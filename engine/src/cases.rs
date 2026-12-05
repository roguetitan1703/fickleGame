use crate::pieces::{CELL, Q};
use crate::rnd::rnd;
use crate::world::{Params, World, CIRCULATE, EXCHANGE, MOVE, OBSTRUCT, SCATTER, SPREAD};

pub const R0: i64 = 131072;
pub const W0: i64 = 1048576;

pub const NAMES: [&str; 11] = [
    "case1",
    "case2",
    "case3",
    "case4_side",
    "case4_vertical",
    "case5",
    "case6",
    "tower8",
    "slow",
    "relax",
    "wide_heap",
];

fn world(wc: u32, hc: u32, seed: u64) -> World {
    World::new(Params { width: wc, height: hc, species: 1, den: 1024, num: vec![128], seed }).unwrap()
}

fn add(w: &mut World, x: i64, y: i64, r: i64, wt: i64, s: i64) {
    w.add_piece(x, y, r, wt, s).unwrap();
}

/// The seed the lead's program uses for the case.
pub fn default_seed(name: &str) -> u64 {
    match name {
        "case6" => 3,
        "relax" => 9,
        "wide_heap" => 5,
        _ => 1,
    }
}

pub fn build(name: &str) -> Result<World, String> {
    build_seed(name, default_seed(name))
}

pub fn build_seed(name: &str, seed: u64) -> Result<World, String> {
    let c = CELL;
    let mut w = world(64, 64, seed);
    match name {
        "case1" => {
            add(&mut w, 32 * c, 10 * c, R0, W0, 1024);
            add(&mut w, 16 * c, 10 * c, 2 * R0, 4 * W0, 1024);
            add(&mut w, 48 * c, 30 * c, R0, -W0, 1024);
            add(&mut w, 8 * c, 30 * c, R0, 0, 1024);
        }
        "case2" => add(&mut w, 32 * c, 64 * c - R0, R0, W0, 1024),
        "case3" => {
            add(&mut w, 20 * c, 20 * c, R0, 0, 1024);
            add(&mut w, 20 * c + 200000, 20 * c, R0, 0, 1024);
        }
        "case4_side" => {
            add(&mut w, 20 * c, 20 * c, R0, W0, 1024);
            add(&mut w, 20 * c + 2 * R0, 20 * c, R0, W0, 1024);
        }
        "case4_vertical" => {
            add(&mut w, 20 * c, 20 * c, R0, W0, 1024);
            add(&mut w, 20 * c, 20 * c + 2 * R0, R0, W0, 1024);
        }
        "case5" => {
            add(&mut w, 64 * c - 100000, 20 * c, R0, 0, 1024);
            add(&mut w, 100000, 20 * c, R0, 0, 1024);
        }
        "case6" => {
            add(&mut w, 20 * c, 20 * c, R0, 0, 1024);
            add(&mut w, 20 * c, 20 * c, R0, 0, 1024);
        }
        // towerN: N typical pieces stacked on the floor, in a world as wide as the others and
        // tall enough (at least 64 cells; for tower8 exactly the old world).
        n if n.starts_with("tower") && n[5..].parse::<i64>().map_or(false, |k| k >= 1) => {
            let count: i64 = n[5..].parse().unwrap();
            let hc = ((count * 2 * R0 + c - 1) / c + 4).max(64);
            let mut w = world(64, hc as u32, seed);
            for m in 0..count {
                add(&mut w, 32 * c, hc * c - R0 - 2 * R0 * m, R0, W0, 1024);
            }
            return Ok(w);
        }
        "slow" => add(&mut w, 32 * c, 10 * c, R0, 1000, 1024),
        "relax" => {
            let s: i64 = 209715; // int(2 * R0 * 0.8)
            for q in -2i64..=2 {
                for rr in -2i64..=2 {
                    if (q + rr).abs() <= 2 {
                        let x = 32 * c + s * q + (s * rr).div_euclid(2);
                        let y = 32 * c + (s * rr * 866).div_euclid(1000);
                        add(&mut w, x, y, R0, 0, 1024);
                    }
                }
            }
        }
        "wide_heap" => {
            let mut w = world(40, 40, seed);
            let wp = w.wp();
            let mut k: u64 = 0;
            for row in 0..6i64 {
                for col in 0..9i64 {
                    let big = k % 3 != 0;
                    let r = if big { R0 } else { R0 * 3 / 4 };
                    let wt = if big { W0 } else { W0 * 9 / 16 };
                    let jx = (rnd(5, k, 0, 0) % 30000) as i64;
                    let jy = (rnd(5, k, 1, 0) % 30000) as i64;
                    add(&mut w, (col * 4 * c + 2 * c + jx) % wp, 4 * c + row * 5 * c + jy, r, wt, 1024);
                    k += 1;
                }
            }
            return Ok(w);
        }
        _ => return Err(format!("unknown case {}", name)),
    }
    Ok(w)
}

/// `n` typical pieces on a lattice `spacing` apart (20 deep), resting on the floor side,
/// with a jitter of up to 30,000 from `rnd`. Only movement runs (no dissolved matter spread).
pub fn lattice(n: usize, spacing: i64, spread: bool) -> World {
    let cols = (n + 19) / 20;
    let width = (cols as i64 * spacing + CELL - 1) / CELL;
    let height = (20 * spacing + 4 * CELL + CELL - 1) / CELL;
    let mut w = world(width as u32, height as u32, 1);
    if !spread {
        w.processes = MOVE;
    }
    let wp = w.wp();
    let yf = w.yf();
    for k in 0..n as i64 {
        let col = k % cols as i64;
        let row = k / cols as i64;
        let jx = (rnd(1, k as u64, 0, 0) % 30000) as i64;
        let jy = (rnd(1, k as u64, 1, 0) % 30000) as i64;
        let x = (col * spacing + spacing / 2 + jx) % wp;
        let y = yf - R0 - row * spacing - jy;
        add(&mut w, x, y, R0, W0, 1024);
    }
    w
}

/// `n` typical pieces touching, 256 across, rows 227,000 apart with every second row shifted
/// by 131,072 (close to hexagonal packing), the lowest row on the floor, jitter up to 30,000.
/// Only movement runs.
pub fn heap(n: usize) -> World {
    let across = 256usize;
    let rows = (n + across - 1) / across;
    let wp = across as i64 * 262144;
    let height = ((rows as i64 * 227000 + 6 * CELL) / CELL + 1) as u32;
    let mut w = world((wp / CELL) as u32, height, 1);
    w.processes = MOVE;
    let yf = w.yf();
    for k in 0..n {
        let col = (k % across) as i64;
        let row = (k / across) as i64;
        let jx = (rnd(1, k as u64, 0, 0) % 30000) as i64;
        let jy = (rnd(1, k as u64, 1, 0) % 30000) as i64;
        let shift = if row % 2 == 1 { 131072 } else { 0 };
        let x = (col * 262144 + R0 + shift + jx) % wp;
        let y = yf - R0 - row * 227000 - jy;
        add(&mut w, x, y, R0, W0, 1024);
    }
    w
}

// ---- Law L3: the worlds of docs/spec/worked/L3.py, by the names in its CASES table ----

pub const L3_NAMES: [&str; 9] = [
    "seven_bonded",
    "seven_loose",
    "pull50",
    "pull90",
    "pull110",
    "pull200",
    "chain",
    "ring_bonded",
    "ring_loose",
];

/// Weight changes: at the step (steps done so far) listed, set the weight of each piece named.
pub type Schedule = Vec<(u64, Vec<(usize, i64)>)>;

const S2: i64 = 2 * R0;
const SUNIT: i64 = 1 << 16;

fn l3_world(wc: u32, hc: u32) -> World {
    let mut w = world(wc, hc, 1);
    w.processes = MOVE;
    w
}

fn addf(w: &mut World, x: i64, y: i64, r: i64, wt: i64, adh: i64) {
    w.add_piece_full(x, y, r, wt, 1024, adh, adh, crate::pieces::Q, 0).unwrap();
}

pub fn l3_build(name: &str) -> Result<(World, Schedule), String> {
    let c = CELL;
    let h866 = S2 * 866 / 1000;
    match name {
        "seven_bonded" | "seven_loose" => {
            let adh = if name == "seven_bonded" { 1024 } else { 0 };
            let mut w = l3_world(64, 400);
            let hex = [
                (0, 0),
                (S2, 0),
                (-S2, 0),
                (S2 / 2, h866),
                (-S2 / 2, h866),
                (S2 / 2, -h866),
                (-S2 / 2, -h866),
            ];
            for (x, y) in hex {
                addf(&mut w, 32 * c + x, 20 * c + y, R0, W0, adh);
            }
            Ok((w, Vec::new()))
        }
        "pull50" | "pull90" | "pull110" | "pull200" => {
            let pct: i64 = name[4..].parse().unwrap();
            let t = (1024 * SUNIT) * pct / 100;
            let mut w = l3_world(64, 400);
            addf(&mut w, 32 * c, 100 * c, R0, -t, 1024);
            addf(&mut w, 32 * c, 100 * c + S2, R0, t, 1024);
            let sched = vec![(1, vec![(0, 0), (1, 0)]), (2, vec![(0, -t), (1, t)])];
            Ok((w, sched))
        }
        "chain" => {
            let mut w = l3_world(128, 400);
            for i in 0..6 {
                addf(&mut w, 20 * c + i * S2, 100 * c, R0, 0, 1024);
            }
            let sched = vec![
                (1, vec![(0, W0 * 4), (5, W0 * 4), (3, -W0 * 4), (2, -W0 * 4)]),
                (3001, (0..6).map(|k| (k, 0)).collect()),
            ];
            Ok((w, sched))
        }
        "ring_bonded" | "ring_loose" => {
            let adh = if name == "ring_bonded" { 1024 } else { 0 };
            let mut w = l3_world(64, 64);
            let dirs: [(i64, i64); 12] = [
                (1000, 0),
                (866, 500),
                (500, 866),
                (0, 1000),
                (-500, 866),
                (-866, 500),
                (-1000, 0),
                (-866, -500),
                (-500, -866),
                (0, -1000),
                (500, -866),
                (866, -500),
            ];
            let rad = S2 * 1000 / 518;
            let cy = 64 * c - R0 - rad;
            for (cx, cyy) in dirs {
                // floor division, as the Python program does
                let x = 32 * c + (rad * cx).div_euclid(1000);
                let y = cy + (rad * cyy).div_euclid(1000);
                addf(&mut w, x, y, R0, W0, adh);
            }
            Ok((w, Vec::new()))
        }
        _ => Err(format!("unknown case {}", name)),
    }
}

