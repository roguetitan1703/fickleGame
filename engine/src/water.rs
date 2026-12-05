// Law L4: pieces and the water. Part (a), matter in the way of spreading (a factor for each path
// between two neighbouring cells), and part (b), exchange between a piece's pool and the cells
// round it at eight places. The arithmetic is that of docs/spec/worked/L4.py, operation for
// operation, every division rounded toward zero.
//
// Every amount moved is worked from old values only and each is computed once and applied to
// both its holders, so the result does not depend on how the work is divided between threads.
use crate::pieces::{Piece, CELL};
use crate::world::{World, CHEMISTRY, CIRCULATE, DIGEST, DIVIDE, EXCHANGE, GENOME, HEAT, LIGHT, MAKEUP, MOVE, OBSTRUCT, SPREAD};
use std::sync::atomic::{AtomicU64, Ordering};

/// Time spent (nanoseconds, all runs of this process) in spreading, in the factors and places,
/// in exchange and in the movement of pieces. For `fe bench-pieces`.
pub static SPREAD_NS: AtomicU64 = AtomicU64::new(0);
pub static FACTORS_NS: AtomicU64 = AtomicU64::new(0);
pub static EXCHANGE_NS: AtomicU64 = AtomicU64::new(0);
pub static MOVE_NS: AtomicU64 = AtomicU64::new(0);

const ONE: i64 = 1024;
const QS: i64 = 1 << 30;
const B: i64 = 1 << 15;
const OUT: i64 = 49152;
const C8: i64 = 30274;
const S8: i64 = 12540;
/// The eight places: (part along the axis, part across it).
const PLACES: [(i64, i64); 8] =
    [(C8, S8), (S8, C8), (-S8, C8), (-C8, S8), (-C8, -S8), (-S8, -C8), (S8, -C8), (C8, -S8)];

/// The factor of every path: `gx[a]` from the centre of cell `a` to the cell on its right,
/// `gy[a]` to the cell below. 1,024 where no piece touches.
pub struct Factors {
    pub gx: Vec<u16>,
    pub gy: Vec<u16>,
}

fn short(dx: i64, wp: i64) -> i64 {
    if dx > wp / 2 {
        dx - wp
    } else if dx < -(wp / 2) {
        dx + wp
    } else {
        dx
    }
}

pub fn factors(pieces: &[Piece], w: usize, h: usize) -> Factors {
    let mut gx = vec![1024u16; w * h];
    let mut gy = vec![1024u16; w * h];
    let wp = w as i64 * CELL;
    for a in pieces {
        let g = a.pt;
        if g >= 1024 {
            continue;
        }
        let r = a.r;
        let rr = r * r;
        let i0 = (a.x - r).div_euclid(CELL) - 1;
        let i1 = (a.x + r).div_euclid(CELL) + 1;
        let j0 = ((a.y - r).div_euclid(CELL) - 1).max(0);
        let j1 = ((a.y + r).div_euclid(CELL) + 1).min(h as i64 - 1);
        let mut j = j0;
        while j <= j1 {
            let yc = j * CELL + CELL / 2;
            for ii in i0..=i1 {
                let i = ii.rem_euclid(w as i64);
                let x0 = i * CELL + CELL / 2;
                let dx = short(a.x - x0, wp);
                let dy = a.y - yc;
                let ex = dx - dx.max(0).min(CELL);
                let at = j as usize * w + i as usize;
                if ex * ex + dy * dy <= rr && g < gx[at] {
                    gx[at] = g;
                }
                if j < h as i64 - 1 {
                    let ey = dy - dy.max(0).min(CELL);
                    if dx * dx + ey * ey <= rr && g < gy[at] {
                        gy[at] = g;
                    }
                }
            }
            j += 1;
        }
    }
    Factors { gx, gy }
}

/// The cell of each place (`cellof[8 * piece + k]`, -1 for none) and, for each cell, the shift
/// that limits what its places may take from it in one step.
pub struct Places {
    pub cellof: Vec<i32>,
    pub sh: Vec<u8>,
}

pub fn places(pieces: &[Piece], w: usize, h: usize) -> Places {
    let mut cellof = vec![-1i32; pieces.len() * 8];
    let mut count = vec![0u32; w * h];
    for (pi, a) in pieces.iter().enumerate() {
        for (k, &(ca, sp)) in PLACES.iter().enumerate() {
            let dx = (ca * a.ax - sp * a.ay) / QS;
            let dy = (ca * a.ay + sp * a.ax) / QS;
            let px = a.x + (dx * (a.r + OUT)) / B;
            let py = a.y + (dy * (a.r + OUT)) / B;
            let j = py.div_euclid(CELL);
            if j < 0 || j >= h as i64 {
                continue;
            }
            let i = px.div_euclid(CELL).rem_euclid(w as i64);
            let c = j as usize * w + i as usize;
            cellof[pi * 8 + k] = c as i32;
            count[c] += 1;
        }
    }
    let sh = count
        .iter()
        .map(|&n| if n > 0 { 2 + (64 - ((n - 1) as u64).leading_zeros()) as u8 } else { 2 })
        .collect();
    Places { cellof, sh }
}

