//! Browser bindings. Plain exported functions and shared memory, with no binding generator, so the
//! build needs nothing but the compiler.
#![allow(static_mut_refs)]

use fickle_core::brush::{self, Tool};
use fickle_core::flows::air_capacity;
use fickle_core::gen::{new_world, Options};
use fickle_core::observe;
use fickle_core::plants::suits;
use fickle_core::render::{self, Lens};
use fickle_core::settings::{Settings, TABLE};
use fickle_core::world::{MATERIALS, YEAR};
use fickle_core::{Dials, World};

static mut WORLDS: Vec<World> = Vec::new();
static mut TEXT: String = String::new();
static mut CELLS: Vec<f32> = Vec::new();
/// The settings and map size the next `fk_new` builds with (set by `fk_pending_set` and `fk_map_size`).
static mut PENDING: Option<Settings> = None;
static mut SIZE: (usize, usize) = (256, 160);

/// Settings that are read only when a world is made. Changing one on a running world does nothing,
/// so the page marks them "new world". Everything else in the table is read while the world runs.
const BIRTH: &[&str] = &[
    "sea_share", "continent_size", "fragmentation", "mountain_height", "mountain_share", "ruggedness", "valley_depth",
    "plateau_share", "coast_raggedness", "island_scatter", "gw_start", "soil_fertile", "sand_fertile", "rock_fertile",
    "clay_fertile", "found_fit", "found_start", "ocean_offmap", "wind_prevail", "plant_eaters", "flesh_eaters",
];
const DIAL_ROWS: &[&str] = &["sun", "radiation", "oxygen", "sea_level", "tilt"];

/// Numbers handed over per cell by `fk_cells`.
pub const CELL_FIELDS: usize = 13;

fn world(id: u32) -> Option<&'static mut World> {
    unsafe { WORLDS.get_mut(id as usize) }
}

fn text(s: String) -> *const u8 {
    unsafe {
        TEXT = s;
        TEXT.as_ptr()
    }
}

#[no_mangle]
pub extern "C" fn fk_text_len() -> u32 {
    unsafe { TEXT.len() as u32 }
}

/// Throw away every world.
#[no_mangle]
pub extern "C" fn fk_reset() {
    unsafe { WORLDS.clear() }
}

#[no_mangle]
pub extern "C" fn fk_new(seed: f64, bare: u32, sun: f32, radiation: f32, oxygen: f32, sea: f32, tilt: f32) -> u32 {
    let (set, (w, h)) = unsafe { (PENDING.clone().unwrap_or_default(), SIZE) };
    let wd = new_world(Options { w, h, seed: seed as u64, bare: bare != 0, dials: Dials { sun, radiation, oxygen, sea, tilt }, set, ..Options::default() });
    unsafe {
        WORLDS.push(wd);
        WORLDS.len() as u32 - 1
    }
}

/// Map size in cells for the next `fk_new` (width, height).
#[no_mangle]
pub extern "C" fn fk_map_size(w: u32, h: u32) {
    unsafe { SIZE = (w.clamp(32, 1024) as usize, h.clamp(20, 640) as usize) }
}

/// The settings table as a JSON array, in table order: index, name, unit, default, min, max, group,
/// one sentence, and whether the row is read only when a world is made ("birth").
#[no_mangle]
pub extern "C" fn fk_table() -> *const u8 {
    let rows: Vec<String> = TABLE
        .iter()
        .enumerate()
        .map(|(i, (g, m))| {
            format!(
                "{{\"i\":{},\"name\":\"{}\",\"unit\":\"{}\",\"def\":{},\"min\":{},\"max\":{},\"group\":\"{}\",\"meaning\":\"{}\",\"birth\":{}}}",
                i, m.name, m.unit, m.default, m.min, m.max, g, m.meaning.replace('"', "'"), BIRTH.contains(&m.name)
            )
        })
        .collect();
    text(format!("[{}]", rows.join(",")))
}

/// A setting's value in one world, by table index. NaN if there is no such world or row.
#[no_mangle]
pub extern "C" fn fk_get(id: u32, idx: u32) -> f32 {
    match (world(id), TABLE.get(idx as usize)) {
        (Some(w), Some((_, m))) => w.set.get(m.name).unwrap_or(f32::NAN),
        _ => f32::NAN,
    }
}

