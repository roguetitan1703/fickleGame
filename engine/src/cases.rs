use crate::pieces::CELL;
use crate::rnd::rnd;
use crate::world::{Params, World, MOVE};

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
