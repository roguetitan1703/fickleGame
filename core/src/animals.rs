//! Animals: individuals with a body, needs and a genome of twenty numbers.
//!
//! Nothing here knows a kind of animal. A creature is a position in metres, an age, a sex, its
//! parents, stores of energy and water, tiredness, chill and wounds, and its genes. What it can
//! eat, how fast it goes, what it fears and what it does next are all worked out from those
//! numbers and from what its senses show. Animals step once an hour; the rest of the world steps
//! daily. Everything eaten, drunk, dropped, born and dead goes through the books.
//!
//! Scale: each creature on the map stands for `stand_for` real animals that share its body and
//! choices (a family group). Its life, genes and decisions are one; what it takes from the
//! ground and gives back is that many times its own. Without this, a few hundred real animals on
//! a 64 km2 cell could never dent the plants (see docs/LIFE.md, "Animals, first slice as built").

use crate::engine::*;
use crate::plants;
use crate::rng::{rand, randf, Purpose};
use crate::shapes::{quarter_power, ramp};
use crate::world::World;

// ---- the genome ----
pub const G_MASS: usize = 0; // adult mass, kg
pub const G_LEG: usize = 1; // leg length: speed against upkeep
pub const G_GUT: usize = 2; // 0: gut for plants only, 1: for flesh only; between does both poorly
pub const G_BITE: usize = 3; // jaws and claws: wins fights, costs upkeep
pub const G_COAT: usize = 4; // coat thickness: keeps cold out, makes heat harder to bear
pub const G_EYE: usize = 5; // eye range, costs upkeep
pub const G_NOSE: usize = 6; // nose range, works by night, costs upkeep
pub const G_YOUNG: usize = 7; // young per birth (mean)
pub const G_BSIZE: usize = 8; // size at birth, share of adult mass
pub const G_HUNGER: usize = 9; // behaviour weights, 0..3
pub const G_THIRST: usize = 10;
pub const G_TIRED: usize = 11;
pub const G_FEAR: usize = 12;
pub const G_BREED: usize = 13;
pub const G_NEAR: usize = 14; // staying near others like itself
pub const G_KIN: usize = 15; // staying near kin
pub const G_BOLD: usize = 16; // boldness toward smaller creatures
pub const G_COVER: usize = 17; // liking for cover when resting
pub const G_NIGHT: usize = 18; // 0 active by day, 1 by night
pub const G_COLOUR: usize = 19; // coat colour, 0 pale to 1 dark: a dark coat warms in the sun
pub const NG: usize = 20;

#[derive(Clone, Copy, Debug)]
pub struct GeneDef {
    pub name: &'static str,
    pub unit: &'static str,
    pub lo: f32,
    pub hi: f32,
}

pub const GENES: [GeneDef; NG] = [
    GeneDef { name: "adult mass", unit: "kg", lo: 1.0, hi: 5000.0 },
    GeneDef { name: "leg length", unit: "0..1", lo: 0.0, hi: 1.0 },
    GeneDef { name: "gut (plant 0, flesh 1)", unit: "0..1", lo: 0.0, hi: 1.0 },
    GeneDef { name: "bite", unit: "0..1", lo: 0.0, hi: 1.0 },
    GeneDef { name: "coat thickness", unit: "0..1", lo: 0.0, hi: 1.0 },
    GeneDef { name: "eye range", unit: "0..1", lo: 0.0, hi: 1.0 },
    GeneDef { name: "nose range", unit: "0..1", lo: 0.0, hi: 1.0 },
    GeneDef { name: "young per birth", unit: "count", lo: 1.0, hi: 8.0 },
    GeneDef { name: "size at birth", unit: "share of adult", lo: 0.01, hi: 0.3 },
    GeneDef { name: "weight: hunger", unit: "0..3", lo: 0.0, hi: 3.0 },
    GeneDef { name: "weight: thirst", unit: "0..3", lo: 0.0, hi: 3.0 },
    GeneDef { name: "weight: tiredness", unit: "0..3", lo: 0.0, hi: 3.0 },
    GeneDef { name: "weight: fear", unit: "0..3", lo: 0.0, hi: 3.0 },
    GeneDef { name: "weight: urge to breed", unit: "0..3", lo: 0.0, hi: 3.0 },
    GeneDef { name: "weight: near others like itself", unit: "0..3", lo: 0.0, hi: 3.0 },
    GeneDef { name: "weight: near kin", unit: "0..3", lo: 0.0, hi: 3.0 },
    GeneDef { name: "weight: boldness toward smaller", unit: "0..3", lo: 0.0, hi: 3.0 },
    GeneDef { name: "weight: liking for cover", unit: "0..3", lo: 0.0, hi: 3.0 },
    GeneDef { name: "active by night", unit: "0..1", lo: 0.0, hi: 1.0 },
    GeneDef { name: "coat colour (pale 0, dark 1)", unit: "0..1", lo: 0.0, hi: 1.0 },
];

/// The two starting stocks. They differ only in these numbers; the rules are the same.
pub const PLANT_EATER: [f32; NG] = [120.0, 0.5, 0.05, 0.2, 0.5, 0.6, 0.4, 1.2, 0.07, 1.0, 1.0, 1.0, 1.5, 0.8, 0.9, 0.8, 0.1, 0.3, 0.15, 0.3];
pub const FLESH_EATER: [f32; NG] = [50.0, 0.6, 0.92, 0.85, 0.5, 0.7, 0.7, 2.6, 0.03, 1.2, 1.0, 1.0, 0.6, 0.8, 0.3, 0.6, 1.0, 0.6, 0.55, 0.6];

/// What a creature is doing this hour.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
#[repr(u8)]
pub enum Act {
    #[default]
    Rest = 0,
    Drink = 1,
    Graze = 2,
    Scavenge = 3,
    Hunt = 4,
    Flee = 5,
    Mate = 6,
    Herd = 7,
    Kin = 8,
    Wander = 9,
}

/// The need that won this hour's choice.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
#[repr(u8)]
pub enum Need {
    #[default]
    Tired = 0,
    Thirst = 1,
    Hunger = 2,
    Fear = 3,
    Breed = 4,
    Company = 5,
    Kin = 6,
    Restless = 7,
    Night = 8,
}

/// How a creature died.
#[derive(Clone, Copy, PartialEq, Debug)]
#[repr(u8)]
pub enum Cause {
    Hunger = 0,
    Thirst = 1,
    Cold = 2,
    Heat = 3,
    Killed = 4,
    Age = 5,
    Wounds = 6,
}

#[derive(Clone, Default)]
pub struct Creature {
    pub id: u32,
    /// Position in metres from the map's top-left corner.
    pub x: f32,
    pub y: f32,
    /// Position at the start of the last hour (for drawing in between).
    pub px: f32,
    pub py: f32,
    /// Hour of birth (before 0 for the first animals).
    pub born: i64,
    /// 0 female, 1 male.
    pub sex: u8,
    pub mother: u32,
    pub father: u32,
    /// The founder at the head of its mother's line (for the observer).
    pub line: u32,
    pub g: [f32; NG],
    /// Body mass now, kg, and its cube root (kept with it; a length scale for the body).
    pub mass: f32,
    pub cb: f32,
    /// Energy store, MJ.
    pub energy: f32,
    /// Water store, kg (how much it can still lose).
    pub water: f64,
    /// Nutrients in the body, kg.
    pub nut: f64,
    /// 0 rested .. 1 exhausted.
    pub tired: f32,
    /// Chill or heat beyond what the body can make up for, 0..1 (1 kills).
    pub stress: f32,
    /// Wounds, 0..1 (1 kills).
    pub injury: f32,
    pub act: Act,
    pub need: Need,
    /// Strength of the winning need, 0..~3.
    pub need_v: f32,
    /// Direction of travel, unit vector.
    pub hx: f32,
    pub hy: f32,
    /// Hours of pregnancy left (0: not pregnant), and the father's genes.
    pub preg: u32,
    pub sire: Option<Box<[f32; NG]>>,
    pub sire_id: u32,
    pub weaned: bool,
    /// Where it last drank (NaN: nowhere yet).
    pub drink_x: f32,
    pub drink_y: f32,
    /// Counts for the observer; no rule reads them.
    pub kills: u32,
    pub litters: u32,
    pub alive: bool,
}

#[derive(Clone)]
pub struct Carcass {
    pub id: u32,
    pub x: f32,
    pub y: f32,
    /// Flesh left, kg (for one creature's worth).
    pub flesh: f32,
    pub nut: f64,
    /// Mass of the body when it died, kg.
    pub mass0: f32,
    pub coat: f32,
    pub died: u64,
}

/// A raw fact the rules leave for the observer.
#[derive(Clone, Copy, Debug)]
pub enum Fact {
    Born { id: u32, mother: u32 },
    Weaned { id: u32 },
    Kill { hunter: u32, prey: u32 },
    GaveBirth { mother: u32, n: u32 },
    Died { id: u32, cause: Cause, by: u32 },
}

