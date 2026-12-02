use crate::pieces::{self, Ctx, Grid, Piece, CELL, CONTACT};
use crate::rnd::rnd;

#[derive(Clone, Debug)]
pub struct Params {
    pub width: u32,
    pub height: u32,
    pub species: u32,
    pub den: u64,
    pub num: Vec<u64>,
    pub seed: u64,
}

impl Params {
    pub fn validate(&self) -> Result<(), String> {
        if self.width < 1 || self.height < 1 {
            return Err("width and height must be at least 1".into());
        }
        if self.species < 1 || self.species > 16 {
            return Err("species must be 1 to 16".into());
        }
        if self.den == 0 {
            return Err("den must be positive".into());
        }
        if !self.den.is_power_of_two() {
            return Err("den must be a power of two".into());
        }
        if self.den > 65536 {
            return Err("den must not exceed 65536".into());
        }
        if self.num.len() != self.species as usize {
            return Err("num must have one entry per species".into());
        }
        for (s, n) in self.num.iter().enumerate() {
            if (*n as u128) * 8 > self.den as u128 {
                return Err(format!("8 * num[{}] must not exceed den", s));
            }
        }
        Ok(())
    }
}

pub const SPREAD: u32 = 1;
pub const MOVE: u32 = 2;
pub const MAX_AMOUNT: i64 = 1 << 46;

#[derive(Clone, Debug)]
pub struct World {
    pub params: Params,
    pub step: u64,
    pub processes: u32,
    pub cells: Vec<i64>,
    pub scratch: Vec<i64>,
    pub pieces: Vec<Piece>,
    pub pscratch: Vec<Piece>,
    pub cut_short: u64,
    pub contact: i64,
}

impl World {
    pub fn new(params: Params) -> Result<World, String> {
        params.validate()?;
        let n = params.width as usize * params.height as usize * params.species as usize;
        Ok(World {
            params,
            step: 0,
            processes: SPREAD | MOVE,
            cells: vec![0; n],
            scratch: vec![0; n],
            pieces: Vec::new(),
            pscratch: Vec::new(),
            cut_short: 0,
            contact: CONTACT,
        })
    }

    pub fn fill_uneven(&mut self, fill_max: u64) -> Result<(), String> {
        if fill_max > MAX_AMOUNT as u64 {
            return Err("amount exceeds 2^46".into());
        }
        let (w, h, k) = (self.params.width, self.params.height, self.params.species);
        for y in 0..h {
            for x in 0..w {
                for s in 0..k {
                    let idx = (y as usize * w as usize + x as usize) * k as usize + s as usize;
                    self.cells[idx] =
                        (rnd(self.params.seed, x as u64, y as u64, s as u64) % fill_max) as i64;
                }
            }
        }
        Ok(())
    }

    pub fn put(&mut self, x: u32, y: u32, s: u32, amount: i64) -> Result<(), String> {
        if amount < 0 || amount > MAX_AMOUNT {
            return Err("amount exceeds 2^46".into());
        }
        let idx = (y as usize * self.params.width as usize + x as usize)
            * self.params.species as usize
            + s as usize;
        self.cells[idx] = amount;
        Ok(())
    }

    pub fn total(&self, s: u32) -> i128 {
        let k = self.params.species as usize;
        let mut t: i128 = 0;
        let mut i = s as usize;
        while i < self.cells.len() {
            t += self.cells[i] as i128;
            i += k;
        }
        t
    }

    pub fn min(&self) -> i64 {
        self.cells.iter().copied().min().unwrap_or(0)
    }