#[inline(always)]
fn cut(v: i64, g: i64) -> i64 {
    let v = v * g;
    (v + ((v >> 63) & 1023)) >> 10
}

/// One row (species `r / h`, row `r % h`) of the new amounts, spreading with the factors if any.
#[allow(clippy::too_many_arguments)]
fn spread_row(
    old: &[i64],
    r: usize,
    out: &mut [i64],
    w: usize,
    h: usize,
    nu: i64,
    mask: i64,
    shift: u32,
    fac: Option<&Factors>,
) {
    let y = r % h;
    let row = &old[r * w..(r + 1) * w];
    let up: &[i64] = if y == 0 { row } else { &old[(r - 1) * w..r * w] };
    let dn: &[i64] = if y + 1 == h { row } else { &old[(r + 1) * w..(r + 2) * w] };
    for x in 0..w {
        let a = row[x];
        let lx = if x == 0 { w - 1 } else { x - 1 };
        let rx = if x + 1 == w { 0 } else { x + 1 };
        let fl = crate::run::flow(nu, a, row[lx], mask, shift);
        let fr = crate::run::flow(nu, a, row[rx], mask, shift);
        let fu = crate::run::flow(nu, a, up[x], mask, shift);
        let fd = crate::run::flow(nu, a, dn[x], mask, shift);
        let sum = match fac {
            None => fl + fr + fu + fd,
            Some(f) => {
                let gl = f.gx[y * w + lx] as i64;
                let gr = f.gx[y * w + x] as i64;
                let gu = if y == 0 { 1024 } else { f.gy[(y - 1) * w + x] as i64 };
                let gd = f.gy[y * w + x] as i64;
                cut(fl, gl) + cut(fr, gr) + cut(fu, gu) + cut(fd, gd)
            }
        };
        out[x] = a - sum;
    }
}

fn spread_all(world: &World, new: &mut [i64], fac: Option<&Factors>, threads: usize) {
    let p = &world.params;
    let (w, h, k) = (p.width as usize, p.height as usize, p.species as usize);
    let shift = p.den.trailing_zeros();
    let mask = (p.den - 1) as i64;
    let rows = k * h;
    let old = &world.cells;
    let t = threads.max(1).min(rows);
    let band = |r0: usize, out: &mut [i64]| {
        for lr in 0..out.len() / w {
            let r = r0 + lr;
            let nu = p.num[r / h] as i64;
            spread_row(old, r, &mut out[lr * w..(lr + 1) * w], w, h, nu, mask, shift, fac);
        }
    };
    if t == 1 {
        band(0, new);
        return;
    }
    std::thread::scope(|sc| {
        let mut rest: &mut [i64] = new;
        for i in 0..t {
            let (r0, r1) = (i * rows / t, (i + 1) * rows / t);
            let (head, tail) = rest.split_at_mut((r1 - r0) * w);
            rest = tail;
            let band = &band;
            sc.spawn(move || band(r0, head));
        }
    });
}

/// Exchange for one species, first part: what each place of each piece takes (positive: into
/// the piece), and the new pools. Works from the old amounts `old` (the species' block).
#[allow(clippy::too_many_arguments)]
fn exchange_pieces(
    s: usize,
    k: usize,
    ease: i64,
    old: &[i64],
    pieces: &[Piece],
    pools: &mut [i64],
    cellof: &[i32],
    sh: &[u8],
    fout: &mut [i64],
) -> (u64, u64) {
    let (mut held_cell, mut held_pool) = (0u64, 0u64);
    for (li, a) in pieces.iter().enumerate() {
        let r = a.r;
        let m = pools[li * k + s];
        let vk = (r * r * 201) >> 28;
        let u = (m * ONE) / vk;
        let mut gain = 0i64;
        for (q, &(ca, _)) in PLACES.iter().enumerate() {
            let cell = cellof[li * 8 + q];
            if cell < 0 {
                fout[li * 8 + q] = 0;
                continue;
            }
            let cell = cell as usize;
            let p = if ca > 0 { a.pf as i64 } else { a.pb as i64 };
            let k16 = (((p * r * 201) >> 24) * ease) >> 10;
            let mut f = (k16 * (old[cell] - u)) / 65536;
            if f > 0 {
                let lim = old[cell] >> sh[cell];
                if f > lim {
                    f = lim;
                    held_cell += 1;
                }
            } else if f < 0 {
                let lim = m >> 4;
                if -f > lim {
                    f = -lim;
                    held_pool += 1;
                }
            }
            fout[li * 8 + q] = f;
            gain += f;
        }
        pools[li * k + s] = m + gain;
    }
    (held_cell, held_pool)
}

