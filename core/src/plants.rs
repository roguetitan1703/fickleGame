//! Plants, soil and fire.
//!
//! A plant kind is a body in real units: stem height in metres and the share of it that is wood,
//! leaf area per ground area and leaf thickness, root depth, a store held back, seed size, and its
//! climate genes. Nothing here knows what a "tree" or "grass" is. Each part helps in one way and
//! costs in another, the costs coming from physics (holding a stem up and lifting water get dearer
//! with height and with gravity), and the sun, water, nutrients and the neighbours decide who
//! wins. Plant mass is kg/m2 and moves only with its nutrients, through the books: a kilogram of
//! plant holds `nutr_content` kilograms of nutrients.

use crate::engine::*;
use crate::rng::{rand, randf, Purpose};
use crate::settings::Settings;
use crate::shapes::{bell, ramp, room, saturating, share, warmth};
use crate::world::World;

// Genes that are shares, 0..1.
pub const T_OPT: usize = 0; // temperature it grows best at
pub const T_WID: usize = 1; // how wide a range it tolerates (wide costs peak growth)
pub const M_OPT: usize = 2; // how wet it wants the soil
pub const WOOD: usize = 4; // share of the stem that is wood: holds height up cheaply, resists fire, slow to make
pub const DEFENCE: usize = 6; // costs growth; will matter once something eats plants
pub const WATER: usize = 7; // 0: land plant; 1: lives under water
// Genes that are sizes in real units, open upward: they stop where their cost stops them.
pub const HEIGHT: usize = 3; // stem height, m
pub const SEED: usize = 5; // seed size, kg
pub const ROOT: usize = 8; // root depth, m
pub const LEAF: usize = 9; // leaf area per ground area, m2/m2
pub const THICK: usize = 10; // leaf thickness, mm
pub const STORE: usize = 11; // food and water held back, kg/m2
pub const GENES: usize = 12;
/// The genes that are sizes. A copying error changes them by a share of themselves.
pub const SIZES: [usize; 6] = [HEIGHT, SEED, ROOT, LEAF, THICK, STORE];
/// Earth's gravity, m/s2. The costs that gravity scales are stated at this value.
pub const G_EARTH: f32 = 9.8;

#[derive(Clone, Debug)]
pub struct Species {
    pub g: [f32; GENES],
    pub parent: u16,
    pub born: u64,
    pub founder: bool,
    /// Cells it holds, refreshed by `observe::census`.
    pub cells: u32,
    /// Multiplies growth. Copying errors mostly lower it; it is inherited.
    pub vigour: f32,
    /// Mass of a full stand, kg/m2: the low growth plus stems, roots, leaves and store.
    pub cap: f32,
    /// Best temperature and tolerance width, C.
    pub topt: f32,
    pub twid: f32,
    /// Everything below is worked out from the genes and the settings when the kind arises.
    /// Growth multiplier from the light its leaves catch, how thick they are, wood and defence.
    pub earn: f32,
    /// Upkeep of a full stand's tissues that does not depend on the place, kg/m2/day.
    pub keep: f32,
    /// Share of losses to drought, frost and heat that thick leaves and the store take away.
    pub hardy: f32,
    /// How much food a seed carries, 0..1 (seed size against `seed_big`): the seedling's start
    /// mass and how well it does on poor ground.
    pub reserve: f32,
    /// Share of the extra reach and drift of the smallest seeds (seed size).
    pub small: f32,
    /// Mass of a seedling stand, kg/m2.
    pub start: f32,
    /// Water breathed out per kilogram per square metre made, m (thick leaves save some).
    pub drink: f32,
    /// Wetness at which it makes half what it could: `water_half` for leaves `leaf_seal` thick,
    /// twice that for paper-thin leaves, less for thicker ones.
    pub thirsty: f32,
}

impl Species {
    pub fn none() -> Self {
        Species { g: [0.0; GENES], parent: 0, born: 0, founder: true, cells: 0, vigour: 1.0, cap: 1.0, topt: 0.0, twid: 1.0, earn: 0.0, keep: 0.0, hardy: 0.0, reserve: 0.0, small: 0.0, start: 0.0, drink: 0.0, thirsty: 1.0 }
    }
    pub fn new(g: [f32; GENES], s: &Settings, parent: u16, born: u64, founder: bool, vigour: f32) -> Self {
        let leaf = g[LEAF] * g[THICK] * s.leaf_kg;
        let stem = g[HEIGHT] * s.stem_kg;
        let root = g[ROOT] * s.root_kg;
        let store = g[STORE];
        let cap = s.mass_min + stem + root + leaf + store;
        // Leaves catch light with diminishing returns; thick leaves earn more slowly.
        let earn = saturating(g[LEAF], s.lai_half) / (1.0 + g[THICK] / s.leaf_slow) * (1.0 - s.wood_cost * g[WOOD]) * (1.0 - s.defence_cost * g[DEFENCE]);
        let keep = s.upkeep * s.mass_min + s.leaf_keep * leaf + s.leaf_area_keep * g[LEAF] + (s.stem_keep + s.wood_keep * g[WOOD]) * stem + s.root_keep * root + s.store_keep * store;
        let hardy = 1.0 - (1.0 - saturating(g[THICK], s.leaf_hardy)) * (1.0 - saturating(store, s.store_half));
        let reserve = saturating(g[SEED], s.seed_big);
        let small = 1.0 - saturating(g[SEED], s.seed_small);
        let start = s.seed_mass + s.seed_mass_big * reserve;
        let drink = s.water_per_kg * (1.0 - s.leaf_water_save * saturating(g[THICK], s.leaf_seal));
        let thirsty = 2.0 * s.water_half * (1.0 - saturating(g[THICK], s.leaf_seal));
        Species {
            g,
            parent,
            born,
            founder,
            cells: 0,
            vigour,
            cap,
            topt: s.t_opt_low + s.t_opt_span * g[T_OPT],
            twid: s.t_wid_low + s.t_wid_span * g[T_WID],
            earn,
            keep,
            hardy,
            reserve,
            small,
            start,
            drink,
            thirsty,
        }
    }
    #[inline]
    pub fn t_opt(&self) -> f32 {
        self.topt
    }
    #[inline]
    pub fn t_wid(&self) -> f32 {
        self.twid
    }
    /// Mass of a full stand, kg/m2.
    #[inline]
    pub fn max_bio(&self) -> f32 {
        self.cap
    }
    /// Stem height, m.
    #[inline]
    pub fn height(&self) -> f32 {
        self.g[HEIGHT]
    }
}

