// E008: one world cut across between two devices; the two rows at the join are exchanged each step.
use crate::cl;
use fickle_engine::world::World;
use std::time::Instant;

pub const SOURCE: &str = include_str!("split.cl");
pub const KERNEL: &str = "spread_band";

/// Row `y` of the world as k blocks of w (index s*w + x).
fn row_planes(world: &World, y: usize) -> Vec<i64> {
    let (w, k) = (world.params.width as usize, world.params.species as usize);
    let mut t = vec![0i64; w * k];
    for s in 0..k {
        for x in 0..w {
            t[s * w + x] = world.cells[s * w * (world.params.height as usize) + y * w + x];
        }
    }
    t
}

struct Band<'a> {
    s: &'a cl::Session,
    bufs: [cl::Buffer; 2],
    num: cl::Buffer,
    halo: cl::Buffer,
    edge: cl::Buffer,
    cur: usize,
    y0: usize,
    hb: usize,
    has_up: i32,
    has_dn: i32,
}

impl<'a> Band<'a> {
    fn new(s: &'a cl::Session, world: &World, y0: usize, y1: usize, has_up: i32, has_dn: i32)
           -> Result<Band<'a>, String> {
        let p = &world.params;
        let (w, k) = (p.width as usize, p.species as usize);
        let hb = y1 - y0;
        let n = w * hb;
        let mut t = vec![0i64; n * k];
        for sp in 0..k {
            for y in 0..hb {
                for x in 0..w {
                    t[sp * n + y * w + x] = world.cells[sp * w * (world.params.height as usize) + (y0 + y) * w + x];
                }
            }
        }
        let bufs = [s.buffer(n * k)?, s.buffer(n * k)?];
        s.write(&bufs[0], &t)?;
        let num = s.buffer(p.num.len())?;
        let numv: Vec<i64> = p.num.iter().map(|v| *v as i64).collect();
        s.write(&num, &numv)?;
        let halo = s.buffer(2 * w * k)?;
        s.write(&halo, &vec![0i64; 2 * w * k])?;
        let edge = s.buffer(2 * w * k)?;
        Ok(Band { s, bufs, num, halo, edge, cur: 0, y0, hb, has_up, has_dn })
    }
    fn enqueue(&mut self, p: &fickle_engine::world::Params) -> Result<(), String> {
        let (i, o) = (self.cur, 1 - self.cur);
        self.s.band(&self.bufs[i], &self.bufs[o], &self.num, &self.halo, &self.edge, p.width as i32,
                    self.hb as i32, p.species as i32, p.den.trailing_zeros() as i32, (p.den - 1) as i64,
                    self.has_up, self.has_dn)?;
        self.cur = o;
        Ok(())
    }
    fn read_into(&self, out: &mut World) -> Result<(), String> {
        let p = &out.params;
        let (w, k) = (p.width as usize, p.species as usize);
        let n = w * self.hb;
        let mut t = vec![0i64; n * k];
        self.s.read(&self.bufs[self.cur], &mut t)?;
        for sp in 0..k {
            for y in 0..self.hb {
                for x in 0..w {
                    out.cells[sp * w * (out.params.height as usize) + (self.y0 + y) * w + x] = t[sp * n + y * w + x];
                }
            }
        }
        Ok(())
    }
}

pub struct Split<'a> {
    world: World,
    a: Band<'a>, // rows 0..h0, device 0
    b: Band<'a>, // rows h0..H, device 1
    pub steps: u64,
    pub exchange_ns: u128,
}

impl<'a> Split<'a> {
    pub fn new(s0: &'a cl::Session, s1: &'a cl::Session, world: &World, h0: usize) -> Result<Split<'a>, String> {
        let h = world.params.height as usize;
        if h0 < 1 || h0 >= h {
            return Err(format!("cut at row {} of {} leaves a side empty", h0, h));
        }
        let (w, k) = (world.params.width as usize, world.params.species as usize);
        let a = Band::new(s0, world, 0, h0, 0, 1)?;
        let b = Band::new(s1, world, h0, h, 1, 0)?;
        // device 0's copy of row h0 (below its band), device 1's copy of row h0-1 (above its band)
        s0.write_at(&a.halo, k * w, &row_planes(world, h0))?;
        s1.write_at(&b.halo, 0, &row_planes(world, h0 - 1))?;
        Ok(Split { world: world.clone(), a, b, steps: 0, exchange_ns: 0 })
    }

    /// Both devices compute at once; then 2 reads and 2 writes carry the join rows.
    pub fn run(&mut self, n: u64) -> Result<(), String> {
        let p = self.world.params.clone();
        let kw = p.width as usize * p.species as usize;
        let mut ra = vec![0i64; kw];
        let mut rb = vec![0i64; kw];
        for _ in 0..n {
            self.a.enqueue(&p)?;
            self.b.enqueue(&p)?;
            self.a.s.flush()?;
            self.b.s.flush()?;
            self.a.s.finish()?;
            self.b.s.finish()?;
            let t = Instant::now();
            self.a.s.read_at(&self.a.edge, kw, &mut ra)?; // last row of the upper band
            self.b.s.read_at(&self.b.edge, 0, &mut rb)?; // first row of the lower band
            self.b.s.write_at(&self.b.halo, 0, &ra)?;
            self.a.s.write_at(&self.a.halo, kw, &rb)?;
            self.exchange_ns += t.elapsed().as_nanos();
            self.steps += 1;
        }
        Ok(())
    }

    pub fn read(&self) -> Result<World, String> {
        let mut out = self.world.clone();
        self.a.read_into(&mut out)?;
        self.b.read_into(&mut out)?;
        out.step = self.world.step + self.steps;
        Ok(out)
    }
}