fn exchange_species(world: &mut World, new: &mut [i64], pl: &Places, s: usize, fbuf: &mut [i64], threads: usize) {
    let k = world.params.species as usize;
    let n = world.pieces.len();
    let cn = world.params.width as usize * world.params.height as usize;
    let ease = world.ease[s];
    let t = threads.max(1).min(n);
    let mut held = (0u64, 0u64);
    {
        let old = &world.cells[s * cn..(s + 1) * cn];
        let pieces = &world.pieces;
        if t == 1 {
            held = exchange_pieces(s, k, ease, old, pieces, &mut world.pools, &pl.cellof, &pl.sh, fbuf);
        } else {
            let hs: Vec<(u64, u64)> = std::thread::scope(|sc| {
                let mut pr: &mut [i64] = &mut world.pools;
                let mut fr: &mut [i64] = &mut fbuf[..];
                let mut hs = Vec::new();
                for i in 0..t {
                    let (i0, i1) = (i * n / t, (i + 1) * n / t);
                    let (ph, ptl) = pr.split_at_mut((i1 - i0) * k);
                    pr = ptl;
                    let (fh, ft) = fr.split_at_mut((i1 - i0) * 8);
                    fr = ft;
                    let pc = &pieces[i0..i1];
                    let cc = &pl.cellof[i0 * 8..i1 * 8];
                    let sh = &pl.sh[..];
                    hs.push(sc.spawn(move || exchange_pieces(s, k, ease, old, pc, ph, cc, sh, fh)));
                }
                hs.into_iter().map(|j| j.join().unwrap()).collect()
            });
            for (a, b) in hs {
                held.0 += a;
                held.1 += b;
            }
        }
    }
    world.held_cell += held.0;
    world.held_pool += held.1;
    // Second part: each cell loses what its places take. Every amount is applied once.
    let block = &mut new[s * cn..(s + 1) * cn];
    let fb: &[i64] = fbuf;
    let apply = |c0: usize, band: &mut [i64]| {
        let c1 = c0 + band.len();
        for (idx, &c) in pl.cellof.iter().enumerate() {
            if c >= 0 {
                let c = c as usize;
                if c >= c0 && c < c1 {
                    band[c - c0] -= fb[idx];
                }
            }
        }
    };
    let t = threads.max(1).min(cn);
    if t == 1 {
        apply(0, block);
    } else {
        std::thread::scope(|sc| {
            let mut rest: &mut [i64] = block;
            for i in 0..t {
                let (c0, c1) = (i * cn / t, (i + 1) * cn / t);
                let (head, tail) = rest.split_at_mut(c1 - c0);
                rest = tail;
                let apply = &apply;
                sc.spawn(move || apply(c0, head));
            }
        });
    }
}