#[derive(Clone, Default)]
pub struct Animals {
    pub list: Vec<Creature>,
    pub carcs: Vec<Carcass>,
    pub next_id: u32,
    pub next_carc: u32,
    /// Hours lived since the world began.
    pub hour: u64,
    pub facts: Vec<(u64, Fact, f32, f32)>,
    pub chron: crate::chronicle::Chronicle,
    /// Records of creatures that have died, kept for the observer (bounded by the chronicle).
    pub dead: Vec<Creature>,
    // spatial buckets: one per map cell
    pub(crate) head: Vec<u32>,
    pub(crate) nexti: Vec<u32>,
    pub(crate) threat_head: Vec<u32>,
    pub(crate) threat_next: Vec<u32>,
    pub(crate) agg: Vec<[f32; 6]>,
    pub(crate) touched: Vec<u32>,
    /// Time spent in the animal part, nanoseconds (native only).
    pub nanos: u64,
}

// ---- small pieces ----

/// Cube root by Newton's rule from a quarter-power guess: the same on every machine.
#[inline]
pub fn cbrt(x: f32) -> f32 {
    if x <= 0.0 {
        return 0.0;
    }
    let mut y = quarter_power(x, 1).max(1e-3);
    for _ in 0..8 {
        y = (2.0 * y + x / (y * y)) / 3.0;
    }
    y
}

/// Readiness to breed from the share of the energy store that is full: none below a third, full at three quarters.
#[inline]
fn condition(full: f32) -> f32 {
    ramp(full, 0.35, 0.75)
}

#[inline]
fn urg(n: f32) -> f32 {
    let n = n.clamp(0.0, 1.0);
    n * (0.5 + n)
}

#[inline]
pub fn dig_plant(g: &[f32; NG]) -> f32 {
    let p = 1.0 - g[G_GUT];
    p * p
}
#[inline]
pub fn dig_flesh(g: &[f32; NG]) -> f32 {
    g[G_GUT] * g[G_GUT]
}

/// How much a body threatens others as an eater of flesh, 0..1: nothing below a gut of about 0.3.
#[inline]
fn flesh_drive(g: &[f32; NG]) -> f32 {
    ramp(dig_flesh(g), 0.1, 0.6)
}

impl Creature {
    pub fn age_hours(&self, now: u64) -> u64 {
        (now as i64 - self.born).max(0) as u64
    }
    pub fn adult(&self) -> f32 {
        self.g[G_MASS]
    }
    fn fat_cap(&self, s: &crate::settings::Settings) -> f32 {
        s.fat_store * self.mass
    }
    fn water_cap(&self, s: &crate::settings::Settings) -> f64 {
        (s.water_store * self.mass) as f64
    }
    /// Energy used at rest per day, MJ: mass^0.75 times the upkeep of legs, jaws and senses.
    pub fn rest_day(&self, s: &crate::settings::Settings) -> f32 {
        let g = &self.g;
        s.rest_cost * quarter_power(self.mass, 3) * (1.0 + s.leg_upkeep * g[G_LEG] + s.bite_upkeep * g[G_BITE] + s.sense_upkeep * (g[G_EYE] + g[G_NOSE]))
    }
    /// Walking speed, m/h: legs, size (as mass^(1/6)) and wounds.
    pub fn walk(&self, s: &crate::settings::Settings) -> f32 {
        s.walk_speed * (0.4 + 1.2 * self.g[G_LEG]) * (self.cb * 0.215_443_5).sqrt() * (1.0 - 0.7 * self.injury)
    }
    /// Strength in a fight: weight and weapons.
    pub fn strength(&self) -> f32 {
        self.mass * (0.3 + self.g[G_BITE])
    }
    /// How far it senses, m, at this light.
    pub fn sense(&self, light: f32) -> f32 {
        let g = &self.g;
        let eye = (300.0 + 2700.0 * g[G_EYE]) * (light + (1.0 - light) * 0.6 * g[G_NIGHT]);
        let nose = 100.0 + 1400.0 * g[G_NOSE];
        eye.max(nose)
    }
    /// How awake it is meant to be at this light, 0..1.
    pub fn active(&self, light: f32) -> f32 {
        let n = self.g[G_NIGHT];
        (1.0 - n) * light + n * (1.0 - light)
    }
    pub fn leg_height(&self) -> f32 {
        (0.2 + 0.8 * self.g[G_LEG]) * 0.3 * self.cb
    }
    pub fn mature(&self, s: &crate::settings::Settings) -> bool {
        self.mass >= s.mature_share * self.g[G_MASS]
    }
}

/// Days of typical life for an adult mass.
pub fn life_days(s: &crate::settings::Settings, adult: f32) -> f32 {
    s.life_span * 360.0 * quarter_power(adult, 1)
}

/// Difference between two genomes, 0..1 (mean share of each gene's range; mass by ratio).
pub fn gene_distance(a: &[f32; NG], b: &[f32; NG]) -> f32 {
    let mut d = 0.0;
    for k in 0..NG {
        d += if k == G_MASS { (a[k] - b[k]).abs() / a[k].max(b[k]).max(1e-6) } else { (a[k] - b[k]).abs() / (GENES[k].hi - GENES[k].lo) };
    }
    d / NG as f32
}

// ---- the books ----

#[inline]
fn rec(wd: &mut World, f: usize, i: usize, kg: f64) {
    let a = wd.book.area_of[i] as usize;
    let ca = wd.book.cell_area;
    wd.book.serial().tab[f * NA + a] += kg / ca;
}

/// Add the animals' holdings to the books' table (kg or m3 per stock and area).
pub fn holdings(wd: &World, held: &mut [f64]) {
    let sf = wd.set.stand_for as f64;
    for c in wd.animals.list.iter().filter(|c| c.alive) {
        let a = wd.book.area_of[cell_of(wd, c.x, c.y)] as usize;
        held[N_ANIMAL * NA + a] += c.nut * sf;
        held[W_ANIMAL * NA + a] += c.water * sf / 1000.0;
    }
    for k in wd.animals.carcs.iter() {
        let a = wd.book.area_of[cell_of(wd, k.x, k.y)] as usize;
        held[N_CARCASS * NA + a] += k.nut * sf;
    }
}

#[inline]
pub fn cell_of(wd: &World, x: f32, y: f32) -> usize {
    let cx = ((x / wd.cell_m) as usize).min(wd.w - 1);
    let cy = ((y / wd.cell_m) as usize).min(wd.h - 1);
    cy * wd.w + cx
}

/// Fresh standing water a body can drink in a cell, 0..1, and whether it is frozen.
#[inline]
fn drinkable(wd: &World, i: usize) -> (f32, bool) {
    if wd.sea_hold(i) >= 0.5 {
        return (0.0, false);
    }
    let d = wd.set.drink_min;
    (ramp(wd.water[i], d * 0.5, d * 1.5), wd.heat[i] < -1.0)
}

/// Cover for resting in a cell, 0..1: tall plants or broken ground.
fn cover(wd: &World, i: usize) -> f32 {
    let p = wd.plant[i] as usize;
    let plants = if p != 0 { let sp = &wd.species[p]; sp.g[crate::plants::HEIGHT] * (wd.bio[i] / sp.max_bio()).min(1.0) } else { 0.0 };
    let (x, y) = (i % wd.w, i / wd.w);
    let mut slope = 0.0f32;
    if x > 0 && x + 1 < wd.w && y > 0 && y + 1 < wd.h {
        let dz = (wd.height[i + 1] - wd.height[i - 1]).abs() + (wd.height[i + wd.w] - wd.height[i - wd.w]).abs();
        slope = dz / (2.0 * wd.cell_m);
    }
    plants.max(ramp(slope, 0.0, 0.08)).min(1.0)
}

/// Daylight, 0..1, for an hour of the day: full from about 7 to 17, dark from about 19 to 5.
pub fn light_at(hour: u64) -> f32 {
    let hd = (hour % 24) as f32 + 0.5;
    ramp(6.5 - (hd - 12.0).abs(), 0.0, 1.5)
}

/// Air temperature at a cell for an hour: the day's temperature, warmest at 14:00.
pub fn air_at(wd: &World, i: usize, hour: u64) -> f32 {
    let hd = (hour % 24) as f32 + 0.5;
    let warm = (1.0 - (hd - 14.0).abs() / 12.0).clamp(0.0, 1.0);
    wd.heat[i] + wd.set.day_swing * (warm - 0.5)
}

// ---- making creatures ----

fn mutate(wd: &World, g: &mut [f32; NG], id: u32, scale: f32) {
    let s = &wd.set;
    let sd = s.gene_sd * (s.copy_error / 0.012) * (1.0 + s.copy_error_rad * wd.dials.radiation) * scale;
    for k in 0..NG {
        let r = (randf(wd.seed, Purpose::AnimalGenes, id as u64, k as u64, 0) + randf(wd.seed, Purpose::AnimalGenes, id as u64, k as u64, 1) + randf(wd.seed, Purpose::AnimalGenes, id as u64, k as u64, 2) + randf(wd.seed, Purpose::AnimalGenes, id as u64, k as u64, 3) - 2.0) * 1.732;
        let gd = &GENES[k];
        g[k] = if k == G_MASS { g[k] * (1.0 + r * sd * 2.0) } else { g[k] + r * sd * (gd.hi - gd.lo) };
        g[k] = g[k].clamp(gd.lo, gd.hi);
    }
}