    pub fn advance_reference(&mut self, threads: usize) {
        if self.processes & SPREAD != 0 {
            let w = self.params.width as usize;
            let h = self.params.height as usize;
            let k = self.params.species as usize;
            let den = self.params.den as i128;
            let num = &self.params.num;
            let old = &self.cells;
            let mut new = vec![0i64; old.len()];
            let band = |row0: usize, out: &mut [i64]| {
                let rows = out.len() / (w * k);
                for ry in 0..rows {
                    let y = row0 + ry;
                    for x in 0..w {
                        let left = (x + w - 1) % w;
                        let right = (x + 1) % w;
                        for s in 0..k {
                            let idx = (y * w + x) * k + s;
                            let a = old[idx] as i128;
                            let nu = num[s] as i128;
                            let mut sum: i128 = 0;
                            sum += nu * (a - old[(y * w + left) * k + s] as i128) / den;
                            sum += nu * (a - old[(y * w + right) * k + s] as i128) / den;
                            if y > 0 {
                                sum += nu * (a - old[((y - 1) * w + x) * k + s] as i128) / den;
                            }
                            if y + 1 < h {
                                sum += nu * (a - old[((y + 1) * w + x) * k + s] as i128) / den;
                            }
                            out[(ry * w + x) * k + s] = (a - sum) as i64;
                        }
                    }
                }
            };
            let t = threads.max(1);
            if t == 1 {
                band(0, &mut new[..]);
            } else {
                std::thread::scope(|sc| {
                    let mut rest: &mut [i64] = &mut new[..];
                    for i in 0..t {
                        let r0 = i * h / t;
                        let r1 = (i + 1) * h / t;
                        let (head, tail) = rest.split_at_mut((r1 - r0) * w * k);
                        rest = tail;
                        let band = &band;
                        sc.spawn(move || band(r0, head));
                    }
                });
            }
            self.cells = new;
        }
        if self.processes & MOVE != 0 {
            self.step_pieces(threads, true);
        }
        self.step += 1;
    }

    pub fn advance(&mut self, threads: usize) {
        if self.processes & SPREAD != 0 {
            let w = self.params.width as usize;
            let h = self.params.height as usize;
            let k = self.params.species as usize;
            let shift = self.params.den.trailing_zeros();
            let mask = (self.params.den - 1) as i64;
            let num = &self.params.num;
            let old = &self.cells;
            let flow = |nu: i64, a: i64, b: i64| -> i64 {
                let v = nu * (a - b);
                (v + ((v >> 63) & mask)) >> shift
            };
            let band = |row0: usize, out: &mut [i64]| {
                let rows = out.len() / (w * k);
                for ry in 0..rows {
                    let y = row0 + ry;
                    for x in 0..w {
                        let left = (x + w - 1) % w;
                        let right = (x + 1) % w;
                        for s in 0..k {
                            let idx = (y * w + x) * k + s;
                            let a = old[idx];
                            let nu = num[s] as i64;
                            let mut sum: i64 = 0;
                            sum += flow(nu, a, old[(y * w + left) * k + s]);
                            sum += flow(nu, a, old[(y * w + right) * k + s]);
                            if y > 0 {
                                sum += flow(nu, a, old[((y - 1) * w + x) * k + s]);
                            }
                            if y + 1 < h {
                                sum += flow(nu, a, old[((y + 1) * w + x) * k + s]);
                            }
                            out[(ry * w + x) * k + s] = a - sum;
                        }
                    }
                }
            };
            let t = threads.max(1);
            let new = &mut self.scratch;
            if t == 1 {
                band(0, &mut new[..]);
            } else {
                std::thread::scope(|sc| {
                    let mut rest: &mut [i64] = &mut new[..];
                    for i in 0..t {
                        let r0 = i * h / t;
                        let r1 = (i + 1) * h / t;
                        let (head, tail) = rest.split_at_mut((r1 - r0) * w * k);
                        rest = tail;
                        let band = &band;
                        sc.spawn(move || band(r0, head));
                    }
                });
            }
            std::mem::swap(&mut self.cells, &mut self.scratch);
        }
        if self.processes & MOVE != 0 {
            self.step_pieces(threads, false);
        }
        self.step += 1;
    }

    pub fn wp(&self) -> i64 {
        self.params.width as i64 * CELL
    }

    pub fn yf(&self) -> i64 {
        self.params.height as i64 * CELL
    }

    fn ctx(&self) -> Ctx {
        Ctx { wp: self.wp(), yf: self.yf(), seed: self.params.seed, step: self.step, kfac: self.contact }
    }