/// `steps` steps of a world with part (a) and pieces that move, or with part (b) on: the same
/// result for any number of threads.
pub fn run_water(world: &mut World, steps: u64, threads: usize) {
    let procs = world.processes;
    let spreading = procs & SPREAD != 0;
    let moving = procs & MOVE != 0 && !world.pieces.is_empty();
    let obstruct = procs & OBSTRUCT != 0;
    let exchange = procs & EXCHANGE != 0 && !world.pieces.is_empty();
    let (w, h, k) = (world.params.width as usize, world.params.height as usize, world.params.species as usize);
    world.pools.resize(world.pieces.len() * k, 0);
    world.chem.resize(world.pieces.len(), Default::default());
    let chemistry = procs & CHEMISTRY != 0;
    let light = procs & LIGHT != 0;
    let digest = procs & DIGEST != 0;
    let heatlaw = procs & HEAT != 0;
    if heatlaw {
        if !chemistry {
            panic!("heat needs the chemistry");
        }
        if let Err(e) = crate::heat::check(world) {
            panic!("{}", e);
        }
    }
    if digest && !chemistry {
        panic!("self-digestion needs the chemistry");
    }
    if light && !chemistry {
        panic!("light needs the chemistry");
    }
    world.lit.resize(world.pieces.len(), Default::default());
    world.mk.resize(world.pieces.len(), Default::default());
    let makeup = procs & MAKEUP != 0;
    let divide = procs & DIVIDE != 0;
    if makeup && !chemistry {
        panic!("the make-up of a piece needs the chemistry");
    }
    if divide && !makeup {
        panic!("division needs the make-up of a piece");
    }
    if chemistry && k < 8 {
        panic!("the chemistry needs at least 8 species");
    }
    let genome = procs & GENOME != 0;
    if genome && !divide {
        panic!("the genome of law L12 needs division");
    }
    if genome {
        crate::genome::fit(world);
    }
    let mut new = vec![0i64; world.cells.len()];
    let mut fbuf = vec![0i64; world.pieces.len() * 8];
    let mut fac: Option<Factors> = None;
    let mut plc: Option<Places> = None;
    let mut dirty = true;
    // Law L11: part (a), the carrying of what is dissolved, when the world has a flow.
    let circ = procs & CIRCULATE != 0 && world.flow.is_some();
    let circ_mask = match &world.flow {
        Some(f) => (1u64 << f.nc) - 1,
        None => 0,
    };
    let mut cscratch: Vec<i64> = Vec::new();
    // With nothing that changes the water on, the amounts stay as they are (no copy is needed).
    let still = !spreading && !exchange && !chemistry && !light && !digest && !heatlaw && procs & EXCHANGE == 0;
    for _ in 0..steps {
        // Law L12 at the very start of a step whose number is a multiple of 32: before every other law
        if genome && world.step % crate::genome::TICK == 0 {
            crate::genome::network(world);
        }
        // Law L11 part (a) at the very start of a step whose number is a multiple of 2^nc:
        // before every other law
        if circ && world.step & circ_mask == 0 {
            crate::circ::circulate(world, &mut cscratch, threads);
        }
        // Law L10 at the very start of a step, then law L9: before every other law
        if divide && crate::divide::lifecycle(world) {
            dirty = true;
        }
        if makeup && crate::makeup::derive_all(world) {
            dirty = true;
        }
        fbuf.resize(world.pieces.len() * 8, 0);
        if dirty {
            let t0 = std::time::Instant::now();
            fac = if obstruct { Some(factors(&world.pieces, w, h)) } else { None };
            plc = if exchange { Some(places(&world.pieces, w, h)) } else { None };
            FACTORS_NS.fetch_add(t0.elapsed().as_nanos() as u64, Ordering::Relaxed);
            dirty = moving;
        }
        let t0 = std::time::Instant::now();
        if spreading {
            spread_all(world, &mut new, fac.as_ref(), threads);
        } else if !still {
            new.copy_from_slice(&world.cells);
        }
        SPREAD_NS.fetch_add(t0.elapsed().as_nanos() as u64, Ordering::Relaxed);
        let warm = if heatlaw { Some(crate::heat::Warm::new(world)) } else { None };
        let leaks = if digest { crate::chem::digest(world, warm.as_ref()) } else { Vec::new() };
        let lheat = if light { Some(crate::light::shine(world, threads)) } else { None };
        let oldpools = if chemistry { world.pools.clone() } else { Vec::new() };
        let t0 = std::time::Instant::now();
        if let Some(pl) = &plc {
            for s in 0..k {
                exchange_species(world, &mut new, pl, s, &mut fbuf, threads);
            }
        }
        EXCHANGE_NS.fetch_add(t0.elapsed().as_nanos() as u64, Ordering::Relaxed);
        if chemistry {
            let t0 = std::time::Instant::now();
            crate::chem::cells(world, &mut new, threads, warm.as_ref());
            crate::chem::CELLS_NS.fetch_add(t0.elapsed().as_nanos() as u64, Ordering::Relaxed);
            let t0 = std::time::Instant::now();
            crate::chem::pieces(world, &oldpools, &mut new, threads, warm.as_ref());
            crate::chem::PIECES_NS.fetch_add(t0.elapsed().as_nanos() as u64, Ordering::Relaxed);
        }
        if !leaks.is_empty() {
            let cn = w * h;
            for &(c, v) in &leaks {
                let x = &mut new[crate::chem::HEAT * cn + c];
                *x += v;
                if *x >= crate::chem::MAX_AMOUNT {
                    panic!("step {}: heat in cell ({}, {}) passes 2^46", world.step, c % w, c / w);
                }
            }
        }
        if let Some(lh) = lheat {
            let cn = lh.len();
            let mut sum = 0i64;
            for (c, v) in lh.iter().enumerate() {
                let x = &mut new[crate::chem::HEAT * cn + c];
                *x += *v;
                sum += *v;
                if *x >= crate::light::LIMIT {
                    panic!("step {}: heat in cell ({}, {}) passes 2^46", world.step, c % w, c / w);
                }
            }
            world.light += sum;
        }
        if heatlaw {
            crate::heat::end_of_step(world, &mut new);
        }
        if !still {
            std::mem::swap(&mut world.cells, &mut new);
        }
        if moving {
            let t0 = std::time::Instant::now();
            world.step_pieces(threads, false);
            MOVE_NS.fetch_add(t0.elapsed().as_nanos() as u64, Ordering::Relaxed);
        }
        world.step += 1;
    }
}