/// Place the two starting stocks near fresh water in green lowland. Called once when a world is
/// made, before the books open. Their bodies come out of the soil and water where they stand.
pub fn seed(wd: &mut World) {
    // the animals' clock starts with the world's (the warm-up before it does not count)
    wd.animals.hour = 0;
    wd.animals.next_id = wd.animals.next_id.max(1);
    let n = wd.w * wd.h;
    let mut cand: Vec<(f32, usize)> = Vec::new();
    for i in 0..n {
        if wd.is_edge(i) || wd.sea_hold(i) > 0.1 || wd.water[i] > 1.0 {
            continue;
        }
        let (x, y) = (i % wd.w, i / wd.w);
        let mut wet = 0.0f32;
        for dy in -1i32..=1 {
            for dx in -1i32..=1 {
                let j = (y as i32 + dy) as usize * wd.w + (x as i32 + dx) as usize;
                wet = wet.max(drinkable(wd, j).0);
            }
        }
        let (food, _) = plants::edible(wd, i);
        let food = food / wd.book.cell_area;
        let low = 1.0 - ramp(wd.height[i] - wd.dials.sea, 300.0, 900.0);
        let mild = ramp(wd.heat[i], 2.0, 10.0) * (1.0 - ramp(wd.heat[i], 26.0, 34.0));
        let score = wet * ramp(food as f32, 0.2, 1.5) * low * mild;
        if score > 0.3 {
            cand.push((score, i));
        }
    }
    if cand.is_empty() {
        return;
    }
    // Herd sites: the best-scoring places, spread out by taking every k-th of a shuffled list.
    cand.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap().then(a.1.cmp(&b.1)));
    let top = cand.len().min(400);
    let pe = wd.set.plant_eaters.round() as usize;
    let fe = wd.set.flesh_eaters.round() as usize;
    let herds = ((pe + 24) / 25).max(1);
    let mut sites: Vec<usize> = Vec::new();
    let mut tries = 0u64;
    while sites.len() < herds && tries < 4000 {
        let k = (rand(wd.seed, Purpose::AnimalPlace, 0, tries, 0) % top as u64) as usize;
        tries += 1;
        let i = cand[k].1;
        let far = sites.iter().all(|&j| {
            let (dx, dy) = ((i % wd.w) as i32 - (j % wd.w) as i32, (i / wd.w) as i32 - (j / wd.w) as i32);
            dx * dx + dy * dy >= 36
        });
        if far || tries > 3000 {
            sites.push(i);
        }
    }
    let mut made = 0u64;
    for (stock, count) in [(PLANT_EATER, pe), (FLESH_EATER, fe)] {
        for k in 0..count {
            // Flesh-eaters start in pairs beside the herds.
            let site = if stock[G_GUT] < 0.5 { sites[k % sites.len()] } else { sites[(k / 2) % sites.len()] };
            let id = wd.animals.next_id;
            wd.animals.next_id += 1;
            let r = |d: u64| randf(wd.seed, Purpose::AnimalPlace, id as u64, 1, d);
            let mut g = stock;
            mutate(wd, &mut g, id, 0.7);
            let x = ((site % wd.w) as f32 + 0.2 + 0.6 * r(0)) * wd.cell_m;
            let y = ((site / wd.w) as f32 + 0.2 + 0.6 * r(1)) * wd.cell_m;
            let life = life_days(&wd.set, g[G_MASS]) * 24.0;
            let age = (0.08 + 0.5 * r(2)) * life;
            let s = &wd.set;
            let mut c = Creature { id, x, y, px: x, py: y, born: 0, sex: if stock[G_GUT] < 0.5 { (k / sites.len()) % 2 } else { k % 2 } as u8, mother: 0, father: 0, line: id, g, alive: true, weaned: true, drink_x: f32::NAN, drink_y: f32::NAN, hx: 1.0, ..Default::default() };
            c.born = -(age as i64); // born before the world's first hour
            c.mass = g[G_MASS] * (0.6 + 0.4 * ramp(age, 0.0, 0.15 * life));
            c.cb = cbrt(c.mass);
            c.energy = 0.7 * s.fat_store * c.mass;
            c.water = 0.8 * (s.water_store * c.mass) as f64;
            c.nut = (c.mass * s.body_nutr) as f64;
            let i = cell_of(wd, x, y);
            let sf = s.stand_for as f64;
            let ca = wd.book.cell_area;
            wd.nutr[i] = (wd.nutr[i] as f64 - c.nut * sf / ca).max(0.0) as f32;
            wd.water[i] = (wd.water[i] as f64 - c.water * sf / 1000.0 / ca).max(0.0) as f32;
            wd.animals.list.push(c);
            made += 1;
        }
    }
    let _ = made;
    crate::chronicle::founded(wd);
}

// ---- the hour ----

/// Run the animals up to the end of the current day (the world's step calls this first).
pub fn catch_up(wd: &mut World) {
    let end = day_end(wd, wd.tick);
    if wd.animals.list.is_empty() && wd.animals.carcs.is_empty() {
        wd.animals.hour = wd.animals.hour.max(end);
        return;
    }
    #[cfg(not(target_arch = "wasm32"))]
    let t0 = std::time::Instant::now();
    while wd.animals.hour < end {
        hour(wd);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        wd.animals.nanos += t0.elapsed().as_nanos() as u64;
    }
}

fn day_end(wd: &World, tick: u64) -> u64 {
    ((tick + 1) as f64 * wd.dt_days as f64 * 24.0).round() as u64
}

/// Advance by one hour, stepping the rest of the world first when a new day begins. Watching hour
/// by hour gives exactly the world that stepping day by day gives.
pub fn advance_hour(wd: &mut World) {
    while wd.animals.hour >= day_end(wd, wd.tick) {
        wd.step();
    }
    if !(wd.animals.list.is_empty() && wd.animals.carcs.is_empty()) {
        hour(wd);
    } else {
        wd.animals.hour += 1;
    }
}

fn buckets(wd: &mut World) {
    let n = wd.w * wd.h;
    let an = &mut wd.animals;
    if an.head.len() != n {
        an.head = vec![u32::MAX; n];
        an.threat_head = vec![u32::MAX; n];
        an.agg = vec![[0.0; 6]; n];
        an.touched.clear();
    }
    for &t in an.touched.iter() {
        an.head[t as usize] = u32::MAX;
        an.threat_head[t as usize] = u32::MAX;
        an.agg[t as usize] = [0.0; 6];
    }
    an.touched.clear();
    let m = an.list.len();
    an.nexti.resize(m, u32::MAX);
    an.threat_next.resize(m, u32::MAX);
    let (w, h, cm) = (wd.w, wd.h, wd.cell_m);
    for k in (0..m).rev() {
        let c = &an.list[k];
        if !c.alive {
            continue;
        }
        let i = ((c.y / cm) as usize).min(h - 1) * w + ((c.x / cm) as usize).min(w - 1);
        if an.head[i] == u32::MAX && an.threat_head[i] == u32::MAX && an.agg[i][0] == 0.0 && an.agg[i][1] == 0.0 {
            an.touched.push(i as u32);
        }
        an.nexti[k] = an.head[i];
        an.head[i] = k as u32;
        if flesh_drive(&c.g) > 0.0 {
            an.threat_next[k] = an.threat_head[i];
            an.threat_head[i] = k as u32;
        }
        let gp = 1.0 - c.g[G_GUT];
        let gf = c.g[G_GUT];
        let a = &mut an.agg[i];
        a[0] += gp;
        a[1] += gf;
        a[2] += gp * c.x;
        a[3] += gp * c.y;
        a[4] += gf * c.x;
        a[5] += gf * c.y;
    }
}

/// One hour for every creature, then carcasses rot, the dead are cleared, and the observer looks.
pub fn hour(wd: &mut World) {
    let now = wd.animals.hour;
    let light = light_at(now);
    let t0 = clock();
    buckets(wd);
    let t1 = clock();
    let m = wd.animals.list.len();
    for k in 0..m {
        if !wd.animals.list[k].alive {
            continue;
        }
        let mut c = std::mem::take(&mut wd.animals.list[k]);
        // the empty place keeps the id, so the list stays in id order while this one acts
        wd.animals.list[k].id = c.id;
        live(wd, &mut c, k, now, light);
        wd.animals.list[k] = c;
    }
    let t2 = clock();
    rot(wd);
    if wd.animals.list.iter().any(|c| !c.alive) {
        let mut dead = Vec::new();
        wd.animals.list.retain(|c| {
            if c.alive {
                true
            } else {
                dead.push(c.clone());
                false
            }
        });
        crate::chronicle::bury(wd, dead);
    }
    let t3 = clock();
    wd.animals.hour += 1;
    crate::chronicle::after_hour(wd);
    let t4 = clock();
    prof(0, t0, t1);
    prof(1, t1, t2);
    prof(2, t2, t3);
    prof(3, t3, t4);
}