/// Run a world from its present step to step `target`, applying the weight schedule.
pub fn run_to(w: &mut World, sched: &Schedule, target: u64, threads: usize) {
    loop {
        for (at, ws) in sched {
            if *at == w.step {
                for (k, wt) in ws {
                    w.pieces[*k].w = *wt;
                }
            }
        }
        if w.step >= target {
            break;
        }
        let next = sched.iter().map(|e| e.0).filter(|a| *a > w.step).min().unwrap_or(u64::MAX).min(target);
        w.run(next - w.step, threads);
    }
}

/// The L3 case `name` after `steps` steps on `threads` threads.
pub fn l3_run(name: &str, steps: u64, threads: usize) -> World {
    let (mut w, sched) = l3_build(name).unwrap();
    run_to(&mut w, &sched, steps, threads);
    w
}

/// Like `heap`, with adhesion `adh` on both halves of every piece.
pub fn heap_adh(n: usize, adh: i64) -> World {
    let mut w = heap(n);
    for p in w.pieces.iter_mut() {
        p.af = adh;
        p.ab = adh;
    }
    w
}

// ---- Law L4: the worlds of docs/spec/worked/L4.py, by the names in its CASES table ----

pub const L4_NAMES: [&str; 26] = [
    "wall0",
    "wall64",
    "wall410",
    "wall512",
    "wall1024",
    "wall_none",
    "ring0",
    "ring_gap",
    "ring_flat",
    "ring64",
    "ring410",
    "ring_polar",
    "fill",
    "fill_front",
    "fill_tight",
    "fill_two",
    "fill_ease",
    "empty",
    "empty_small",
    "clump",
    "clump_open",
    "clump_loose",
    "clump_sealed",
    "crowd",
    "sink",
    "sink_closed",
];

pub const BIG: i64 = 1_000_000_000;
const ONE: i64 = 1024;
/// The centre of the ring cases, the radius of its ring of pieces, the inner and outer distance.
pub const RC: (i64, i64) = (32 * CELL, 16 * CELL);
const RING: i64 = 500000;
pub const INSIDE: i64 = 5 * CELL;
pub const OUTSIDE: i64 = RING + R0 + CELL;
pub const DIRS12: [(i64, i64); 12] = [
    (1000, 0),
    (866, 500),
    (500, 866),
    (0, 1000),
    (-500, 866),
    (-866, 500),
    (-1000, 0),
    (-866, -500),
    (-500, -866),
    (0, -1000),
    (500, -866),
    (866, -500),
];

/// A world as `L4.py` makes one: `rates` as (num, den), spreading and the two processes of
/// law L4 as asked.
fn l4_world(wc: u32, hc: u32, rates: &[(u64, u64)], obstruct: bool, exchange: bool) -> World {
    let den = rates.iter().map(|r| r.1).max().unwrap();
    let num = rates.iter().map(|r| r.0 * (den / r.1)).collect();
    let mut w = World::new(Params { width: wc, height: hc, species: rates.len() as u32, den, num, seed: 1 }).unwrap();
    w.processes = SPREAD | if obstruct { OBSTRUCT } else { 0 } | if exchange { EXCHANGE } else { 0 };
    w
}

fn l4_piece(w: &mut World, x: i64, y: i64, r: i64, pt: i64, pf: i64, pb: i64) {
    w.add_piece_water(x, y, r, 0, pt, pf, pb, Q, 0).unwrap();
}

fn l4_wall(pt: i64, obstruct: bool) -> World {
    let mut w = l4_world(32, 24, &[(1, 8)], obstruct, false);
    for k in 0..8 {
        l4_piece(&mut w, 2 * CELL + k * 4 * CELL, 12 * CELL, R0, pt, 0, 0);
    }
    for j in 0..8 {
        for i in 0..32 {
            w.cells[j * 32 + i] = BIG;
        }
    }
    w
}

fn l4_ring(pt: i64, skip: Option<usize>, flat: bool) -> World {
    let mut w = l4_world(64, 40, &[(1, 8)], true, false);
    for (k, (a, b)) in DIRS12.iter().enumerate() {
        if Some(k) == skip {
            continue;
        }
        if flat {
            l4_piece(&mut w, 10 * CELL + k as i64 * 4 * CELL, RC.1 + 6 * CELL, R0, pt, 0, 0);
        } else {
            l4_piece(&mut w, RC.0 + (RING * a).div_euclid(1000), RC.1 + (RING * b).div_euclid(1000), R0, pt, 0, 0);
        }
    }
    for j in 0..40i64 {
        for i in 0..64i64 {
            let ex = i * CELL + CELL / 2 - RC.0;
            let ey = j * CELL + CELL / 2 - RC.1;
            if ex * ex + ey * ey <= (4 * CELL) * (4 * CELL) {
                w.cells[(j * 64 + i) as usize] = BIG;
            }
        }
    }
    w
}

fn l4_ring_polar() -> World {
    let mut w = l4_ring(0, None, false);
    w.processes |= EXCHANGE;
    for (p, (dx, dy)) in w.pieces.iter_mut().zip(DIRS12.iter()) {
        p.ax = (-dx * Q).div_euclid(1000);
        p.ay = (-dy * Q).div_euclid(1000);
        p.pf = 1024;
    }
    w
}

#[allow(clippy::too_many_arguments)]
fn l4_fill(pt: i64, pf: i64, pb: i64, r: i64, rates: &[(u64, u64)], water: i64, pool: i64, ease: Option<&[i64]>) -> World {
    let mut w = l4_world(32, 32, rates, true, true);
    l4_piece(&mut w, 16 * CELL, 16 * CELL, r, pt, pf, pb);
    for s in 0..rates.len() {
        for c in 0..32 * 32 {
            w.cells[s * 32 * 32 + c] = water;
        }
        w.pools[s] = pool;
    }
    if let Some(e) = ease {
        for (s, v) in e.iter().enumerate() {
            w.set_ease(s as u32, *v).unwrap();
        }
    }
    w
}

fn l4_sink(pt: i64, pf: i64, pb: i64) -> World {
    let mut w = l4_world(32, 64, &[(1, 8)], true, true);
    w.add_piece_water(16 * CELL + 1000, 8 * CELL + 500, R0, 1 << 25, pt, pf, pb, 0, Q).unwrap();
    w.processes |= MOVE;
    for j in 0..16 {
        for i in 0..32 {
            w.cells[j * 32 + i] = BIG;
        }
    }
    w
}

/// The nineteen places of a hexagonal clump: (q, r).
pub fn hex19() -> Vec<(i64, i64)> {
    let mut v = Vec::new();
    for r in -2i64..=2 {
        for q in -2i64..=2 {
            if (q + r).abs() <= 2 {
                v.push((q, r));
            }
        }
    }
    v
}

fn l4_clump(pt: i64, p: i64, obstruct: bool) -> World {
    let mut w = l4_world(48, 48, &[(1, 8)], obstruct, true);
    for (q, r) in hex19() {
        l4_piece(&mut w, 24 * CELL + 2 * R0 * q + R0 * r, 24 * CELL + 227023 * r, R0, pt, p, p);
    }
    for c in w.cells.iter_mut() {
        *c = BIG;
    }
    w
}

fn l4_crowd(n: u64) -> World {
    let mut w = l4_world(16, 16, &[(1, 8)], true, true);
    for k in 0..n {
        let x = 7 * CELL + (rnd(7, k, 0, 0) % (2 * CELL as u64)) as i64;
        let y = 7 * CELL + (rnd(7, k, 1, 0) % (2 * CELL as u64)) as i64;
        l4_piece(&mut w, x, y, 4096, ONE, ONE, ONE);
    }
    for c in w.cells.iter_mut() {
        *c = 100000;
    }
    w
}

/// The L4 case `name`, as `L4.py` builds it.
pub fn l4_build(name: &str) -> Result<World, String> {
    let e8 = [(1u64, 8u64)];
    Ok(match name {
        "wall0" => l4_wall(0, true),
        "wall64" => l4_wall(64, true),
        "wall410" => l4_wall(410, true),
        "wall512" => l4_wall(512, true),
        "wall1024" => l4_wall(ONE, true),
        "wall_none" => l4_wall(0, false),
        "ring0" => l4_ring(0, None, false),
        "ring_gap" => l4_ring(0, Some(0), false),
        "ring_flat" => l4_ring(0, None, true),
        "ring64" => l4_ring(64, None, false),
        "ring410" => l4_ring(410, None, false),
        "ring_polar" => l4_ring_polar(),
        "fill" => l4_fill(ONE, ONE, ONE, R0, &e8, BIG, 0, None),
        "fill_front" => l4_fill(0, ONE, 0, R0, &e8, BIG, 0, None),
        "fill_tight" => l4_fill(16, 16, 16, R0, &e8, BIG, 0, None),
        "fill_two" => l4_fill(ONE, ONE, ONE, R0, &[(1, 8), (1, 16)], BIG, 0, None),
        "fill_ease" => l4_fill(ONE, ONE, ONE, R0, &[(1, 8), (1, 8)], BIG, 0, Some(&[ONE, 64])),
        "empty" => l4_fill(ONE, ONE, ONE, R0, &e8, 0, 12864 * BIG / ONE, None),
        "empty_small" => l4_fill(ONE, ONE, ONE, 4096, &e8, 0, 1_000_000, None),
        "clump" => l4_clump(512, 512, true),
        "clump_open" => l4_clump(512, 512, false),
        "clump_loose" => l4_clump(410, 64, true),
        "clump_sealed" => l4_clump(0, 64, true),
        "crowd" => l4_crowd(800),
        "sink" => l4_sink(ONE, ONE, ONE),
        "sink_closed" => l4_sink(0, ONE, 0),
        _ => return Err(format!("unknown case {}", name)),
    })
}