/// How wet a cell is for a plant: the soil's fullness, or more where the ground is flooded.
#[inline]
pub fn wetness(s: &Settings, water: f32, moist: f32) -> f32 {
    if water > s.wet_line { 1.0 + (water / s.wet_full).min(1.0) } else { moist }
}

/// How wet a kind wants the ground.
#[inline]
pub fn wants(s: &Settings, sp: &Species) -> f32 {
    let a = sp.g[WATER];
    sp.g[M_OPT] * (1.0 - a) + s.water_wants * a
}

/// How well temperature and wetness suit a kind, 0..1 each.
#[inline]
pub fn fit(s: &Settings, sp: &Species, heat: f32, water: f32, moist: f32) -> (f32, f32) {
    let tf = bell((heat - sp.topt) / sp.twid) * (1.0 - s.width_cost * sp.g[T_WID]);
    let mf = bell((wetness(s, water, moist) - wants(s, sp)) / s.wet_width);
    (tf, mf)
}

/// How well the temperature and wetness of a cell suit a kind, 0..1. Nutrients are handled separately.
#[inline]
pub fn suits(wd: &World, sp: &Species, i: usize) -> (f32, f32) {
    fit(&wd.set, sp, wd.heat[i], wd.water[i], wd.moist[i])
}

/// Cost per day of a full stand standing up and drinking, kg/m2/day: holding the stem up (grows
/// with height squared, eased by wood), lifting water (grows with height and leaf area, dearer from
/// dry soil), and breakage by wind (grows with height, more on high ground), all times gravity.
/// Standing water carries the part of a stem below its surface.
#[inline]
pub fn stand_cost(s: &Settings, sp: &Species, water: f32, wet: f32, windy: f32) -> f32 {
    let gx = s.gravity / G_EARTH;
    let h = sp.g[HEIGHT];
    let ha = (h - water.max(0.0)).max(0.0);
    let hold = s.support * gx * ha * ha * (1.0 - s.wood_props * sp.g[WOOD]);
    let lift = s.lift * gx * ha * sp.g[LEAF] * (1.0 + s.lift_dry) / (wet.max(0.0) + s.lift_dry);
    hold + lift + s.wind_cost * gx * windy * h
}

/// The starting kinds. They are only starting points: every one of them can drift. Every one is
/// under a metre tall with shallow roots, so any forest has to evolve.
pub fn founders() -> Vec<[f32; GENES]> {
    vec![
        //  t_opt t_wid m_opt height wood  seed     def   water root  leaf thick store
        [0.55, 0.60, 0.40, 0.30, 0.00, 2e-6, 0.10, 0.00, 0.30, 2.0, 0.25, 0.05], // short, fast, tolerant
        [0.10, 0.45, 0.45, 0.08, 0.00, 1e-6, 0.20, 0.00, 0.15, 1.5, 0.40, 0.10], // cold ground cover
        [0.75, 0.50, 0.14, 0.40, 0.25, 2e-5, 0.60, 0.00, 0.60, 1.0, 0.60, 0.30], // hot and dry
        [0.60, 0.50, 0.90, 0.80, 0.05, 5e-6, 0.10, 0.45, 0.30, 3.0, 0.20, 0.05], // wet margins
        [0.60, 0.40, 0.62, 0.60, 0.10, 2e-5, 0.20, 0.00, 0.40, 3.0, 0.20, 0.05], // warm, wet
        [0.28, 0.45, 0.50, 0.50, 0.10, 1e-5, 0.40, 0.00, 0.30, 2.0, 0.35, 0.10], // cold
        [0.55, 0.60, 0.50, 0.20, 0.00, 1e-6, 0.00, 1.00, 0.10, 2.0, 0.10, 0.02], // under water
        [0.55, 0.45, 0.50, 0.70, 0.20, 5e-5, 0.35, 0.00, 0.50, 2.5, 0.30, 0.10], // middling
        [0.85, 0.40, 0.05, 0.20, 0.10, 3e-5, 0.90, 0.00, 0.80, 0.8, 0.80, 0.40], // very hot, very dry
    ]
}

/// The old rich mix, tall woods included, for quick tests (`found_rich` = 1).
pub fn rich_founders() -> Vec<[f32; GENES]> {
    vec![
        //  t_opt t_wid m_opt height wood  seed     def   water root  leaf thick store
        [0.55, 0.60, 0.40, 0.50, 0.00, 2e-6, 0.10, 0.00, 0.30, 2.0, 0.25, 0.05], // short, fast, tolerant
        [0.10, 0.45, 0.45, 0.10, 0.00, 1e-6, 0.20, 0.00, 0.15, 1.5, 0.40, 0.10], // cold ground cover
        [0.75, 0.50, 0.14, 1.00, 0.25, 2e-5, 0.60, 0.00, 1.50, 1.0, 0.60, 0.30], // hot and dry
        [0.60, 0.50, 0.90, 2.00, 0.05, 5e-6, 0.10, 0.45, 0.30, 3.0, 0.20, 0.05], // wet margins
        [0.60, 0.40, 0.62, 25.0, 0.90, 2e-3, 0.20, 0.00, 3.00, 4.0, 0.25, 0.30], // tall, warm, wet
        [0.28, 0.45, 0.50, 20.0, 0.90, 5e-4, 0.40, 0.00, 2.00, 4.0, 0.60, 0.30], // tall, cold
        [0.55, 0.60, 0.50, 0.20, 0.00, 1e-6, 0.00, 1.00, 0.10, 2.0, 0.10, 0.02], // under water
        [0.55, 0.45, 0.50, 5.00, 0.55, 2e-4, 0.35, 0.00, 1.50, 3.0, 0.35, 0.20], // mid height
        [0.85, 0.40, 0.05, 0.50, 0.10, 3e-5, 0.90, 0.00, 2.00, 0.8, 0.80, 0.50], // very hot, very dry
    ]
}

pub fn add_founders(wd: &mut World) {
    let list = if wd.set.found_rich >= 0.5 { rich_founders() } else { founders() };
    for g in list {
        let sp = Species::new(g, &wd.set, 0, 0, true, 1.0);
        wd.species.push(sp);
    }
}

