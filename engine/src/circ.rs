// Law L11: the circulation of the water. The arithmetic is that of docs/spec/worked/L11.py,
// operation for operation: the flow across every side from `psi` (made once, when the world is
// made or loaded), part (a) the carrying of what is dissolved every `2^nc` steps, and part (b)
// the water's move for a piece (used by law L2's movement in `pieces.rs`).
//
// Part (a) works every cell from its own four sides and the old amounts only, so that the result
// does not depend on the order of work or on the number of threads.
use crate::pieces::CELL;
use crate::world::World;

/// No flow is greater than `2^(cq + nc - SPEED_LIMIT)`.
pub const SPEED_LIMIT: i64 = 7;

/// The flow across the sides. `u[j * w + i]` is the flow across the left side of cell `(i, j)`,
/// positive to the right; `v[j * w + i]` the flow across its upper side, positive downward (row
/// `h` is the floor, zero).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Flow {
    pub w: usize,
    pub h: usize,
    pub cq: u32,
    pub nc: u32,
    pub u: Vec<i64>,
    pub v: Vec<i64>,
}

/// `psi` at the corner `(i, j)`: the corner `i` across and `j` down in a roll, the sign reversed
/// in every second roll; zero along the surface and from row `cd` down.
fn psi(i: usize, j: usize, cw: i64, cd: i64, cs: u32) -> Result<i64, String> {
    if j == 0 || j as i64 >= cd {
        return Ok(0);
    }
    let (k, il) = (i as i64 / cw, i as i64 % cw);
    let j = j as i64;
    let v = ((il as i128 * (cw - il) as i128 * j as i128 * (cd - j) as i128 * (cd - j) as i128) >> cs) as i128;
    let v = i64::try_from(v).map_err(|_| "psi does not fit in 64 bits".to_string())?;
    Ok(if k & 1 == 1 { -v } else { v })
}

impl Flow {
    /// The flow of the trial rolls, or the reason it is refused.
    pub fn new(w: usize, h: usize, cw: i64, cd: i64, cs: i64, cq: i64, nc: i64) -> Result<Flow, String> {
        if cw < 1 || cd < 0 || !(0..=62).contains(&cs) || !(1..=40).contains(&cq) || !(0..=20).contains(&nc) {
            return Err(format!("the circulation constants cw {} cd {} cs {} cq {} nc {} are out of range", cw, cd, cs, cq, nc));
        }
        if cq + nc < SPEED_LIMIT {
            return Err(format!("cq + nc must be at least {}", SPEED_LIMIT));
        }
        if cq + nc - SPEED_LIMIT > 16 {
            return Err("2^(cq + nc - 7) must not exceed 2^16, or an amount times a flow may not fit in 64 bits".into());
        }
        if w as i64 % (2 * cw) != 0 {
            return Err(format!("the width {} is not an even number of rolls of {} cells", w, cw));
        }
        if cd > h as i64 {
            return Err(format!("a roll {} rows deep is deeper than the world ({} rows)", cd, h));
        }
        let (cs, cq, nc) = (cs as u32, cq as u32, nc as u32);
        let mut u = vec![0i64; w * h];
        let mut v = vec![0i64; w * (h + 1)];
        for j in 0..h {
            for i in 0..w {
                u[j * w + i] = psi(i, j + 1, cw, cd, cs)? - psi(i, j, cw, cd, cs)?;
            }
        }
        for j in 0..=h {
            for i in 0..w {
                v[j * w + i] = psi(i, j, cw, cd, cs)? - psi((i + 1) % w, j, cw, cd, cs)?;
            }
        }
        let top = 1i64 << (cq + nc - SPEED_LIMIT as u32);
        if let Some(f) = u.iter().chain(v.iter()).map(|f| f.abs()).max() {
            if f > top {
                return Err(format!("the flow {} across a side is greater than 2^(cq + nc - 7) = {}", f, top));
            }
        }
        let half = 1i64 << (cq - 1);
        for j in 0..h {
            for i in 0..w {
                let a = j * w + i;
                let out = (-u[a]).max(0) + u[j * w + (i + 1) % w].max(0) + (-v[a]).max(0) + v[a + w].max(0);
                if out > half {
                    return Err(format!("cell ({}, {}) would give up {} in an act, more than half ({}) of what it holds", i, j, out, half));
                }
            }
        }
        Ok(Flow { w, h, cq, nc, u, v })
    }