/// What `python docs/spec/worked/L4.py dump NAME N` prints, for a world of law L4.
pub fn l4_dump(w: &World) -> String {
    let n = w.params.width as usize * w.params.height as usize;
    let mut out = String::new();
    for s in 0..w.params.species as usize {
        let mut check: u64 = 0;
        for (k, v) in w.cells[s * n..(s + 1) * n].iter().enumerate() {
            check = check.wrapping_add((*v as u64).wrapping_mul(k as u64 + 1));
        }
        out.push_str(&format!("water {} {} {}\n", s, w.total(s as u32), check));
    }
    let k = w.params.species as usize;
    for (i, p) in w.pieces.iter().enumerate() {
        out.push_str(&format!("pool {}", p.n));
        for s in 0..k {
            out.push_str(&format!(" {}", w.pools[i * k + s]));
        }
        out.push('\n');
    }
    out.push_str(&format!("held {} {}\n", w.held_cell, w.held_pool));
    out
}

/// `heap(n)` in even water of `k` species (a thousand million a cell, spreading at an eighth),
/// every piece with passage 410 and permeability 1,024 on both halves. Starts with movement
/// only, so that the heap can settle; the caller turns the other processes on.
pub fn heap_water(n: usize, k: usize) -> World {
    let h = heap(n);
    let mut w = l4_world(h.params.width, h.params.height, &vec![(1, 8); k], true, true);
    w.processes = MOVE;
    w.pieces = h.pieces;
    for p in w.pieces.iter_mut() {
        p.pt = 410;
        p.pf = 1024;
        p.pb = 1024;
    }
    w.pools = vec![0; w.pieces.len() * k];
    w.chem = vec![Default::default(); w.pieces.len()];
    w.lit = vec![Default::default(); w.pieces.len()];
    for c in w.cells.iter_mut() {
        *c = BIG;
    }
    w
}

// ---- Law L5: the worlds of docs/spec/worked/L5.py, by the names in its CASES table ----

pub const L5_NAMES: [&str; 12] = [
    "cycle",
    "sinking",
    "rust",
    "persist",
    "front",
    "decay",
    "decay_small",
    "light_fed",
    "light_starved",
    "dark_fed",
    "dark_no_oxidant",
    "flooded",
];

fn l5_world(wc: u32, hc: u32) -> World {
    let mut w = l4_world(wc, hc, &[(1, 8); 8], true, true);
    for s in 0..7 {
        w.set_ease(s, ONE).unwrap();
    }
    w.set_ease(7, 0).unwrap();
    w.enable_chemistry().unwrap();
    w
}

fn l5_even(w: &mut World, amounts: &[(usize, i64)]) {
    let cn = (w.params.width * w.params.height) as usize;
    for (s, v) in amounts {
        for c in 0..cn {
            w.cells[s * cn + c] = *v;
        }
    }
}

/// A piece as `add_unit` of `L5.py`: passage 410, permeability `pf`, `pb`, built matter,
/// usable energy and the rest of what law L5 gives a piece.
#[allow(clippy::too_many_arguments)]
fn l5_unit(
    w: &mut World,
    x: i64,
    y: i64,
    pf: i64,
    pb: i64,
    built: i64,
    energy: i64,
    kd: i64,
    kt: i64,
    red: [i64; 3],
    oxi: [i64; 3],
    syn: [i64; 3],
    income: i64,
) {
    let n = w.add_piece_water(x, y, R0, 0, 410, pf, pb, Q, 0).unwrap() as usize;
    let c = &mut w.chem[n];
    c.built = [built; 3];
    c.e = energy;
    c.kd = kd;
    c.kt = kt;
    c.red = red;
    c.oxi = oxi;
    c.syn = syn;
    c.income = income;
}

const UB: i64 = 100_000_000_000;

fn l5_light_fed(income: i64) -> World {
    let mut w = l5_world(24, 24);
    l5_even(&mut w, &[(0, BIG), (2, BIG), (4, BIG)]);
    l5_unit(&mut w, 12 * CELL, 12 * CELL, ONE, ONE, UB, 0, 0, 2, [128; 3], [0; 3], [128; 3], income);
    w
}

fn l5_dark_fed(oxidant: i64) -> World {
    let mut w = l5_world(24, 24);
    l5_even(&mut w, &[(1, BIG), (3, BIG), (5, BIG), (6, oxidant)]);
    l5_unit(&mut w, 12 * CELL, 12 * CELL, ONE, ONE, UB, 0, 0, 2, [0; 3], [256, 0, 0], [0, 128, 128], 0);
    w
}

fn l5_decay(built: i64) -> World {
    let mut w = l5_world(24, 24);
    l5_unit(&mut w, 12 * CELL, 12 * CELL, 512, 512, built, 0, 64, 0, [0; 3], [0; 3], [0; 3], 0);
    w
}

/// The L5 case `name`, as `L5.py` builds it.
pub fn l5_build(name: &str) -> Result<World, String> {
    Ok(match name {
        "cycle" => {
            let mut w = l5_world(24, 24);
            l5_even(&mut w, &[(0, BIG)]);
            l5_unit(&mut w, 12 * CELL, 12 * CELL, ONE, ONE, UB, UB, 0, 2, [256, 0, 0], [256, 0, 0], [0; 3], 0);
            w
        }
        "sinking" => {
            let mut w = l5_world(16, 48);
            w.add_piece_water(8 * CELL + 1000, 8 * CELL + 500, R0, 1 << 25, 410, 512, 512, Q, 0).unwrap();
            w.chem[0].built = [UB; 3];
            w.chem[0].kd = 4096;
            w.processes |= MOVE;
            w
        }
        "rust" => {
            let mut w = l5_world(8, 8);
            l5_even(&mut w, &[(1, BIG), (6, BIG)]);
            w
        }
        "persist" => {
            let mut w = l5_world(8, 8);
            l5_even(&mut w, &[(1, BIG), (3, BIG), (5, BIG), (6, BIG)]);
            w.kself = [4, 1, 0];
            w
        }
        "front" => {
            let mut w = l5_world(32, 8);
            let cn = 32 * 8;
            for j in 0..8 {
                for i in 0..32 {
                    let s = if i < 16 { 1 } else { 6 };
                    w.cells[s * cn + j * 32 + i] = BIG;
                }
            }
            w
        }
        "decay" => l5_decay(UB),
        "decay_small" => l5_decay(100),
        "light_fed" => l5_light_fed(2_000_000_000),
        "light_starved" => l5_light_fed(0),
        "dark_fed" => l5_dark_fed(BIG),
        "dark_no_oxidant" => l5_dark_fed(0),
        "flooded" => {
            let mut w = l5_world(24, 24);
            l5_even(&mut w, &[(0, BIG)]);
            l5_unit(&mut w, 12 * CELL, 12 * CELL, ONE, ONE, UB, 0, 0, 2, [64, 0, 0], [0; 3], [0; 3], 100_000_000_000);
            w
        }
        _ => return Err(format!("unknown case {}", name)),
    })
}

/// What `python docs/spec/worked/L5.py dump NAME N` prints.
pub fn l5_dump(w: &World) -> String {
    let n = w.params.width as usize * w.params.height as usize;
    let mut out = String::new();
    for s in 0..8usize {
        let mut check: u64 = 0;
        for (k, v) in w.cells[s * n..(s + 1) * n].iter().enumerate() {
            check = check.wrapping_add((*v as u64).wrapping_mul(k as u64 + 1));
        }
        out.push_str(&format!("water {} {} {}\n", s, w.total(s as u32), check));
    }
    let k = w.params.species as usize;
    for (i, p) in w.pieces.iter().enumerate() {
        out.push_str(&format!("pool {}", p.n));
        for s in 0..8 {
            out.push_str(&format!(" {}", w.pools[i * k + s]));
        }
        out.push('\n');
        let c = &w.chem[i];
        out.push_str(&format!("built {} {} {} {} {}\n", p.n, c.built[0], c.built[1], c.built[2], c.e));
    }
    out.push_str(&format!("held {} {} {}\n", w.held_cell, w.held_pool, w.scaled));
    out
}

/// `heap_water(n, 16)` with every piece acting by law L5 as `fe bench-pieces --chemistry`
/// says: built matter of a thousand million of each element, usable energy a thousand
/// million, `kd` 64, `kt` 2, all twelve drives 128, income a million.
pub fn heap_chem(n: usize, k: usize) -> World {
    let mut w = heap_water(n, k);
    for c in w.chem.iter_mut() {
        c.built = [BIG; 3];
        c.e = BIG;
        c.kd = 64;
        c.kt = 2;
        c.red = [128; 3];
        c.oxi = [128; 3];
        c.syn = [128; 3];
        c.brk = [128; 3];
        c.income = 1_000_000;
    }
    w
}

// ---- Law L6: the worlds of docs/spec/worked/L6.py, by the names in its CASES table ----

pub const L6_NAMES: [&str; 22] = [
    "empty",
    "empty_slant",
    "empty_half",
    "one",
    "one_down",
    "one_side",
    "one_slant",
    "one_dark",
    "stack",
    "stack_dark",
    "stack_aside",
    "bed",
    "bed_bare",
    "bed_once",
    "beside",
    "beside_bare",
    "ring",
    "flat",
    "mixed",
    "ring_dense",
    "day",
    "grow",
];