/// Put each founder where it suits best, so a new world does not start empty.
pub fn place_founders(wd: &mut World) {
    add_founders(wd);
    let n = wd.w * wd.h;
    for i in 0..n {
        if wd.is_edge(i) || wd.water[i] > 2.4 {
            continue;
        }
        let mut best = 0usize;
        let mut best_fit = wd.set.found_fit;
        for s in 1..wd.species.len() {
            let (tf, mf) = suits(wd, &wd.species[s], i);
            let f = tf * mf * (0.75 + 0.5 * wd.rng.f());
            if f > best_fit {
                best_fit = f;
                best = s;
            }
        }
        if best > 0 {
            let mb = wd.species[best].max_bio();
            let b = mb * wd.set.found_start * best_fit.min(1.0);
            // The plant's nutrients come out of the soil it stands on.
            let take = (b * wd.set.nutr_content).min(wd.nutr[i]);
            wd.plant[i] = best as u16;
            wd.mv(F_UPTAKE, i, take);
        }
    }
}

/// A seed cast from one cell toward another, settled after the phase.
#[derive(Clone, Copy, Debug)]
pub struct Cast {
    pub to: u32,
    pub from: u32,
    pub kind: u16,
    /// The crop's kind: an existing kind, or `NEW_KIND` with `new` its index among the band's crops
    /// (made global in `after_life`).
    pub like: u16,
    pub new: u32,
}

/// Marks a crop that is a kind not yet in the table.
pub const NEW_KIND: u16 = u16::MAX;

/// Are two kinds within `k` steps of likeness on every gene: sizes within a share `kin_size` x k
/// of each other, shares within `gene_step` x k?
pub fn alike(s: &Settings, a: &Species, b: &Species, k: f32) -> bool {
    (0..GENES).all(|n| {
        if SIZES.contains(&n) {
            a.g[n].max(b.g[n]) <= (1.0 + s.kin_size * k) * a.g[n].min(b.g[n])
        } else {
            (a.g[n] - b.g[n]).abs() <= s.gene_step * k
        }
    })
}

/// Draw the pollen stand for a crop at cell `i`: among stands within `pollen_range` cells (as the
/// seep phase saw them), with weight mass / (1 + distance squared), the home stand included.
fn pollen(c: &Ctx, i: usize, p: usize) -> usize {
    let s = c.s();
    let r = s.pollen_range.max(0.0) as isize;
    let (x, y) = ((i % c.w) as isize, (i / c.w) as isize);
    let mut total = 0.0f32;
    for dy in -r..=r {
        for dx in -r..=r {
            let (nx, ny) = (x + dx, y + dy);
            if nx < 0 || ny < 0 || nx >= c.w as isize || ny >= c.h as isize {
                continue;
            }
            let j = ny as usize * c.w + nx as usize;
            if c.kind_seen.r(j) != 0 {
                total += c.mass_seen.r(j) / (1.0 + (dx * dx + dy * dy) as f32);
            }
        }
    }
    if total <= 0.0 {
        return p;
    }
    let mut pick = randf(c.seed, Purpose::Pollen, i as u64, c.tick, 0) * total;
    for dy in -r..=r {
        for dx in -r..=r {
            let (nx, ny) = (x + dx, y + dy);
            if nx < 0 || ny < 0 || nx >= c.w as isize || ny >= c.h as isize {
                continue;
            }
            let j = ny as usize * c.w + nx as usize;
            let q = c.kind_seen.r(j) as usize;
            if q != 0 {
                pick -= c.mass_seen.r(j) / (1.0 + (dx * dx + dy * dy) as f32);
                if pick <= 0.0 {
                    return q;
                }
            }
        }
    }
    p
}

/// Make a crop at cell `i` from kind `p` (home) and a pollen kind: each gene, and vigour, from one
/// parent or the other; a copying error with the world's chance. Returns the crop's kind (existing,
/// or `NEW_KIND` with its index in `out.crops`), or None if the parents are too unlike.
fn make_crop(c: &Ctx, out: &mut BandOut, i: usize, p: usize) -> Option<(u16, u32)> {
    let s = c.s();
    let q = pollen(c, i, p);
    let (a, b) = (c.sp(p), c.sp(q));
    if q != p && !alike(s, a, b, s.breed_gap) {
        out.fails += 1;
        return None;
    }
    let mut g = a.g;
    let mut vigour = a.vigour;
    if q != p {
        for n in 0..GENES {
            if randf(c.seed, Purpose::Cross, i as u64, c.tick, n as u64) < 0.5 {
                g[n] = b.g[n];
            }
        }
        if randf(c.seed, Purpose::Cross, i as u64, c.tick, GENES as u64) < 0.5 {
            vigour = b.vigour;
        }
    }
    let mu = s.copy_error * (1.0 + s.copy_error_rad * c.radiation);
    if randf(c.seed, Purpose::CopyError, i as u64, c.tick, 1) < mu {
        let base = Species { g, vigour, ..a.clone() };
        let kid = variant_of(s, &base, p, i, c.seed, c.tick);
        out.crops.push(kid);
        return Some((NEW_KIND, out.crops.len() as u32 - 1));
    }
    if g == a.g && vigour == a.vigour {
        return Some((p as u16, 0));
    }
    if g == b.g && vigour == b.vigour {
        return Some((q as u16, 0));
    }
    out.crops.push(Species::new(g, s, p as u16, c.tick, false, vigour));
    Some((NEW_KIND, out.crops.len() as u32 - 1))
}

/// The species a crop is, for judging it.
fn crop_species<'a>(c: &'a Ctx, out: &'a BandOut, crop: (u16, u32)) -> &'a Species {
    if crop.0 == NEW_KIND { &out.crops[crop.1 as usize] } else { c.sp(crop.0 as usize) }
}

/// How much of its full mass a stand has, 0..1.
#[inline]
pub fn cover_of(sp: &Species, bio: f32) -> f32 {
    (bio / sp.cap).min(1.0)
}

