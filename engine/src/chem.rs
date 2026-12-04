// Law L5: the chemistry of three elements, an oxidant, built matter and the account of energy.
// The arithmetic is that of docs/spec/worked/L5.py, operation for operation, every division
// rounded toward zero. Every part reads the state at the start of the step; every amount is a
// function of old values only, and every sum is of integers, so the result does not depend on
// how the work is divided between threads.
//
// Species 0 to 7 of the water: A oxidised, A reduced, B oxidised, B reduced, C oxidised,
// C reduced, the oxidant, heat.
use crate::pieces::{Piece, CELL};
use crate::rnd::rnd;
use crate::heat::Warm;
use crate::world::World;
use std::sync::atomic::AtomicU64;

/// Time spent (nanoseconds, all runs of this process) in the chemistry of the cells and of
/// the pieces. For `fe bench-pieces --chemistry`.
pub static CELLS_NS: AtomicU64 = AtomicU64::new(0);
pub static PIECES_NS: AtomicU64 = AtomicU64::new(0);

pub const OX: usize = 6;
pub const HEAT: usize = 7;
pub const E_RED: i64 = 8;
pub const E_BOND: i64 = 1;
pub const COST_RED: i64 = 2 * E_RED;
pub const GAIN_OXI: i64 = E_RED / 2;
pub const COST_SYN: i64 = 2 * E_BOND;
pub const STORE: i64 = 4;
pub const MAX_AMOUNT: i64 = 1 << 46;

/// What a piece holds for law L5. Kept apart from `Piece`, in the world's order of pieces.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Chem {
    pub built: [i64; 3],
    pub e: i64,
    pub kd: i64,
    pub kt: i64,
    pub red: [i64; 3],
    pub oxi: [i64; 3],
    pub syn: [i64; 3],
    pub brk: [i64; 3],
    pub income: i64,
}

impl Chem {
    /// True if any field is above 0.
    pub fn any(&self) -> bool {
        self.built.iter().chain(&self.red).chain(&self.oxi).chain(&self.syn).chain(&self.brk).any(|v| *v > 0)
            || self.e > 0
            || self.kd > 0
            || self.kt > 0
            || self.income > 0
    }
}

/// Part (1) for the cells `c0 ..` of one chunk. `blocks[s]` is the chunk of species `s`'s block
/// of the new amounts. Returns the first cell where heat would pass the limit.
fn cells_chunk(old: &[i64], cn: usize, c0: usize, blocks: &mut [&mut [i64]], kself: &[i64; 3], warm: Option<&Warm>) -> Option<usize> {
    let len = blocks[0].len();
    let mut bad = None;
    for li in 0..len {
        let i = c0 + li;
        let ox = old[OX * cn + i];
        if ox < 65536 {
            continue;
        }
        for k in 0..3 {
            let (o, r) = (2 * k, 2 * k + 1);
            let xr = old[r * cn + i];
            let q = (((xr >> 16) * (ox >> 16)) >> 8) * kself[k];
            let mut q = q.min(xr >> 3).min(ox >> 4);
            if q != 0 {
                if let Some(wm) = warm {
                    q = ((q * wm.cell(i)) >> 10).min(xr >> 3).min(ox >> 4);
                }
            }
            if q != 0 {
                blocks[r][li] -= q;
                blocks[o][li] += q;
                blocks[OX][li] -= q;
                blocks[HEAT][li] += E_RED * q;
                if blocks[HEAT][li] > MAX_AMOUNT && bad.is_none() {
                    bad = Some(i);
                }
            }
        }
    }
    bad
}

/// Part (1), in every cell: oxidation by itself. Reads the old amounts, changes `new`.
pub fn cells(world: &World, new: &mut [i64], threads: usize, warm: Option<&Warm>) {
    let cn = world.params.width as usize * world.params.height as usize;
    let old = &world.cells;
    let t = threads.max(1).min(cn);
    let cs = (cn + t - 1) / t;
    let (head, _) = new.split_at_mut(8 * cn);
    let mut its: Vec<_> = head.chunks_mut(cn).map(|b| b.chunks_mut(cs)).collect();
    let mut work: Vec<(usize, Vec<&mut [i64]>)> = Vec::new();
    let mut c0 = 0;
    while c0 < cn {
        work.push((c0, its.iter_mut().map(|it| it.next().unwrap()).collect()));
        c0 += cs;
    }
    let kself = world.kself;
    let bad: Option<usize> = if work.len() == 1 {
        let (c0, mut blocks) = work.pop().unwrap();
        cells_chunk(old, cn, c0, &mut blocks, &kself, warm)
    } else {
        std::thread::scope(|sc| {
            let hs: Vec<_> = work
                .into_iter()
                .map(|(c0, mut blocks)| sc.spawn(move || cells_chunk(old, cn, c0, &mut blocks, &kself, warm)))
                .collect();
            hs.into_iter().filter_map(|h| h.join().unwrap()).min()
        })
    };
    if let Some(i) = bad {
        let w = world.params.width as usize;
        panic!("step {}: heat in cell ({}, {}) would pass 2^46", world.step, i % w, i / w);
    }
}

