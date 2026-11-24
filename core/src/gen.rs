//! Making a new world from a seed.
//!
//! Terrain noise is sampled in world coordinates (metres), so the same seed gives the same
//! continents at any cell size. World generation keeps its own stream of random numbers.

use crate::engine::{self, Book};
use crate::plants::{self, Species};
use crate::rng::{hash2, Rng};
use crate::settings::Settings;
use crate::world::{Dials, Ledger, World};

/// Metres per unit of the height noise: the terrain spans about 0 to 3000 m.
pub const HEIGHT_SCALE: f32 = 3000.0;
/// Extent of the reference map (256 by 160 cells of 4000 m), metres.
pub const REF_WIDTH_M: f32 = 1_024_000.0;
pub const REF_HEIGHT_M: f32 = 640_000.0;

fn smooth(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

fn value_noise(x: f32, y: f32, seed: u32) -> f32 {
    let ix = x.floor() as i32;
    let iy = y.floor() as i32;
    let fx = smooth(x - ix as f32);
    let fy = smooth(y - iy as f32);
    let a = hash2(ix, iy, seed);
    let b = hash2(ix + 1, iy, seed);
    let c = hash2(ix, iy + 1, seed);
    let d = hash2(ix + 1, iy + 1, seed);
    (a * (1.0 - fx) + b * fx) * (1.0 - fy) + (c * (1.0 - fx) + d * fx) * fy
}

fn fbm(x: f32, y: f32, seed: u32) -> f32 {
    let mut amp = 0.5;
    let mut freq = 1.0;
    let mut total = 0.0;
    let mut norm = 0.0;
    for o in 0..5 {
        total += amp * value_noise(x * freq, y * freq, seed.wrapping_add(o * 131));
        norm += amp;
        amp *= 0.5;
        freq *= 2.0;
    }
    total / norm
}

fn fbm2(x: f32, y: f32, seed: u32) -> f32 {
    let a = value_noise(x, y, seed);
    let b = value_noise(x * 2.0, y * 2.0, seed.wrapping_add(131));
    (a + 0.5 * b) / 1.5
}

pub struct Options {
    pub w: usize,
    pub h: usize,
    /// Metres across a cell. The reference world is 256 by 160 cells of 4000 m.
    pub cell_m: f32,
    /// Days per step.
    pub dt_days: f32,
    pub seed: u64,
    /// The dials. They override the dial entries of `set`.
    pub dials: Dials,
    pub set: Settings,
    /// Start with no plants at all.
    pub bare: bool,
    /// Days of weather to run before plants are placed, so rivers and lakes exist.
    pub spin_up_days: u64,
}

impl Default for Options {
    fn default() -> Self {
        Options { w: 256, h: 160, cell_m: 4000.0, dt_days: 1.0, seed: 1, dials: Dials::default(), set: Settings::default(), bare: false, spin_up_days: 720 }
    }
}

impl Options {
    /// A map of the reference extent with `w` cells across.
    pub fn sized(mut self, w: usize) -> Self {
        self.w = w;
        self.h = (w * 5 / 8).max(8);
        self.cell_m = REF_WIDTH_M / w as f32;
        self
    }
}

pub fn gw_room(s: &Settings, m: u8) -> f32 {
    [s.soil_gw_room, s.sand_gw_room, s.rock_gw_room, s.clay_gw_room][m as usize]
}

pub fn fertile(s: &Settings, m: u8) -> f32 {
    match m {
        0 => s.soil_fertile,
        1 => s.sand_fertile,
        2 => s.rock_fertile,
        _ => s.clay_fertile,
    }
}

pub fn new_world(o: Options) -> World {
    let n = o.w * o.h;
    let s32 = (o.seed ^ (o.seed >> 32)) as u32;
    let mut set = o.set.clone();
    set.sun = o.dials.sun;
    set.radiation = o.dials.radiation;
    set.oxygen = o.dials.oxygen;
    set.sea_level = o.dials.sea;
    set.tilt = o.dials.tilt;
    let mut wd = World {
        w: o.w,
        h: o.h,
        cell_m: o.cell_m,
        dt_days: o.dt_days,
        tick: 0,
        seed: o.seed,
        rng: Rng::new(o.seed),
        dials: o.dials,
        set,
        height: vec![0.0; n],
        water: vec![0.0; n],
        heat: vec![0.0; n],
        moist: vec![0.3; n],
        nutr: vec![0.0; n],
        diss: vec![0.0; n],
        vapor: vec![0.0; n],
        rain: vec![0.0; n],
        mat: vec![0; n],
        lat: vec![0.0; n],
        plant: vec![0; n],
        bio: vec![0.0; n],
        burn: vec![0.0; n],
        char: vec![0.0; n],
        fires: vec![0; n],
        species: vec![Species::none()],
        burning: Vec::new(),
        free: Vec::new(),
        wind: (0.0, 0.0),
        prevailing: (0.0, 0.0),
        sea_t: 0.0,
        ledger: Ledger::default(),
        book: Book::new(o.w, o.h, o.cell_m),
        gw: vec![0.0; n],
        gdiss: vec![0.0; n],
        out8: vec![0.0; n * 8],
        dout8: vec![0.0; n * 8],
        gout8: vec![0.0; n * 8],
        gdout8: vec![0.0; n * 8],
        hooks: Default::default(),
        trace_run: Vec::new(),
        trace_rain: Vec::new(),
        trace_sea: Vec::new(),
        tmp: vec![0.0; n],
        tmp2: vec![0.0; n],
        pixels: vec![0; n * 4],
    };

    // Each world has its own prevailing wind.
    let a = wd.rng.f();
    let b = wd.rng.f() * 0.5 - 0.25;
    let pw = wd.set.wind_prevail;
    wd.prevailing = (if a < 0.5 { pw } else { -pw }, b * 2.0 * pw);
    wd.wind = wd.prevailing;
    let sea_u = wd.dials.sea / HEIGHT_SCALE;
    // 3.4 waves of the coarsest noise across the reference map's height.
    let per_m = 3.4 / REF_HEIGHT_M;
    for y in 0..o.h {
        for x in 0..o.w {
            let i = y * o.w + x;
            let fx = (x as f32 + 0.5) * o.cell_m * per_m;
            let fy = (y as f32 + 0.5) * o.cell_m * per_m;
            let base = fbm(fx, fy, s32);
            let ridge = 1.0 - (fbm(fx * 0.8 + 9.0, fy * 0.8 + 4.0, s32 ^ 0x51) * 2.0 - 1.0).abs();
            let mut e = base * 0.70 + ridge * ridge * ridge * 0.36 + 0.03;
            let dx = ((x as f32 + 0.5) / o.w as f32 - 0.5).abs() * 2.0;
            let dy = ((y as f32 + 0.5) / o.h as f32 - 0.5).abs() * 2.0;
            let d = dx.max(dy);
            e -= d * d * d * 0.34;
            let e = e.clamp(0.0, 1.0);
            wd.height[i] = e * HEIGHT_SCALE;

            let m = fbm(fx * 1.7 + 31.0, fy * 1.7 + 17.0, s32 ^ 0xA7);
            let above = e - sea_u;
            wd.mat[i] = if above > 0.30 {
                2 // rock
            } else if above < 0.02 {
                1 // sand
            } else if m > 0.62 {
                3 // clay
            } else if m < 0.34 {
                1
            } else if above > 0.22 && m > 0.5 {
                2
            } else {
                0 // soil
            };
        }
    }

    // Latitude for sunlight: the row fraction, bent by a fixed smooth field so the cold line wanders.
    let lper_m = 3.0 / REF_WIDTH_M;
    let lseed = s32 ^ 0x1A7C_0DE5;
    for y in 0..o.h {
        for x in 0..o.w {
            let xm = (x as f32 + 0.5) * o.cell_m;
            let ym = (y as f32 + 0.5) * o.cell_m;
            let nz = fbm2(xm * lper_m, ym * lper_m, lseed);
            let row = (y as f32 + 0.5) / o.h as f32;
            wd.lat[y * o.w + x] = (row + 0.11 * (nz - 0.5) * 2.0).clamp(0.0, 1.0);
        }
    }

    settle_basins(&mut wd);

    let season = wd.season();
    let (mut sea_vol, mut sea_t, mut sea_n) = (0.0f64, 0.0f64, 0.0f64);
    for i in 0..n {
        wd.nutr[i] = fertile(&wd.set, wd.mat[i]);
        wd.water[i] = (wd.dials.sea - wd.height[i]).max(0.0);
        wd.heat[i] = wd.equilibrium(i, season);
        wd.vapor[i] = 0.2;
        // Groundwater: the ground below starts part full, and never below sea level near the sea.
        let base = wd.table(i) - wd.gw[i] / gw_room(&wd.set, wd.mat[i]);
        let depth = wd.height[i] - base;
        let t0 = (base + wd.set.gw_start * depth).max(wd.dials.sea.min(wd.height[i]));
        wd.gw[i] = gw_room(&wd.set, wd.mat[i]) * (t0 - base).clamp(0.0, depth);
        if wd.is_sea(i) {
            sea_vol += wd.water[i] as f64;
            sea_t += wd.heat[i] as f64;
            sea_n += 1.0;
        }
    }
    // The ocean beyond the map: a finite body of water with its own mean temperature.
    wd.book.pool[engine::W_SEA] = sea_vol * wd.book.cell_area * wd.set.ocean_offmap as f64;
    wd.sea_t = if sea_n > 0.0 { (sea_t / sea_n) as f32 } else { 10.0 };

    // Let weather run so that rivers, lakes and dry regions exist before anything grows.
    let spin = wd.steps_for_days(o.spin_up_days as f64);
    wd.run(spin);
    wd.tick = 0;
    wd.ledger = Ledger::default();

    if !o.bare {
        plants::place_founders(&mut wd);
    } else {
        plants::add_founders(&mut wd);
    }
    engine::open_books(&mut wd);
    crate::observe::census(&mut wd);
    wd
}

/// Raw noise leaves closed hollows everywhere, and every one of them would fill into a lake.
/// On a real landscape, sediment has long since filled most hollows into plains that drain to the
/// sea. This does the same: it finds the level each hollow would fill to and raises the floor most
/// of the way, leaving a gentle slope toward the outlet and only shallow dips for lakes.
fn settle_basins(wd: &mut World) {
    use std::cmp::Reverse;
    use std::collections::BinaryHeap;
    let (w, h) = (wd.w, wd.h);
    let n = w * h;
    let mut fill = vec![0.0f32; n];
    let mut seen = vec![false; n];
    // Filled plains still fall gently toward their outlet: 0.19 m per km.
    let rise = 0.0001875 * wd.cell_m;
    // Heights are never negative, so their bit patterns sort the same way the numbers do.
    let mut heap: BinaryHeap<Reverse<(u32, u32)>> = BinaryHeap::new();
    for i in 0..n {
        if wd.is_edge(i) {
            fill[i] = wd.height[i].max(wd.dials.sea);
            seen[i] = true;
            heap.push(Reverse((fill[i].to_bits(), i as u32)));
        }
    }
    while let Some(Reverse((bits, i))) = heap.pop() {
        let level = f32::from_bits(bits);
        let i = i as usize;
        let (x, y) = (i % w, i / w);
        // Eight neighbours, the corners a diagonal step away, so filled plains slope out in
        // rounded fans rather than diamonds.
        for d in 0..8 {
            let (dx, dy) = ([-1isize, 1, 0, 0, -1, 1, -1, 1][d], [0isize, 0, -1, 1, -1, -1, 1, 1][d]);
            let (nx, ny) = (x as isize + dx, y as isize + dy);
            if nx < 0 || ny < 0 || nx >= w as isize || ny >= h as isize {
                continue;
            }
            let j = ny as usize * w + nx as usize;
            if !seen[j] {
                seen[j] = true;
                let step = if d < 4 { rise } else { rise * 1.4142135 };
                fill[j] = wd.height[j].max(level + step);
                heap.push(Reverse((fill[j].to_bits(), j as u32)));
            }
        }
    }
    let keep = 1.0 - BASIN_DIP;
    for i in 0..n {
        if wd.height[i] >= wd.dials.sea - 0.01 * HEIGHT_SCALE && fill[i] > wd.height[i] {
            wd.height[i] += (fill[i] - wd.height[i]) * keep;
        }
    }
}

/// Share of each hollow's depth left unfilled, to hold lakes.
pub const BASIN_DIP: f32 = 0.07;