/// Soil water spreads from wet soil to drier soil beside it, which is what greens a river bank.
/// New values go to a spare buffer. Each cell's canopy (height times cover, m) is noted for the
/// neighbours' light in the next phase.
pub fn seep(c: &Ctx, band: usize, y0: usize, y1: usize) {
    let s = c.s();
    let acc = c.acc(band);
    let k = (s.seep_spread * c.dt_life / (c.cell_m * c.cell_m)).min(0.24);
    for i in y0 * c.w..y1 * c.w {
        let p = c.plant.r(i) as usize;
        c.canopy.w(i, if p == 0 { 0.0 } else { let sp = c.sp(p); sp.g[HEIGHT] * cover_of(sp, c.bio.r(i)) });
        c.kind_seen.w(i, p as u16);
        c.mass_seen.w(i, c.bio.r(i));
        let mi = c.moist.r(i);
        let hi = c.hold(i);
        let mut depth = 0.0f32;
        let (x, y) = (i % c.w, i / c.w);
        for d in 0..4 {
            let j = match d {
                0 if x > 0 => i - 1,
                1 if x + 1 < c.w => i + 1,
                2 if y > 0 => i - c.w,
                3 if y + 1 < c.h => i + c.w,
                _ => continue,
            };
            let mj = c.moist.r(j);
            let f = (mj - mi) * k * hi.min(c.hold(j));
            depth += f;
            if f > 0.0 {
                c.cross(acc, F_SEEP, j, i, f);
            }
        }
        c.tmp.w(i, mi + depth / hi);
    }
}

/// Soil and plants on each cell: water soaks in, rock weathers, plants grow, die back, may catch
/// fire and may cast seed.
pub fn life(c: &Ctx, band: usize, y0: usize, y1: usize) {
    let s = c.s();
    let acc = c.acc(band);
    let out = c.out(band);
    let dt = c.dt_life;
    let fade = 1.0 - share(s.scorch_fade, dt);
    for i in y0 * c.w..y1 * c.w {
        let m = c.tmp.r(i);
        c.moist.w(i, m);
        let d = c.dry.r(i);
        c.dry.w(i, if m < d { m } else { d + (m - d) * share(s.dry_memory, dt) });
        let m = c.mat.r(i) as usize;
        // Rock slowly weathers into nutrients, more slowly as the soil fills with them.
        let wr = c.weather[m] * (s.weather_half / (s.weather_half + c.nutr.r(i).max(0.0))) * dt;
        c.mv(acc, F_WEATHER, i, wr);
        c.char.w(i, c.char.r(i) * fade);
        if c.plant.r(i) != 0 {
            plant(c, acc, out, i, dt);
        } else if c.heat.r(i) > s.scorch_heat {
            // Bare ground that has been heated hard still shows as scorched.
            c.char.w(i, 1.0);
        }
    }
}

/// Mean canopy (height times cover, m) of the four side neighbours, as the seep phase noted it.
#[inline]
fn neighbour_canopy(c: &Ctx, i: usize) -> f32 {
    let (x, y) = (i % c.w, i / c.w);
    let mut sum = 0.0f32;
    let mut n = 0.0f32;
    if x > 0 {
        sum += c.canopy.r(i - 1);
        n += 1.0;
    }
    if x + 1 < c.w {
        sum += c.canopy.r(i + 1);
        n += 1.0;
    }
    if y > 0 {
        sum += c.canopy.r(i - c.w);
        n += 1.0;
    }
    if y + 1 < c.h {
        sum += c.canopy.r(i + c.w);
        n += 1.0;
    }
    if n > 0.0 { sum / n } else { 0.0 }
}

/// How windy a place is: the wind against the reference wind, more on high ground.
#[inline]
pub fn windiness(s: &Settings, wind: (f32, f32), above_sea: f32) -> f32 {
    (wind.0.abs() + wind.1.abs()) / s.wind_ref * (1.0 + above_sea.max(0.0) / s.wind_rise)
}

/// What a place offers a plant: the numbers its growth and costs are worked out from.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub insol: f32,
    pub heat: f32,
    pub water: f32,
    pub moist: f32,
    pub nutr: f32,
    /// Mean canopy of the neighbours, m.
    pub shade: f32,
    pub windy: f32,
    /// How far down the water table stands, m.
    pub below: f32,
    /// Water in the soil and groundwater, m, and the length of the plant step, days.
    pub soil: f32,
    pub gw: f32,
    pub dt: f32,
}

/// Water a kind's roots reach here, m: its share of the soil's water (root / (root + `root_half`))
/// and, as far as its roots go below the water table, the groundwater (half of it at most).
#[inline]
pub fn reachable(s: &Settings, sp: &Species, pl: &Place) -> (f32, f32) {
    let r = sp.g[ROOT];
    let soil = pl.soil.max(0.0) * r / (r + s.root_half);
    let gw = pl.gw.max(0.0) * 0.5 * ramp(r - pl.below, 0.0, s.root_fade);
    (soil, gw)
}

/// A full stand's economy in a place: what it makes per day (kg/m2/day) and what it loses per day
/// as a share of its mass.
///
/// Making: sunlight, times how well temperature and wetness suit it, times the scarcer of water
/// and nutrients, times the water there is (saturating), times the light it wins (leaf area, and height against the neighbours' canopy:
/// 1 among equals, up to 2 with none, toward 0 under much taller ones), times what thick leaves,
/// wood and defence cost it, times vigour, times the warmth curve of the place; and no more than
/// the water its roots reach allows (see `reachable`, `Species::drink`). Losing: tissue upkeep, standing up and
/// drinking (see `stand_cost`), harsh heat or cold and drought (eased by thick leaves and store),
/// and drowning.
#[inline]
pub fn economy(s: &Settings, sp: &Species, pl: &Place) -> (f32, f32, f32) {
    let g = &sp.g;
    let moist = pl.moist;
    let (tf, mf) = fit(s, sp, pl.heat, pl.water, moist);
    let h = g[HEIGHT];
    let comp = (2.0 * h + s.shade_floor) / (h + pl.shade + s.shade_floor);
    let nf = saturating(pl.nutr, s.nutr_half);
    let wet = wetness(s, pl.water, moist);
    // Leaves take in air only as fast as they can afford to lose water, so dry ground makes less
    // whatever the plant prefers.
    // Thick leaves lose less water for what they take in, so they need less water to make as much.
    // Water over the top of a plant takes the light: half is gone under `water_light` metres.
    let sunk = (pl.water - h).max(0.0);
    // Cold slows every plant: the engine's warmth curve of the cell's temperature, on top of the
    // kind's own fit. Below `grow_cold` nothing takes up water or makes anything.
    let cold = warmth(pl.heat, s.grow_cold, s.grow_best);
    let make = s.grow * pl.insol * tf * cold * mf.min(nf) * saturating(wet, sp.thirsty) * sp.earn * comp * sp.vigour / (1.0 + sunk / s.water_light);
    // Making spends water: no more than the water the roots reach allows over the plant step.
    let (ws, wg) = reachable(s, sp, pl);
    let make = make.min((ws + wg) / (pl.dt.max(1e-6) * sp.drink));
    let mut lr = (sp.keep + stand_cost(s, sp, pl.water, wet, pl.windy)) / sp.cap;
    // Hard frost or heat far outside its range kills tissue, fading in over a width either side.
    // Thick leaves and a store carry a stand through.
    let z = (pl.heat - sp.topt).abs() / sp.twid;
    lr += s.harsh_loss * ramp(z, s.harsh_z - 0.5, s.harsh_z + 0.5) * (1.0 - sp.hardy);
    // Drowned or parched far beyond what it can stand; thick leaves and a store ease thirst only.
    let thirst = if wet < wants(s, sp) { 1.0 - sp.hardy } else { 1.0 };
    lr += s.drown_loss * (1.0 - ramp(mf, 0.0, s.drown_fit)) * thirst;
    (make, lr, 0.0)
}