type Opt = [[i64; 3]; 2];
const CAP: Opt = [[48, 8, 0], [48, 8, 0]];
const GRAIN: Opt = [[0, 16, 96], [0, 16, 96]];
const DARK: Opt = [[0, 400, 0], [0, 400, 0]];

fn l6_world(wc: u32, hc: u32) -> World {
    let mut w = l5_world(wc, hc);
    w.enable_light(true).unwrap();
    w
}

/// A piece as `add_lit` of `L6.py`: a unit of L5 with optical numbers and an axis.
fn l6_piece(w: &mut World, x: i64, y: i64, opt: Opt, ax: i64, ay: i64) -> usize {
    l5_unit(w, x, y, 64, 64, 0, 0, 0, 0, [0; 3], [0; 3], [0; 3], 0);
    let n = w.pieces.len() - 1;
    w.pieces[n].ax = ax;
    w.pieces[n].ay = ay;
    w.lit[n].opt = opt;
    n
}

fn l6_empty(k: i64) -> World {
    let mut w = l6_world(8, 64);
    w.l0 = [BIG, BIG];
    w.hours = vec![(1024, k)];
    w
}

fn l6_one(ax: i64, ay: i64, opt: Opt, k: i64) -> World {
    let mut w = l6_world(16, 24);
    w.l0 = [BIG, BIG];
    w.hours = vec![(1024, k)];
    l6_piece(&mut w, 8 * CELL, 8 * CELL, opt, ax, ay);
    w
}

fn l6_stack(top: Opt, dx: i64) -> World {
    let mut w = l6_world(16, 32);
    w.l0 = [BIG, BIG];
    l6_piece(&mut w, 8 * CELL + dx, 6 * CELL, top, 0, -Q);
    l6_piece(&mut w, 8 * CELL, 14 * CELL, CAP, 0, -Q);
    w
}

fn l6_bed(grains: bool) -> World {
    let mut w = l6_world(16, 24);
    w.l0 = [BIG, BIG];
    w.kw = [8, 4];
    l6_piece(&mut w, 8 * CELL, 12 * CELL, CAP, 0, Q);
    if grains {
        for i in 0..4 {
            l6_piece(&mut w, (2 + 4 * i) * CELL, 22 * CELL, GRAIN, Q, 0);
        }
    }
    w
}

fn l6_beside(grain: bool) -> World {
    let mut w = l6_world(24, 24);
    w.l0 = [BIG, BIG];
    w.kw = [8, 4];
    for i in [0, 1, 2, 5] {
        l6_piece(&mut w, (2 + 4 * i) * CELL, 3 * CELL, DARK, Q, 0);
    }
    l6_piece(&mut w, 8 * CELL, 12 * CELL, CAP, Q, 0);
    if grain {
        l6_piece(&mut w, 14 * CELL, 12 * CELL, GRAIN, Q, 0);
    }
    w
}

const C30: i64 = 454049;
const H8: i64 = 8 * CELL;
const H4: i64 = 4 * CELL;
const RING12: [(i64, i64); 12] = [
    (H8, 0),
    (C30, H4),
    (H4, C30),
    (0, H8),
    (-H4, C30),
    (-C30, H4),
    (-H8, 0),
    (-C30, -H4),
    (-H4, -C30),
    (0, -H8),
    (H4, -C30),
    (C30, -H4),
];
const QC: i64 = 929887697;
const QH: i64 = Q / 2;
const UNITV: [(i64, i64); 12] = [
    (Q, 0),
    (QC, QH),
    (QH, QC),
    (0, Q),
    (-QH, QC),
    (-QC, QH),
    (-Q, 0),
    (-QC, -QH),
    (-QH, -QC),
    (0, -Q),
    (QH, -QC),
    (QC, -QH),
];

fn l6_twelve(shape: &str, opt: Opt) -> World {
    let mut w = l6_world(64, 48);
    w.l0 = [BIG, BIG];
    w.kw = [8, 4];
    for i in 0..12usize {
        if shape == "flat" {
            l6_piece(&mut w, (8 + 4 * i as i64) * CELL, 20 * CELL, opt, 0, -Q);
        } else {
            let (x, y) = RING12[i];
            let (ux, uy) = if shape == "ring" { UNITV[i] } else { UNITV[(5 * i + 3) % 12] };
            l6_piece(&mut w, 32 * CELL + x, 20 * CELL + y, opt, -ux, -uy);
        }
    }
    w
}

/// The L6 case `name`, as `L6.py` builds it.
pub fn l6_build(name: &str) -> Result<World, String> {
    Ok(match name {
        "empty" => l6_empty(0),
        "empty_slant" => l6_empty(2),
        "empty_half" => l6_empty(-1),
        "one" => l6_one(0, -Q, CAP, 0),
        "one_down" => l6_one(0, Q, CAP, 0),
        "one_side" => l6_one(Q, 0, CAP, 0),
        "one_slant" => l6_one(0, -Q, CAP, 2),
        "one_dark" => l6_one(0, -Q, DARK, 0),
        "stack" => l6_stack(CAP, 0),
        "stack_dark" => l6_stack(DARK, 0),
        "stack_aside" => l6_stack(CAP, 5 * CELL),
        "bed" => l6_bed(true),
        "bed_bare" => l6_bed(false),
        "bed_once" => {
            let mut w = l6_bed(true);
            w.processes &= !SCATTER;
            w
        }
        "beside" => l6_beside(true),
        "beside_bare" => l6_beside(false),
        "ring" => l6_twelve("ring", CAP),
        "flat" => l6_twelve("flat", CAP),
        "mixed" => l6_twelve("mixed", CAP),
        "ring_dense" => l6_twelve("ring", [[300, 50, 50], [300, 50, 50]]),
        "day" => {
            let mut w = l6_one(0, -Q, CAP, 0);
            let mut hours = vec![(0, 0); 3];
            hours.extend([(256, 2), (724, 1), (1024, 0), (1024, 0), (724, -1), (256, -2)]);
            hours.extend([(0, 0); 3]);
            w.hours = hours;
            w.per = 4;
            w
        }
        "grow" => {
            let mut w = l6_world(24, 24);
            l5_even(&mut w, &[(0, BIG), (2, BIG), (4, BIG)]);
            w.l0 = [4 * BIG, 4 * BIG];
            w.kw = [8, 4];
            l5_unit(&mut w, 12 * CELL, 12 * CELL, ONE, ONE, UB, 0, 0, 2, [128; 3], [0; 3], [128; 3], 0);
            let n = w.pieces.len() - 1;
            w.pieces[n].ax = 0;
            w.pieces[n].ay = -Q;
            w.lit[n].opt = CAP;
            w
        }
        _ => return Err(format!("unknown case {}", name)),
    })
}

/// What `python docs/spec/worked/L6.py dump NAME N` prints.
pub fn l6_dump(w: &World) -> String {
    let n = w.params.width as usize * w.params.height as usize;
    let mut out = String::new();
    for s in 0..8usize {
        let mut check: u64 = 0;
        for (k, v) in w.cells[s * n..(s + 1) * n].iter().enumerate() {
            check = check.wrapping_add((*v as u64).wrapping_mul(k as u64 + 1));
        }
        out.push_str(&format!("water {} {} {}\n", s, w.total(s as u32), check));
    }
    let k = w.params.species as usize;
    for (i, p) in w.pieces.iter().enumerate() {
        out.push_str(&format!("pool {}", p.n));
        for s in 0..8 {
            out.push_str(&format!(" {}", w.pools[i * k + s]));
        }
        out.push('\n');
        let c = &w.chem[i];
        out.push_str(&format!("built {} {} {} {} {}\n", p.n, c.built[0], c.built[1], c.built[2], c.e));
        let l = &w.lit[i];
        out.push_str(&format!("lit {} {} {} {}\n", p.n, l.u(), l.lf, l.lb));
    }
    out.push_str(&format!("held {} {} {}\n", w.held_cell, w.held_pool, w.scaled));
    out.push_str(&format!("light {} {}\n", w.entered, w.left));
    out
}

/// `heap_chem(n, k)` with every piece taking light as `fe bench-pieces --light` says: the
/// numbers (48, 8, 16) in both wavebands, a thousand million entering each top cell.
pub fn heap_light(n: usize, k: usize) -> World {
    let mut w = heap_chem(n, k);
    for l in w.lit.iter_mut() {
        l.opt = [[48, 8, 16]; 2];
    }
    w.l0 = [BIG, BIG];
    w
}

// ---- Law L7: the worlds of docs/spec/worked/L7.py, by the names in its CASES table ----

pub const L7_NAMES: [&str; 9] = ["dead", "dead_wall", "dead_rich", "dead_small", "full", "half", "lit", "dim", "dark"];

fn l7_world(wc: u32, hc: u32) -> World {
    let mut w = l6_world(wc, hc);
    w.enable_digest().unwrap();
    w
}

fn l7_lone(built: [i64; 3], energy: i64) -> World {
    let mut w = l7_world(24, 24);
    w.kw = [8, 4];
    l5_unit(&mut w, 12 * CELL, 12 * CELL, 512, 512, 0, energy, 0, 0, [0; 3], [0; 3], [0; 3], 0);
    let n = w.pieces.len() - 1;
    w.pieces[n].ax = 0;
    w.pieces[n].ay = -Q;
    w.lit[n].opt = CAP;
    w.chem[n].built = built;
    w
}

fn l7_living(light: i64) -> World {
    let mut w = l7_world(24, 24);
    l5_even(&mut w, &[(0, BIG), (2, BIG), (4, BIG)]);
    w.l0 = [light, light];
    w.kw = [8, 4];
    l5_unit(&mut w, 12 * CELL, 12 * CELL, ONE, ONE, UB, 0, 0, 2, [128; 3], [0; 3], [128; 3], 0);
    let n = w.pieces.len() - 1;
    w.pieces[n].ax = 0;
    w.pieces[n].ay = -Q;
    w.lit[n].opt = CAP;
    w
}

