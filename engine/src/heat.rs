// Law L8: heat held in blocks, spreading between blocks, leaving at the surface, and the
// multiplier of rates by temperature. The arithmetic is that of docs/spec/worked/L8.py.
// Heat of the cells is added to blocks at the end of the step, so cells hold none between steps.
use crate::world::World;

pub const HLIMIT: i64 = 1 << 60;
const ONE: i64 = 1024;

/// The multiplier `warm` of law L8 part (d), in 1,024ths, for a temperature `t`.
pub fn warm_of(t: i64, t0: i64, tds: i64) -> i64 {
    if tds == 0 {
        return ONE;
    }
    let d = t - t0;
    let whole = d >> tds;
    if whole >= 4 {
        return ONE << 4;
    }
    if whole < -4 {
        return ONE >> 4;
    }
    let frac = (d - (whole << tds)) >> (tds - 10);
    if whole >= 0 {
        (ONE + frac) << whole
    } else {
        (ONE + frac) >> (-whole)
    }
}

/// The multiplier of every block, worked from the heat at the start of the step.
pub struct Warm {
    per_block: Vec<i64>,
    hs: u32,
    bw: usize,
    w: usize,
}

impl Warm {
    pub fn new(world: &World) -> Warm {
        let hs = world.hs;
        let (w, h) = (world.params.width as usize, world.params.height as usize);
        let per_block = world.hb.iter().map(|v| warm_of(v >> (2 * hs), world.t0, world.tds)).collect();
        let _ = h;
        Warm { per_block, hs, bw: w >> hs, w }
    }

    /// The multiplier for the cell `c` (row-major index).
    #[inline(always)]
    pub fn cell(&self, c: usize) -> i64 {
        let (y, x) = (c / self.w, c % self.w);
        self.per_block[(y >> self.hs) * self.bw + (x >> self.hs)]
    }
}

/// An error if the world is not whole blocks, or the settings are out of range.
pub fn check(world: &World) -> Result<(), String> {
    let (w, h) = (world.params.width as usize, world.params.height as usize);
    if world.hs > 4 {
        return Err("hs must be 0 to 4".into());
    }
    if w % (1 << world.hs) != 0 || h % (1 << world.hs) != 0 {
        return Err("the width and depth of the world must be whole blocks".into());
    }
    if world.hb.len() != (w >> world.hs) * (h >> world.hs) {
        return Err("the heat of the blocks does not fit the world".into());
    }
    if !(0..=512).contains(&world.ks) {
        return Err("ks must be 0 to 512".into());
    }
    if world.tds != 0 && !(10..=50).contains(&world.tds) {
        return Err("tds must be 0, or 10 to 50".into());
    }
    Ok(())
}

/// At the end of a step: all heat in species 7 of every cell (in `new`) goes to its block and
/// the cell is set to 0; then the blocks spread and the top row loses, from the heat at the
/// start of the step.
pub fn end_of_step(world: &mut World, new: &mut [i64]) {
    let (w, h) = (world.params.width as usize, world.params.height as usize);
    let cn = w * h;
    let hs = world.hs;
    let (bw, bh) = (w >> hs, h >> hs);
    let old = world.hb.clone();
    let mut nw = old.clone();
    let row = &mut new[crate::chem::HEAT * cn..(crate::chem::HEAT + 1) * cn];
    for (c, v) in row.iter_mut().enumerate() {
        if *v != 0 {
            nw[((c / w) >> hs) * bw + ((c % w) >> hs)] += *v;
            *v = 0;
        }
    }
    let mut gone = 0i64;
    for j in 0..bh {
        for i in 0..bw {
            let a = j * bw + i;
            let mut nb = [usize::MAX; 4];
            let mut n = 2;
            nb[0] = j * bw + (i + 1) % bw;
            nb[1] = j * bw + (i + bw - 1) % bw;
            if j > 0 {
                nb[n] = a - bw;
                n += 1;
            }
            if j < bh - 1 {
                nb[n] = a + bw;
                n += 1;
            }
            for &b in &nb[..n] {
                nw[a] -= (old[a] - old[b]) / 8;
            }
            if j == 0 {
                let q = (old[a] >> 10) * world.ks;
                nw[a] -= q;
                gone += q;
            }
        }
    }
    if nw.iter().any(|v| *v < 0 || *v >= HLIMIT) {
        let at = nw.iter().position(|v| *v < 0 || *v >= HLIMIT).unwrap();
        panic!("step {}: heat of block ({}, {}) out of range", world.step, at % bw, at / bw);
    }
    world.gone += gone;
    world.hb = nw;
}