/// What a full stand of this kind would have left over per day here, kg/m2/day.
#[inline]
pub fn surplus(s: &Settings, sp: &Species, pl: &Place) -> f32 {
    let (make, lr, _) = economy(s, sp, pl);
    make - lr * sp.cap
}

fn plant(c: &Ctx, acc: &mut Acc, out: &mut BandOut, i: usize, dt: f32) {
    let s = c.s();
    let p = c.plant.r(i) as usize;
    let sp = c.sp(p);
    let cap = sp.cap;
    let water = c.water.r(i);
    let moist = c.moist.r(i);
    let nc = s.nutr_content;
    let bio = c.bio.r(i);
    let pl = Place {
        insol: c.insolation(i),
        heat: c.heat.r(i),
        water,
        moist,
        nutr: c.nutr.r(i),
        shade: neighbour_canopy(c, i),
        windy: windiness(s, c.wind, c.height.r(i) - c.sea),
        below: c.height.r(i) - c.table(i),
        soil: moist.max(0.0) * c.hold(i),
        gw: c.gw.r(i),
        dt,
    };
    let (make, lr, _) = economy(s, sp, &pl);
    // What the stand makes grows with how full it is; it adds to the stand less as the stand
    // nears its full mass. A share of it goes to seed and does not add to the stand.
    let mut made = make * ((bio + s.sprout) / cap).min(1.0);
    // Making spends water, breathed out: from the soil the roots reach first, then from groundwater.
    let need = dt * made * sp.drink;
    if need > 0.0 {
        let (ws, wg) = reachable(s, sp, &pl);
        let from_soil = need.min(ws);
        let from_gw = (need - from_soil).min(wg);
        if from_soil + from_gw < need {
            made *= (from_soil + from_gw) / need;
        }
        if from_soil > 0.0 {
            c.mv(acc, F_BREATHE, i, from_soil);
        }
        if from_gw > 0.0 {
            c.mv(acc, F_BREATHE_GW, i, from_gw);
        }
    }
    let gain = dt * made * room(bio, cap) * (1.0 - s.seed_spend);
    let take = (gain * nc).min(c.nutr.r(i).max(0.0));
    if take > 0.0 {
        c.mv(acc, F_UPTAKE, i, take);
    }
    let bio = c.bio.r(i);
    let loss = (bio * share(lr.max(0.0), dt)).min(bio);
    if loss > 0.0 {
        c.mv(acc, F_DECAY, i, loss * nc);
    }
    let bio = c.bio.r(i);
    if bio < s.die_mass {
        if bio > 0.0 {
            c.mv(acc, F_DECAY, i, bio * nc);
        }
        c.bio.w(i, 0.0);
        c.plant.w(i, 0);
        return;
    }

    // Enough heat on dry fuel, with enough oxygen in the air, and it burns.
    if let Some(budget) = ignites(s, c.oxygen, sp, bio, c.burn.r(i), water, c.rain.r(i), moist, c.heat.r(i)) {
        out.lit.push((i as u32, budget));
    }

    // Seeding: a share of what the stand makes goes to seed; small seeds are many, large ones few.
    // The more seeds, the likelier some reach another place.
    let count = s.seed_spend * made / sp.g[SEED];
    if bio > s.seed_ripe * cap && randf(c.seed, Purpose::Seed, i as u64, c.tick, 0) < share(s.seed_chance * saturating(count, s.seed_half_n), dt) {
        let reach = (s.seed_reach + sp.small * s.seed_reach_small) / c.cell_m;
        let drift = sp.small * s.seed_drift / c.cell_m;
        // From the cell's centre, so seed lands as often on either side (truncating from the corner sent
        // near seed only up and to the left).
        // A crop has two parents: this stand and a pollen stand nearby. Too unlike, and it fails.
        let Some(crop) = make_crop(c, out, i, p) else { return };
        // Most of a crop falls at home. If it is unlike the stand, it outgrows it with chance
        // d / (1 + d), d = `select` x (a - b) / (|a| + |b|), a and b what full stands of each would
        // have left over there through the year.
        if crop.0 != p as u16 {
            let kid = crop_species(c, out, crop);
            let k = 1.0 - s.season_lat * c.lat.r(i);
            let (dry, swing, now) = (c.dry.r(i), s.season_amp * c.tilt * k, c.season * k);
            let a = year_surplus_at(s, kid, &pl, dry, swing, now);
            let b = year_surplus_at(s, sp, &pl, dry, swing, now);
            let d = s.select * ((a - b) / (a.abs() + b.abs()).max(1e-12)).max(0.0);
            if randf(c.seed, Purpose::SeedTake, i as u64, c.tick, u64::MAX) < d / (1.0 + d) {
                out.kinds.push((i as u32, crop.0, crop.1));
            }
        }
        let (x, y) = ((i % c.w) as f32 + 0.5, (i / c.w) as f32 + 0.5);
        let rx = randf(c.seed, Purpose::SeedWhere, i as u64, c.tick, 0);
        let ry = randf(c.seed, Purpose::SeedWhere, i as u64, c.tick, 1);
        let tx = x + (rx * 2.0 - 1.0) * reach + c.wind.0 * drift;
        let ty = y + (ry * 2.0 - 1.0) * reach + c.wind.1 * drift;
        if tx >= 1.0 && ty >= 1.0 && tx < (c.w - 1) as f32 && ty < (c.h - 1) as f32 {
            let j = ty as usize * c.w + tx as usize;
            if j != i {
                out.seeds.push(Cast { to: j as u32, from: i as u32, kind: p as u16, like: crop.0, new: crop.1 });
            }
        }
    }
}