/// The L7 case `name`, as `L7.py` builds it.
pub fn l7_build(name: &str) -> Result<World, String> {
    Ok(match name {
        "dead" => l7_lone([UB; 3], 0),
        "dead_wall" => l7_lone([3 * UB, 0, 0], 0),
        "dead_rich" => l7_lone([UB, 2 * UB, 0], 0),
        "dead_small" => l7_lone([100; 3], 0),
        "full" => l7_lone([UB; 3], 12 * UB),
        "half" => l7_lone([UB; 3], 6 * UB),
        "lit" => l7_living(4 * BIG),
        "dim" => l7_living(BIG / 4),
        "dark" => l7_living(0),
        _ => return Err(format!("unknown case {}", name)),
    })
}

/// What `python docs/spec/worked/L7.py dump NAME N` prints: as for law L6, with the rate as a
/// sixth number of the `built` line.
pub fn l7_dump(w: &World) -> String {
    let d = l6_dump(w);
    let mut out = String::new();
    let mut i = 0;
    for line in d.lines() {
        if line.starts_with("built ") {
            out.push_str(&format!("{} {}\n", line, w.chem[i].kd));
            i += 1;
        } else {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

// ---- Law L8: the worlds of docs/spec/worked/L8.py, by the names in its CASES table ----

pub const L8_NAMES: [&str; 16] = [
    "still",
    "still_one",
    "still_two",
    "column",
    "column_open",
    "sun",
    "sun_closed",
    "walled",
    "alive",
    "alive_warm",
    "alive_cold",
    "alive_plain",
    "dead_warm",
    "dead_cold",
    "rust_warm",
    "rust_cold",
];

const HOT: i64 = 64_000_000_000;
const T0: i64 = 64_000_000_000;
const TDS: i64 = 34;
const TSTEP: i64 = 1 << TDS;

fn l8_world(wc: u32, hc: u32, hs: u32) -> World {
    let mut w = l7_world(wc, hc);
    w.enable_heat(hs).unwrap();
    w
}

fn l8_alive(t0: i64, plain: bool) -> World {
    let mut w = l8_world(24, 24, 3);
    l5_even(&mut w, &[(0, BIG), (2, BIG), (4, BIG)]);
    w.l0 = [4 * BIG, 4 * BIG];
    w.kw = [8, 4];
    w.t0 = t0;
    w.tds = if plain { 0 } else { TDS };
    w.ks = 16;
    for v in w.hb.iter_mut() {
        *v = T0 * 64;
    }
    l5_unit(&mut w, 12 * CELL, 12 * CELL, ONE, ONE, UB, 0, 0, 2, [128; 3], [0; 3], [128; 3], 0);
    let n = w.pieces.len() - 1;
    w.pieces[n].ax = 0;
    w.pieces[n].ay = -Q;
    w.lit[n].opt = CAP;
    w
}

fn l8_dead(temp: i64) -> World {
    let mut w = l8_world(24, 24, 3);
    w.t0 = T0;
    w.tds = TDS;
    for v in w.hb.iter_mut() {
        *v = temp * 64;
    }
    l5_unit(&mut w, 12 * CELL, 12 * CELL, 512, 512, UB, 0, 0, 0, [0; 3], [0; 3], [0; 3], 0);
    let n = w.pieces.len() - 1;
    w.pieces[n].ax = 0;
    w.pieces[n].ay = -Q;
    w.lit[n].opt = CAP;
    w
}

fn l8_rust(temp: i64) -> World {
    let mut w = l8_world(8, 8, 3);
    l5_even(&mut w, &[(1, BIG), (6, BIG)]);
    w.t0 = T0;
    w.tds = TDS;
    w.hb = vec![temp * 64];
    w
}

/// The L8 case `name`, as `L8.py` builds it.
pub fn l8_build(name: &str) -> Result<World, String> {
    Ok(match name {
        "still" => {
            let mut w = l8_world(32, 32, 3);
            w.hb[0] = HOT;
            w
        }
        "still_one" => {
            let mut w = l8_world(4, 4, 0);
            w.hb[0] = HOT;
            w
        }
        "still_two" => {
            let mut w = l8_world(4, 8, 1);
            w.hb[0] = HOT;
            w
        }
        "column" | "column_open" => {
            let mut w = l8_world(8, 64, 3);
            w.hb[0] = HOT;
            w.ks = if name == "column" { 0 } else { 16 };
            w
        }
        "sun" | "sun_closed" => {
            let mut w = l8_world(8, 64, 3);
            w.l0 = [BIG, BIG];
            w.ks = if name == "sun" { 16 } else { 0 };
            w
        }
        "walled" => {
            let mut w = l8_world(32, 24, 3);
            for k in 0..8 {
                w.add_piece_water(2 * CELL + k * 4 * CELL, 12 * CELL, R0, 0, 0, 0, 0, Q, 0).unwrap();
            }
            for j in 0..8 {
                for i in 0..32 {
                    w.cells[j * 32 + i] = BIG;
                }
            }
            for b in 0..4 {
                w.hb[b] = HOT;
            }
            w
        }
        "alive" => l8_alive(T0, false),
        "alive_warm" => l8_alive(T0 - TSTEP, false),
        "alive_cold" => l8_alive(T0 + TSTEP, false),
        "alive_plain" => l8_alive(0, true),
        "dead_warm" => l8_dead(T0 + TSTEP),
        "dead_cold" => l8_dead(T0 - TSTEP),
        "rust_warm" => l8_rust(T0 + TSTEP + TSTEP / 2),
        "rust_cold" => l8_rust(T0 - 3 * TSTEP),
        _ => return Err(format!("unknown case {}", name)),
    })
}

/// What `python docs/spec/worked/L8.py dump NAME N` prints.
pub fn l8_dump(w: &World) -> String {
    let n = w.params.width as usize * w.params.height as usize;
    let mut out = String::new();
    for s in 0..8usize {
        let mut check: u64 = 0;
        for (k, v) in w.cells[s * n..(s + 1) * n].iter().enumerate() {
            check = check.wrapping_add((*v as u64).wrapping_mul(k as u64 + 1));
        }
        out.push_str(&format!("water {} {} {}\n", s, w.total(s as u32), check));
    }
    let k = w.params.species as usize;
    for (i, p) in w.pieces.iter().enumerate() {
        out.push_str(&format!("pool {}", p.n));
        for s in 0..8 {
            out.push_str(&format!(" {}", w.pools[i * k + s]));
        }
        out.push('\n');
        // a piece made only by the law of matter in the way has no chemistry and no optics
        if w.chem[i] == Default::default() && w.lit[i] == Default::default() {
            continue;
        }
        let c = &w.chem[i];
        out.push_str(&format!("built {} {} {} {} {} {}\n", p.n, c.built[0], c.built[1], c.built[2], c.e, c.kd));
        let l = &w.lit[i];
        out.push_str(&format!("lit {} {} {} {}\n", p.n, l.u(), l.lf, l.lb));
    }
    out.push_str(&format!("held {} {} {}\n", w.held_cell, w.held_pool, w.scaled));
    out.push_str(&format!("light {} {}\n", w.entered, w.left));
    out.push_str(&format!("heat {} {}\n", w.hb.iter().sum::<i64>(), w.gone));
    let bw = (w.params.width >> w.hs) as usize;
    for j in 0..(w.params.height >> w.hs) as usize {
        out.push_str(&format!("blocks {}", j));
        for v in &w.hb[j * bw..(j + 1) * bw] {
            out.push_str(&format!(" {}", v));
        }
        out.push('\n');
    }
    out
}

// ---- Law L9: the worlds of docs/spec/worked/L9.py, by the names in its CASES table ----

pub const L9_NAMES: [&str; 8] = ["thirds", "worker", "walled", "storer", "swollen", "shut", "husk", "speck"];

/// A world as `made` of `L9.py`: the lead's `World(24, 24)` with heat as in laws L5 to L7, light
/// `light` entering, the water `water` of each of A, B and C oxidised everywhere (none if 0),
/// and one piece made of `built` at the centre, front upward, with the drives of the growing unit
/// if `drives`.
#[allow(clippy::too_many_arguments)]
fn l9_made(built: [i64; 3], light: i64, water: i64, drives: bool, sw: i64, perm: [i64; 2], adh: [i64; 2], seal: i64) -> World {
    let mut w = l7_world(24, 24);
    w.enable_makeup().unwrap();
    if water != 0 {
        l5_even(&mut w, &[(0, water), (2, water), (4, water)]);
    }
    w.l0 = [light, light];
    w.kw = [8, 4];
    let n = w.add_made(12 * CELL, 12 * CELL, built, sw, perm, adh, seal, 0, -Q).unwrap();
    if drives {
        w.chem[n].red = [128; 3];
        w.chem[n].syn = [128; 3];
    }
    w
}

/// The L9 case `name`, as `L9.py` builds it.
pub fn l9_build(name: &str) -> Result<World, String> {
    let g = UB;
    let m = |b: [i64; 3], sw: i64, perm: [i64; 2]| l9_made(b, 4 * BIG, BIG, true, sw, perm, [ONE, ONE], 0);
    Ok(match name {
        "thirds" => m([g, g, g], ONE, [ONE, ONE]),
        "worker" => m([g / 2, 2 * g, g / 2], ONE, [ONE, ONE]),
        "walled" => m([2 * g, g / 2, g / 2], ONE, [ONE, ONE]),
        "storer" => m([g / 2, g / 2, 2 * g], ONE, [ONE, ONE]),
        "swollen" => m([g, g, g], 2 * ONE, [ONE, ONE]),
        "shut" => m([g, g, g], ONE, [0, 0]),
        "husk" => l9_made([3 * g, 0, 0], 0, 0, false, ONE, [ONE, ONE], [ONE, ONE], 0),
        "speck" => l9_made([40, 30, 30], 0, 0, false, ONE, [ONE, ONE], [ONE, ONE], 0),
        _ => return Err(format!("unknown case {}", name)),
    })
}

/// What `python docs/spec/worked/L9.py dump NAME N` prints.
pub fn l9_dump(w: &World) -> String {
    let n = w.params.width as usize * w.params.height as usize;
    let mut out = String::new();
    for s in 0..8usize {
        let mut check: u64 = 0;
        for (k, v) in w.cells[s * n..(s + 1) * n].iter().enumerate() {
            check = check.wrapping_add((*v as u64).wrapping_mul(k as u64 + 1));
        }
        out.push_str(&format!("water {} {} {}\n", s, w.total(s as u32), check));
    }
    let k = w.params.species as usize;
    for (i, p) in w.pieces.iter().enumerate() {
        out.push_str(&format!("pool {}", p.n));
        for s in 0..8 {
            out.push_str(&format!(" {}", w.pools[i * k + s]));
        }
        out.push('\n');
        let c = &w.chem[i];
        out.push_str(&format!("built {} {} {} {} {} {}\n", p.n, c.built[0], c.built[1], c.built[2], c.e, c.kd));
        let l = &w.lit[i];
        out.push_str(&format!("lit {} {} {} {}\n", p.n, l.u(), l.lf, l.lb));
        out.push_str(&format!(
            "made {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}\n",
            p.n, p.r, p.w, p.s, p.pt, p.pf, p.pb, p.af, p.ab, c.kt, l.opt[0][0], l.opt[0][1], l.opt[0][2], l.opt[1][0],
            l.opt[1][1], l.opt[1][2]
        ));
    }
    out.push_str(&format!("held {} {} {}\n", w.held_cell, w.held_pool, w.scaled));
    out.push_str(&format!("light {} {}\n", w.entered, w.left));
    out
}

/// A whole number with thousands separators, as Python's `{:,}`.
pub fn commas(v: i64) -> String {
    let s = v.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    if v < 0 {
        out.insert(0, '-');
    }
    out
}

/// One line in the form of `show` of `L9.py`.
pub fn props_line(name: &str, d: &crate::makeup::Props) -> String {
    let o = &d.opt;
    format!(
        "{:9} radius {:>9} weight {:>10} stiffness {:>5} surface {:>5} passage {:>4} permeability {:>5} adhesion {:>5} light (({}, {}, {}), ({}, {}, {}))",
        name,
        commas(d.r),
        commas(d.w),
        d.s,
        d.smax,
        d.pt,
        d.pf,
        d.af,
        o[0][0],
        o[0][1],
        o[0][2],
        o[1][0],
        o[1][1],
        o[1][2]
    )
}

/// The fifteen make-ups of `python L9.py table`, with their names.
pub fn l9_table() -> Vec<(&'static str, [i64; 3], i64, [i64; 2], i64)> {
    let g = UB;
    let o = [ONE, ONE];
    vec![
        ("thirds", [g, g, g], ONE, o, 0),
        ("worker", [g / 2, 2 * g, g / 2], ONE, o, 0),
        ("walled", [2 * g, g / 2, g / 2], ONE, o, 0),
        ("storer", [g / 2, g / 2, 2 * g], ONE, o, 0),
        ("all C", [0, 0, 3 * g], ONE, o, 0),
        ("floater", [g / 10, g / 2, 3 * g], ONE, o, 0),
        ("swollen", [g, g, g], 2 * ONE, o, 0),
        ("pressed", [g, g, g], ONE / 2, o, 0),
        ("sealed", [g, g, g], ONE, o, ONE),
        ("shut", [g, g, g], ONE, [0, 0], 0),
        ("double", [2 * g, 2 * g, 2 * g], ONE, o, 0),
        ("half", [g / 2, g / 2, g / 2], ONE, o, 0),
        ("husk", [3 * g, 0, 0], ONE, o, 0),
        ("speck", [40, 30, 30], ONE, o, 0),
        ("nothing", [0, 0, 0], ONE, o, 0),
    ]
}

// ---- Law L10: the worlds of docs/spec/worked/L10.py, by the names in its CASES table ----

pub const L10_NAMES: [&str; 7] = ["halves", "quarter", "sideways", "tiny", "again", "growing", "empty"];

/// `parent` of `L10.py`: a world of 24 by 24 cells with no light and no water and one piece at the
/// centre, with pools of `pool + k` (none of heat), `energy` usable energy, an axis, the amount at
/// which it divides (0: never) and the share of the front daughter.
pub fn l10_parent(share: i64, divide_at: i64, pool: i64, energy: i64, built: [i64; 3], ax: i64, ay: i64) -> World {
    let mut w = l7_world(24, 24);
    w.enable_makeup().unwrap();
    w.enable_divide().unwrap();
    w.l0 = [0, 0];
    w.kw = [8, 4];
    let n = w.add_made(12 * CELL, 12 * CELL, built, ONE, [ONE, ONE], [ONE, ONE], 0, ax, ay).unwrap();
    w.chem[n].e = energy;
    let k = w.params.species as usize;
    for s in 0..8 {
        w.pools[n * k + s] = pool + s as i64;
    }
    w.pools[n * k + 7] = 0;
    w.mk[n].divide_at = divide_at;
    w.mk[n].share = share;
    w
}

/// The L10 case `name`, as `L10.py` builds it.
pub fn l10_build(name: &str) -> Result<World, String> {
    let g = UB;
    let p = |share: i64, divide_at: i64, built: [i64; 3], energy: i64, ax: i64, ay: i64| {
        l10_parent(share, divide_at, BIG, energy, built, ax, ay)
    };
    Ok(match name {
        "halves" => p(512, 1, [g, g, g], 4 * g, 0, -Q),
        "quarter" => p(256, 1, [g, g, g], 4 * g, 0, -Q),
        "sideways" => p(512, 1, [g, g, g], 4 * g, Q, 0),
        "tiny" => p(512, 1, [100_000_000; 3], 0, 0, -Q),
        "again" => p(512, 10_000_000_000, [g, g, g], 4 * g, 0, -Q),
        "empty" => p(512, 0, [0, 0, 0], 0, 0, -Q),
        "growing" => {
            let mut w = l7_world(24, 24);
            w.enable_makeup().unwrap();
            w.enable_divide().unwrap();
            l5_even(&mut w, &[(0, BIG), (2, BIG), (4, BIG)]);
            w.l0 = [4 * BIG, 4 * BIG];
            w.kw = [8, 4];
            let n = w.add_made(12 * CELL, 12 * CELL, [g, g, g], ONE, [ONE, ONE], [ONE, ONE], 0, 0, -Q).unwrap();
            w.chem[n].red = [128; 3];
            w.chem[n].syn = [128; 3];
            w.mk[n].divide_at = 315 * 10i64.pow(9);
            w.mk[n].share = 512;
            w
        }
        _ => return Err(format!("unknown case {}", name)),
    })
}

/// What `python docs/spec/worked/L10.py dump NAME N` prints.
pub fn l10_dump(w: &World) -> String {
    let n = w.params.width as usize * w.params.height as usize;
    let mut out = String::new();
    for s in 0..8usize {
        let mut check: u64 = 0;
        for (k, v) in w.cells[s * n..(s + 1) * n].iter().enumerate() {
            check = check.wrapping_add((*v as u64).wrapping_mul(k as u64 + 1));
        }
        out.push_str(&format!("water {} {} {}\n", s, w.total(s as u32), check));
    }
    let k = w.params.species as usize;
    for (i, p) in w.pieces.iter().enumerate() {
        out.push_str(&format!("piece {} {} {} {}\n", p.n, p.x, p.y, p.r));
        out.push_str(&format!("pool {}", p.n));
        for s in 0..8 {
            out.push_str(&format!(" {}", w.pools[i * k + s]));
        }
        out.push('\n');
        let c = &w.chem[i];
        out.push_str(&format!("built {} {} {} {} {} {}\n", p.n, c.built[0], c.built[1], c.built[2], c.e, c.kd));
    }
    out.push_str(&format!("life {} {} {} {}\n", w.divided, w.refused, w.removed, w.pieces.len()));
    out
}

/// A made piece alone in a world with nothing else acting (no light, no dissolved matter,
/// self-digestion off) and movement on: E016 check 7.
pub fn l9_free(built: [i64; 3]) -> World {
    let mut w = l9_made(built, 0, 0, false, ONE, [ONE, ONE], [ONE, ONE], 0);
    w.processes &= !crate::world::DIGEST;
    w.processes |= MOVE;
    w
}

// ---- Law L11: the worlds of docs/spec/worked/L11.py, by the names in its CASES table ----

pub const L11_NAMES: [&str; 8] = ["uniform", "blob", "blob_still", "blob_each", "sunk", "sunk_still", "deep", "deep_still"];

/// The trial flow as (cw, cd, cs, cq, nc): two rolls of 16 by 16 in a world of 32 by 16 cells, and
/// the flow of a full world (two rolls of 250 by 256 cells).
pub const L11_SMALL: [i64; 5] = [16, 16, 4, 13, 4];
pub const L11_FULL: [i64; 5] = [250, 256, 16, 17, 4];

/// `small()` of `L11.py`: the world of 32 by 16 cells with the laws of the earlier worlds (heat
/// as in laws L5 to L7), spreading as `spread` says and the flow `flow` (none: no circulation).
fn l11_small(spread: bool, flow: Option<[i64; 5]>) -> World {
    let mut w = l7_world(32, 16);
    w.enable_makeup().unwrap();
    w.enable_divide().unwrap();
    if !spread {
        w.params.num = vec![0; 8];
    }
    if let Some(f) = flow {
        w.set_circulation(f[0], f[1], f[2], f[3], f[4]).unwrap();
        w.processes |= CIRCULATE;
    }
    w
}

/// The world of `deep` of the measured items of E019: 500 by 256 cells, one species, spreading
/// only (and the circulation of the full flow if `flow`), a thousand million of oxidised A in
/// every cell of rows 240 to 255.
fn l11_deep(flow: bool, k: u32) -> World {
    let mut w = World::new(Params { width: 500, height: 256, species: k, den: 8, num: vec![1; k as usize], seed: 1 }).unwrap();
    w.processes = SPREAD;
    if k >= 8 {
        w.enable_chemistry().unwrap();
    }
    if flow {
        let f = L11_FULL;
        w.set_circulation(f[0], f[1], f[2], f[3], f[4]).unwrap();
        w.processes |= CIRCULATE;
    }
    for j in 240..256 {
        for i in 0..500 {
            w.cells[j * 500 + i] = BIG;
        }
    }
    w
}

/// The L11 case `name`, as `L11.py` builds it (`deep` and `deep_still` are the measured worlds of E019).
pub fn l11_build(name: &str) -> Result<World, String> {
    l11_build_k(name, 1)
}

/// As `l11_build`, with `k` species in the two measured worlds (the recorder needs 8, and the
/// chemistry, which is then on there).
pub fn l11_build_k(name: &str, k: u32) -> Result<World, String> {
    Ok(match name {
        "uniform" => {
            let mut w = l11_small(true, Some(L11_SMALL));
            l5_even(&mut w, &[(0, BIG), (2, BIG), (4, BIG), (6, BIG)]);
            w
        }
        "blob" | "blob_still" | "blob_each" => {
            let mut w = match name {
                "blob" => l11_small(true, Some(L11_SMALL)),
                "blob_still" => l11_small(false, Some(L11_SMALL)),
                _ => l11_small(true, Some([16, 16, 4, 17, 0])),
            };
            w.cells[2 * 32 + 8] = 64 * BIG;
            w
        }
        "sunk" | "sunk_still" => {
            let mut w = l11_small(true, if name == "sunk" { Some(L11_SMALL) } else { None });
            for j in [14usize, 15] {
                for i in 0..32 {
                    w.cells[j * 32 + i] = BIG;
                }
            }
            w
        }
        "deep" => l11_deep(true, k),
        "deep_still" => l11_deep(false, k),
        _ => return Err(format!("unknown case {}", name)),
    })
}

/// What `python docs/spec/worked/L11.py dump NAME N` prints (the water lines); for the two
/// measured worlds, the sum of oxidised A in the top 64 rows and in all.
pub fn l11_dump(w: &World) -> String {
    let mut out = String::new();
    if w.params.width == 500 && w.params.height == 256 {
        let wd = w.params.width as usize;
        let top: i128 = w.cells[..64 * wd].iter().map(|v| *v as i128).sum();
        out.push_str(&format!("deep top64 {} total {}\n", top, w.total(0)));
        return out;
    }
    let n = w.params.width as usize * w.params.height as usize;
    for s in 0..8usize {
        let mut check: u64 = 0;
        for (k, v) in w.cells[s * n..(s + 1) * n].iter().enumerate() {
            check = check.wrapping_add((*v as u64).wrapping_mul(k as u64 + 1));
        }
        out.push_str(&format!("water {} {} {}\n", s, w.total(s as u32), check));
    }
    out
}

/// The world of `full()` (500 by 320 cells with the full flow) or `small()` (32 by 16 cells with
/// the small flow) of `L11.py` for single pieces: nothing dissolved, movement and the
/// circulation only.
pub fn l11_alone_world(full: bool) -> Result<World, String> {
    l11_alone_world_k(full, 1)
}

/// As `l11_alone_world` with `k` species (the recorder needs 8, and the chemistry, which is then on).
pub fn l11_alone_world_k(full: bool, k: u32) -> Result<World, String> {
    let (wc, hc, f) = if full { (500, 320, L11_FULL) } else { (32, 16, L11_SMALL) };
    let mut w = World::new(Params { width: wc, height: hc, species: k, den: 8, num: vec![1; k as usize], seed: 1 })?;
    w.processes = MOVE | CIRCULATE;
    if k >= 8 {
        w.enable_chemistry()?;
    }
    w.set_circulation(f[0], f[1], f[2], f[3], f[4])?;
    Ok(w)
}

/// `alone(full(), x, y, r, wgt, ..)` of `L11.py`: that world with one piece of stiffness 1,024.
pub fn l11_alone(full: bool, x: i64, y: i64, r: i64, wgt: i64) -> Result<World, String> {
    l11_alone_k(full, x, y, r, wgt, 1)
}

/// As `l11_alone` with `k` species.
pub fn l11_alone_k(full: bool, x: i64, y: i64, r: i64, wgt: i64, k: u32) -> Result<World, String> {
    let mut w = l11_alone_world_k(full, k)?;
    w.add_piece(x, y, r, wgt, 1024)?;
    Ok(w)
}

// ---- Build B016: options for the cases of law L9, and a world with units in it ----

/// The options `fe case` takes for the cases of law L9 (all of them may be left out): the three
/// constants, the light entering each top cell in each waveband and the amount of each oxidised
/// form in every cell.
#[derive(Clone, Debug, Default)]
pub struct CaseOpts {
    pub kt: Option<i64>,
    pub kd: Option<i64>,
    pub kl: Option<i64>,
    pub light: Option<i64>,
    pub dissolved: Option<i64>,
}

/// Change a world made by `l9_build` as the options say.
pub fn apply_case_options(w: &mut World, o: &CaseOpts) -> Result<(), String> {
    w.set_constants(o.kt.unwrap_or(w.kt), o.kd.unwrap_or(w.kd), o.kl.unwrap_or(w.kl))?;
    if let Some(l) = o.light {
        if !(0..=crate::world::MAX_AMOUNT).contains(&l) {
            return Err("light must be 0 to 2^46".into());
        }
        w.l0 = [l, l];
    }
    if let Some(d) = o.dissolved {
        if !(0..=crate::world::MAX_AMOUNT).contains(&d) {
            return Err("dissolved must be 0 to 2^46".into());
        }
        l5_even(w, &[(0, d), (2, d), (4, d)]);
    }
    Ok(())
}

/// What `fe new-world` takes.
#[derive(Clone, Debug)]
pub struct NewWorld {
    pub width: u32,
    pub depth: u32,
    pub dissolved: i64,
    pub light: i64,
    pub kt: i64,
    pub kd: i64,
    pub kl: i64,
    pub ks: i64,
    pub t0: i64,
    pub tds: i64,
    /// The flow of law L11: cw, cd, cs, cq, nc.
    pub flow: [i64; 5],
    pub units: u64,
    pub seed: u64,
    pub divide_at: i64,
    pub share: i64,
    /// The rows between which the centre of each unit is drawn down (build B017): `[32, 224]`.
    pub rows: [i64; 2],
    /// Scattered light on (not in the plan's world: `fe new-world --scatter`, for a comparison).
    pub scatter: bool,
    /// The direction the first units point (build B022); `Way::Up` is the world as it was.
    pub axis: Way,
    /// The turning of a free piece (law L11, part (c); build B023): `fe new-world --turn`.
    pub turn: bool,
}

/// The direction of the axis given to each first unit (build B022): `fe new-world --axis`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Up,
    Right,
    Down,
    Left,
    /// Unit `n` takes up, right, down, left for `n mod 4` = 0, 1, 2, 3.
    Mixed,
}

impl Way {
    pub fn parse(s: &str) -> Result<Way, String> {
        match s {
            "up" => Ok(Way::Up),
            "right" => Ok(Way::Right),
            "down" => Ok(Way::Down),
            "left" => Ok(Way::Left),
            "mixed" => Ok(Way::Mixed),
            _ => Err(format!("--axis must be up, down, left, right or mixed; got {}", s)),
        }
    }

    /// The axis `(ax, ay)` of unit `n` (rows counted downward).
    pub fn axis(self, n: u64) -> (i64, i64) {
        match self {
            Way::Up => (0, -Q),
            Way::Right => (Q, 0),
            Way::Down => (0, Q),
            Way::Left => (-Q, 0),
            Way::Mixed => [Way::Up, Way::Right, Way::Down, Way::Left][(n % 4) as usize].axis(n),
        }
    }
}

/// A world of `p.width` by `p.depth` cells with every law on (spreading, movement, matter in the
/// way, exchange, the chemistry, direct light, self-digestion, heat, make-up, division and the
/// circulation), `p.dissolved` of each oxidised form in every cell and nothing else, light
/// entering each top cell, and `p.units` pieces made as the case `growing` of law L10 makes its
/// piece but with no adhesion. The centre of unit `n` (in order of number) is drawn from the
/// world's own random numbers: across anywhere, down between rows 32 and 224; a place within four
/// radii of an earlier unit (across the world's edge too) is drawn again.
pub fn new_world(p: &NewWorld) -> Result<World, String> {
    if !(0..=crate::world::MAX_AMOUNT).contains(&p.dissolved) || !(0..=crate::world::MAX_AMOUNT).contains(&p.light) {
        return Err("dissolved and light must be 0 to 2^46".into());
    }
    let [ra, rb] = p.rows;
    if p.units > 0 && !(4 <= ra && ra < rb && rb + 4 <= p.depth as i64) {
        return Err(format!("--rows A,B needs 4 <= A < B and B + 4 <= depth ({}); got {},{}", p.depth, ra, rb));
    }
    if p.divide_at < 0 || !(0..=ONE).contains(&p.share) {
        return Err("divide-at must not be negative and share must be 0 to 1024".into());
    }
    if p.turn && p.divide_at == 0 {
        return Err("--turn needs division: --divide-at must be above 0".into());
    }
    let mut w = l4_world(p.width, p.depth, &[(1, 8); 8], true, true);
    w.params.seed = p.seed;
    for s in 0..7 {
        w.set_ease(s, ONE)?;
    }
    w.set_ease(7, 0)?;
    w.enable_chemistry()?;
    w.enable_light(p.scatter)?;
    w.enable_digest()?;
    w.enable_heat(3)?;
    w.enable_makeup()?;
    w.enable_divide()?;
    if p.turn {
        w.processes |= crate::world::TURN;
    }
    w.set_constants(p.kt, p.kd, p.kl)?;
    w.processes |= MOVE;
    l5_even(&mut w, &[(0, p.dissolved), (2, p.dissolved), (4, p.dissolved)]);
    w.l0 = [p.light, p.light];
    w.kw = [8, 4];
    w.ks = p.ks;
    w.t0 = p.t0;
    w.tds = p.tds;
    for v in w.hb.iter_mut() {
        *v = p.t0 * 64;
    }
    crate::heat::check(&w)?;
    let f = p.flow;
    w.set_circulation(f[0], f[1], f[2], f[3], f[4])?;
    if f[0] != 0 {
        w.processes |= CIRCULATE;
    }
    let g = UB;
    let wp = w.wp();
    let mut centres: Vec<(i64, i64)> = Vec::new();
    let mut radius = 0;
    for n in 0..p.units {
        let mut tries = 0u64;
        let (x, y) = loop {
            tries += 1;
            if tries > 1_000_000 {
                return Err(format!("no place for unit {} after a million draws", n));
            }
            let x = (rnd(p.seed, 0xB016_0000 + n, tries, 0) % wp as u64) as i64;
            let y = ra * CELL + (rnd(p.seed, 0xB016_0000 + n, tries, 1) % ((rb - ra) * CELL) as u64) as i64;
            if radius == 0 {
                break (x, y);
            }
            let lim = 4 * radius;
            let near = centres.iter().any(|&(cx, cy)| {
                let mut dx = (x - cx).abs();
                dx = dx.min(wp - dx);
                let dy = y - cy;
                dx * dx + dy * dy < lim * lim
            });
            if !near {
                break (x, y);
            }
        };
        let (ax, ay) = p.axis.axis(n);
        let i = w.add_made(x, y, [g, g, g], ONE, [ONE, ONE], [0, 0], 0, ax, ay)?;
        w.chem[i].red = [128; 3];
        w.chem[i].syn = [128; 3];
        w.mk[i].divide_at = p.divide_at;
        w.mk[i].share = p.share;
        radius = w.pieces[i].r;
        centres.push((x, y));
    }
    Ok(w)
}

/// The levels `fe change` sets (build B020); `None` leaves a level as it is.
#[derive(Clone, Copy, Debug, Default)]
pub struct Levels {
    pub sw: Option<i64>,
    pub perm: Option<[i64; 2]>,
    pub syn: Option<[i64; 3]>,
    /// Adhesion of the front and back half (build B021).
    pub adh: Option<[i64; 2]>,
    /// The three drives to reduce, elements A, B, C (build B025).
    pub red: Option<[i64; 3]>,
}

/// `fe change` (build B020): of the living pieces (built matter over `record::LIVING`), in the
/// world's order of pieces and counting from 0, each whose count `c` has `c % every == phase`
/// gets the levels given. Nothing else changes. Returns one line for each changed piece
/// (number, made, row, column) and a last line `changed N of M living`. On an error nothing is
/// changed.
pub fn change(w: &mut World, every: i64, phase: i64, lv: &Levels) -> Result<String, String> {
    change_in(w, every, phase, lv, None)
}

/// `fe change` with `--cols` (build B025): when `cols` is given (ranges of columns of cells, both
/// ends included), only living pieces whose column `x / CELL` lies in a range are counted and
/// listed, and the last line is `changed N of M living in the columns given (L living in all)`.
pub fn change_in(w: &mut World, every: i64, phase: i64, lv: &Levels, cols: Option<&[(i64, i64)]>) -> Result<String, String> {
    if let Some(cs) = cols {
        let width = w.params.width as i64;
        for &(l, h) in cs {
            if l < 0 || l > h || h >= width {
                return Err(format!("--cols ranges need 0 <= l <= h < {} (the width)", width));
            }
        }
    }
    if let Some(r) = lv.red {
        if r.iter().any(|v| !(0..=ONE).contains(v)) {
            return Err("--red levels must be 0 to 1024".into());
        }
    }
    if every < 1 {
        return Err("--every must be 1 or more".into());
    }
    if !(0..every).contains(&phase) {
        return Err(format!("--phase must be 0 to {} (under --every)", every - 1));
    }
    if let Some(sw) = lv.sw {
        if !(1..=crate::makeup::SW_MAX).contains(&sw) {
            return Err("--sw must be 1 to 4096".into());
        }
    }
    if let Some(p) = lv.perm {
        if p.iter().any(|v| !(0..=ONE).contains(v)) {
            return Err("--perm levels must be 0 to 1024".into());
        }
    }
    if let Some(s) = lv.syn {
        if s.iter().any(|v| !(0..=ONE).contains(v)) {
            return Err("--syn levels must be 0 to 1024".into());
        }
    }
    if let Some(a) = lv.adh {
        if a.iter().any(|v| !(0..=ONE).contains(v)) {
            return Err("--adh levels must be 0 to 1024".into());
        }
    }
    if w.processes & crate::world::MAKEUP == 0 {
        return Err("the world has no law L9 (make-up is off)".into());
    }
    let mut out = String::new();
    let (mut count, mut changed, mut all) = (0i64, 0i64, 0i64);
    for i in 0..w.pieces.len() {
        if w.chem[i].built.iter().sum::<i64>() <= crate::record::LIVING {
            continue;
        }
        all += 1;
        if let Some(cs) = cols {
            let col = w.pieces[i].x / CELL;
            if !cs.iter().any(|&(l, h)| (l..=h).contains(&col)) {
                continue;
            }
        }
        let c = count;
        count += 1;
        if c % every != phase {
            continue;
        }
        if let Some(sw) = lv.sw {
            w.mk[i].sw = sw;
        }
        if let Some(p) = lv.perm {
            w.mk[i].perm = p;
        }
        if let Some(s) = lv.syn {
            w.chem[i].syn = s;
        }
        if let Some(a) = lv.adh {
            w.mk[i].adh = a;
        }
        if let Some(r) = lv.red {
            w.chem[i].red = r;
        }
        changed += 1;
        let p = &w.pieces[i];
        out.push_str(&format!("{}\t{}\t{}\t{}\n", p.n, w.mk[i].born, p.y / CELL, p.x / CELL));
    }
    match cols {
        None => out.push_str(&format!("changed {} of {} living\n", changed, count)),
        Some(_) => out.push_str(&format!(
            "changed {} of {} living in the columns given ({} living in all)\n",
            changed, count, all
        )),
    }
    Ok(out)
}

/// `fe units`: one line for each piece (build B017): number, row and column of its centre in
/// cells, built A, B, C, usable energy (the store), the rate of self-digestion it holds and its
/// radius, then (build B020) made, sw, perm_f, perm_b, syn_a, syn_b, syn_c, then (build B021) adh_f, adh_b and bonds, then (build B022) ax and ay, the piece's axis as it is held (0 for the make-up
/// columns of a piece with no make-up), then (build B025) red_a, red_b, red_c, the three drives
/// to reduce as held; then the count of pieces and of living pieces (built
/// matter over 1,000,000,000).
pub fn units_table(w: &World) -> String {
    units_table_with(w, false)
}

/// Build B027: `units_table` with ten more columns at the end of every unit's line when `pools`
/// is set: the unit's own pools (oxidised and reduced A, B, C, then oxidant) and the dissolved
/// oxidised A, B, C of the cell its centre is in. The last line is the same either way.
pub fn units_table_with(w: &World, pools: bool) -> String {
    let mut s = String::from("n\trow\tcol\tbuilt_a\tbuilt_b\tbuilt_c\tstore\tkd\tradius\tmade\tsw\tperm_f\tperm_b\tsyn_a\tsyn_b\tsyn_c\tadh_f\tadh_b\tbonds\tax\tay\tred_a\tred_b\tred_c");
    if pools {
        s.push_str("\tp_ox_a\tp_red_a\tp_ox_b\tp_red_b\tp_ox_c\tp_red_c\tp_oxidant\tw_ox_a\tw_ox_b\tw_ox_c");
    }
    s.push('\n');
    let (wd, ht) = (w.params.width as i64, w.params.height as i64);
    let k = w.params.species as usize;
    let mut living = 0;
    let mut nb = vec![0usize; w.pieces.len()];
    for b in w.bonds.iter() {
        nb[b.i] += 1;
        nb[b.j] += 1;
    }
    for (i, p) in w.pieces.iter().enumerate() {
        let c = &w.chem[i];
        let m = &w.mk[i];
        if c.built.iter().sum::<i64>() > crate::record::LIVING {
            living += 1;
        }
        let on = |v: i64| if m.on { v } else { 0 };
        s.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            p.n, p.y / CELL, p.x / CELL, c.built[0], c.built[1], c.built[2], c.e, c.kd, p.r,
            on(m.born as i64), on(m.sw), on(m.perm[0]), on(m.perm[1]), c.syn[0], c.syn[1], c.syn[2], on(m.adh[0]), on(m.adh[1]), nb[i], p.ax, p.ay, c.red[0], c.red[1], c.red[2]
        ));
        if pools {
            s.pop();
            let g = |sp: usize| w.pools.get(i * k + sp).copied().unwrap_or(0);
            let cx = p.x.div_euclid(CELL).rem_euclid(wd) as u32;
            let cy = p.y.div_euclid(CELL).clamp(0, ht - 1) as u32;
            s.push_str(&format!(
                "\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                g(0), g(1), g(2), g(3), g(4), g(5), g(crate::chem::OX), w.cell(cx, cy, 0), w.cell(cx, cy, 2), w.cell(cx, cy, 4)
            ));
        }
    }
    s.push_str(&format!("pieces {} living {}\n", w.pieces.len(), living));
    s
}