/// Time spent in parts of the hour, nanoseconds (native only): buckets, creatures, carcasses and
/// clearing the dead, the observer.
pub static PROF_A: [std::sync::atomic::AtomicU64; 9] = [const { std::sync::atomic::AtomicU64::new(0) }; 9];

#[inline]
fn clock() -> Option<std::time::Instant> {
    #[cfg(target_arch = "wasm32")]
    {
        None
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        Some(std::time::Instant::now())
    }
}
#[inline]
fn prof(k: usize, a: Option<std::time::Instant>, b: Option<std::time::Instant>) {
    if let (Some(a), Some(b)) = (a, b) {
        PROF_A[k].fetch_add((b - a).as_nanos() as u64, std::sync::atomic::Ordering::Relaxed);
    }
}

fn rot(wd: &mut World) {
    let s = wd.set.rot_rate / 24.0;
    let sf = wd.set.stand_for as f64;
    let mut k = 0;
    while k < wd.animals.carcs.len() {
        let (x, y, nut, flesh) = { let c = &wd.animals.carcs[k]; (c.x, c.y, c.nut, c.flesh) };
        let i = cell_of(wd, x, y);
        let gone = flesh < 0.02 * wd.animals.carcs[k].mass0.max(0.05);
        let dn = if gone { nut } else { nut * s as f64 };
        if dn > 0.0 {
            to_soil(wd, i, dn * sf, F_ROT);
        }
        if gone {
            wd.animals.carcs.remove(k);
            continue;
        }
        let c = &mut wd.animals.carcs[k];
        c.nut -= dn;
        c.flesh *= 1.0 - s;
        k += 1;
    }
}

/// Put nutrients (kg, the whole stand-for group's) into a cell's soil along flow `f`.
fn to_soil(wd: &mut World, i: usize, kg: f64, f: usize) {
    let ca = wd.book.cell_area;
    wd.nutr[i] = (wd.nutr[i] as f64 + kg / ca) as f32;
    rec(wd, f, i, kg);
}

struct Sensed {
    fear: f32,
    fx: f32,
    fy: f32,
    prey: Option<(usize, f32, f32)>, // index, score, distance
    carc: Option<(usize, f32)>,      // index, distance
    mate: Option<(usize, f32)>,
    like_n: f32,
    like_x: f32,
    like_y: f32,
    game_n: f32,
    game_x: f32,
    game_y: f32,
}

fn sense(wd: &World, c: &Creature, k: usize, light: f32, range: f32, _now: u64, hungry_flesh: bool, wants_mate: bool) -> Sensed {
    let s = &wd.set;
    let an = &wd.animals;
    let (cx, cy) = (((c.x / wd.cell_m) as i32).min(wd.w as i32 - 1), ((c.y / wd.cell_m) as i32).min(wd.h as i32 - 1));
    let mut out = Sensed { fear: 0.0, fx: 0.0, fy: 0.0, prey: None, carc: None, mate: None, like_n: 0.0, like_x: 0.0, like_y: 0.0, game_n: 0.0, game_x: 0.0, game_y: 0.0 };
    let my_str = c.strength();
    let my_run = c.walk(s) * s.run_speed;
    let (a, b) = (1.0 - c.g[G_GUT], c.g[G_GUT]);
    let r2 = range * range;
    for dy in -1..=1 {
        for dx in -1..=1 {
            let (x, y) = (cx + dx, cy + dy);
            if x < 0 || y < 0 || x >= wd.w as i32 || y >= wd.h as i32 {
                continue;
            }
            let i = y as usize * wd.w + x as usize;
            if an.head.is_empty() {
                continue;
            }
            // others like itself, from the cell's sums
            let ag = &an.agg[i];
            let n = a * ag[0] + b * ag[1];
            if n > 0.0 {
                out.like_n += n;
                out.like_x += a * ag[2] + b * ag[4];
                out.like_y += a * ag[3] + b * ag[5];
            }
            // danger: bodies that eat flesh and could overpower it
            let mut t = an.threat_head[i];
            while t != u32::MAX {
                let j = t as usize;
                t = an.threat_next[j];
                if j == k {
                    continue;
                }
                let o = &an.list[j];
                if !o.alive {
                    continue;
                }
                let (ddx, ddy) = (o.x - c.x, o.y - c.y);
                let d2 = ddx * ddx + ddy * ddy;
                if d2 > r2 {
                    continue;
                }
                let os = o.strength();
                let win = os / (os + my_str);
                // its own kind rarely hunts it
                let gd = gene_distance(&c.g, &o.g) / s.mate_like;
                let th = flesh_drive(&o.g) * ramp(win, 0.3, 0.7) * (1.0 - d2.sqrt() / range) * gd * gd / (1.0 + gd * gd);
                if th > out.fear {
                    out.fear = th;
                    out.fx = o.x;
                    out.fy = o.y;
                }
            }
            // a mate: the first one in reach in its own cell
            if wants_mate && dx == 0 && dy == 0 {
                let mut t = an.head[i];
                let mut seen = 0;
                while t != u32::MAX && seen < 32 && out.mate.is_none() {
                    let j = t as usize;
                    t = an.nexti[j];
                    seen += 1;
                    let o = &an.list[j];
                    if j == k || !o.alive || o.sex == c.sex || o.preg != 0 || !o.mature(s) {
                        continue;
                    }
                    let d2 = sq(o.x - c.x) + sq(o.y - c.y);
                    if d2 <= r2 {
                        out.mate = Some((j, d2.sqrt()));
                    }
                }
            }
            if !hungry_flesh {
                continue;
            }
            // prey: every body in the cell
            let mut t = an.head[i];
            let mut seen = 0;
            while t != u32::MAX && seen < 96 {
                let j = t as usize;
                t = an.nexti[j];
                seen += 1;
                if j == k {
                    continue;
                }
                let o = &an.list[j];
                if !o.alive {
                    continue;
                }
                let (ddx, ddy) = (o.x - c.x, o.y - c.y);
                let d2 = ddx * ddx + ddy * ddy;
                if d2 > r2 {
                    continue;
                }
                let d = d2.sqrt();
                if hungry_flesh && o.mother != c.id && c.mother != o.id && o.id != c.mother {
                    let os = o.strength();
                    let p_over = my_str / (my_str + os);
                    let orun = o.walk(s) * s.run_speed;
                    let p_catch = my_run * my_run / (my_run * my_run + orun * orun);
                    let p = p_over * p_catch;
                    // boldness: willing to take on bodies near its own size; food value by its gut
                    let food = o.mass.min(4.0 * c.mass);
                    // the risk of a wound from a prey with weapons of its own
                    let risk = s.hunt_injury * (0.3 + o.g[G_BITE]) * os / (os + my_str) * (1.0 - p);
                    let hide = if o.act == Act::Rest { 1.0 - 0.5 * cover(wd, i) } else { 1.0 };
                    // a body very like itself is a possible mate, not food
                    let gd = gene_distance(&c.g, &o.g) / s.mate_like;
                    let unlike = gd * gd / (1.0 + gd * gd);
                    let sc = (p * (0.3 + c.g[G_BOLD]) - 2.0 * risk) * ramp(food, 0.0, 2.0 * c.mass) * (1.0 - 0.5 * d / range) * hide * unlike;
                    if out.prey.map_or(true, |q| sc > q.1) && sc > 0.0 {
                        out.prey = Some((j, sc, d));
                    }
                }
            }
        }
    }
    // remove itself from the sums
    let own = a * (1.0 - c.g[G_GUT]) + b * c.g[G_GUT];
    out.like_n -= own;
    out.like_x -= own * c.x;
    out.like_y -= own * c.y;
    if out.like_n > 0.5 {
        out.like_x /= out.like_n;
        out.like_y /= out.like_n;
    } else {
        out.like_n = 0.0;
    }
    // where bodies unlike itself are, up to four cells round: a flesh-eater follows the herds by their trail;
    // it follows the strongest trail, weakened by distance (the cell with most such bodies for
    // its distance), not the middle of all trails
    if hungry_flesh {
        let mut best = 0.0f32;
        // the hungrier, the further it casts about for a trail: four cells round, up to twelve
        let tr = 4 + (8.0 * (1.0 - (c.energy / (s.fat_store * c.mass)).clamp(0.0, 1.0))) as i32;
        for dy in -tr..=tr {
            for dx in -tr..=tr {
                let (x, y) = (cx + dx, cy + dy);
                if x < 0 || y < 0 || x >= wd.w as i32 || y >= wd.h as i32 || an.agg.is_empty() {
                    continue;
                }
                let ag = &an.agg[y as usize * wd.w + x as usize];
                let mut n = b * ag[0] + a * ag[1];
                let (mut sx, mut sy) = (b * ag[2] + a * ag[4], b * ag[3] + a * ag[5]);
                if dx == 0 && dy == 0 {
                    // not itself
                    let own = b * (1.0 - c.g[G_GUT]) + a * c.g[G_GUT];
                    n -= own;
                    sx -= own * c.x;
                    sy -= own * c.y;
                }
                let v = n / (1.0 + (dx * dx + dy * dy) as f32);
                if n > 0.5 && v > best {
                    best = v;
                    out.game_n = n;
                    out.game_x = sx;
                    out.game_y = sy;
                }
            }
        }
    }
    if out.game_n > 0.5 {
        out.game_x /= out.game_n;
        out.game_y /= out.game_n;
    } else {
        out.game_n = 0.0;
    }
    if hungry_flesh {
        for (q, cc) in an.carcs.iter().enumerate() {
            let (ddx, ddy) = (cc.x - c.x, cc.y - c.y);
            let d2 = ddx * ddx + ddy * ddy;
            if d2 <= r2 * 1.5 && cc.flesh > 0.0 && out.carc.map_or(true, |p| d2.sqrt() < p.1) {
                out.carc = Some((q, d2.sqrt()));
            }
        }
    }
    // fire is danger to every body
    let _ = light;
    out
}