/// Would plants of this kind and mass catch fire at this heat? If so, how much of them would burn.
///
/// Enough heat on dry fuel, with enough oxygen in the air, and it burns. Wet ground means wet fuel,
/// which takes far more heat to light. Thin growth has too little fuel to carry a fire, and nothing
/// lights in the rain. Wood resists: a grown woody stand has bark, and wood keeps its share on wet
/// ground. Tall stems with no wood carry the fire up into the crown.
#[inline]
pub fn ignites(s: &Settings, oxygen: f32, sp: &Species, bio: f32, burn: f32, water: f32, rain: f32, moist: f32, heat: f32) -> Option<f32> {
    if burn > 0.0 || bio <= s.fuel_min || water >= s.fire_wet || rain >= s.fire_rain || oxygen <= s.burn_line {
        return None;
    }
    let g = &sp.g;
    let bark = if bio > s.bark_grown * sp.cap { s.bark * g[WOOD] } else { 0.0 };
    let need = (s.light_heat + s.light_wet * moist + bark) * (s.oxygen_ref / oxygen).min(s.thin_air_max);
    if heat <= need {
        return None;
    }
    // A fire takes the dry part of what is there, not all of it.
    let crown = s.crown_fire * (1.0 - g[WOOD]) * g[HEIGHT] / (g[HEIGHT] + s.crown_h);
    let sh = (s.burn_least + s.burn_dry * (1.0 - moist) - s.wood_shelter * g[WOOD] * moist + crown).clamp(s.burn_share_min, s.burn_share_max);
    Some(bio * sh)
}

pub fn ignition(wd: &World, i: usize) -> Option<f32> {
    let p = wd.plant[i] as usize;
    if p == 0 {
        return None;
    }
    ignites(&wd.set, wd.dials.oxygen, &wd.species[p], wd.bio[i], wd.burn[i], wd.water[i], wd.rain[i], wd.moist[i], wd.heat[i])
}

pub fn light(wd: &mut World, i: usize, budget: f32) {
    if wd.burn[i] == 0.0 {
        wd.burn[i] = budget;
        if let Err(k) = wd.burning.binary_search(&(i as u32)) {
            wd.burning.insert(k, i as u32);
        }
        wd.ledger.burnt += 1;
        wd.fires[i] = wd.fires[i].saturating_add(1);
    }
}

/// After soil and plants: light what caught fire, then settle the seeds cast this step.
///
/// Every cast is judged against the ground as it stands after growth. Where several seeds reach
/// the same cell, the one from the lowest-numbered cell that succeeds wins; a cast from a cell
/// that is itself taken over this step is void. So the result does not depend on the order in
/// which bands ran.
pub fn after_life(wd: &mut World) {
    let mut lit = Vec::new();
    let mut casts: Vec<Cast> = Vec::new();
    let mut kinds: Vec<(u32, u16, u32)> = Vec::new();
    let mut crops: Vec<Option<Species>> = Vec::new();
    for o in wd.book.outs.iter_mut() {
        let base = crops.len() as u32;
        lit.append(&mut o.lit);
        for mut c in o.seeds.drain(..) {
            c.new += base;
            casts.push(c);
        }
        for (i, k, n) in o.kinds.drain(..) {
            kinds.push((i, k, n + base));
        }
        crops.extend(o.crops.drain(..).map(Some));
        wd.ledger.crop_fails += o.fails;
        o.fails = 0;
    }
    for (i, b) in lit {
        light(wd, i as usize, b);
    }
    // A crop's kind, put in the table the first time it takes ground.
    fn kind_of(wd: &mut World, crops: &mut [Option<Species>], like: u16, new: u32) -> Option<usize> {
        if like != NEW_KIND {
            return Some(like as usize);
        }
        if wd.species.len() >= 60000 && wd.free.is_empty() {
            return None;
        }
        let sp = crops[new as usize].take()?;
        Some(insert(wd, sp))
    }
    // Crops that outgrew their parents' stand at home, in cell order. A cell whose kind changed
    // this way sends no seed of the old kind this step.
    kinds.sort_by_key(|k| k.0);
    for (i, like, new) in kinds {
        if let Some(kind) = kind_of(wd, &mut crops, like, new) {
            wd.plant[i as usize] = kind as u16;
            wd.ledger.in_place += 1;
        }
    }
    if casts.is_empty() {
        return;
    }
    casts.sort_by_key(|c| (c.to, c.from));
    wd.ledger.casts += casts.len() as u64;
    let s = wd.set.clone();
    let mut won: Vec<Cast> = Vec::new();
    let mut k = 0;
    while k < casts.len() {
        let to = casts[k].to;
        let mut done = false;
        while k < casts.len() && casts[k].to == to {
            let cst = casts[k];
            k += 1;
            if done {
                continue;
            }
            let (j, i, p) = (cst.to as usize, cst.from as usize, cst.kind as usize);
            if wd.burn[j] > 0.0 || wd.plant[i] as usize != p {
                continue;
            }
            let q = wd.plant[j] as usize;
            if cst.like != NEW_KIND && q == cst.like as usize {
                continue;
            }
            let crop: Species = if cst.like == NEW_KIND {
                match &crops[cst.new as usize] {
                    Some(sp) => sp.clone(),
                    None => continue,
                }
            } else {
                wd.species[cst.like as usize].clone()
            };
            if q == p {
                // A crop falling on another stand of its home kind: as at home, it outgrows the stand
                // with chance d / (1 + d), d = `select` x (a - b) / (|a| + |b|) over the year.
                let (a, b) = (year_surplus(wd, &crop, j), year_surplus(wd, &wd.species[p], j));
                let d = s.select * ((a - b) / (a.abs() + b.abs()).max(1e-12)).max(0.0);
                if randf(wd.seed, Purpose::SeedTake, j as u64, wd.tick, u64::MAX) < d / (1.0 + d) {
                    if let Some(kind) = kind_of(wd, &mut crops, cst.like, cst.new) {
                        wd.plant[j] = kind as u16;
                        wd.ledger.in_place += 1;
                        done = true;
                    }
                }
                continue;
            }
            let (tf, mf) = suits(wd, &crop, j);
            // Large seeds carry their own food, so they can start on poorer ground.
            if tf * mf < s.take_fit * (1.0 - s.seed_poor * crop.reserve) {
                continue;
            }
            if q != 0 {
                let other = &wd.species[q];
                let weak = wd.bio[j] < s.weak_stand * other.cap;
                // A seedling takes ground from a weak stand, or by growing over a shorter one: the
                // more it outgrows it, the likelier. It starts in the stand's shade, which large
                // seeds carry it through better; the deeper the canopy, the larger the seed it takes.
                let (hp, hq) = (crop.g[HEIGHT], other.g[HEIGHT]);
                let est = crop.g[SEED] / (crop.g[SEED] + s.seed_shade * wd.canopy[j]);
                let over = s.overtop_chance * ((hp - hq) / (hp + hq)).max(0.0) * est;
                let chance = if weak { over.max(s.weak_chance) } else { over };
                if randf(wd.seed, Purpose::SeedTake, j as u64, wd.tick, i as u64) >= chance {
                    continue;
                }
            }
            won.push(cst);
            done = true;
        }
    }
    // A cell taken over cannot also send its seed.
    let taken: Vec<u32> = won.iter().map(|c| c.to).collect();
    let nc = s.nutr_content;
    for cst in won {
        if taken.binary_search(&cst.from).is_ok() {
            continue;
        }
        let (j, i) = (cst.to as usize, cst.from as usize);
        let Some(kind) = kind_of(wd, &mut crops, cst.like, cst.new) else { continue };
        if wd.plant[j] != 0 && wd.bio[j] > 0.0 {
            let b = wd.bio[j];
            wd.mv(F_DECAY, j, b * nc);
            wd.bio[j] = 0.0;
        }
        wd.ledger.takes += 1;
        // The seed's substance comes out of the parent.
        let start = wd.species[kind].start.min(wd.bio[i] * s.seed_from_parent);
        wd.bio[i] -= start;
        wd.bio[j] = start;
        let (a, b) = (wd.book.area_of[i] as usize, wd.book.area_of[j] as usize);
        if a != b {
            let acc = wd.book.serial();
            acc.rec(F_SEED, a, -start * nc);
            acc.rec(F_SEED, b, start * nc);
        }
        wd.plant[j] = kind as u16;
    }
}

