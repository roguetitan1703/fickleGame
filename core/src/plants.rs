//! Plants, soil and fire.
//!
//! A plant kind is eight numbers. Nothing here knows what a "tree" or "grass" is. Height, wood and
//! the rest each help in one way and cost in another, and the sun, water and nutrients decide who wins.

use crate::flows::FREEZE;
use crate::world::{World, MATERIALS};

pub const T_OPT: usize = 0; // temperature it grows best at
pub const T_WID: usize = 1; // how wide a range it tolerates (wide costs peak growth)
pub const M_OPT: usize = 2; // how wet it wants the soil
pub const HEIGHT: usize = 3; // tall plants take the light and displace short ones, but cost upkeep
pub const WOOD: usize = 4; // makes height cheap to hold up and survives fire, but grows slowly
pub const SEED: usize = 5; // 0: many small seeds that travel; 1: few large seeds that establish well
pub const DEFENCE: usize = 6; // costs growth; will matter once something eats plants
pub const WATER: usize = 7; // 0: land plant; 1: lives under water
pub const GENES: usize = 8;

/// Nutrients locked up in one unit of plant mass.
pub const NC: f32 = 0.12;

#[derive(Clone, Debug)]
pub struct Species {
    pub g: [f32; GENES],
    pub parent: u16,
    pub born: u64,
    pub founder: bool,
    /// Cells it holds, refreshed by `observe::census`.
    pub cells: u32,
}

impl Species {
    pub fn none() -> Self {
        Species { g: [0.0; GENES], parent: 0, born: 0, founder: true, cells: 0 }
    }
    #[inline]
    pub fn t_opt(&self) -> f32 {
        -10.0 + 50.0 * self.g[T_OPT]
    }
    #[inline]
    pub fn t_wid(&self) -> f32 {
        4.0 + 18.0 * self.g[T_WID]
    }
    #[inline]
    pub fn max_bio(&self) -> f32 {
        0.3 + 1.7 * self.g[HEIGHT]
    }
}

/// A bell shape without `exp`, so results are identical on every platform.
#[inline]
fn bell(z: f32) -> f32 {
    let z2 = z * z;
    1.0 / (1.0 + z2 * z2)
}