/// Best cell around for a purpose, judged where the senses reach: returns (cell, value).
fn best_cell(wd: &World, c: &Creature, range: f32, f: &dyn Fn(usize) -> f32) -> (usize, f32) {
    let here = cell_of(wd, c.x, c.y);
    let (cx, cy) = (here % wd.w, here / wd.w);
    let mut best = (here, f(here));
    let half = 0.5 * wd.cell_m;
    for dy in -1i32..=1 {
        for dx in -1i32..=1 {
            if dx == 0 && dy == 0 {
                continue;
            }
            let (x, y) = (cx as i32 + dx, cy as i32 + dy);
            if x < 0 || y < 0 || x >= wd.w as i32 || y >= wd.h as i32 {
                continue;
            }
            let j = y as usize * wd.w + x as usize;
            let (mx, my) = ((x as f32 + 0.5) * wd.cell_m, (y as f32 + 0.5) * wd.cell_m);
            let gx = ((c.x - mx).abs() - half).max(0.0);
            let gy = ((c.y - my).abs() - half).max(0.0);
            if gx * gx + gy * gy > range * range {
                continue;
            }
            let v = f(j);
            if v > best.1 {
                best = (j, v);
            }
        }
    }
    best
}

/// Share of a cell's ground under water deeper than the legs, judged from the mean depth: a cell's
/// water lies in its low parts, so a mean depth of 1.5 legs means about none, of 4 legs about all.
#[inline]
fn wade(depth: f32, legs: f32) -> f32 {
    ramp(depth, 1.5 * legs, 4.0 * legs + 0.01)
}

fn dist_to(wd: &World, c: &Creature, j: usize) -> f32 {
    let (mx, my) = centre(wd, j);
    let half = 0.5 * wd.cell_m;
    let gx = ((c.x - mx).abs() - half).max(0.0);
    let gy = ((c.y - my).abs() - half).max(0.0);
    (gx * gx + gy * gy).sqrt()
}

/// Best cell within `r` cells (the ground it knows), whatever its senses show now.
fn best_cell_r(wd: &World, c: &Creature, r: i32, f: &dyn Fn(usize) -> f32) -> (usize, f32) {
    let here = cell_of(wd, c.x, c.y);
    let (cx, cy) = ((here % wd.w) as i32, (here / wd.w) as i32);
    let mut best = (here, f(here));
    for dy in -r..=r {
        for dx in -r..=r {
            let (x, y) = (cx + dx, cy + dy);
            if (dx == 0 && dy == 0) || x < 0 || y < 0 || x >= wd.w as i32 || y >= wd.h as i32 {
                continue;
            }
            let j = y as usize * wd.w + x as usize;
            let v = f(j);
            if v > best.1 {
                best = (j, v);
            }
        }
    }
    best
}

/// The nearest point of cell `j`, a little inside it.
fn near_point(wd: &World, c: &Creature, j: usize) -> (f32, f32) {
    let (x0, y0) = ((j % wd.w) as f32 * wd.cell_m, (j / wd.w) as f32 * wd.cell_m);
    let m = 0.08 * wd.cell_m;
    (c.x.clamp(x0 + m, x0 + wd.cell_m - m), c.y.clamp(y0 + m, y0 + wd.cell_m - m))
}

fn centre(wd: &World, i: usize) -> (f32, f32) {
    (((i % wd.w) as f32 + 0.5) * wd.cell_m, ((i / wd.w) as f32 + 0.5) * wd.cell_m)
}

/// Move toward (tx, ty) at most `dist` metres; returns the energy it cost, MJ. Never onto the sea.
fn go(wd: &mut World, c: &mut Creature, tx: f32, ty: f32, dist: f32) -> f32 {
    let (dx, dy) = (tx - c.x, ty - c.y);
    let d = (dx * dx + dy * dy).sqrt();
    if d < 1.0 || dist <= 0.0 {
        return 0.0;
    }
    let step = d.min(dist);
    let (ux, uy) = (dx / d, dy / d);
    let (nx, ny) = ((c.x + ux * step).clamp(1.0, wd.w as f32 * wd.cell_m - 1.0), (c.y + uy * step).clamp(1.0, wd.h as f32 * wd.cell_m - 1.0));
    let i = cell_of(wd, c.x, c.y);
    let j = cell_of(wd, nx, ny);
    if j != i && wd.sea_hold(j) >= 0.5 && wd.sea_hold(i) < 0.5 {
        return 0.0;
    }
    let s = &wd.set;
    c.hx = ux;
    c.hy = uy;
    let climb = if j != i { (wd.height[j] - wd.height[i]).max(0.0) } else { 0.0 };
    // swimming where both ends are deep: at a shore it walks on the dry side
    let deep = wade(wd.water[j], c.leg_height()).min(wade(wd.water[i], c.leg_height()));
    let cost = (s.move_cost * c.mass * step * (1.0 + (s.swim_cost - 1.0) * deep) + c.mass * 9.81 * climb / s.climb_eff) * 1e-6;
    // nutrients and water carried between areas
    let (a, b) = (wd.book.area_of[i], wd.book.area_of[j]);
    if a != b {
        let sf = wd.set.stand_for as f64;
        let ca = wd.book.cell_area;
        let acc = wd.book.serial();
        acc.tab[F_ANIMAL_N_MOVE * NA + a as usize] -= c.nut * sf / ca;
        acc.tab[F_ANIMAL_N_MOVE * NA + b as usize] += c.nut * sf / ca;
        acc.tab[F_ANIMAL_W_MOVE * NA + a as usize] -= c.water * sf / 1000.0 / ca;
        acc.tab[F_ANIMAL_W_MOVE * NA + b as usize] += c.water * sf / 1000.0 / ca;
    }
    c.x = nx;
    c.y = ny;
    cost
}

fn die(wd: &mut World, c: &mut Creature, cause: Cause, by: u32, now: u64) {
    if !c.alive {
        return;
    }
    c.alive = false;
    let i = cell_of(wd, c.x, c.y);
    let sf = wd.set.stand_for as f64;
    // body to a carcass, its water to the air
    rec(wd, F_DIE, i, c.nut * sf);
    if c.water > 0.0 {
        let ca = wd.book.cell_area;
        let v = c.water * sf / 1000.0;
        wd.vapor[i] = (wd.vapor[i] as f64 + v / ca) as f32;
        rec(wd, F_BREATH, i, v);
    }
    let id = wd.animals.next_carc;
    wd.animals.next_carc += 1;
    wd.animals.carcs.push(Carcass { id, x: c.x, y: c.y, flesh: c.mass * 0.8, nut: c.nut, mass0: c.mass, coat: c.g[G_COLOUR], died: now });
    c.nut = 0.0;
    c.water = 0.0;
    wd.animals.facts.push((now, Fact::Died { id: c.id, cause, by }, c.x, c.y));
}

/// Index of a creature by id, if alive (the list is kept in id order).
pub fn find(wd: &World, id: u32) -> Option<usize> {
    wd.animals.list.binary_search_by_key(&id, |c| c.id).ok().filter(|&k| wd.animals.list[k].alive)
}