/// Set a setting in one running world, by table index. Returns 1 if it was set. The five dial rows
/// also go to the world's dials. Birth rows can be set but do nothing until a new world is made.
#[no_mangle]
pub extern "C" fn fk_set(id: u32, idx: u32, v: f32) -> u32 {
    let (Some(w), Some((_, m))) = (world(id), TABLE.get(idx as usize)) else { return 0 };
    if !w.set.set(m.name, v) {
        return 0;
    }
    match DIAL_ROWS.iter().position(|n| *n == m.name) {
        Some(0) => w.dials.sun = v,
        Some(1) => w.dials.radiation = v,
        Some(2) => w.dials.oxygen = v,
        Some(3) => w.dials.sea = v,
        Some(4) => w.dials.tilt = v,
        _ => {}
    }
    1
}

/// Set a setting for the NEXT world made by `fk_new`, by table index.
#[no_mangle]
pub extern "C" fn fk_pending_set(idx: u32, v: f32) -> u32 {
    let Some((_, m)) = TABLE.get(idx as usize) else { return 0 };
    unsafe { PENDING.get_or_insert_with(Settings::default).set(m.name, v) as u32 }
}

/// Copy a world exactly. The copy then lives its own life.
#[no_mangle]
pub extern "C" fn fk_fork(id: u32) -> u32 {
    unsafe {
        match WORLDS.get(id as usize) {
            Some(w) => {
                let copy = w.clone();
                WORLDS.push(copy);
                WORLDS.len() as u32 - 1
            }
            None => u32::MAX,
        }
    }
}

/// Drop the newest world (used to end a fork).
#[no_mangle]
pub extern "C" fn fk_drop_last() {
    unsafe {
        if WORLDS.len() > 1 {
            WORLDS.pop();
        }
    }
}