/// Parts (2) and (3) for one piece. `m` is the old pool (first eight species), `pool` the
/// pool now (the old one plus what exchange gave). Returns the heat made and whether the
/// spending was cut to the usable energy.
fn one_piece(n: u64, ch: &mut Chem, m: &[i64], pool: &mut [i64], seed: u64, step: u64, warm: i64) -> (i64, bool) {
    let mut heat = 0i64;
    let b = &mut ch.built;
    // (2) decay of built matter into the pool
    let mut dec = [0i64; 3];
    for k in 0..3 {
        let v = b[k] * ch.kd;
        let mut q = v >> 20;
        if (rnd(seed, step, n, k as u64) & ((1 << 20) - 1)) < (v & ((1 << 20) - 1)) as u64 {
            q += 1;
        }
        dec[k] = q.min((b[k] >> 3).max(b[k].min(1)));
    }
    // (3) what the piece does by its own action, each as a share of its capacity
    let cap = (b[1] * ch.kt) >> 10;
    let cap = (cap * warm) >> 10;
    let dsum = 1024.max(
        ch.red.iter().sum::<i64>() + ch.oxi.iter().sum::<i64>() + ch.syn.iter().sum::<i64>() + ch.brk.iter().sum::<i64>(),
    );
    let (mut red, mut oxi, mut syn, mut brk) = ([0i64; 3], [0i64; 3], [0i64; 3], [0i64; 3]);
    for k in 0..3 {
        let (o, r) = (2 * k, 2 * k + 1);
        red[k] = ((cap * ch.red[k]) / dsum).min(m[o] >> 2);
        oxi[k] = ((cap * ch.oxi[k]) / dsum).min(m[r] >> 3).min(m[OX] >> 3);
        syn[k] = ((cap * ch.syn[k]) / dsum).min(m[r] >> 3);
        brk[k] = ((cap * ch.brk[k]) / dsum).min(b[k] >> 3);
    }
    let mut cost = COST_RED * red.iter().sum::<i64>() + COST_SYN * syn.iter().sum::<i64>();
    let mut cut = false;
    if cost > ch.e {
        let f = (ch.e * 1024) / cost;
        for k in 0..3 {
            red[k] = (red[k] * f) >> 10;
            syn[k] = (syn[k] * f) >> 10;
        }
        cost = COST_RED * red.iter().sum::<i64>() + COST_SYN * syn.iter().sum::<i64>();
        cut = true;
    }
    for k in 0..3 {
        let (o, r) = (2 * k, 2 * k + 1);
        pool[o] += oxi[k] - red[k];
        pool[r] += red[k] - oxi[k] - syn[k] + brk[k] + dec[k];
        pool[OX] += red[k] - oxi[k];
        b[k] += syn[k] - brk[k] - dec[k];
    }
    let (sr, so, ss, sb, sd) = (
        red.iter().sum::<i64>(),
        oxi.iter().sum::<i64>(),
        syn.iter().sum::<i64>(),
        brk.iter().sum::<i64>(),
        dec.iter().sum::<i64>(),
    );
    heat += E_RED * sr + (E_RED - GAIN_OXI) * so + E_BOND * ss;
    heat += E_BOND * (sb + sd);
    let mut e = ch.e - cost + GAIN_OXI * so + ch.income;
    let top = STORE * b.iter().sum::<i64>();
    if e > top {
        heat += e - top;
        e = top;
    }
    ch.e = e;
    (heat, cut)
}

