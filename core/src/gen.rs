//! Making a new world from a seed.
//!
//! The land comes from the terrain generator (`terrain::Terrain::build`): heights in metres
//! relative to its sea level, ground materials, and hints of where lakes and rivers lie, all on a
//! fixed 1 km grid over the whole 1024 km by 640 km extent. A map of any size covers that whole
//! extent; each cell takes the mean height and the commonest material of the grid cells under it,
//! so the same seed gives the same land at any cell size. The mean heights are then lowered where
//! needed so the map keeps the land's drainage (`drain_heights`). World generation keeps its own
//! stream of random numbers.

use crate::engine::{self, Book};
use crate::plants::{self, Species};
use crate::rng::{hash2, Rng};
use crate::settings::Settings;
use crate::terrain::{Shape, Terrain};
use crate::world::{Dials, Ledger, World};
use std::sync::{Arc, Mutex};

/// Extent of the map, metres. The land is always this extent; a finer map has smaller cells.
pub const REF_WIDTH_M: f32 = crate::terrain::WORLD_W_M as f32;
pub const REF_HEIGHT_M: f32 = crate::terrain::WORLD_H_M as f32;
/// Highest ground a brush can raise, metres above the land's datum (sea level 0).
pub const MAX_HEIGHT: f32 = 9000.0;
/// Deepest ground a brush can lower, metres.
pub const MIN_HEIGHT: f32 = -6000.0;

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

fn fbm2(x: f32, y: f32, seed: u32) -> f32 {
    let a = value_noise(x, y, seed);
    let b = value_noise(x * 2.0, y * 2.0, seed.wrapping_add(131));
    (a + 0.5 * b) / 1.5
}

pub struct Options {
    pub w: usize,
    pub h: usize,
    /// Metres across a cell. With `land` on it is worked out from the map width (the land's
    /// extent over `w`); the reference world is 256 by 160 cells of 4000 m.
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
    /// Build the land with the terrain generator. Off for test worlds whose ground the caller
    /// writes itself: they start as flat soil 300 m above the sea, at the given `cell_m`.
    pub land: bool,
}

impl Default for Options {
    fn default() -> Self {
        Options { w: 256, h: 160, cell_m: 4000.0, dt_days: 1.0, seed: 1, dials: Dials::default(), set: Settings::default(), bare: false, spin_up_days: 720, land: true }
    }
}