/// How well the temperature and wetness of a cell suit a kind, 0..1. Nutrients are handled separately.
#[inline]
pub fn suits(wd: &World, sp: &Species, i: usize) -> (f32, f32) {
    let tf = bell((wd.heat[i] - sp.t_opt()) / sp.t_wid()) * (1.0 - 0.35 * sp.g[T_WID]);
    let wet = if wd.water[i] > 0.006 { 1.0 + (wd.water[i] / 0.05).min(1.0) } else { wd.moist[i] };
    let a = sp.g[WATER];
    let want = sp.g[M_OPT] * (1.0 - a) + 1.6 * a;
    let mf = bell((wet - want) / 0.32);
    (tf, mf)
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

/// Put each founder where it suits best, so a new world does not start empty.
pub fn add_founders(wd: &mut World) {
    for g in founders() {
        wd.species.push(Species { g, parent: 0, born: 0, founder: true, cells: 0 });
    }
}

pub fn place_founders(wd: &mut World) {
    add_founders(wd);
    let n = wd.w * wd.h;
    for i in 0..n {
        if wd.is_edge(i) || wd.water[i] > 0.12 {
            continue;
        }
        let mut best = 0usize;
        let mut best_fit = 0.22;
        for s in 1..wd.species.len() {
            let (tf, mf) = suits(wd, &wd.species[s], i);
            let fit = tf * mf * (0.75 + 0.5 * wd.rng.f());
            if fit > best_fit {
                best_fit = fit;
                best = s;
            }
        }
        if best > 0 {
            let mb = wd.species[best].max_bio();
            let b = mb * 0.45 * best_fit.min(1.0);
            // The plant's nutrients come out of the soil it stands on.
            let take = (b * NC).min(wd.nutr[i]);
            wd.nutr[i] -= take;
            wd.plant[i] = best as u16;
            wd.bio[i] = take / NC;
        }
    }
}

/// Soil and plants are updated a quarter of the rows at a time, so each cell is visited every 4 days.
pub fn grow(wd: &mut World) {
    let stripe = (wd.tick % 4) as usize;
    let (w, h) = (wd.w, wd.h);
    for y in (stripe..h).step_by(4) {
        for x in 0..w {
            let i = y * w + x;
            soil(wd, i, x, y);
            if wd.plant[i] != 0 {
                plant(wd, i, x, y);
            } else if wd.heat[i] > 400.0 {
                // Bare ground that has been heated hard still shows as scorched.
                wd.char[i] = 1.0;
            }
        }
    }
    if wd.tick % 360 == 359 {
        crate::observe::census(wd);
    }
}

/// Soil alone, used while a new world's weather settles.
pub fn soil_only(wd: &mut World) {
    let stripe = (wd.tick % 4) as usize;
    let (w, h) = (wd.w, wd.h);
    for y in (stripe..h).step_by(4) {
        for x in 0..w {
            soil(wd, y * w + x, x, y);
        }
    }
}

#[inline]
fn soil(wd: &mut World, i: usize, x: usize, y: usize) {
    let m = MATERIALS[wd.mat[i] as usize];
    // Standing water soaks in.
    if wd.water[i] > 0.0 && wd.heat[i] > FREEZE {
        let room = (1.0 - wd.moist[i]).max(0.0) * m.hold;
        let s = wd.water[i].min(m.porosity * 4.0).min(room);
        wd.water[i] -= s;
        wd.moist[i] += s / m.hold;
    }
    // Wet soil shares with drier soil beside it, which is what greens a river bank.
    if x + 1 < wd.w {
        seep(wd, i, i + 1);
    }
    if y + 1 < wd.h {
        seep(wd, i, i + wd.w);
    }
    // Rock slowly weathers into nutrients; running water slowly carries them away.
    wd.nutr[i] += m.weather * 4.0;
    wd.ledger.nutr_flux += (m.weather * 4.0) as f64;
    if wd.water[i] > 0.004 {
        let lost = wd.nutr[i] * 0.0008;
        wd.nutr[i] -= lost;
        wd.ledger.nutr_flux -= lost as f64;
    }
    wd.char[i] *= 0.985;
}

#[inline]
fn seep(wd: &mut World, a: usize, b: usize) {
    let ha = MATERIALS[wd.mat[a] as usize].hold;
    let hb = MATERIALS[wd.mat[b] as usize].hold;
    let depth = (wd.moist[a] - wd.moist[b]) * 0.06 * ha.min(hb);
    wd.moist[a] -= depth / ha;
    wd.moist[b] += depth / hb;
}

fn plant(wd: &mut World, i: usize, x: usize, y: usize) {
    let p = wd.plant[i] as usize;
    let g = wd.species[p].g;
    let max_bio = wd.species[p].max_bio();
    let (tf, mf) = suits(wd, &wd.species[p], i);
    let mut bio = wd.bio[i];

    // Growth is set by whichever of water and nutrients is scarcer.
    let nf = wd.nutr[i] / (wd.nutr[i] + 0.15);
    let rad = wd.dials.radiation.min(2.0);
    let rate = 0.09 * wd.insolation(i) * tf * mf.min(nf) * (1.0 - 0.30 * g[WOOD]) * (1.0 - 0.35 * g[DEFENCE]) * (1.0 - 0.3 * rad);
    let mut gain = rate * bio * (1.0 - bio / max_bio).max(0.0) + 0.002 * rate;
    let take = gain * NC;
    if take > wd.nutr[i] {
        gain = wd.nutr[i].max(0.0) / NC;
    }
    wd.nutr[i] -= gain * NC;

    // Upkeep. Height is expensive to hold up unless it is wood.
    let mut loss = bio * (0.010 + 0.030 * g[HEIGHT] * (1.0 - 0.8 * g[WOOD]) - 0.008 * g[WOOD]);
    // Hard frost or heat far outside its range kills tissue.
    let off = (wd.heat[i] - wd.species[p].t_opt()).abs() / wd.species[p].t_wid();
    if off > 2.2 {
        loss += bio * 0.06;
    }
    // Drowned or parched far beyond what it can stand.
    if mf < 0.02 {
        loss += bio * 0.04;
    }
    bio += gain - loss;
    wd.nutr[i] += loss.min(bio + loss).max(0.0) * NC;

    if bio < 0.01 {
        wd.nutr[i] += bio.max(0.0) * NC;
        wd.bio[i] = 0.0;
        wd.plant[i] = 0;
        return;
    }
    wd.bio[i] = bio;

    // Enough heat on dry fuel, with enough oxygen in the air, and it burns. That is the whole rule.
    // Heat from anywhere (a brush, a strike) can light it.
    if let Some(budget) = ignition(wd, i) {
        light(wd, i, budget);
    }

    // Seeding.
    if bio > 0.35 * max_bio && wd.rng.f() < 0.12 * (1.0 - 0.7 * g[SEED]) {
        seed(wd, i, x, y, p, &g);
    }
}

fn seed(wd: &mut World, i: usize, x: usize, y: usize, p: usize, g: &[f32; GENES]) {
    let reach = 1.0 + (1.0 - g[SEED]) * 7.0;
    let drift = (1.0 - g[SEED]) * 3.0;
    let tx = x as f32 + (wd.rng.f() * 2.0 - 1.0) * reach + wd.wind.0 * drift;
    let ty = y as f32 + (wd.rng.f() * 2.0 - 1.0) * reach + wd.wind.1 * drift;
    if tx < 1.0 || ty < 1.0 || tx >= (wd.w - 1) as f32 || ty >= (wd.h - 1) as f32 {
        return;
    }
    let j = ty as usize * wd.w + tx as usize;
    if j == i || wd.burn[j] > 0.0 {
        return;
    }
    let (tf, mf) = suits(wd, &wd.species[p], j);
    if tf * mf < 0.22 {
        return;
    }
    let q = wd.plant[j] as usize;
    if q == p {
        return;
    }
    if q != 0 {
        let other = &wd.species[q];
        let weak = wd.bio[j] < 0.15 * other.max_bio();
        let overtop = g[HEIGHT] > other.g[HEIGHT] + 0.08;
        // A seedling takes ground only from a weak stand, or by growing over a shorter one.
        // Large seeds are better at establishing in shade.
        let chance = if overtop { 0.40 * (0.3 + g[SEED]) } else if weak { 0.3 } else { 0.0 };
        if wd.rng.f() >= chance {
            return;
        }
        wd.nutr[j] += wd.bio[j] * NC;
        wd.bio[j] = 0.0;
    }
    // The seed's substance comes out of the parent.
    let start = (0.03 + 0.07 * g[SEED]).min(wd.bio[i] * 0.3);
    wd.bio[i] -= start;
    wd.bio[j] = start;

    // Copying is imperfect. Hard radiation makes it more so.
    let mu = 0.012 * (1.0 + 10.0 * wd.dials.radiation);
    let kind = if wd.rng.f() < mu { mutate(wd, p) } else { p };
    wd.plant[j] = kind as u16;
}

fn mutate(wd: &mut World, p: usize) -> usize {
    if wd.species.len() >= 60000 && wd.free.is_empty() {
        return p;
    }
    let mut g = wd.species[p].g;
    let changes = 1 + wd.rng.below(2);
    for _ in 0..changes {
        let k = wd.rng.below(GENES);
        g[k] = (g[k] + wd.rng.normal() * 0.07).clamp(0.0, 1.0);
    }
    wd.ledger.mutations += 1;
    let kind = Species { g, parent: p as u16, born: wd.tick, founder: false, cells: 0 };
    if let Some(slot) = wd.free.pop() {
        wd.species[slot as usize] = kind;
        return slot as usize;
    }
    wd.species.push(kind);
    wd.species.len() - 1
}

/// Would the plants on this cell catch fire at the cell's present heat? If so, returns how much
/// of their mass would burn.
///
/// Enough heat on dry fuel, with enough oxygen in the air, and it burns. Wet ground means wet fuel,
/// which takes far more heat to light. Thin growth has too little fuel to carry a fire, and nothing
/// lights in the rain.
pub fn ignition(wd: &World, i: usize) -> Option<f32> {
    let p = wd.plant[i] as usize;
    let bio = wd.bio[i];
    if p == 0 || wd.burn[i] > 0.0 || bio <= 0.10 || wd.water[i] >= 0.003 || wd.rain[i] >= 0.0003 || wd.dials.oxygen <= 0.16 {
        return None;
    }
    let g = &wd.species[p].g;
    let moist = wd.moist[i];
    // Tall wood holds its crown above a ground fire and has thick bark.
    let bark = if bio > 0.5 * wd.species[p].max_bio() { 140.0 * g[WOOD] * g[HEIGHT] } else { 0.0 };
    let need = (150.0 + 520.0 * moist + bark) * (0.21 / wd.dials.oxygen).min(2.0);
    if wd.heat[i] <= need {
        return None;
    }
    // A fire takes the dry part of what is there, not all of it. Dry grass burns nearly to the
    // ground; a damp wood loses its litter and understorey and stands.
    let share = (0.25 + 0.75 * (1.0 - moist) - 0.35 * g[WOOD] * moist).clamp(0.15, 0.9);
    Some(bio * share)
}

pub fn light(wd: &mut World, i: usize, budget: f32) {
    if wd.burn[i] == 0.0 {
        wd.burn[i] = budget;
        wd.burning.push(i as u32);
        wd.ledger.burnt += 1;
        wd.fires[i] = wd.fires[i].saturating_add(1);
    }
}

/// Burning cells eat their fuel, return part of it to the soil as ash, and heat their neighbours.
/// Fire spreads only because that heat pushes the next cell over its own ignition point.
pub fn fire(wd: &mut World) {
    if wd.burning.is_empty() {
        return;
    }
    let (w, h) = (wd.w as isize, wd.h as isize);
    let (wx, wy) = wd.wind;
    let o2 = (wd.dials.oxygen / 0.21).min(2.0);
    let mut fresh: Vec<(usize, f32)> = Vec::new();
    let mut k = 0;
    while k < wd.burning.len() {
        let i = wd.burning[k] as usize;
        let p = wd.plant[i] as usize;
        let fuel = wd.bio[i];
        let left = wd.burn[i];
        // Standing water or heavy rain puts it out.
        let mut out = left <= 0.0 || p == 0 || wd.water[i] > 0.003 || wd.rain[i] > 0.0006;
        if !out {
            let c = (0.03 + 0.10 * left).min(left).min(fuel);
            wd.bio[i] = fuel - c;
            wd.burn[i] = left - c;
            wd.nutr[i] += c * NC * 0.6;
            wd.ledger.nutr_flux -= (c * NC * 0.4) as f64;
            wd.heat[i] = wd.heat[i].max(350.0);
            wd.char[i] = 1.0;
            // A fire can only heat its neighbours as hot as it burns itself. A grass fire lights
            // dry grass and nothing else; only a big fire in heavy fuel can light damp fuel.
            let intensity = (c / 0.07).min(2.0) * 0.5;
            let push = 60.0 * (0.4 + intensity) * o2;
            let cap = (130.0 + 280.0 * intensity) * o2.min(1.5);
            let x = (i % wd.w) as isize;
            let y = (i / wd.w) as isize;
            for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (1, -1), (-1, 1), (1, 1)] {
                let nx = x + dx;
                let ny = y + dy;
                if nx < 0 || ny < 0 || nx >= w || ny >= h {
                    continue;
                }
                let along = dx as f32 * wx + dy as f32 * wy;
                let diag = if dx != 0 && dy != 0 { 0.7 } else { 1.0 };
                let n = ny as usize * wd.w + nx as usize;
                let reach = cap * (1.0 + 0.3 * along).clamp(0.6, 1.4);
                if wd.heat[n] < reach {
                    wd.heat[n] = (wd.heat[n] + push * diag * (1.0 + 1.2 * along).max(0.2)).min(reach);
                }
                // The neighbour is tested while it is hot, not days later when it has cooled.
                // It does not always catch on the first day.
                if wd.burn[n] == 0.0 && wd.rng.f() < 0.4 {
                    if let Some(budget) = ignition(wd, n) {
                        fresh.push((n, budget));
                    }
                }
            }
            if wd.burn[i] < 0.01 || wd.bio[i] < 0.02 {
                out = true;
                if wd.bio[i] < 0.02 {
                    wd.nutr[i] += wd.bio[i] * NC;
                    wd.bio[i] = 0.0;
                    wd.plant[i] = 0;
                }
            }
        }
        if out {
            wd.burn[i] = 0.0;
            wd.burning.swap_remove(k);
        } else {
            k += 1;
        }
    }
    // Cells lit today start burning tomorrow, so a fire moves at most one cell a day.
    for (n, budget) in fresh {
        light(wd, n, budget);
    }
}
