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
