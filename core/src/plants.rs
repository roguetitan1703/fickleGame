//! Plants, soil and fire.
//!
//! A plant kind is eight numbers and a vigour. Nothing here knows what a "tree" or "grass" is.
//! Height, wood and the rest each help in one way and cost in another, and the sun, water and
//! nutrients decide who wins. Plant mass is kg/m2 and moves only with its nutrients, through the
//! books: a kilogram of plant holds `nutr_content` kilograms of nutrients.

use crate::engine::*;
use crate::rng::{rand, randf, Purpose};
use crate::settings::Settings;
use crate::shapes::{bell, ramp, room, saturating, share};
use crate::world::World;

pub const T_OPT: usize = 0; // temperature it grows best at
pub const T_WID: usize = 1; // how wide a range it tolerates (wide costs peak growth)
pub const M_OPT: usize = 2; // how wet it wants the soil
pub const HEIGHT: usize = 3; // tall plants take the light and displace short ones, but cost upkeep
pub const WOOD: usize = 4; // makes height cheap to hold up and survives fire, but grows slowly
pub const SEED: usize = 5; // 0: many small seeds that travel; 1: few large seeds that establish well
pub const DEFENCE: usize = 6; // costs growth; will matter once something eats plants
pub const WATER: usize = 7; // 0: land plant; 1: lives under water
pub const GENES: usize = 8;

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
    /// Largest mass, kg/m2, best temperature and tolerance width, C. Worked out from the genes
    /// and the settings when the kind arises.
    pub cap: f32,
    pub topt: f32,
    pub twid: f32,
}