fn live(wd: &mut World, c: &mut Creature, k: usize, now: u64, light: f32) {
    c.px = c.x;
    c.py = c.y;
    let i = cell_of(wd, c.x, c.y);
    let sf = wd.set.stand_for as f64;
    let ca = wd.book.cell_area;
    // the settings are not changed while animals step
    let s: &crate::settings::Settings = unsafe { &*(&wd.set as *const crate::settings::Settings) };
    let (seed, cid) = (wd.seed, c.id as u64);
    let rnd = move |d: u64| randf(seed, Purpose::Animal, cid, now, d);

    // ---- what it feels ----
    let fat = c.fat_cap(&s);
    let hunger = 1.0 - (c.energy / fat).clamp(0.0, 1.0);
    let wcap = c.water_cap(&s);
    let thirst = 1.0 - (c.water / wcap).clamp(0.0, 1.0) as f32;
    let act_now = c.active(light);
    let range = c.sense(light);
    let dependent = !c.weaned && find(wd, c.mother).is_some();
    // in good condition and grown, it wants to breed
    let urge = if c.mature(&s) && c.preg == 0 { condition(c.energy / fat) } else { 0.0 };
    let df = dig_flesh(&c.g);
    let p0 = clock();
    let sn = sense(wd, c, k, light, range, now, df > 0.02 && hunger > 0.1 && !dependent, urge > 0.3);
    let p1 = clock();
    prof(4, p0, p1);

    // fire nearby is danger to any body
    let mut fear = sn.fear;
    let (mut fx, mut fy) = (sn.fx, sn.fy);
    if wd.burn[i] > 0.0 {
        fear = 1.0;
        let (a, b) = centre(wd, i);
        fx = a;
        fy = b;
    } else {
        let (j, v) = if wd.burning.is_empty() { (i, 0.0) } else { best_cell(wd, c, range, &|j| if wd.burn[j] > 0.0 { 1.0 } else { 0.0 }) };
        if v > 0.0 && 0.8 > fear {
            fear = 0.8;
            let (a, b) = centre(wd, j);
            fx = a;
            fy = b;
        }
    }

    // food it can get
    let dp = dig_plant(&c.g);
    let legs = c.leg_height();
    let plant_val = |j: usize| -> f32 {
        let (e, def) = plants::edible(wd, j);
        let dens = (e / ca) as f32;
        // plants under water deeper than the legs are out of reach
        dp * s.plant_energy * (1.0 - s.defence_eff * def) * dens / (dens + 0.2) * (1.0 - wade(wd.water[j], legs)) * (wd.sea_hold(j) < 0.5) as u8 as f32
    };
    let here_v = if dp > 0.01 { plant_val(i) } else { 0.0 };
    let (food_cell, food_v) = if dp > 0.01 && hunger > 0.1 { best_cell_r(wd, c, 1, &plant_val) } else { (i, here_v) };
    let flesh_v = df * s.flesh_energy;

    let p2 = clock();
    prof(5, p1, p2);
    // ---- scores ----
    let mut best = (Act::Wander, Need::Restless, 0.12f32);
    let mut pick = |a: Act, n: Need, v: f32| {
        if v > best.2 {
            best = (a, n, v);
        }
    };
    let rest_v = c.g[G_TIRED] * urg(c.tired) + 2.0 * ramp(1.0 - act_now, 0.5, 0.9);
    pick(Act::Rest, if c.tired > 0.5 { Need::Tired } else { Need::Night }, rest_v);
    pick(Act::Drink, Need::Thirst, c.g[G_THIRST] * urg(thirst) * 2.0);
    let eat_scale = c.g[G_HUNGER] * urg(hunger) * 2.0;
    if dependent {
        // milk comes to it; it stays by its mother
    } else {
        if food_v > 0.0 {
            pick(Act::Graze, Need::Hunger, eat_scale * (food_v / 6.0).min(1.2));
        }
        if let Some((_, d)) = sn.carc {
            // food under its nose is eaten even when not very hungry: a body gorges while it can
            let near = if d < 60.0 { 0.5 } else { 0.0 };
            pick(Act::Scavenge, Need::Hunger, c.g[G_HUNGER] * (urg(hunger) + near * (hunger - 0.05).max(0.0)) * 2.0 * (flesh_v / 6.0).min(1.2) * (1.0 - 0.3 * d / range));
        }
        if let Some((_, sc, _)) = sn.prey {
            pick(Act::Hunt, Need::Hunger, eat_scale * (flesh_v / 6.0).min(1.2) * (sc / 0.15).min(1.1) * ramp(hunger, 0.2, 0.45)); // a fed body does not hunt
        } else if sn.game_n > 0.0 {
            // nothing in sight: follow the trail of the herds
            pick(Act::Hunt, Need::Hunger, eat_scale * (flesh_v / 6.0).min(1.2) * 0.6 * crate::shapes::saturating(sn.game_n, 4.0)); // a lone body leaves a faint trail
        }
    }
    pick(Act::Flee, Need::Fear, c.g[G_FEAR] * fear * 2.5);
    // hungry with nothing to eat in reach: go and look
    if !dependent {
        pick(Act::Wander, Need::Hunger, eat_scale * 0.45 * if sn.game_n > 0.0 || food_v > 0.0 { 0.3 } else { 1.0 }); // a trail or food in reach is better than blind search
    }
    if urge > 0.0 {
        pick(Act::Mate, Need::Breed, c.g[G_BREED] * urge * if sn.mate.is_some() { 1.2 } else { 0.5 });
    }
    if sn.like_n > 0.0 {
        let d = (sq(sn.like_x - c.x) + sq(sn.like_y - c.y)).sqrt();
        pick(Act::Herd, Need::Company, c.g[G_NEAR] * ramp(d, 300.0, 3000.0) * 0.8);
    }
    let kin = if c.mother != 0 { find(wd, c.mother) } else { None };
    if let Some(mk) = kin {
        let m = &wd.animals.list[mk];
        let d = (sq(m.x - c.x) + sq(m.y - c.y)).sqrt();
        pick(Act::Kin, Need::Kin, c.g[G_KIN] * ramp(d, 100.0, 2000.0) * if dependent { 2.5 } else { 0.6 });
    }
    let (act, need, nv) = best;
    c.act = act;
    c.need = need;
    c.need_v = nv;

    let p3 = clock();
    prof(6, p2, p3);
    // ---- doing it ----
    let walk = c.walk(&s);
    let mut cost = 0.0f32; // MJ this hour beyond rest
    let mut active = act != Act::Rest;
    match act {
        Act::Rest => {
            // a body that likes cover moves to the best cover close by
            if c.g[G_COVER] > 0.3 {
                let (j, v) = best_cell(wd, c, range.min(1500.0), &|j| cover(wd, j));
                if j != i && v > cover(wd, i) + 0.2 {
                    let (tx, ty) = centre(wd, j);
                    cost += go(wd, c, tx, ty, walk * 0.5);
                    active = true;
                }
            }
        }
        Act::Drink => {
            let (w, frozen) = drinkable(wd, i);
            if w > 0.0 {
                let want = (wcap - c.water).max(0.0).min(0.2 * c.mass as f64 * w as f64);
                let v = want * sf / 1000.0; // m3 for the whole group
                let before = wd.water[i];
                wd.water[i] = (before as f64 - v / ca).max(0.0) as f32;
                let took = (before - wd.water[i]) as f64 * ca; // m3
                rec(wd, F_DRINK, i, took);
                c.water += took * 1000.0 / sf;
                if frozen {
                    cost += 0.334 * (took * 1000.0 / sf) as f32; // melting snow or ice
                }
                c.drink_x = c.x;
                c.drink_y = c.y;
            } else {
                let (j, v) = best_cell_r(wd, c, if thirst > 0.4 { 4 } else { 2 }, &|j| drinkable(wd, j).0 / (1.0 + dist_to(wd, c, j) / 4000.0));
                let (tx, ty) = if v > 0.0 {
                    near_point(wd, c, j)
                } else if c.drink_x.is_finite() {
                    (c.drink_x, c.drink_y)
                } else {
                    // no water known: go downhill, where water gathers
                    let (j, _) = best_cell(wd, c, wd.cell_m * 2.0, &|j| -wd.height[j] - if wd.sea_hold(j) >= 0.5 { 1e9 } else { 0.0 });
                    centre(wd, j)
                };
                cost += go(wd, c, tx, ty, walk);
            }
        }
        Act::Graze => {
            if food_cell != i && here_v < 0.6 * food_v {
                let (tx, ty) = centre(wd, food_cell);
                cost += go(wd, c, tx, ty, walk * 0.7);
            } else {
                let gut = s.gut_size * quarter_power(c.mass, 3) / 10.0; // kg an hour while feeding
                let (e, def) = plants::edible(wd, i);
                let dens = (e / ca) as f32;
                let val = dp * s.plant_energy * (1.0 - s.defence_eff * def);
                let room = ((fat - c.energy) / val.max(0.01)).max(0.0);
                let kg = (gut * dens / (dens + 0.2)).min(room);
                if kg > 0.0 {
                    let (took, nut) = plants::graze(wd, i, kg as f64 * sf);
                    c.energy += val * (took / sf) as f32;
                    c.nut += nut / sf;
                }
                // drift a little while feeding
                let a = rnd(7) * 6.2832;
                let (tx, ty) = (c.x + cos_t(a) * 400.0, c.y + sin_t(a) * 400.0);
                cost += go(wd, c, tx, ty, 300.0);
            }
        }
        Act::Scavenge => {
            if let Some((q, d)) = sn.carc {
                let (tx, ty) = (wd.animals.carcs[q].x, wd.animals.carcs[q].y);
                if d > 60.0 {
                    cost += go(wd, c, tx, ty, walk);
                }
                let d2 = (sq(tx - c.x) + sq(ty - c.y)).sqrt();
                if d2 <= 60.0 {
                    eat_flesh(wd, c, q, fat, flesh_v);
                }
            }
        }
        Act::Hunt => {
            if sn.prey.is_none() {
                cost += go(wd, c, sn.game_x, sn.game_y, walk * 0.8);
            }
            if let Some((j, _, _)) = sn.prey {
                let (tx, ty) = (wd.animals.list[j].x, wd.animals.list[j].y);
                cost += go(wd, c, tx, ty, walk);
                let d = (sq(tx - c.x) + sq(ty - c.y)).sqrt();
                let burst = walk * s.run_speed * 0.1;
                if d <= burst + 50.0 && wd.animals.list[j].alive {
                    cost += go(wd, c, tx, ty, burst);
                    cost += attack(wd, c, j, now, rnd(11), rnd(12));
                }
            }
        }
        Act::Flee => {
            let (dx, dy) = (c.x - fx, c.y - fy);
            let d = (dx * dx + dy * dy).sqrt().max(1.0);
            let run = walk * s.run_speed * 0.3;
            cost += go(wd, c, c.x + dx / d * run, c.y + dy / d * run, run);
        }
        Act::Mate => {
            if let Some((j, d)) = sn.mate {
                let (tx, ty) = (wd.animals.list[j].x, wd.animals.list[j].y);
                cost += go(wd, c, tx, ty, walk);
                if d <= walk + 100.0 {
                    let o = &wd.animals.list[j];
                    let o_fat = o.fat_cap(&s);
                    let o_urge = condition(o.energy / o_fat) * o.g[G_BREED];
                    let gd = gene_distance(&c.g, &o.g) / s.mate_like;
                    let like = 1.0 / (1.0 + gd * gd * gd * gd); // falls steeply: unlike bodies hardly ever have young together
                    if rnd(13) < like * o_urge.min(1.0) {
                        let (mother, father) = if c.sex == 0 { (None, j) } else { (Some(j), usize::MAX) };
                        match mother {
                            None => conceive(&s, c, &wd.animals.list[father].g.clone(), wd.animals.list[father].id),
                            Some(mj) => {
                                let (g, id) = (c.g, c.id);
                                let mut m = std::mem::take(&mut wd.animals.list[mj]);
                                conceive(&s, &mut m, &g, id);
                                wd.animals.list[mj] = m;
                            }
                        }
                    }
                }
            } else {
                wander(wd, c, walk, &mut cost, rnd(14));
            }
        }
        Act::Herd => {
            cost += go(wd, c, sn.like_x, sn.like_y, walk * 0.6);
        }
        Act::Kin => {
            if let Some(mk) = kin {
                let (tx, ty) = (wd.animals.list[mk].x, wd.animals.list[mk].y);
                cost += go(wd, c, tx, ty, walk);
            }
        }
        Act::Wander => wander(wd, c, walk, &mut cost, rnd(14)),
    }
    if !c.alive {
        return;
    }

    let p4 = clock();
    prof(7, p3, p4);
    // ---- the body's hour ----
    let i = cell_of(wd, c.x, c.y);
    let rest = c.rest_day(&s) / 24.0;
    let mut use_e = rest * if active { 1.3 } else { 1.0 } + cost;
    // cold and heat: by the gap between the air and what the coat suits; less for large bodies
    let cov = cover(wd, i);
    let mut t = air_at(wd, i, now) + c.g[G_COLOUR] * light * s.sun_coat;
    if !active {
        t += 3.0 * cov * c.g[G_COVER].min(1.0);
    }
    let lo = s.comfort - s.coat_warm * c.g[G_COAT];
    let hi = s.comfort + 14.0 - s.coat_warm * s.coat_hot * c.g[G_COAT];
    let surf = c.cb * c.cb;
    let cold = (lo - t).max(0.0);
    let hot = (t - hi).max(0.0);
    // a thick coat lowers the cold it lets in, and the point at which it starts
    let thermo = s.thermo_cost * surf * cold / (1.0 + 2.0 * c.g[G_COAT]) / 24.0;
    let can = (s.thermo_max - 1.0) * rest;
    if thermo > can {
        c.stress += (thermo / can.max(1e-6) - 1.0) * 0.08;
    }
    use_e += thermo.min(can);
    // water lost: by size, more in heat and when working
    let mut wl = s.water_loss * quarter_power(c.mass, 3) / 24.0 * (1.0 + s.heat_water * hot) * if active { 1.3 } else { 1.0 };
    if hot > 12.0 {
        c.stress += (hot - 12.0) * 0.01;
        wl *= 1.5;
    }
    if cold <= 0.0 && hot <= 12.0 {
        c.stress = (c.stress - 0.05).max(0.0);
    }
    let wl = (wl as f64).min(c.water.max(0.0));
    if wl > 0.0 {
        let v = wl * sf / 1000.0;
        c.water -= wl;
        wd.vapor[i] = (wd.vapor[i] as f64 + v / ca) as f32;
        rec(wd, F_BREATH, i, v);
    }
    // tiredness
    if active {
        c.tired = (c.tired + 1.0 / 16.0).min(1.5);
    } else {
        c.tired = (c.tired - 1.0 / 8.0).max(0.0);
    }
    c.injury = (c.injury - s.heal / 24.0).max(0.0);

    // feeding young from its own store
    if !c.weaned {
        suckle(wd, c, s);
    }
    // growing
    let adult = c.g[G_MASS];
    if c.mass < adult && c.energy > 0.3 * fat {
        let dm = (s.grow_rate * quarter_power(c.mass, 3) * (1.0 - c.mass / adult) / 24.0).min(adult - c.mass);
        let need_n = ((c.mass + dm) * s.body_nutr) as f64;
        if dm > 0.0 && c.nut >= need_n {
            c.mass += dm;
            c.cb = cbrt(c.mass);
            use_e += dm * s.tissue_energy;
        }
    }
    // carrying young
    if c.preg > 0 {
        let n = (c.g[G_YOUNG]).floor().max(1.0);
        use_e += 1.5 * n * c.g[G_BSIZE] * adult * s.tissue_energy / gest_hours(&s, adult);
        c.preg -= 1;
        if c.preg == 0 {
            give_birth(wd, c, now, &s, rnd(20));
        }
    }
    if c.id == DEBUG.load(std::sync::atomic::Ordering::Relaxed) {
        let (e, _) = plants::edible(wd, i);
        eprintln!("h{} {:?} {:?} E {:.1}/{:.0} W {:.1}/{:.1} use {:.2} (rest {:.2} move {:.2} thermo {:.2} t {:.1} lo {:.1}) food here {:.2} kg/m2 bio {:.2} here_v {:.2} best_v {:.2} water {:.3}", now, act, need, c.energy, fat, c.water, wcap, use_e, rest, cost, thermo, t, lo, e / ca, wd.bio[i], here_v, food_v, wd.water[i]);
    }
    c.energy -= use_e;
    // dung: what the body does not hold
    let keep = (c.mass * s.body_nutr) as f64 * 1.1;
    if c.nut > keep {
        let d = c.nut - keep;
        c.nut = keep;
        to_soil(wd, i, d * sf, F_DUNG);
    }
    if !c.weaned && c.mass >= s.wean_share * adult {
        c.weaned = true;
        wd.animals.facts.push((now, Fact::Weaned { id: c.id }, c.x, c.y));
    }

    prof(8, p4, clock());
    // ---- death ----
    let age_d = c.age_hours(now) as f32 / 24.0;
    let r = age_d / life_days(&s, adult);
    let r2 = r * r;
    let r8 = r2 * r2 * r2 * r2;
    if c.energy <= 0.0 {
        die(wd, c, Cause::Hunger, 0, now);
    } else if c.water <= 0.0 {
        die(wd, c, Cause::Thirst, 0, now);
    } else if c.stress >= 1.0 {
        die(wd, c, if cold > 0.0 { Cause::Cold } else { Cause::Heat }, 0, now);
    } else if c.injury >= 1.0 {
        die(wd, c, Cause::Wounds, 0, now);
    } else if rnd(30) < s.age_hazard * r8 / 24.0 {
        die(wd, c, Cause::Age, 0, now);
    }
}