#[no_mangle]
pub extern "C" fn fk_w(id: u32) -> u32 {
    world(id).map(|w| w.w as u32).unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn fk_h(id: u32) -> u32 {
    world(id).map(|w| w.h as u32).unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn fk_step(id: u32, days: u32) {
    if let Some(w) = world(id) {
        w.run(days as u64);
    }
}

/// Draw part of the world through a lens, `scale` picture elements per cell each way.
/// Returns a pointer to (cw * scale) * (ch * scale) * 4 bytes of RGBA.
#[no_mangle]
pub extern "C" fn fk_draw(id: u32, lens: u32, scale: u32, x0: u32, y0: u32, cw: u32, ch: u32) -> *const u8 {
    match world(id) {
        Some(w) => {
            render::draw_region(w, Lens::from_index(lens), scale as usize, x0 as usize, y0 as usize, cw as usize, ch as usize);
            w.pixels.as_ptr()
        }
        None => std::ptr::null(),
    }
}

#[no_mangle]
pub extern "C" fn fk_brush(id: u32, tool: u32, arg: u32, x: f32, y: f32, radius: f32, strength: f32) {
    let t = match tool {
        0 => Tool::Raise,
        1 => Tool::Lower,
        2 => Tool::Water,
        3 => Tool::Drain,
        4 => Tool::Heat,
        5 => Tool::Cold,
        6 => Tool::Material(arg as u8),
        7 => Tool::Seed(arg as u16),
        8 => Tool::Clear,
        9 => Tool::Feed,
        _ => Tool::Lightning,
    };
    if let Some(w) = world(id) {
        brush::apply(w, t, x, y, radius, strength);
    }
}

#[no_mangle]
pub extern "C" fn fk_dial(id: u32, which: u32, v: f32) {
    if let Some(w) = world(id) {
        match which {
            0 => w.dials.sun = v,
            1 => w.dials.radiation = v,
            2 => w.dials.oxygen = v,
            3 => w.dials.sea = v,
            _ => w.dials.tilt = v,
        }
    }
}

/// What stands on each cell of a rectangle, for drawing plants one by one. Returns a pointer to
/// cw * ch * 13 numbers: height gene (-1 if bare), wood, water gene, cover 0..1, red, green, blue,
/// burning, water depth, temperature, scorch, best-temperature gene, ground material.
#[no_mangle]
pub extern "C" fn fk_cells(id: u32, x0: u32, y0: u32, cw: u32, ch: u32) -> *const f32 {
    let Some(w) = world(id) else { return std::ptr::null() };
    let (x0, y0) = ((x0 as usize).min(w.w - 1), (y0 as usize).min(w.h - 1));
    let (cw, ch) = ((cw as usize).clamp(1, w.w - x0), (ch as usize).clamp(1, w.h - y0));
    unsafe {
        CELLS.clear();
        CELLS.reserve(cw * ch * CELL_FIELDS);
        for y in y0..y0 + ch {
            for x in x0..x0 + cw {
                let i = y * w.w + x;
                let p = w.plant[i] as usize;
                if p != 0 {
                    let sp = &w.species[p];
                    let c = render::plant_color(&sp.g);
                    CELLS.extend_from_slice(&[sp.g[3], sp.g[4], sp.g[7], (w.bio[i] / sp.max_bio()).min(1.0), c[0], c[1], c[2]]);
                } else {
                    CELLS.extend_from_slice(&[-1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
                }
                let topt = if p != 0 { w.species[p].g[0] } else { 0.0 };
                CELLS.extend_from_slice(&[w.burn[i], w.water[i], w.heat[i], w.char[i], topt, w.mat[i] as f32]);
            }
        }
        CELLS.as_ptr()
    }
}

/// One quantity for every cell of a rectangle, row by row, for the pixel-art page and its lenses.
/// Returns a pointer to cw * ch numbers. `which`: 0 height above sea level, 1 standing water,
/// 2 temperature, 3 soil moisture 0..1, 4 nutrients, 5 how full the air is (water in the air over
/// what it can hold), 6 recent rain, 7 plant kind number (0 if bare). Read only.
#[no_mangle]
pub extern "C" fn fk_field(id: u32, which: u32, x0: u32, y0: u32, cw: u32, ch: u32) -> *const f32 {
    let Some(w) = world(id) else { return std::ptr::null() };
    let (x0, y0) = ((x0 as usize).min(w.w - 1), (y0 as usize).min(w.h - 1));
    let (cw, ch) = ((cw as usize).clamp(1, w.w - x0), (ch as usize).clamp(1, w.h - y0));
    unsafe {
        CELLS.clear();
        CELLS.reserve(cw * ch);
        for y in y0..y0 + ch {
            for x in x0..x0 + cw {
                let i = y * w.w + x;
                CELLS.push(match which {
                    0 => w.height[i] - w.dials.sea,
                    1 => w.water[i],
                    2 => w.heat[i],
                    3 => w.moist[i],
                    4 => w.nutr[i],
                    5 => w.vapor[i] / air_capacity(w, i),
                    6 => w.rain[i],
                    _ => w.plant[i] as f32,
                });
            }
        }
        CELLS.as_ptr()
    }
}

/// The names an observer gives the founder kinds, as a JSON array.
#[no_mangle]
pub extern "C" fn fk_founders(id: u32) -> *const u8 {
    let mut s = String::from("[");
    if let Some(w) = world(id) {
        let names: Vec<String> = w.species.iter().skip(1).filter(|s| s.founder).map(|s| { let c = render::plant_color(&s.g); format!("{{\"name\":\"{}\",\"rgb\":[{:.0},{:.0},{:.0}],\"g\":[{:.2},{:.2},{:.2},{:.2}]}}", observe::name(s), c[0], c[1], c[2], s.g[3], s.g[4], s.g[7], s.g[0]) }).collect();
        s.push_str(&names.join(","));
    }
    s.push(']');
    text(s)
}

/// A summary of the world as JSON.
#[no_mangle]
pub extern "C" fn fk_stats(id: u32) -> *const u8 {
    let s = match world(id) {
        Some(w) => {
            let st = observe::stats(w);
            let regions: Vec<String> = st.regions.iter().map(|(n, f)| format!("[\"{}\",{:.4}]", n, f)).collect();
            let season = w.season();
            let day = (w.tick % YEAR) as u32;
            format!(
                "{{\"year\":{:.2},\"day\":{},\"season\":{:.2},\"land\":{:.4},\"fresh\":{},\"ice\":{},\"dry\":{:.4},\"wet\":{:.4},\"planted\":{:.4},\"kinds\":{},\"newKinds\":{},\"burning\":{},\"burnt\":{},\"heat\":{:.2},\"waterErr\":{:.6},\"nutrErr\":{:.6},\"mutations\":{},\"wind\":[{:.3},{:.3}],\"regions\":[{}]}}",
                st.year, day, season, st.land, st.fresh, st.ice, st.dry, st.wet, st.planted, st.kinds, st.new_kinds, st.burning, st.burnt, st.mean_heat, st.water_err * 100.0, st.nutr_err * 100.0, w.ledger.mutations, w.wind.0, w.wind.1, regions.join(",")
            )
        }
        None => String::from("{}"),
    };
    text(s)
}

/// Everything about one cell as JSON, for looking closely.
#[no_mangle]
pub extern "C" fn fk_probe(id: u32, x: u32, y: u32) -> *const u8 {
    let s = match world(id) {
        Some(w) if (x as usize) < w.w && (y as usize) < w.h => {
            let i = y as usize * w.w + x as usize;
            let p = w.plant[i] as usize;
            let plant = if p != 0 {
                let sp = &w.species[p];
                let (tf, mf) = suits(w, sp, i);
                let nf = w.nutr[i] / (w.nutr[i] + 0.15);
                let genes: Vec<String> = sp.g.iter().map(|v| format!("{:.2}", v)).collect();
                format!(
                    ",\"plant\":{{\"name\":\"{}\",\"bio\":{:.3},\"max\":{:.3},\"tempFit\":{:.2},\"waterFit\":{:.2},\"foodFit\":{:.2},\"best\":{:.1},\"range\":{:.1},\"new\":{},\"age\":{:.0},\"genes\":[{}]}}",
                    observe::name(sp), w.bio[i], sp.max_bio(), tf, mf, nf, sp.t_opt(), sp.t_wid(), !sp.founder, (w.tick - sp.born) as f32 / YEAR as f32, genes.join(",")
                )
            } else {
                String::new()
            };
            format!(
                "{{\"x\":{},\"y\":{},\"height\":{:.3},\"above\":{:.3},\"water\":{:.4},\"heat\":{:.1},\"moist\":{:.2},\"nutr\":{:.3},\"vapor\":{:.4},\"rain\":{:.5},\"ground\":\"{}\",\"burning\":{}{}}}",
                x, y, w.height[i], w.height[i] - w.dials.sea, w.water[i], w.heat[i], w.moist[i], w.nutr[i], w.vapor[i], w.rain[i], MATERIALS[w.mat[i] as usize].name, w.burn[i] > 0.0, plant
            )
        }
        _ => String::from("{}"),
    };
    text(s)
}

// ---- Making a world in stages, so the page can stay alive and show progress ----
// begin, then repeated `fk_make_step` calls. The result is the same world `fk_new` makes: the land
// is built in small pieces (the skeleton, then the running water), the world is set up with no
// warm-up, the warm-up runs in chunks, and then the last steps of `new_world` (founders, opening the
// books, the census) are done in its order.

struct Making {
    seed: u64,
    bare: bool,
    dials: Dials,
    set: Settings,
    size: (usize, usize),
    stage: u32, // 0 raising the land, 1 carving rivers, 2 set up, 3 warm-up, 4 done
    land: Option<fickle_core::terrain::TerrainBuild>,
    wd: Option<World>,
    left: u64,
    total: u64,
    id: u32,
}
static mut MAKING: Option<Making> = None;

#[no_mangle]
pub extern "C" fn fk_make_begin(seed: f64, bare: u32, sun: f32, radiation: f32, oxygen: f32, sea: f32, tilt: f32) {
    let (mut set, size) = unsafe { (PENDING.clone().unwrap_or_default(), SIZE) };
    let dials = Dials { sun, radiation, oxygen, sea, tilt };
    set.sun = sun;
    set.radiation = radiation;
    set.oxygen = oxygen;
    set.sea_level = sea;
    set.tilt = tilt;
    unsafe { MAKING = Some(Making { seed: seed as u64, bare: bare != 0, dials, set, size, stage: 0, land: None, wd: None, left: 0, total: 1, id: 0 }) }
}

/// The stage now under way: 0 raising the land, 1 carving rivers, 2 setting the world up, 3 the
/// warm-up, 4 finished.
#[no_mangle]
pub extern "C" fn fk_make_stage() -> u32 {
    unsafe { MAKING.as_ref().map(|m| m.stage).unwrap_or(4) }
}

/// The world's number once the stage is 4.
#[no_mangle]
pub extern "C" fn fk_make_id() -> u32 {
    unsafe { MAKING.as_ref().map(|m| m.id).unwrap_or(0) }
}

/// Do the next piece of work. `chunk` is the budget of this call: for the land, cost units (about
/// a millisecond on a desktop core each); for the warm-up, steps. The page picks it from its own
/// clock. Returns progress inside the current stage as 0..1, so the page can weigh the stages.
#[no_mangle]
pub extern "C" fn fk_make_step(chunk: u32) -> f32 {
    let Some(m) = (unsafe { MAKING.as_mut() }) else { return 1.0 };
    match m.stage {
        0 | 1 => {
            let shape = fickle_core::gen::shape_of(&m.set);
            if m.land.is_none() {
                if fickle_core::gen::land_kept(m.seed, &shape).is_some() {
                    m.stage = 2; // the same land again: nothing to build
                    return 1.0;
                }
                m.land = Some(fickle_core::terrain::TerrainBuild::new(m.seed, &shape));
            }
            let b = m.land.as_mut().unwrap();
            b.step(chunk as f32);
            m.stage = b.stage();
            let p = b.stage_progress();
            if b.is_done() {
                let t = b.take().unwrap();
                fickle_core::gen::keep_land(m.seed, &shape, t);
                m.land = None;
                m.stage = 2;
                return 1.0;
            }
            p
        }
        2 => {
            // The world up to the point where `new_world` would run its warm-up; the warm-up follows in chunks.
            let o = Options { w: m.size.0, h: m.size.1, seed: m.seed, bare: m.bare, dials: m.dials.clone(), set: m.set.clone(), ..Options::default() };
            let wd = fickle_core::gen::start_world(&o);
            m.total = wd.steps_for_days(o.spin_up_days as f64).max(1);
            m.left = m.total;
            m.wd = Some(wd);
            m.stage = 3;
            1.0
        }
        3 => {
            let n = (chunk as u64).max(1).min(m.left);
            if let Some(wd) = m.wd.as_mut() {
                wd.run(n);
            }
            m.left -= n;
            if m.left == 0 {
                let mut wd = m.wd.take().unwrap();
                fickle_core::gen::finish_world(&mut wd, m.bare);
                unsafe {
                    WORLDS.push(wd);
                    m.id = WORLDS.len() as u32 - 1;
                }
                m.stage = 4;
                return 1.0;
            }
            1.0 - m.left as f32 / m.total as f32
        }
        _ => 1.0,
    }
}

/// A fingerprint of a world's main fields, to show two ways of making a world agree.
#[no_mangle]
pub extern "C" fn fk_hash(id: u32) -> f64 {
    let Some(w) = world(id) else { return -1.0 };
    let mut h: u64 = 0xcbf29ce484222325;
    let mut eat = |b: u32| {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    };
    for v in [&w.height, &w.water, &w.heat, &w.moist, &w.nutr, &w.vapor, &w.rain, &w.gw, &w.bio, &w.burn, &w.char] {
        for x in v.iter() {
            eat(x.to_bits());
        }
    }
    for x in w.plant.iter() {
        eat(*x as u32);
    }
    for x in w.mat.iter() {
        eat(*x as u32);
    }
    eat(w.species.len() as u32);
    eat(w.tick as u32);
    eat(w.sea_t.to_bits());
    (h & 0x1F_FFFF_FFFF_FFFF) as f64
}

// ---- Timings, for web/bench.html (zero unless built with `--features prof`) ----

/// Milliseconds spent so far: 0..16 the step's phases (`world::PROF_NAMES`), 16..24 the land
/// build's pieces (`terrain::LAND_PROF_NAMES`).
#[no_mangle]
pub extern "C" fn fk_prof(k: u32) -> f64 {
    use std::sync::atomic::Ordering::Relaxed;
    let k = k as usize;
    let ns = if k < 16 { fickle_core::world::PROF[k].load(Relaxed) } else if k < 24 { fickle_core::terrain::LAND_PROF[k - 16].load(Relaxed) } else { 0 };
    ns as f64 / 1e6
}

/// Set every timing back to zero.
#[no_mangle]
pub extern "C" fn fk_prof_reset() {
    use std::sync::atomic::Ordering::Relaxed;
    for p in fickle_core::world::PROF.iter().chain(fickle_core::terrain::LAND_PROF.iter()) {
        p.store(0, Relaxed);
    }
}
// ---- Animals ----

static mut ANIM: Vec<f32> = Vec::new();

/// Numbers per creature handed over by `fk_animals`.
pub const ANIM_FIELDS: usize = 16;

/// Advance a world by `hours` hours; the rest of the world steps a day each time a day is crossed.
#[no_mangle]
pub extern "C" fn fk_watch(id: u32, hours: u32) {
    if let Some(w) = world(id) {
        for _ in 0..hours {
            fickle_core::animals::advance_hour(w);
        }
    }
}

/// Hours the animals have lived since the world began (hour of day = this mod 24).
#[no_mangle]
pub extern "C" fn fk_hour(id: u32) -> f64 {
    world(id).map(|w| w.animals.hour as f64).unwrap_or(0.0)
}

/// Daylight now, 0..1.
#[no_mangle]
pub extern "C" fn fk_light(id: u32) -> f32 {
    world(id).map(|w| fickle_core::animals::light_at(w.animals.hour.saturating_sub(1))).unwrap_or(1.0)
}

/// Every living creature, 16 numbers each (positions in cells): id, x, y, x and y an hour ago,
/// adult mass kg, mass now over adult mass, gut (0 plants .. 1 flesh), coat colour 0..1, coat
/// thickness 0..1, leg length 0..1, what it is doing (0 rest, 1 drink, 2 graze, 3 eat a carcass,
/// 4 hunt, 5 flee, 6 seek a mate, 7 keep with others, 8 keep with kin, 9 wander), heading x,
/// heading y, 1 if male, 1 if still fed by its mother. Returns the pointer; `fk_animal_count` the count.
#[no_mangle]
pub extern "C" fn fk_animals(id: u32) -> *const f32 {
    unsafe {
        ANIM.clear();
        if let Some(w) = world(id) {
            let cm = w.cell_m;
            for c in w.animals.list.iter().filter(|c| c.alive) {
                ANIM.extend_from_slice(&[
                    c.id as f32,
                    c.x / cm,
                    c.y / cm,
                    c.px / cm,
                    c.py / cm,
                    c.g[0],
                    c.mass / c.g[0],
                    c.g[fickle_core::animals::G_GUT],
                    c.g[fickle_core::animals::G_COLOUR],
                    c.g[fickle_core::animals::G_COAT],
                    c.g[fickle_core::animals::G_LEG],
                    c.act as u8 as f32,
                    c.hx,
                    c.hy,
                    c.sex as f32,
                    (!c.weaned) as u8 as f32,
                ]);
            }
        }
        ANIM.as_ptr()
    }
}

#[no_mangle]
pub extern "C" fn fk_animal_count() -> u32 {
    unsafe { (ANIM.len() / ANIM_FIELDS) as u32 }
}

/// Carcasses: x, y (cells), flesh left over the body's mass, coat colour, the body's mass kg.
/// Count with `fk_animal_count` after this call (it shares the buffer, 5 numbers each... see `fk_carc_count`).
#[no_mangle]
pub extern "C" fn fk_carcasses(id: u32) -> *const f32 {
    unsafe {
        ANIM.clear();
        if let Some(w) = world(id) {
            let cm = w.cell_m;
            for k in w.animals.carcs.iter() {
                ANIM.extend_from_slice(&[k.x / cm, k.y / cm, k.flesh / k.mass0.max(1e-3), k.coat, k.mass0]);
            }
        }
        ANIM.as_ptr()
    }
}

#[no_mangle]
pub extern "C" fn fk_carc_count() -> u32 {
    unsafe { (ANIM.len() / 5) as u32 }
}

/// A creature's card as JSON (living or recently dead).
#[no_mangle]
pub extern "C" fn fk_creature(id: u32, cid: u32) -> *const u8 {
    text(world(id).map(|w| fickle_core::chronicle::card(w, cid)).unwrap_or_else(|| "{}".into()))
}

/// The chronicle as JSON, newest first, at most `max` events.
#[no_mangle]
pub extern "C" fn fk_chronicle(id: u32, max: u32) -> *const u8 {
    text(world(id).map(|w| fickle_core::chronicle::export(w, max as usize)).unwrap_or_else(|| "[]".into()))
}

/// Living creatures by the observer's two words, and events recorded so far, as JSON.
#[no_mangle]
pub extern "C" fn fk_animal_stats(id: u32) -> *const u8 {
    text(match world(id) {
        Some(w) => {
            let (p, f) = fickle_core::animals::counts(w);
            format!("{{\"plant\":{},\"hunter\":{},\"carcasses\":{},\"hour\":{},\"events\":{}}}", p, f, w.animals.carcs.len(), w.animals.hour, w.animals.chron.total)
        }
        None => "{}".into(),
    })
}