impl Species {
    pub fn none() -> Self {
        Species { g: [0.0; GENES], parent: 0, born: 0, founder: true, cells: 0, vigour: 1.0, cap: 1.0, topt: 0.0, twid: 1.0 }
    }
    pub fn new(g: [f32; GENES], s: &Settings, parent: u16, born: u64, founder: bool, vigour: f32) -> Self {
        Species {
            g,
            parent,
            born,
            founder,
            cells: 0,
            vigour,
            cap: s.mass_min + s.mass_tall * g[HEIGHT],
            topt: s.t_opt_low + s.t_opt_span * g[T_OPT],
            twid: s.t_wid_low + s.t_wid_span * g[T_WID],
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
    /// Largest mass, kg/m2.
    #[inline]
    pub fn max_bio(&self) -> f32 {
        self.cap
    }
}

/// How well temperature and wetness suit a kind, 0..1 each.
#[inline]
pub fn fit(s: &Settings, sp: &Species, heat: f32, water: f32, moist: f32) -> (f32, f32) {
    let tf = bell((heat - sp.topt) / sp.twid) * (1.0 - s.width_cost * sp.g[T_WID]);
    let wet = if water > s.wet_line { 1.0 + (water / s.wet_full).min(1.0) } else { moist };
    let a = sp.g[WATER];
    let want = sp.g[M_OPT] * (1.0 - a) + s.water_wants * a;
    let mf = bell((wet - want) / s.wet_width);
    (tf, mf)
}

/// How well the temperature and wetness of a cell suit a kind, 0..1. Nutrients are handled separately.
#[inline]
pub fn suits(wd: &World, sp: &Species, i: usize) -> (f32, f32) {
    fit(&wd.set, sp, wd.heat[i], wd.water[i], wd.moist[i])
}

/// The starting kinds. They are only starting points: every one of them can drift.
pub fn founders() -> Vec<[f32; GENES]> {
    vec![
        //  t_opt t_wid m_opt height wood seed  def  water
        [0.55, 0.60, 0.40, 0.10, 0.00, 0.10, 0.10, 0.00], // short, fast, tolerant
        [0.10, 0.45, 0.45, 0.04, 0.00, 0.15, 0.20, 0.00], // cold ground cover
        [0.75, 0.50, 0.14, 0.14, 0.25, 0.40, 0.60, 0.00], // hot and dry
        [0.60, 0.50, 0.90, 0.30, 0.05, 0.20, 0.10, 0.45], // wet margins
        [0.60, 0.40, 0.62, 0.90, 0.90, 0.70, 0.20, 0.00], // tall, warm, wet
        [0.28, 0.45, 0.50, 0.85, 0.90, 0.55, 0.40, 0.00], // tall, cold
        [0.55, 0.60, 0.50, 0.08, 0.00, 0.10, 0.00, 1.00], // under water
        [0.55, 0.45, 0.50, 0.42, 0.55, 0.60, 0.35, 0.00], // mid height
        [0.85, 0.40, 0.05, 0.10, 0.10, 0.50, 0.90, 0.00], // very hot, very dry
    ]
}

pub fn add_founders(wd: &mut World) {
    for g in founders() {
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
}

/// Soil water spreads from wet soil to drier soil beside it, which is what greens a river bank.
/// New values go to a spare buffer.
pub fn seep(c: &Ctx, band: usize, y0: usize, y1: usize) {
    let s = c.s();
    let acc = c.acc(band);
    let k = (s.seep_spread * c.dt_life / (c.cell_m * c.cell_m)).min(0.24);
    for i in y0 * c.w..y1 * c.w {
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
        c.moist.w(i, c.tmp.r(i));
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

fn plant(c: &Ctx, acc: &mut Acc, out: &mut BandOut, i: usize, dt: f32) {
    let s = c.s();
    let p = c.plant.r(i) as usize;
    let sp = c.sp(p);
    let g = sp.g;
    let cap = sp.cap;
    let (tf, mf) = fit(s, sp, c.heat.r(i), c.water.r(i), c.moist.r(i));
    let nc = s.nutr_content;
    let bio = c.bio.r(i);

    // Growth is set by whichever of water and nutrients is scarcer. Vigour carries the damage
    // that copying errors have done to the kind.
    let nf = saturating(c.nutr.r(i), s.nutr_half);
    let rate = s.grow * c.insolation(i) * tf * mf.min(nf) * (1.0 - s.wood_cost * g[WOOD]) * (1.0 - s.defence_cost * g[DEFENCE]) * sp.vigour;
    let gain = dt * rate * (bio * room(bio, cap) + s.sprout);
    let take = (gain * nc).min(c.nutr.r(i).max(0.0));
    if take > 0.0 {
        c.mv(acc, F_UPTAKE, i, take);
    }

    // Upkeep. Height is expensive to hold up unless it is wood.
    // Deep roots (the water gene stands in for them) cost upkeep.
    let mut lr = s.upkeep + s.height_upkeep * g[HEIGHT] * (1.0 - s.wood_props * g[WOOD]) - s.wood_keeps * g[WOOD] + s.root_cost * g[WATER];
    // Hard frost or heat far outside its range kills tissue, fading in over a width either side.
    let z = (c.heat.r(i) - sp.topt).abs() / sp.twid;
    lr += s.harsh_loss * ramp(z, s.harsh_z - 0.5, s.harsh_z + 0.5);
    // Drowned or parched far beyond what it can stand.
    lr += s.drown_loss * (1.0 - ramp(mf, 0.0, s.drown_fit));
    // Deep roots lift groundwater into the soil when the table is near enough the surface.
    if g[WATER] > 0.0 {
        let gwv = c.gw.r(i);
        let below = c.height.r(i) - c.table(i);
        let reach = ramp(s.root_depth - below, 0.0, s.root_depth);
        if gwv > 0.0 && reach > 0.0 {
            let space = (1.0 - c.moist.r(i)).max(0.0) * c.hold(i);
            let lift = (s.root_draw * g[WATER] * (bio / cap).min(1.0) * reach * dt).min(space).min(gwv * 0.5);
            if lift > 0.0 {
                c.mv(acc, F_ROOTS, i, lift);
            }
        }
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
    if let Some(budget) = ignites(s, c.oxygen, sp, bio, c.burn.r(i), c.water.r(i), c.rain.r(i), c.moist.r(i), c.heat.r(i)) {
        out.lit.push((i as u32, budget));
    }

    // Seeding.
    if bio > s.seed_ripe * cap && randf(c.seed, Purpose::Seed, i as u64, c.tick, 0) < share(s.seed_chance * (1.0 - s.big_seed_fewer * g[SEED]), dt) {
        let reach = (s.seed_reach + (1.0 - g[SEED]) * s.seed_reach_small) / c.cell_m;
        let drift = (1.0 - g[SEED]) * s.seed_drift / c.cell_m;
        // From the cell's centre, so seed lands as often on either side (truncating from the corner sent
        // near seed only up and to the left).
        let (x, y) = ((i % c.w) as f32 + 0.5, (i / c.w) as f32 + 0.5);
        let rx = randf(c.seed, Purpose::SeedWhere, i as u64, c.tick, 0);
        let ry = randf(c.seed, Purpose::SeedWhere, i as u64, c.tick, 1);
        let tx = x + (rx * 2.0 - 1.0) * reach + c.wind.0 * drift;
        let ty = y + (ry * 2.0 - 1.0) * reach + c.wind.1 * drift;
        if tx >= 1.0 && ty >= 1.0 && tx < (c.w - 1) as f32 && ty < (c.h - 1) as f32 {
            let j = ty as usize * c.w + tx as usize;
            if j != i {
                out.seeds.push(Cast { to: j as u32, from: i as u32, kind: p as u16 });
            }
        }
    }
}

/// Would plants of this kind and mass catch fire at this heat? If so, how much of them would burn.
///
/// Enough heat on dry fuel, with enough oxygen in the air, and it burns. Wet ground means wet fuel,
/// which takes far more heat to light. Thin growth has too little fuel to carry a fire, and nothing
/// lights in the rain.
#[inline]
pub fn ignites(s: &Settings, oxygen: f32, sp: &Species, bio: f32, burn: f32, water: f32, rain: f32, moist: f32, heat: f32) -> Option<f32> {
    if burn > 0.0 || bio <= s.fuel_min || water >= s.fire_wet || rain >= s.fire_rain || oxygen <= s.burn_line {
        return None;
    }
    let g = &sp.g;
    // Tall wood holds its crown above a ground fire and has thick bark.
    let bark = if bio > s.bark_grown * sp.cap { s.bark * g[WOOD] * g[HEIGHT] } else { 0.0 };
    let need = (s.light_heat + s.light_wet * moist + bark) * (s.oxygen_ref / oxygen).min(s.thin_air_max);
    if heat <= need {
        return None;
    }
    // A fire takes the dry part of what is there, not all of it.
    let sh = (s.burn_least + s.burn_dry * (1.0 - moist) - s.wood_shelter * g[WOOD] * moist).clamp(s.burn_share_min, s.burn_share_max);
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
    let mut casts = Vec::new();
    for o in wd.book.outs.iter_mut() {
        lit.append(&mut o.lit);
        casts.append(&mut o.seeds);
    }
    for (i, b) in lit {
        light(wd, i as usize, b);
    }
    if casts.is_empty() {
        return;
    }
    casts.sort_by_key(|c| (c.to, c.from));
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
            let (tf, mf) = suits(wd, &wd.species[p], j);
            if tf * mf < s.take_fit {
                continue;
            }
            let q = wd.plant[j] as usize;
            if q == p {
                continue;
            }
            if q != 0 {
                let other = &wd.species[q];
                let weak = wd.bio[j] < s.weak_stand * other.cap;
                let g = wd.species[p].g;
                let overtop = g[HEIGHT] > other.g[HEIGHT] + s.overtop;
                // A seedling takes ground only from a weak stand, or by growing over a shorter one.
                // Large seeds are better at establishing in shade.
                let chance = if overtop { s.overtop_chance * (0.3 + g[SEED]) } else if weak { s.weak_chance } else { 0.0 };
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
        let (j, i, p) = (cst.to as usize, cst.from as usize, cst.kind as usize);
        if wd.plant[j] != 0 && wd.bio[j] > 0.0 {
            let b = wd.bio[j];
            wd.mv(F_DECAY, j, b * nc);
            wd.bio[j] = 0.0;
        }
        // The seed's substance comes out of the parent.
        let g = wd.species[p].g;
        let start = (s.seed_mass + s.seed_mass_big * g[SEED]).min(wd.bio[i] * s.seed_from_parent);
        wd.bio[i] -= start;
        wd.bio[j] = start;
        let (a, b) = (wd.book.area_of[i] as usize, wd.book.area_of[j] as usize);
        if a != b {
            let acc = wd.book.serial();
            acc.rec(F_SEED, a, -start * nc);
            acc.rec(F_SEED, b, start * nc);
        }
        // Copying is imperfect. Hard radiation makes it more so.
        let mu = s.copy_error * (1.0 + s.copy_error_rad * wd.dials.radiation);
        let kind = if randf(wd.seed, Purpose::CopyError, j as u64, wd.tick, 0) < mu { mutate(wd, p, j) } else { p };
        wd.plant[j] = kind as u16;
    }
}

/// A copying error: a new kind with one or two genes changed. Most errors also do harm: they lower
/// the kind's vigour, which every descendant inherits.
fn mutate(wd: &mut World, p: usize, j: usize) -> usize {
    if wd.species.len() >= 60000 && wd.free.is_empty() {
        return p;
    }
    let (seed, tick) = (wd.seed, wd.tick);
    let r = |d: u64| randf(seed, Purpose::Genes, j as u64, tick, d);
    let mut g = wd.species[p].g;
    let changes = 1 + (rand(seed, Purpose::Genes, j as u64, tick, 100) % 2) as u64;
    for c in 0..changes {
        let k = (rand(seed, Purpose::Genes, j as u64, tick, 200 + c) % GENES as u64) as usize;
        let normal = (r(10 * c) + r(10 * c + 1) + r(10 * c + 2) + r(10 * c + 3) - 2.0) * 1.732;
        g[k] = (g[k] + normal * wd.set.gene_step).clamp(0.0, 1.0);
    }
    let s = &wd.set;
    let mut vigour = wd.species[p].vigour;
    let v = randf(seed, Purpose::Vigour, j as u64, tick, 0);
    let size = randf(seed, Purpose::Vigour, j as u64, tick, 1);
    if v < s.harm_chance {
        vigour *= 1.0 - size * s.harm_max;
    } else if v < s.harm_chance + s.help_chance {
        vigour *= 1.0 + size * s.help_max;
    }
    wd.ledger.mutations += 1;
    let kind = Species::new(g, s, p as u16, tick, false, vigour);
    if let Some(slot) = wd.free.pop() {
        wd.species[slot as usize] = kind;
        return slot as usize;
    }
    wd.species.push(kind);
    wd.species.len() - 1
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

// ---- The animals' interface to plants. Animals touch plants only through these two. ----

/// Plant mass in cell `i` that a ground animal can reach and eat, kg for the whole cell, and how
/// well the stand is defended (the kind's defence gene, 0..1). Wood is not food; roots are out of reach.
pub fn edible(wd: &World, i: usize) -> (f64, f32) {
    let p = wd.plant[i] as usize;
    if p == 0 || wd.bio[i] <= 0.0 {
        return (0.0, 0.0);
    }
    let g = &wd.species[p].g;
    let s = &wd.set;
    let share = s.edible_share * (1.0 - s.edible_wood * g[WOOD]);
    ((wd.bio[i] * share) as f64 * wd.book.cell_area, g[DEFENCE])
}

/// Remove up to `kg` of plant mass from cell `i` (never more than `edible` gives), with its
/// nutrients, through the books (nutrients in plants to nutrients in animals). Returns the plant
/// mass and the nutrients actually taken, kg.
pub fn graze(wd: &mut World, i: usize, kg: f64) -> (f64, f64) {
    let (can, _) = edible(wd, i);
    let want = kg.min(can).max(0.0);
    if want <= 0.0 {
        return (0.0, 0.0);
    }
    let ca = wd.book.cell_area;
    let before = wd.bio[i];
    wd.bio[i] = (before as f64 - want / ca).max(0.0) as f32;
    let took = (before - wd.bio[i]) as f64 * ca;
    let nut = took * wd.set.nutr_content as f64;
    let a = wd.book.area_of[i] as usize;
    wd.book.serial().tab[F_GRAZE * NA + a] += nut / ca;
    (took, nut)
}