fn wander(wd: &mut World, c: &mut Creature, walk: f32, cost: &mut f32, r: f32) {
    // keep roughly the same heading, turning a little each hour
    let a = (r - 0.5) * 1.6;
    let (ca_, sa) = (cos_t(a), sin_t(a));
    let (hx, hy) = (c.hx * ca_ - c.hy * sa, c.hx * sa + c.hy * ca_);
    let n = (hx * hx + hy * hy).sqrt().max(1e-6);
    let (hx, hy) = (hx / n, hy / n);
    let d = walk * 0.5;
    let before = (c.x, c.y);
    // it does not wander into water deeper than its legs: it turns back instead
    let ahead = cell_of(wd, c.x + hx * d, c.y + hy * d);
    if wade(wd.water[ahead], c.leg_height()) > 0.5 && ahead != cell_of(wd, c.x, c.y) {
        c.hx = -hx;
        c.hy = -hy;
        return;
    }
    *cost += go(wd, c, c.x + hx * d, c.y + hy * d, d);
    if (c.x, c.y) == before {
        // blocked by the sea: turn round
        c.hx = -hx;
        c.hy = -hy;
    }
}

fn gest_hours(s: &crate::settings::Settings, adult: f32) -> f32 {
    s.gestation * quarter_power(adult, 1) * 24.0
}