    pub fn add_piece(&mut self, x: i64, y: i64, r: i64, w: i64, s: i64) -> Result<u64, String> {
        if r < 4096 || r > 1_048_576 {
            return Err("r must be 4096 to 1048576".into());
        }
        if w.abs() > (1i64 << 40) {
            return Err("|w| must not exceed 2^40".into());
        }
        if s < 1 || s > 1024 {
            return Err("s must be 1 to 1024".into());
        }
        if x < 0 || x >= self.wp() {
            return Err("x outside the world".into());
        }
        if y < 0 || y > self.yf() {
            return Err("y outside the world".into());
        }
        let n = self.pieces.len() as u64;
        self.pieces.push(Piece { n, x, y, r, w, s, ux: 0, uy: 0, qx: 0, qy: 0 });
        Ok(n)
    }

    fn step_pieces(&mut self, threads: usize, single: bool) {
        let ctx = self.ctx();
        let mut new = std::mem::take(&mut self.pscratch);
        self.cut_short += pieces::step_all(&self.pieces, &mut new, &ctx, threads, single);
        self.pscratch = std::mem::replace(&mut self.pieces, new);
    }

    /// Sums over pieces for the present state: total force along x, total force along y
    /// (contacts, floor, surface and weight), and the signed sum of wall pushes along y.
    pub fn contact_sums(&self) -> (i64, i64, i64) {
        let ctx = self.ctx();
        let grid = Grid::build(&self.pieces, ctx.wp, ctx.yf, true);
        let mut buf = Vec::new();
        let (mut sx, mut sy, mut sw) = (0i64, 0i64, 0i64);
        for i in 0..self.pieces.len() {
            let f = pieces::forces(i, &self.pieces, &grid, &ctx, &mut buf);
            sx += f.fx;
            sy += f.fy;
            sw += f.wall;
        }
        (sx, sy, sw)
    }

    pub fn overlap_energy(&self) -> i128 {
        let ctx = self.ctx();
        let p = &self.pieces;
        let mut e: i128 = 0;
        for i in 0..p.len() {
            for j in i + 1..p.len() {
                if let Some(q) = pieces::pair(&p[i], &p[j], &ctx) {
                    e += q.n as i128 * q.o as i128;
                }
            }
            e += pieces::walls(&p[i], &ctx).2;
        }
        e
    }

    /// The same figure as `deepest_overlap`, found through the neighbour grid (for large worlds).
    pub fn deepest_overlap_grid(&self) -> i64 {
        let ctx = self.ctx();
        let p = &self.pieces;
        let grid = Grid::build(p, ctx.wp, ctx.yf, false);
        let mut worst = 0i64;
        for (i, a) in p.iter().enumerate() {
            worst = worst.max(a.y + a.r - ctx.yf);
            grid.for_each(a.x, a.y, |j| {
                if j <= i {
                    return;
                }
                let b = &p[j];
                let mut dx = b.x - a.x;
                let half = ctx.wp / 2;
                if dx > half {
                    dx -= ctx.wp;
                } else if dx < -half {
                    dx += ctx.wp;
                }
                let dy = b.y - a.y;
                let rs = a.r + b.r;
                if dx.abs() > rs || dy.abs() > rs {
                    return;
                }
                let d = pieces::isqrt((dx * dx + dy * dy) as u64) as i64;
                worst = worst.max(rs - d);
            });
        }
        worst
    }

    pub fn deepest_overlap(&self) -> i64 {
        let ctx = self.ctx();
        let p = &self.pieces;
        let mut worst = 0i64;
        for i in 0..p.len() {
            let a = &p[i];
            worst = worst.max(a.y + a.r - ctx.yf);
            for j in i + 1..p.len() {
                let b = &p[j];
                let mut dx = b.x - a.x;
                let half = ctx.wp / 2;
                if dx > half {
                    dx -= ctx.wp;
                } else if dx < -half {
                    dx += ctx.wp;
                }
                let dy = b.y - a.y;
                let rs = a.r + b.r;
                if dx.abs() > rs || dy.abs() > rs {
                    continue;
                }
                let d = pieces::isqrt((dx * dx + dy * dy) as u64) as i64;
                worst = worst.max(rs - d);
            }
        }
        worst
    }

    pub fn reach_count(&self) -> u64 {
        pieces::count_reach(&self.pieces, &self.ctx())
    }
}