impl Options {
    /// A map of the land's whole extent with `w` cells across (and 5/8 as many down).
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

/// The ten land controls from the settings table.
pub fn shape_of(s: &Settings) -> Shape {
    Shape {
        sea_share: s.sea_share as f64,
        continent_size: s.continent_size as f64,
        fragmentation: s.fragmentation as f64,
        mountain_height: s.mountain_height as f64,
        mountain_share: s.mountain_share as f64,
        ruggedness: s.ruggedness as f64,
        valley_depth: s.valley_depth as f64,
        plateau_share: s.plateau_share as f64,
        coast_raggedness: s.coast_raggedness as f64,
        island_scatter: s.island_scatter as f64,
    }
}

type Key = (u64, [u32; 10]);

fn key_of(seed: u64, sh: &Shape) -> Key {
    let v = [sh.sea_share, sh.continent_size, sh.fragmentation, sh.mountain_height, sh.mountain_share, sh.ruggedness, sh.valley_depth, sh.plateau_share, sh.coast_raggedness, sh.island_scatter];
    let mut k = [0u32; 10];
    for (a, b) in k.iter_mut().zip(v.iter()) {
        *a = (*b as f32).to_bits();
    }
    (seed, k)
}

/// The last few lands built, kept so that making the same world again (another resolution, a
/// replay) does not build its land again. The land depends only on the seed and the ten controls.
static LANDS: Mutex<Vec<(Key, Arc<Terrain>)>> = Mutex::new(Vec::new());

/// The land for a seed and shape if it is already kept.
pub fn land_kept(seed: u64, sh: &Shape) -> Option<Arc<Terrain>> {
    let k = key_of(seed, sh);
    let l = LANDS.lock().ok()?;
    l.iter().find(|e| e.0 == k).map(|e| e.1.clone())
}

/// Keep a land built elsewhere (the browser builds it in pieces), so `land_for` finds it.
pub fn keep_land(seed: u64, sh: &Shape, t: Terrain) -> Arc<Terrain> {
    let k = key_of(seed, sh);
    let t = Arc::new(t);
    if let Ok(mut l) = LANDS.lock() {
        l.retain(|e| e.0 != k);
        l.push((k, t.clone()));
        if l.len() > 6 {
            l.remove(0);
        }
    }
    t
}

/// The land for a seed and shape (built once, then kept for reuse).
pub fn land_for(seed: u64, sh: &Shape) -> Arc<Terrain> {
    if let Some(t) = land_kept(seed, sh) {
        return t;
    }
    keep_land(seed, sh, Terrain::build(seed, sh))
}

/// What the land says about each cell of a map, by the fine-grid cells under the cell.
pub struct Footprint {
    /// Mean height, metres relative to the land's sea level.
    pub height: Vec<f32>,
    /// Commonest material.
    pub mat: Vec<u8>,
    /// Mean depth of the land's lake hints over the footprint (0 where none), metres.
    pub lake: Vec<f32>,
    /// Whether any part of the footprint is a terrain river hint.
    pub river: Vec<bool>,
    /// Share of the footprint under a lake hint.
    pub lake_share: Vec<f32>,
    /// Main stem: the drainage (km2) of the grid cell draining most inside the footprint (0 where
    /// there is no land), and the map cell that stem flows into when it leaves (NONE_CELL at the
    /// border or where there is no land).
    pub stem_km2: Vec<f32>,
    pub recv: Vec<u32>,
}

/// No receiving map cell.
pub const NONE_CELL: u32 = u32::MAX;

/// Sample the land over a map of `w` by `h` cells covering its whole extent: area-weighted means
/// over the 1 km grid cells each map cell covers (bicubic at the cell centre when the cell is
/// smaller than a grid cell).
pub fn footprint(t: &Terrain, w: usize, h: usize) -> Footprint {
    let (nx, ny) = t.dims();
    let n = w * h;
    let mut f = Footprint { height: vec![0.0; n], mat: vec![0; n], lake: vec![0.0; n], river: vec![false; n], lake_share: vec![0.0; n], stem_km2: vec![0.0; n], recv: vec![NONE_CELL; n] };
    let (sx, sy) = (nx as f64 / w as f64, ny as f64 / h as f64);
    // Metres per grid cell (1000 on the reference grid).
    let (gw_m, gh_m) = (crate::terrain::WORLD_W_M / nx as f64, crate::terrain::WORLD_H_M / ny as f64);
    // The map cell holding a grid cell's centre.
    let cell_of = |gx: usize, gy: usize| -> usize {
        let mx = (((gx as f64 + 0.5) / sx) as usize).min(w - 1);
        let my = (((gy as f64 + 0.5) / sy) as usize).min(h - 1);
        my * w + mx
    };
    let mut stem = vec![(0.0f32, usize::MAX); n];
    for gy in 0..ny {
        for gx in 0..nx {
            if t.cell_height_m(gx, gy) <= 0.0 {
                continue;
            }
            let c = cell_of(gx, gy);
            let a = t.drainage_km2(gx, gy);
            if a > stem[c].0 {
                stem[c] = (a, gy * nx + gx);
            }
        }
    }
    for c in 0..n {
        let (a, g) = stem[c];
        if g == usize::MAX {
            continue;
        }
        f.stem_km2[c] = a;
        let (mut gx, mut gy) = (g % nx, g / nx);
        loop {
            match t.downstream(gx, gy) {
                None => break,
                Some((x2, y2)) => {
                    let c2 = cell_of(x2, y2);
                    if c2 != c {
                        f.recv[c] = c2 as u32;
                        break;
                    }
                    gx = x2;
                    gy = y2;
                }
            }
        }
    }
    for y in 0..h {
        let (y0, y1) = (y as f64 * sy, (y + 1) as f64 * sy);
        for x in 0..w {
            let i = y * w + x;
            let (x0, x1) = (x as f64 * sx, (x + 1) as f64 * sx);
            let (mut hs, mut ls, mut ws, mut lk) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
            let mut ms = [0.0f64; 4];
            let mut river = false;
            for gy in (y0.floor() as usize)..(y1.ceil() as usize).min(ny) {
                let wy = (y1.min(gy as f64 + 1.0) - y0.max(gy as f64)).max(0.0);
                for gx in (x0.floor() as usize)..(x1.ceil() as usize).min(nx) {
                    let wx = (x1.min(gx as f64 + 1.0) - x0.max(gx as f64)).max(0.0);
                    let wgt = wx * wy;
                    if wgt <= 0.0 {
                        continue;
                    }
                    hs += wgt * t.cell_height_m(gx, gy) as f64;
                    let ld = t.lake_depth_m(gx, gy) as f64;
                    ls += wgt * ld;
                    if ld > 0.0 {
                        lk += wgt;
                    }
                    ms[t.material_at((gx as f64 + 0.5) * gw_m, (gy as f64 + 0.5) * gh_m) as usize] += wgt;
                    river |= t.is_river(gx, gy);
                    ws += wgt;
                }
            }
            f.height[i] = if sx < 1.0 || sy < 1.0 {
                let cw = crate::terrain::WORLD_W_M / w as f64;
                let ch = crate::terrain::WORLD_H_M / h as f64;
                t.height_m((x as f64 + 0.5) * cw, (y as f64 + 0.5) * ch)
            } else {
                (hs / ws) as f32
            };
            f.lake[i] = (ls / ws) as f32;
            f.lake_share[i] = (lk / ws) as f32;
            let mut best = 0;
            for m in 1..4 {
                if ms[m] > ms[best] {
                    best = m;
                }
            }
            f.mat[i] = best as u8;
            f.river[i] = river;
        }
    }
    f
}

/// Heights for a map that keep the land's drainage. Starts from the mean heights and only ever
/// lowers them:
/// 1. Along the main stems: each map cell's main stem leaves it into a receiving cell; cells are
///    taken from the smallest stem to the largest (a stem only grows downstream, so every cell is
///    settled before its receiver) and the receiver is lowered to `drop` metres below the cell,
///    unless the receiver is a lake (lake hints cover at least `keep` of it) or the cell itself is
///    one (a lake's outflow leaves from its surface, not its bed).
/// 2. Any pit left that is not a lake is carved to an outlet: a priority flood from the sea and
///    the border; where it reaches a cell no higher than the cell it came from, the path back
///    toward the outlet is lowered in steps of `drop` until it is below that cell. Lake cells are
///    filled to their spill level by the flood instead, never carved.
pub fn drain_heights(f: &Footprint, w: usize, h: usize, sea: f32, drop: f32, keep: f32) -> Vec<f32> {
    use std::cmp::Reverse;
    use std::collections::BinaryHeap;
    let n = w * h;
    let mut z = f.height.clone();
    let lake = |i: usize| f.lake_share[i] >= keep;
    let edge = |i: usize| {
        let (x, y) = (i % w, i / w);
        x == 0 || y == 0 || x + 1 == w || y + 1 == h
    };
    // 1. main stems, smallest drainage first (ties by index, so the order is fixed)
    let mut order: Vec<usize> = (0..n).filter(|&i| f.stem_km2[i] > 0.0).collect();
    order.sort_by(|&a, &b| f.stem_km2[a].partial_cmp(&f.stem_km2[b]).unwrap().then(a.cmp(&b)));
    for &c in &order {
        let r = f.recv[c];
        if r == NONE_CELL || z[c] <= sea || lake(c) {
            continue;
        }
        let r = r as usize;
        if lake(r) || edge(r) || z[r] <= sea {
            continue;
        }
        let want = (z[c] - drop).max(sea + 0.01);
        if z[r] > want {
            z[r] = want;
        }
    }
    // 2. carve remaining pits to an outlet
    let key = |v: f32| (v + 20000.0).to_bits();
    let mut level = z.clone();
    let mut seen = vec![false; n];
    let mut seed = vec![false; n];
    let mut parent = vec![usize::MAX; n];
    let mut heap: BinaryHeap<Reverse<(u32, u32)>> = BinaryHeap::new();
    for i in 0..n {
        if edge(i) || z[i] <= sea {
            seen[i] = true;
            seed[i] = true;
            level[i] = z[i].max(sea);
            heap.push(Reverse((key(level[i]), i as u32)));
        }
    }
    while let Some(Reverse((_, iu))) = heap.pop() {
        let i = iu as usize;
        let li = level[i];
        let (x, y) = (i % w, i / w);
        for d in 0..8 {
            let (dx, dy) = ([-1isize, 1, 0, 0, -1, 1, -1, 1][d], [0isize, 0, -1, 1, -1, -1, 1, 1][d]);
            let (xx, yy) = (x as isize + dx, y as isize + dy);
            if xx < 0 || yy < 0 || xx >= w as isize || yy >= h as isize {
                continue;
            }
            let j = yy as usize * w + xx as usize;
            if seen[j] {
                continue;
            }
            seen[j] = true;
            parent[j] = i;
            if lake(j) {
                level[j] = z[j].max(li);
            } else {
                if z[j] <= li {
                    // a pit: lower the way out until it runs downhill from here
                    let mut target = z[j] - drop;
                    let mut cur = i;
                    while !seed[cur] && !lake(cur) && z[cur] > target {
                        let v = target.max(sea + 0.01);
                        z[cur] = v;
                        level[cur] = v;
                        if v <= sea + 0.01 {
                            break;
                        }
                        target = v - drop;
                        cur = parent[cur];
                    }
                }
                level[j] = z[j];
            }
            heap.push(Reverse((key(level[j]), j as u32)));
        }
    }
    z
}

/// Land cells (above `sea`, off the border) with no lower neighbour among their 8 and less than
/// `keep` of them under a lake hint, as a share of land cells.
pub fn pit_share(z: &[f32], f: &Footprint, w: usize, h: usize, sea: f32, keep: f32) -> (usize, usize) {
    let (mut pits, mut land) = (0usize, 0usize);
    for y in 1..h - 1 {
        for x in 1..w - 1 {
            let i = y * w + x;
            if z[i] <= sea {
                continue;
            }
            land += 1;
            if f.lake_share[i] >= keep {
                continue;
            }
            let mut lower = false;
            for dy in -1isize..=1 {
                for dx in -1isize..=1 {
                    let j = (y as isize + dy) as usize * w + (x as isize + dx) as usize;
                    if j != i && z[j] < z[i] {
                        lower = true;
                    }
                }
            }
            if !lower {
                pits += 1;
            }
        }
    }
    (pits, land)
}

/// Give the world the generated land. Returns the depth of lake water to start with in each cell:
/// the mean depth of the land's lake hints under the cell, so every map size starts with the same
/// volume of lake water (the water then finds its own level on the map's ground).
fn shape_land(wd: &mut World) -> Vec<f32> {
    let t = land_for(wd.seed, &shape_of(&wd.set));
    let f = footprint(&t, wd.w, wd.h);
    let n = wd.w * wd.h;
    let s = &wd.set;
    let z = drain_heights(&f, wd.w, wd.h, wd.dials.sea, s.drain_slope * wd.cell_m, s.lake_keep);
    let fit = s.drain_fit.clamp(0.0, 1.0);
    let mut lake = vec![0.0f32; n];
    for i in 0..n {
        wd.height[i] = f.height[i] + fit * (z[i] - f.height[i]);
        wd.mat[i] = f.mat[i];
        if f.height[i] > wd.dials.sea {
            lake[i] = f.lake[i];
        }
    }
    lake
}

/// The level each cell's water would fill to before spilling toward the sea (its own height where
/// it drains freely), by flooding inward from the sea and the map border.
pub fn spill_levels(wd: &World) -> Vec<f32> {
    use std::cmp::Reverse;
    use std::collections::BinaryHeap;
    let (w, h) = (wd.w, wd.h);
    let n = w * h;
    let mut fill = vec![0.0f32; n];
    let mut seen = vec![false; n];
    let sea = wd.dials.sea;
    // Ordered keys: heights shifted to be positive, so their bit patterns sort as the numbers do.
    let key = |v: f32| (v + 20000.0).to_bits();
    let mut heap: BinaryHeap<Reverse<(u32, u32)>> = BinaryHeap::new();
    for i in 0..n {
        if wd.is_edge(i) || wd.height[i] <= sea {
            fill[i] = wd.height[i].max(sea);
            seen[i] = true;
            heap.push(Reverse((key(fill[i]), i as u32)));
        }
    }
    while let Some(Reverse((_, i))) = heap.pop() {
        let i = i as usize;
        let level = fill[i];
        let (x, y) = (i % w, i / w);
        for d in 0..8 {
            let (dx, dy) = ([-1isize, 1, 0, 0, -1, 1, -1, 1][d], [0isize, 0, -1, 1, -1, -1, 1, 1][d]);
            let (nx, ny) = (x as isize + dx, y as isize + dy);
            if nx < 0 || ny < 0 || nx >= w as isize || ny >= h as isize {
                continue;
            }
            let j = ny as usize * w + nx as usize;
            if !seen[j] {
                seen[j] = true;
                fill[j] = wd.height[j].max(level);
                heap.push(Reverse((key(fill[j]), j as u32)));
            }
        }
    }
    fill
}

/// Terrain river hints on this world's map (a cell is hinted if any 1 km grid cell under it is).
pub fn river_hints(wd: &World) -> Vec<bool> {
    let t = land_for(wd.seed, &shape_of(&wd.set));
    footprint(&t, wd.w, wd.h).river
}

/// Test ground: flat soil 300 m above the sea.
fn flat_land(wd: &mut World) {
    let sea = wd.dials.sea;
    for v in wd.height.iter_mut() {
        *v = sea + 300.0;
    }
    for m in wd.mat.iter_mut() {
        *m = 0;
    }
}

/// A world as `new_world` makes it, up to the point where the warm-up weather would run. The browser
/// runs the warm-up itself in small chunks and then calls `finish_world`; `new_world` does both.
pub fn start_world(o: &Options) -> World {
    let n = o.w * o.h;
    let s32 = (o.seed ^ (o.seed >> 32)) as u32;
    let mut set = o.set.clone();
    set.sun = o.dials.sun;
    set.radiation = o.dials.radiation;
    set.oxygen = o.dials.oxygen;
    set.sea_level = o.dials.sea;
    set.tilt = o.dials.tilt;
    let cell_m = if o.land { REF_WIDTH_M / o.w as f32 } else { o.cell_m };
    let mut wd = World {
        w: o.w,
        h: o.h,
        cell_m,
        dt_days: o.dt_days,
        tick: 0,
        seed: o.seed,
        rng: Rng::new(o.seed),
        dials: o.dials.clone(),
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
        book: Book::new(o.w, o.h, cell_m),
        gw: vec![0.0; n],
        gdiss: vec![0.0; n],
        bed: vec![0.0; n],
        water_sub_days: 0.0,
        out8: vec![0.0; n * 8],
        wsum: vec![0.0; n * 3],
        gout8: vec![0.0; n * 8],
        gsum: vec![0.0; n * 3],
        seahold: vec![0.0; n],
        open: vec![0; n],
        sea_key: (Vec::new(), 0, 0),
        hooks: Default::default(),
        trace_run: Vec::new(),
        trace_rain: Vec::new(),
        trace_sea: Vec::new(),
        animals: crate::animals::Animals::default(),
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

    let lakes = if o.land { shape_land(&mut wd) } else { flat_land(&mut wd); Vec::new() };

    // Latitude for sunlight: the row fraction, bent by a fixed smooth field so the cold line wanders.
    let lper_m = 3.0 / REF_WIDTH_M;
    let lseed = s32 ^ 0x1A7C_0DE5;
    let ch = if o.land { REF_HEIGHT_M / o.h as f32 } else { cell_m };
    for y in 0..o.h {
        for x in 0..o.w {
            let xm = (x as f32 + 0.5) * cell_m;
            let ym = (y as f32 + 0.5) * ch;
            let nz = fbm2(xm * lper_m, ym * lper_m, lseed);
            let row = (y as f32 + 0.5) / o.h as f32;
            wd.lat[y * o.w + x] = (row + 0.11 * (nz - 0.5) * 2.0).clamp(0.0, 1.0);
        }
    }

    let season = wd.season();
    let (mut sea_vol, mut sea_t, mut sea_n) = (0.0f64, 0.0f64, 0.0f64);
    for i in 0..n {
        wd.nutr[i] = fertile(&wd.set, wd.mat[i]);
        wd.water[i] = (wd.dials.sea - wd.height[i]).max(0.0) + lakes.get(i).copied().unwrap_or(0.0);
        wd.heat[i] = wd.equilibrium(i, season);
        wd.vapor[i] = 0.2;
        // Groundwater: the ground below starts part full, and never below sea level near the sea
        // or below a lake's surface.
        let base = wd.table(i) - wd.gw[i] / gw_room(&wd.set, wd.mat[i]);
        let depth = wd.height[i] - base;
        let t0 = (base + wd.set.gw_start * depth).max(wd.dials.sea.min(wd.height[i])).max(if wd.water[i] > 0.0 { wd.height[i] } else { f32::MIN });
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

    wd
}

/// After the warm-up: the clock and the books start from zero, the plants are placed, the books are opened.
pub fn finish_world(wd: &mut World, bare: bool) {
    wd.tick = 0;
    wd.ledger = Ledger::default();

    if !bare {
        plants::place_founders(wd);
    } else {
        plants::add_founders(wd);
    }
    crate::animals::seed(wd);
    engine::open_books(wd);
    crate::observe::census(wd);
}

pub fn new_world(o: Options) -> World {
    let mut wd = start_world(&o);
    // Let weather run so that rivers, lakes and dry regions exist before anything grows.
    let spin = wd.steps_for_days(o.spin_up_days as f64);
    wd.run(spin);
    finish_world(&mut wd, o.bare);
    wd
}