/// What a place offers, read from the world between steps (the canopy as the last plant step saw it).
pub fn place_at(wd: &World, i: usize) -> Place {
    let (x, y) = (i % wd.w, i / wd.w);
    let mut sum = 0.0f32;
    let mut n = 0.0f32;
    for (ok, j) in [(x > 0, i.wrapping_sub(1)), (x + 1 < wd.w, i + 1), (y > 0, i.wrapping_sub(wd.w)), (y + 1 < wd.h, i + wd.w)] {
        if ok {
            sum += wd.canopy[j];
            n += 1.0;
        }
    }
    Place {
        insol: wd.insolation(i),
        heat: wd.heat[i],
        water: wd.water[i],
        moist: wd.moist[i],
        nutr: wd.nutr[i],
        shade: if n > 0.0 { sum / n } else { 0.0 },
        windy: windiness(&wd.set, wd.wind, wd.height[i] - wd.dials.sea),
        below: wd.height[i] - wd.table(i),
        soil: wd.moist[i].max(0.0) * wd.hold(i),
        gw: wd.gw[i],
        dt: wd.dt_days * wd.set.period_life,
    }
}

/// What a full stand of this kind would have left over per day at cell `i` through its year, kg/m2/day:
/// the mean of four readings, as the place is now, at the coldest and at the warmest time of the
/// year (the season's swing applied to the temperature now), and with the soil as dry as it has
/// lately been. So thick leaves, stores and deep roots are judged on the hard times they are for.
pub fn year_surplus(wd: &World, sp: &Species, i: usize) -> f32 {
    let s = &wd.set;
    let k = 1.0 - s.season_lat * wd.lat[i];
    year_surplus_at(s, sp, &place_at(wd, i), wd.dry[i], s.season_amp * wd.dials.tilt * k, wd.season() * k)
}

/// The same from a place: `dry` the driest soil lately, `swing` the season's swing in temperature
/// there, `now` how far the season has moved the temperature now.
pub fn year_surplus_at(s: &Settings, sp: &Species, pl: &Place, dry: f32, swing: f32, now: f32) -> f32 {
    let cold = Place { heat: pl.heat - swing - now, ..*pl };
    let warm = Place { heat: pl.heat + swing - now, ..*pl };
    let dry = Place { moist: dry.min(pl.moist), ..*pl };
    (surplus(s, sp, pl) + surplus(s, sp, &cold) + surplus(s, sp, &warm) + surplus(s, sp, &dry)) * 0.25
}

/// Add a new kind to the table, reusing a free slot if there is one. Returns its number.
fn insert(wd: &mut World, kind: Species) -> usize {
    wd.ledger.mutations += 1;
    if let Some(slot) = wd.free.pop() {
        wd.species[slot as usize] = kind;
        return slot as usize;
    }
    wd.species.push(kind);
    wd.species.len() - 1
}