fn conceive(s: &crate::settings::Settings, m: &mut Creature, sire: &[f32; NG], sire_id: u32) {
    if m.preg > 0 {
        return;
    }
    m.preg = gest_hours(s, m.g[G_MASS]).max(1.0) as u32;
    m.sire = Some(Box::new(*sire));
    m.sire_id = sire_id;
}

fn give_birth(wd: &mut World, m: &mut Creature, now: u64, s: &crate::settings::Settings, r: f32) {
    let sire = m.sire.take().map(|b| *b).unwrap_or(m.g);
    let n = (m.g[G_YOUNG] + r).floor().max(1.0) as u32;
    let mut born = 0;
    for b in 0..n {
        let bm = m.g[G_BSIZE] * m.g[G_MASS];
        let need_n = (bm * s.body_nutr) as f64;
        let need_w = (0.8 * s.water_store * bm) as f64;
        let need_e = 0.5 * s.fat_store * bm;
        // a mother who cannot spare the body loses the young
        if m.nut - need_n < (m.mass * s.body_nutr) as f64 * 0.7 || m.energy < need_e * 2.0 || m.water < need_w * 2.0 {
            break;
        }
        let id = wd.animals.next_id;
        wd.animals.next_id += 1;
        let mut g = [0.0; NG];
        for k in 0..NG {
            g[k] = if randf(wd.seed, Purpose::AnimalGenes, id as u64, 100 + k as u64, b as u64) < 0.5 { m.g[k] } else { sire[k] };
        }
        mutate(wd, &mut g, id, 1.0);
        m.nut -= need_n;
        m.water -= need_w;
        m.energy -= need_e;
        let ang = randf(wd.seed, Purpose::Animal, id as u64, now, 1) * 6.2832;
        let c = Creature {
            id,
            x: m.x,
            y: m.y,
            px: m.x,
            py: m.y,
            born: now as i64,
            sex: (randf(wd.seed, Purpose::Animal, id as u64, now, 2) < 0.5) as u8,
            mother: m.id,
            father: m.sire_id,
            line: m.line,
            g,
            mass: bm,
            cb: cbrt(bm),
            energy: need_e,
            water: need_w,
            nut: need_n,
            hx: cos_t(ang),
            hy: sin_t(ang),
            drink_x: m.drink_x,
            drink_y: m.drink_y,
            alive: true,
            ..Default::default()
        };
        wd.animals.facts.push((now, Fact::Born { id, mother: m.id }, m.x, m.y));
        wd.animals.list.push(c);
        born += 1;
    }
    if born > 0 {
        m.litters += 1;
        wd.animals.facts.push((now, Fact::GaveBirth { mother: m.id, n: born }, m.x, m.y));
    }
}

/// An unweaned young near its mother feeds from her store.
fn suckle(wd: &mut World, y: &mut Creature, s: &crate::settings::Settings) {
    let Some(mk) = find(wd, y.mother) else { return };
    let m = &mut wd.animals.list[mk];
    let fat_m = s.fat_store * m.mass;
    if sq(y.x - m.x) + sq(y.y - m.y) > 1000.0 * 1000.0 || m.energy < 0.2 * fat_m {
        return;
    }
    let y_fat = s.fat_store * y.mass;
    let want = (0.9 * y_fat - y.energy).max(0.0).min(y.rest_day(s) / 6.0 + s.tissue_energy * s.grow_rate * quarter_power(y.mass, 3) / 24.0);
    let give = want.min(m.energy - 0.2 * fat_m);
    if give <= 0.0 {
        return;
    }
    m.energy -= give / s.milk_eff;
    // milk carries nutrients and water too
    let dn = ((y.mass * s.body_nutr) as f64 * 1.05 - y.nut).max(0.0).min(m.nut * 0.01);
    let wcap = (s.water_store * y.mass) as f64;
    let dw = (wcap - y.water).max(0.0).min(m.water * 0.05);
    m.nut -= dn;
    m.water -= dw;
    y.energy += give;
    y.nut += dn;
    y.water += dw;
}

fn eat_flesh(wd: &mut World, c: &mut Creature, q: usize, fat: f32, val: f32) {
    let s = &wd.set;
    let sf = s.stand_for as f64;
    let gut = s.gut_size * quarter_power(c.mass, 3); // gorging: up to a day's fill in an hour
    let room = ((fat - c.energy) / val.max(0.01)).max(0.0);
    let k = &mut wd.animals.carcs[q];
    let kg = gut.min(room).min(k.flesh);
    if kg <= 0.0 {
        return;
    }
    let dn = k.nut * (kg / k.flesh) as f64;
    k.flesh -= kg;
    k.nut -= dn;
    let (x, y) = (k.x, k.y);
    c.energy += kg * val;
    c.nut += dn;
    let i = cell_of(wd, x, y);
    rec(wd, F_SCAVENGE, i, dn * sf);
}

/// An attack: caught by speed, won by weight and weapons. A failed attack may wound the attacker.
fn attack(wd: &mut World, c: &mut Creature, j: usize, now: u64, r1: f32, r2: f32) -> f32 {
    let s = wd.set.clone();
    let (prey_str, prey_run, cov, prey_bite, aware) = {
        let o = &wd.animals.list[j];
        (o.strength(), o.walk(&s) * s.run_speed, if o.act == Act::Rest { cover(wd, cell_of(wd, o.x, o.y)) } else { 0.0 }, o.g[G_BITE], o.act == Act::Flee)
    };
    let my_str = c.strength();
    let my_run = c.walk(&s) * s.run_speed;
    // a prey that has not seen it coming is caught more easily
    let run = my_run * my_run / (my_run * my_run + prey_run * prey_run);
    let p_catch = if aware { run } else { 0.5 + 0.5 * run } * (1.0 - 0.4 * cov);
    let p_over = my_str / (my_str + prey_str);
    let cost = 0.02 * c.rest_day(&s);
    if r1 < p_catch * p_over {
        let mut o = std::mem::take(&mut wd.animals.list[j]);
        die(wd, &mut o, Cause::Killed, c.id, now);
        wd.animals.list[j] = o;
        c.kills += 1;
        wd.animals.facts.push((now, Fact::Kill { hunter: c.id, prey: wd.animals.list[j].id }, c.x, c.y));
        let q = wd.animals.carcs.len() - 1;
        let fat = c.fat_cap(&s);
        eat_flesh(wd, c, q, fat, dig_flesh(&c.g) * s.flesh_energy);
    } else if r2 < s.hunt_injury * (0.3 + prey_bite) * prey_str / (my_str + prey_str) {
        c.injury += 0.15 + 0.4 * prey_str / (my_str + prey_str);
        if c.injury >= 1.0 {
            die(wd, c, Cause::Wounds, wd.animals.list[j].id, now);
        }
    }
    cost
}

/// Counts of creatures by the observer's two words: plant-eaters (gut under 0.5) and hunters.
pub fn counts(wd: &World) -> (usize, usize) {
    let mut p = 0;
    let mut f = 0;
    for c in wd.animals.list.iter().filter(|c| c.alive) {
        if c.g[G_GUT] < 0.5 {
            p += 1;
        } else {
            f += 1;
        }
    }
    (p, f)
}

#[inline]
fn sq(x: f32) -> f32 {
    x * x
}

/// Sine from a rational formula (Bhaskara's), so turning is the same on every machine.
pub fn sin_t(a: f32) -> f32 {
    const PI: f32 = 3.14159265;
    let mut x = a % (2.0 * PI);
    if x < -PI {
        x += 2.0 * PI;
    } else if x > PI {
        x -= 2.0 * PI;
    }
    let (sg, x) = if x < 0.0 { (-1.0, -x) } else { (1.0, x) };
    sg * 16.0 * x * (PI - x) / (5.0 * PI * PI - 4.0 * x * (PI - x))
}
pub fn cos_t(a: f32) -> f32 {
    sin_t(a + 1.5707963)
}

/// A creature whose every hour is printed (0: none). For diagnosis only; no rule reads it.
pub static DEBUG: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