/// Parts (2) and (3), every piece. `oldpools` is the pool of every piece at the start of the
/// step. Adds the heat of each piece to the cell its centre was in at the start of the step
/// (`new` is the new amounts, the pieces have not moved yet). Returns the energy come in.
pub fn pieces(world: &mut World, oldpools: &[i64], new: &mut [i64], threads: usize, warm: Option<&Warm>) {
    let n = world.pieces.len();
    if n == 0 {
        return;
    }
    let k = world.params.species as usize;
    let (w, h) = (world.params.width as usize, world.params.height as usize);
    let cn = w * h;
    let seed = world.params.seed;
    let step = world.step;
    let mut heat = vec![0i64; n];
    // the multiplier of each piece's cell, from the heat at the start of the step
    let wv: Vec<i64> = world
        .pieces
        .iter()
        .map(|a| match warm {
            None => 1024,
            Some(wm) => {
                let cx = a.x.div_euclid(CELL).rem_euclid(w as i64) as usize;
                let cy = a.y.div_euclid(CELL).clamp(0, h as i64 - 1) as usize;
                wm.cell(cy * w + cx)
            }
        })
        .collect();
    let wv = &wv[..];
    let t = threads.max(1).min(n);
    let (pieces, chem, pools) = (&world.pieces, &mut world.chem, &mut world.pools);
    let work = |i0: usize, ch: &mut [Chem], pl: &mut [i64], ht: &mut [i64]| -> u64 {
        let mut scaled = 0u64;
        for li in 0..ch.len() {
            let i = i0 + li;
            let (hv, cut) = one_piece(
                pieces[i].n,
                &mut ch[li],
                &oldpools[i * k..i * k + 8],
                &mut pl[li * k..li * k + 8],
                seed,
                step,
                wv[i],
            );
            ht[li] = hv;
            scaled += cut as u64;
        }
        scaled
    };
    let scaled: u64 = if t == 1 {
        work(0, &mut chem[..], &mut pools[..], &mut heat[..])
    } else {
        std::thread::scope(|sc| {
            let (mut cr, mut pr, mut hr): (&mut [Chem], &mut [i64], &mut [i64]) = (&mut chem[..], &mut pools[..], &mut heat[..]);
            let mut hs = Vec::new();
            for ti in 0..t {
                let (i0, i1) = (ti * n / t, (ti + 1) * n / t);
                let (c1, c2) = cr.split_at_mut(i1 - i0);
                cr = c2;
                let (p1, p2) = pr.split_at_mut((i1 - i0) * k);
                pr = p2;
                let (h1, h2) = hr.split_at_mut(i1 - i0);
                hr = h2;
                let work = &work;
                hs.push(sc.spawn(move || work(i0, c1, p1, h1)));
            }
            hs.into_iter().map(|j| j.join().unwrap()).sum()
        })
    };
    world.scaled += scaled;
    let mut light = 0i64;
    for i in 0..n {
        light += world.chem[i].income;
        let a: &Piece = &world.pieces[i];
        let cx = a.x.div_euclid(CELL).rem_euclid(w as i64) as usize;
        let cy = a.y.div_euclid(CELL).clamp(0, h as i64 - 1) as usize;
        let cell = cy * w + cx;
        let v = &mut new[HEAT * cn + cell];
        *v += heat[i];
        if *v > MAX_AMOUNT {
            panic!("step {}: heat in cell ({}, {}) would pass 2^46", world.step, cx, cy);
        }
    }
    world.light += light;
}

/// Law L7: the rate of each piece from its make-up and the usable energy it holds, and the
/// loss from the store. Worked at the start of the step, before anything else. Returns, for
/// each piece that lost energy, the cell of its centre and the amount (heat, added after the
/// chemistry).
pub const KD: i64 = 768;
pub const KL: u32 = 12;
pub const CMIN: i64 = 32;

pub fn digest(world: &mut World, warm: Option<&Warm>) -> Vec<(usize, i64)> {
    let (w, h) = (world.params.width as usize, world.params.height as usize);
    let mut leaks = Vec::new();
    let (world_kd, world_kl) = (world.kd, world.kl);
    for (i, ch) in world.chem.iter_mut().enumerate() {
        let tot: i64 = ch.built.iter().sum();
        ch.kd = if tot == 0 {
            0
        } else {
            let cat = ((ch.built[1] * 1024) / tot).max(CMIN);
            let base = (world_kd * cat) >> 10;
            let top = STORE * tot;
            let lack = top - ch.e.min(top);
            (base * lack) / top
        };
        let a = &world.pieces[i];
        let cx = a.x.div_euclid(CELL).rem_euclid(w as i64) as usize;
        let cy = a.y.div_euclid(CELL).clamp(0, h as i64 - 1) as usize;
        if let Some(wm) = warm {
            ch.kd = (ch.kd * wm.cell(cy * w + cx)) >> 10;
        }
        let leak = if ch.e > 0 { ((ch.e * world_kl) >> KL).max(1) } else { 0 };
        ch.e -= leak;
        leaks.push((cy * w + cx, leak));
    }
    leaks
}