    /// The water's move in one step round the cell of the point `(x, y)` (the row held inside the
    /// world): `((U(i, j) + U(i+1, j)) * 32768) / 2^(cq + nc)` across and the same of `V` down,
    /// each rounded toward zero.
    pub fn water_move(&self, x: i64, y: i64) -> (i64, i64) {
        let w = self.w;
        let i = x.div_euclid(CELL).rem_euclid(w as i64) as usize;
        let j = y.div_euclid(CELL).clamp(0, self.h as i64 - 1) as usize;
        let a = j * w + i;
        let r = j * w + (i + 1) % w;
        let den = 1i64 << (self.cq + self.nc);
        ((self.u[a] + self.u[r]) * 32768 / den, (self.v[a] + self.v[a + w]) * 32768 / den)
    }
}

/// One row of the new amounts of one species from the old ones.
fn row(fl: &Flow, old: &[i64], y: usize, out: &mut [i64]) {
    let w = fl.w;
    let cq = fl.cq;
    for x in 0..w {
        let a = y * w + x;
        let lx = if x == 0 { w - 1 } else { x - 1 };
        let rx = if x + 1 == w { 0 } else { x + 1 };
        let me = old[a];
        let mut v = me;
        // the left side: positive flow enters this cell from the left
        let f = fl.u[a];
        if f > 0 {
            v += (old[y * w + lx] * f) >> cq;
        } else if f < 0 {
            v -= (me * -f) >> cq;
        }
        // the right side is the left side of the cell on the right
        let f = fl.u[y * w + rx];
        if f > 0 {
            v -= (me * f) >> cq;
        } else if f < 0 {
            v += (old[y * w + rx] * -f) >> cq;
        }
        // the upper side: positive flow enters this cell from above (row 0 has none)
        let f = fl.v[a];
        if f > 0 {
            v += (old[a - w] * f) >> cq;
        } else if f < 0 {
            v -= (me * -f) >> cq;
        }
        // the lower side is the upper side of the cell below (the floor has none)
        let f = fl.v[a + w];
        if f > 0 {
            v -= (me * f) >> cq;
        } else if f < 0 {
            v += (old[a + w] * -f) >> cq;
        }
        out[x] = v;
    }
}

/// Part (a): every dissolved species carried across every side with a flow. `scratch` is
/// kept by the caller between acts. A species with nothing in it is left alone.
pub fn circulate(world: &mut World, scratch: &mut Vec<i64>, threads: usize) {
    let fl = match &world.flow {
        Some(f) => f,
        None => return,
    };
    let (w, h) = (fl.w, fl.h);
    let k = world.params.species as usize;
    let n = w * h;
    scratch.resize(n, 0);
    for s in 0..k {
        let block = &mut world.cells[s * n..(s + 1) * n];
        if block.iter().all(|v| *v == 0) {
            continue;
        }
        {
            let old: &[i64] = block;
            let band = |r0: usize, out: &mut [i64]| {
                for lr in 0..out.len() / w {
                    row(fl, old, r0 + lr, &mut out[lr * w..(lr + 1) * w]);
                }
            };
            let t = threads.max(1).min(h);
            if t == 1 {
                band(0, &mut scratch[..n]);
            } else {
                std::thread::scope(|sc| {
                    let mut rest: &mut [i64] = &mut scratch[..n];
                    for i in 0..t {
                        let (r0, r1) = (i * h / t, (i + 1) * h / t);
                        let (head, tail) = rest.split_at_mut((r1 - r0) * w);
                        rest = tail;
                        let band = &band;
                        sc.spawn(move || band(r0, head));
                    }
                });
            }
        }
        block.copy_from_slice(&scratch[..n]);
    }
}