/// A copy of `parent` (number `p`) with a copying error, made at cell `j` at step `tick`.
fn variant_of(s: &Settings, parent: &Species, p: usize, j: usize, seed: u64, tick: u64) -> Species {
    let r = |d: u64| randf(seed, Purpose::Genes, j as u64, tick, d);
    let mut g = parent.g;
    let changes = 1 + (rand(seed, Purpose::Genes, j as u64, tick, 100) % 2) as u64;
    for c in 0..changes {
        let k = (rand(seed, Purpose::Genes, j as u64, tick, 200 + c) % GENES as u64) as usize;
        let normal = (r(10 * c) + r(10 * c + 1) + r(10 * c + 2) + r(10 * c + 3) - 2.0) * 1.732;
        if SIZES.contains(&k) {
            // Grow by 1 + x or shrink by 1 / (1 + x): even steps up and down on a ratio scale.
            let x = normal.abs() * s.size_step;
            g[k] = if normal >= 0.0 { g[k] * (1.0 + x) } else { g[k] / (1.0 + x) };
        } else {
            g[k] = (g[k] + normal * s.gene_step).clamp(0.0, 1.0);
        }
    }
    let mut vigour = parent.vigour;
    let v = randf(seed, Purpose::Vigour, j as u64, tick, 0);
    let size = randf(seed, Purpose::Vigour, j as u64, tick, 1);
    if v < s.harm_chance {
        vigour *= 1.0 - size * s.harm_max;
    } else if v < s.harm_chance + s.help_chance {
        // A helpful error mends damage done before; an undamaged kind has vigour 1 and stays there.
        vigour = (vigour * (1.0 + size * s.help_max)).min(1.0);
    }
    Species::new(g, s, p as u16, tick, false, vigour)
}

/// Burning cells eat their fuel, return part of it to the soil as ash, and heat their neighbours.
/// Fire spreads only because that heat pushes the next cell over its own ignition point.
///
/// Everything is worked out from the heat at the start of the step and combined by taking the
/// hottest, so the order of the burning cells cannot change the result.
pub fn fire(wd: &mut World) {
    if wd.burning.is_empty() {
        return;
    }
    let s = wd.set.clone();
    let dt = wd.dt_days;
    let (w, h) = (wd.w as isize, wd.h as isize);
    let (wx, wy) = (wd.wind.0 / s.wind_ref, wd.wind.1 / s.wind_ref);
    let o2 = (wd.dials.oxygen / s.oxygen_ref).min(s.rich_air_max);
    let nc = s.nutr_content;
    let mut hot: Vec<(u32, f32, u32)> = Vec::new();
    let mut keep = Vec::with_capacity(wd.burning.len());
    let list = std::mem::take(&mut wd.burning);
    for &iu in &list {
        let i = iu as usize;
        let p = wd.plant[i] as usize;
        let fuel = wd.bio[i];
        let left = wd.burn[i];
        // Standing water or heavy rain puts it out.
        let mut out = left <= 0.0 || p == 0 || wd.water[i] > s.fire_wet || wd.rain[i] > s.fire_rain_out;
        if !out {
            // Burnt area still depends on cell size (6 seeds, 40 years: +92% at 512 by 320, +13% at
            // 128 by 80). Burning for as long as the front takes to cross the cell (rates times
            // 4000 m / cell width) overcorrected it (-59% and +91%) and was taken out again.
            let rate = (s.burn_base + s.burn_rate * left) * dt;
            let c = rate.min(left).min(fuel);
            wd.mv(F_ASH, i, c * nc * s.ash_keep);
            wd.mv(F_SMOKE, i, c * nc * (1.0 - s.ash_keep));
            wd.burn[i] = left - c;
            hot.push((iu, s.fire_heat, u32::MAX));
            wd.char[i] = 1.0;
            // A fire can only heat its neighbours as hot as it burns itself.
            let intensity = (rate.min(left).min(fuel) / dt / s.fire_full).min(2.0) * 0.5;
            let push = s.fire_push * dt * (s.fire_floor_push + intensity) * o2;
            let cap = (s.fire_reach + s.fire_reach_hot * intensity) * o2.min(s.rich_air_reach);
            let x = (i % wd.w) as isize;
            let y = (i / wd.w) as isize;
            for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (1, -1), (-1, 1), (1, 1)] {
                let (nx, ny) = (x + dx, y + dy);
                if nx < 0 || ny < 0 || nx >= w || ny >= h {
                    continue;
                }
                let along = dx as f32 * wx + dy as f32 * wy;
                let diag = if dx != 0 && dy != 0 { s.fire_diag } else { 1.0 };
                let n = ny as usize * wd.w + nx as usize;
                let reach = cap * (1.0 + s.fire_wind * along).clamp(0.6, 1.4);
                let prev = wd.heat[n];
                let cand = if prev < reach { (prev + push * diag * (1.0 + s.fire_wind_push * along).max(0.2)).min(reach) } else { prev };
                hot.push((n as u32, cand, iu));
            }
            if wd.burn[i] < s.fire_done || wd.bio[i] < s.fire_dies {
                out = true;
                if wd.bio[i] < s.fire_dies {
                    let b = wd.bio[i];
                    if b > 0.0 {
                        wd.mv(F_DECAY, i, b * nc);
                    }
                    wd.bio[i] = 0.0;
                    wd.plant[i] = 0;
                }
            }
        }
        if out {
            wd.burn[i] = 0.0;
        } else {
            keep.push(iu);
        }
    }
    wd.burning = keep;
    for &(n, cand, _) in &hot {
        let n = n as usize;
        if cand > wd.heat[n] {
            wd.heat[n] = cand;
        }
    }
    // The neighbour is tested while it is hot. A fire front moves at `fire_speed` metres a day:
    // a cell lit this step burns from the next, so with a chance v * dt / distance per step of
    // catching, the expected time to cross to a neighbour is distance / v at any cell size (as
    // long as v * dt is less than a cell).
    let mut fresh: Vec<(usize, f32)> = Vec::new();
    for &(n, _, src) in &hot {
        let n = n as usize;
        if src == u32::MAX {
            continue;
        }
        let diag = (n % wd.w != src as usize % wd.w) && (n / wd.w != src as usize / wd.w);
        let dist = if diag { wd.cell_m * 1.4142135 } else { wd.cell_m };
        let catch = (s.fire_speed * dt / dist).min(1.0);
        if wd.burn[n] == 0.0 && randf(wd.seed, Purpose::FireCatch, n as u64, wd.tick, src as u64) < catch {
            if let Some(budget) = ignition(wd, n) {
                fresh.push((n, budget));
            }
        }
    }
    fresh.sort_by_key(|f| f.0);
    for (n, budget) in fresh {
        light(wd, n, budget);
    }
}
