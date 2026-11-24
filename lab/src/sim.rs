//! The one door between the lab and the world engine. Everything else in the lab goes through this
//! file, so moving the lab onto a new engine means rewriting this file and nothing else.
//!
//! Lab controls (no rain, fixed temperature, held wind, lab rain) are applied here, between the
//! engine's own steps, by overwriting state. They never change a rule. Each one is labelled where
//! it is used, and every amount of water or nutrient the lab adds or removes is booked separately
//! so the engine's own books can still be checked.

use fickle_core::brush::{self, Tool};
use fickle_core::gen::{new_world, Options};
use fickle_core::observe;
use fickle_core::plants::{HEIGHT, M_OPT, NC};
use fickle_core::render::{self, Lens};
use fickle_core::world::{Ledger, MATERIALS, YEAR};
use fickle_core::{Dials, World};

/// Days in a year.
pub const DAYS_PER_YEAR: u64 = YEAR;

/// Below this temperature standing water counts as ice.
pub const FREEZE: f64 = fickle_core::flows::FREEZE as f64;

/// The dials.
#[derive(Clone, Debug)]
pub struct Settings {
    pub sun: f32,
    pub radiation: f32,
    pub oxygen: f32,
    pub sea: f32,
    pub tilt: f32,
}

impl Default for Settings {
    fn default() -> Self {
        let d = Dials::default();
        Settings { sun: d.sun, radiation: d.radiation, oxygen: d.oxygen, sea: d.sea, tilt: d.tilt }
    }
}

impl Settings {
    pub fn get(&self, k: &str) -> f32 {
        match k {
            "sun" => self.sun,
            "radiation" => self.radiation,
            "oxygen" => self.oxygen,
            "sea" => self.sea,
            "tilt" => self.tilt,
            _ => panic!("no dial {}", k),
        }
    }
    pub fn set(&mut self, k: &str, v: f32) {
        match k {
            "sun" => self.sun = v,
            "radiation" => self.radiation = v,
            "oxygen" => self.oxygen = v,
            "sea" => self.sea = v,
            "tilt" => self.tilt = v,
            _ => panic!("no dial {}", k),
        }
    }
    pub fn flags(&self) -> String {
        format!("--sun {} --radiation {} --oxygen {} --sea {} --tilt {}", self.sun, self.radiation, self.oxygen, self.sea, self.tilt)
    }
    fn dials(&self) -> Dials {
        Dials { sun: self.sun, radiation: self.radiation, oxygen: self.oxygen, sea: self.sea, tilt: self.tilt }
    }
}

pub const DIALS: [&str; 5] = ["sun", "radiation", "oxygen", "sea", "tilt"];

/// Controls the lab applies on top of the engine. All off by default.
#[derive(Clone, Debug, Default)]
pub struct Controls {
    /// LAB: water in the air is set to zero at the start of every day, the wind is stilled, and any
    /// rain that still forms (sea air blowing in at the map edge) is taken out right after the air
    /// step. Evaporation still happens and is measured in `evaporated`.
    pub no_rain: bool,
    /// LAB: every cell's temperature is overwritten with this value at the start of the day and
    /// again after the engine's heat step (before evaporation and plants read it).
    pub fixed_temp: Option<f32>,
    /// LAB: the wind is reset to the prevailing wind before every step.
    pub hold_wind: bool,
    /// LAB: this depth of water is added to every non-edge cell each day and recorded as rain
    /// (so fire sees it as rain).
    pub lab_rain: f32,
}

/// Totals of the world at this moment.
#[derive(Clone, Debug, Default)]
pub struct Totals {
    /// Standing water (liquid or frozen) on cells whose ground is at or above sea level.
    pub standing_land: f64,
    /// Standing water everywhere, sea included.
    pub standing_all: f64,
    /// Frozen standing water on land.
    pub ice_land: f64,
    /// Water held in the soil, as a depth summed over cells.
    pub soil: f64,
    pub vapour: f64,
    pub nutr_soil: f64,
    pub nutr_living: f64,
    pub plant_mass: f64,
    pub burning: usize,
    pub burnt_ever: u64,
    pub mutations: u64,
    /// (total now − (total at opening + engine flux + lab flux)) / total now.
    pub books_water: f64,
    pub books_nutr: f64,
}

/// One plant kind, as the observer sees it.
#[derive(Clone, Debug)]
pub struct Kind {
    pub id: usize,
    /// The founder kind this one descends from (follows parent links; slots can be reused, so this
    /// is approximate for old lines).
    pub root: usize,
    pub form: &'static str,
    pub name: String,
    pub tall: bool,
    pub wants_wet: f32,
    pub cells: u32,
}

pub struct Sim {
    wd: World,
    pub ctl: Controls,
    /// Net water the lab put in (positive) or took out (negative), including lab rain and vapour removal.
    pub lab_water: f64,
    pub lab_nutr: f64,
    /// Water removed by the lab's no-rain control (what evaporated or blew in that day).
    pub lab_vapour_removed: f64,
    /// Water taken out by the sea edge rule, by side of the map (left, right, top, bottom) and by
    /// cells held as sea inside the map. Positive means water left the land.
    pub edge_out: [f64; 5],
    /// Rain that fell on the last day the air step ran, total over the map, and the field.
    pub rain_today: f64,
    pub rain_field_today: Vec<f32>,
    pub rain_total: f64,
    rain_prev: Vec<f32>,
    /// Water moved off the ground into the air (standing water and soil, plants' breathing included).
    pub evaporated: f64,
    /// Rain that formed under the no-rain control and was taken out by the lab.
    pub lab_rain_removed: f64,
    /// Change in each cell's water made by the flow rule alone on the last day.
    pub flow_change: Vec<f32>,
    flow_prev: Vec<f32>,
    /// When set, the land water budget below is kept (costs a few passes over the map per day).
    pub trace_land: bool,
    pub rain_land: f64,
    pub soaked_land: f64,
    pub evaporated_land: f64,
}

fn mk(wd: World) -> Sim {
    let n = wd.w * wd.h;
    let mut s = Sim {
        wd,
        ctl: Controls::default(),
        lab_water: 0.0,
        lab_nutr: 0.0,
        lab_vapour_removed: 0.0,
        edge_out: [0.0; 5],
        rain_today: 0.0,
        rain_field_today: vec![0.0; n],
        rain_total: 0.0,
        rain_prev: vec![0.0; n],
        evaporated: 0.0,
        lab_rain_removed: 0.0,
        flow_change: vec![0.0; n],
        flow_prev: vec![0.0; n],
        trace_land: false,
        rain_land: 0.0,
        soaked_land: 0.0,
        evaporated_land: 0.0,
    };
    s.open_books();
    s
}

impl Sim {
    /// A world from the engine's own generator.
    pub fn generated(w: usize, h: usize, seed: u64, s: &Settings, bare: bool) -> Sim {
        mk(new_world(Options { w, h, seed, dials: s.dials(), bare, spin_up: 720 }))
    }

    /// A blank bench world: flat ground at `base`, soil everywhere, latitude 0.6, dry air, no
    /// plants (the founder kinds are in the table, ready to plant). Set the fields afterwards.
    pub fn blank(w: usize, h: usize, seed: u64, s: &Settings, base: f32) -> Sim {
        let mut wd = new_world(Options { w, h, seed, dials: s.dials(), bare: true, spin_up: 0 });
        let n = w * h;
        for i in 0..n {
            wd.height[i] = base;
            wd.water[i] = 0.0;
            wd.mat[i] = 0;
            wd.lat[i] = 0.6;
            wd.moist[i] = 0.0;
            wd.nutr[i] = MATERIALS[0].fertile;
            wd.vapor[i] = 0.0;
            wd.rain[i] = 0.0;
            wd.plant[i] = 0;
            wd.bio[i] = 0.0;
        }
        let season = wd.season();
        for i in 0..n {
            wd.heat[i] = wd.equilibrium(i, season);
        }
        mk(wd)
    }

    pub fn w(&self) -> usize {
        self.wd.w
    }
    pub fn h(&self) -> usize {
        self.wd.h
    }
    pub fn day(&self) -> u64 {
        self.wd.tick
    }
    pub fn sea_level(&self) -> f64 {
        self.wd.dials.sea as f64
    }
    /// Cells burning now (cheap).
    pub fn burning(&self) -> usize {
        self.wd.burning.len()
    }
    pub fn burnt_ever(&self) -> u64 {
        self.wd.ledger.burnt
    }
    pub fn seed(&self) -> u64 {
        self.wd.seed
    }
    pub fn prevailing_wind(&self) -> (f32, f32) {
        self.wd.prevailing
    }

    /// Start the books from the present state. Call after a setup has written fields.
    pub fn open_books(&mut self) {
        self.wd.ledger = Ledger { burnt: self.wd.ledger.burnt, mutations: self.wd.ledger.mutations, ..Ledger::default() };
        self.wd.ledger.water0 = observe::total_water(&self.wd);
        self.wd.ledger.nutr0 = observe::total_nutr(&self.wd);
        self.lab_water = 0.0;
        self.lab_nutr = 0.0;
        self.lab_vapour_removed = 0.0;
        self.edge_out = [0.0; 5];
        self.rain_total = 0.0;
        self.evaporated = 0.0;
        self.lab_rain_removed = 0.0;
    }

    fn fix_temp(&mut self) {
        if let Some(t) = self.ctl.fixed_temp {
            for v in self.wd.heat.iter_mut() {
                *v = t;
            }
        }
    }

    fn zero_vapour(&mut self) {
        let mut sum = 0.0f64;
        for v in self.wd.vapor.iter_mut() {
            sum += *v as f64;
            *v = 0.0;
        }
        self.lab_vapour_removed += sum;
        self.lab_water -= sum;
        self.wd.wind = (0.0, 0.0);
    }

    /// What the sea edge rule is about to take out, by side.
    fn book_edges(&mut self) {
        let (w, h) = (self.wd.w, self.wd.h);
        let sea = self.wd.dials.sea;
        for i in 0..w * h {
            let (x, y) = (i % w, i / w);
            let edge = x == 0 || y == 0 || x == w - 1 || y == h - 1;
            if !edge && self.wd.height[i] >= sea - 0.004 {
                continue;
            }
            let want = (sea - self.wd.height[i]).max(0.0);
            let out = (self.wd.water[i] - want) as f64;
            let side = if x == 0 {
                0
            } else if x == w - 1 {
                1
            } else if y == 0 {
                2
            } else if y == h - 1 {
                3
            } else {
                4
            };
            self.edge_out[side] += out;
        }
    }

    /// Standing plus soil water on cells that are not sea and not the map edge.
    pub fn ground_water_land(&self) -> f64 {
        let wd = &self.wd;
        let sea = wd.dials.sea;
        let mut t = 0.0f64;
        for i in 0..wd.w * wd.h {
            if wd.height[i] >= sea - 0.004 && !wd.is_edge(i) {
                t += wd.water[i] as f64 + (wd.moist[i] * MATERIALS[wd.mat[i] as usize].hold) as f64;
            }
        }
        t
    }
    fn soil_land(&self) -> f64 {
        let wd = &self.wd;
        let sea = wd.dials.sea;
        let mut t = 0.0f64;
        for i in 0..wd.w * wd.h {
            if wd.height[i] >= sea - 0.004 && !wd.is_edge(i) {
                t += (wd.moist[i] * MATERIALS[wd.mat[i] as usize].hold) as f64;
            }
        }
        t
    }

    fn ground_water(&self) -> f64 {
        let wd = &self.wd;
        let mut t = 0.0f64;
        for i in 0..wd.w * wd.h {
            t += wd.water[i] as f64 + (wd.moist[i] * MATERIALS[wd.mat[i] as usize].hold) as f64;
        }
        t
    }

    /// Advance one day. This runs the engine's own steps in the same order as `World::step`
    /// (checked by the bench experiment engine-match) and applies the lab controls between them.
    /// It also records the change made by the flow rule alone, the rain that fell, and evaporation.
    pub fn step_day(&mut self) {
        self.book_edges();
        if self.ctl.hold_wind {
            self.wd.wind = self.wd.prevailing;
        }
        if self.ctl.no_rain {
            self.zero_vapour();
        }
        self.fix_temp();
        if self.ctl.lab_rain > 0.0 {
            let r = self.ctl.lab_rain;
            let mut add = 0.0f64;
            for i in 0..self.wd.w * self.wd.h {
                if !self.wd.is_edge(i) {
                    self.wd.water[i] += r;
                    self.wd.rain[i] += r;
                    add += r as f64;
                }
            }
            self.lab_water += add;
        }
        fickle_core::flows::sea_edge(&mut self.wd);
        self.flow_prev.copy_from_slice(&self.wd.water);
        fickle_core::flows::water(&mut self.wd);
        for i in 0..self.wd.w * self.wd.h {
            self.flow_change[i] = self.wd.water[i] - self.flow_prev[i];
        }
        self.rain_today = 0.0;
        if self.wd.tick % 2 == 0 {
            fickle_core::flows::heat(&mut self.wd);
            if let Some(t) = self.ctl.fixed_temp {
                for v in self.wd.heat.iter_mut() {
                    *v = t;
                }
            }
            if self.ctl.hold_wind {
                self.wd.wind = self.wd.prevailing;
            }
            self.rain_prev.copy_from_slice(&self.wd.rain);
            let s0 = self.ground_water();
            let l0 = if self.trace_land { self.ground_water_land() } else { 0.0 };
            fickle_core::flows::air(&mut self.wd);
            let s1 = self.ground_water();
            if self.trace_land {
                let l1 = self.ground_water_land();
                let sea = self.wd.dials.sea;
                let mut fell_land = 0.0f64;
                for i in 0..self.wd.w * self.wd.h {
                    if self.wd.height[i] >= sea - 0.004 && !self.wd.is_edge(i) {
                        fell_land += (self.wd.rain[i] - 0.9 * self.rain_prev[i]).max(0.0) as f64;
                    }
                }
                self.rain_land += fell_land;
                self.evaporated_land += l0 - l1 + fell_land;
            }
            let mut fell = 0.0f64;
            let mut removed = 0.0f64;
            for i in 0..self.wd.w * self.wd.h {
                let f = (self.wd.rain[i] - 0.9 * self.rain_prev[i]).max(0.0);
                self.rain_field_today[i] = f;
                fell += f as f64;
                if self.ctl.no_rain && f > 0.0 {
                    // LAB: rain that formed anyway (sea air blowing in at the map edge) is taken out.
                    let take = f.min(self.wd.water[i]);
                    self.wd.water[i] -= take;
                    self.wd.rain[i] -= take;
                    removed += take as f64;
                }
            }
            self.evaporated += s0 - s1 + fell;
            self.lab_water -= removed;
            self.lab_rain_removed += removed;
            self.rain_today = fell;
            self.rain_total += fell;
        } else {
            for v in self.rain_field_today.iter_mut() {
                *v = 0.0;
            }
        }
        fickle_core::plants::fire(&mut self.wd);
        let g0 = if self.trace_land { self.soil_land() } else { 0.0 };
        fickle_core::plants::grow(&mut self.wd);
        if self.trace_land {
            // Only the soil step changes soil water inside grow; seeping between cells conserves it,
            // so this is what soaked in today (on land, not counting the map edge).
            self.soaked_land += self.soil_land() - g0;
        }
        self.wd.tick += 1;
        if self.ctl.no_rain {
            self.wd.wind = (0.0, 0.0);
        }
    }

    pub fn step(&mut self, days: u64) {
        for _ in 0..days {
            self.step_day();
        }
    }

    /// Names of the per-cell fields `read` understands.
    pub const FIELDS: [&'static str; 17] =
        ["height", "water", "heat", "moist", "soilwater", "nutr", "vapour", "rain", "bio", "burn", "char", "fires", "lat", "mat", "plant", "tall", "wants_wet"];

    /// Read any per-cell field by name, as f64.
    pub fn read(&self, name: &str) -> Vec<f64> {
        let wd = &self.wd;
        let n = wd.w * wd.h;
        let f32s = |v: &Vec<f32>| v.iter().map(|x| *x as f64).collect::<Vec<f64>>();
        match name {
            "height" => f32s(&wd.height),
            "water" => f32s(&wd.water),
            "heat" => f32s(&wd.heat),
            "moist" => f32s(&wd.moist),
            "soilwater" => (0..n).map(|i| (wd.moist[i] * MATERIALS[wd.mat[i] as usize].hold) as f64).collect(),
            "nutr" => f32s(&wd.nutr),
            "vapour" => f32s(&wd.vapor),
            "rain" => f32s(&wd.rain),
            "rain_today" => f32s(&self.rain_field_today),
            "flow_change" => f32s(&self.flow_change),
            "bio" => f32s(&wd.bio),
            "burn" => f32s(&wd.burn),
            "char" => f32s(&wd.char),
            "fires" => wd.fires.iter().map(|x| *x as f64).collect(),
            "lat" => f32s(&wd.lat),
            "mat" => wd.mat.iter().map(|x| *x as f64).collect(),
            "plant" => wd.plant.iter().map(|x| *x as f64).collect(),
            "tall" => wd.plant.iter().map(|p| if *p != 0 && wd.species[*p as usize].g[HEIGHT] > 0.6 { 1.0 } else { 0.0 }).collect(),
            "wants_wet" => wd.plant.iter().map(|p| if *p != 0 { wd.species[*p as usize].g[M_OPT] as f64 } else { 0.0 }).collect(),
            _ => panic!("no field {}", name),
        }
    }

    /// Write a per-cell field by name. Water, soil water, vapour, nutrients and plant mass written
    /// here are booked as lab flux.
    pub fn write(&mut self, name: &str, v: &[f64]) {
        let n = self.wd.w * self.wd.h;
        assert_eq!(v.len(), n);
        for i in 0..n {
            self.set(name, i, v[i]);
        }
    }

    pub fn set(&mut self, name: &str, i: usize, v: f64) {
        let wd = &mut self.wd;
        let x = v as f32;
        match name {
            "height" => wd.height[i] = x,
            "water" => {
                self.lab_water += (x - wd.water[i]) as f64;
                wd.water[i] = x;
            }
            "heat" => wd.heat[i] = x,
            "moist" => {
                let hold = MATERIALS[wd.mat[i] as usize].hold;
                self.lab_water += ((x - wd.moist[i]) * hold) as f64;
                wd.moist[i] = x;
            }
            "nutr" => {
                self.lab_nutr += (x - wd.nutr[i]) as f64;
                wd.nutr[i] = x;
            }
            "vapour" => {
                self.lab_water += (x - wd.vapor[i]) as f64;
                wd.vapor[i] = x;
            }
            "lat" => wd.lat[i] = x,
            "mat" => {
                // Keep the same share of fullness; book the change in held water.
                let old = MATERIALS[wd.mat[i] as usize].hold;
                let m = (v as usize).min(MATERIALS.len() - 1);
                let new = MATERIALS[m].hold;
                self.lab_water += (wd.moist[i] * (new - old)) as f64;
                wd.mat[i] = m as u8;
            }
            "bio" => {
                self.lab_nutr += ((x - wd.bio[i]) * NC) as f64;
                wd.bio[i] = x;
            }
            "plant" => {
                let k = v as usize;
                assert!(k < wd.species.len());
                wd.plant[i] = k as u16;
                if k == 0 {
                    self.lab_nutr -= (wd.bio[i] * NC) as f64;
                    wd.bio[i] = 0.0;
                }
            }
            _ => panic!("cannot write field {}", name),
        }
    }

    /// Plant a stand of kind `k` at a share of its full size.
    pub fn plant(&mut self, i: usize, k: usize, share: f32) {
        let mb = self.wd.species[k].max_bio();
        self.set("plant", i, k as f64);
        self.set("bio", i, (mb * share) as f64);
    }

    /// Apply a player brush by name: raise, lower, water, drain, heat, cold, seed:K, clear, feed, lightning.
    pub fn brush(&mut self, tool: &str, x: f32, y: f32, r: f32, strength: f32) {
        let t = match tool {
            "raise" => Tool::Raise,
            "lower" => Tool::Lower,
            "water" => Tool::Water,
            "drain" => Tool::Drain,
            "heat" => Tool::Heat,
            "cold" => Tool::Cold,
            "clear" => Tool::Clear,
            "feed" => Tool::Feed,
            "lightning" => Tool::Lightning,
            s if s.starts_with("seed:") => Tool::Seed(s[5..].parse().unwrap()),
            _ => panic!("no brush {}", tool),
        };
        brush::apply(&mut self.wd, t, x, y, r, strength);
    }

    pub fn totals(&self) -> Totals {
        let wd = &self.wd;
        let sea = wd.dials.sea;
        let mut t = Totals::default();
        for i in 0..wd.w * wd.h {
            let wv = wd.water[i] as f64;
            t.standing_all += wv;
            if wd.height[i] >= sea - 0.004 && !wd.is_edge(i) {
                t.standing_land += wv;
                if (wd.heat[i] as f64) < FREEZE {
                    t.ice_land += wv;
                }
            }
            t.soil += (wd.moist[i] * MATERIALS[wd.mat[i] as usize].hold) as f64;
            t.vapour += wd.vapor[i] as f64;
            t.nutr_soil += wd.nutr[i] as f64;
            t.nutr_living += (wd.bio[i] * NC) as f64;
            t.plant_mass += wd.bio[i] as f64;
        }
        t.burning = wd.burning.len();
        t.burnt_ever = wd.ledger.burnt;
        t.mutations = wd.ledger.mutations;
        let tw = observe::total_water(wd);
        let tn = observe::total_nutr(wd);
        t.books_water = (tw - (wd.ledger.water0 + wd.ledger.water_flux + self.lab_water)) / tw.max(1e-9);
        t.books_nutr = (tn - (wd.ledger.nutr0 + wd.ledger.nutr_flux + self.lab_nutr)) / tn.max(1e-9);
        t
    }

    /// Ground materials: (index, name, soak rate per day, soil capacity as depth).
    pub fn materials() -> Vec<(usize, &'static str, f64, f64)> {
        MATERIALS.iter().enumerate().map(|(k, m)| (k, m.name, m.porosity as f64, m.hold as f64)).collect()
    }
    pub fn material_index(name: &str) -> usize {
        MATERIALS.iter().position(|m| m.name == name).unwrap()
    }

    /// The founder kinds: (id, form, name, height gene, wants-wet gene).
    pub fn founders(&self) -> Vec<(usize, &'static str, String)> {
        (1..self.wd.species.len()).filter(|k| self.wd.species[*k].founder).map(|k| (k, observe::form(&self.wd.species[k]), observe::name(&self.wd.species[k]))).collect()
    }

    pub fn kinds(&self) -> Vec<Kind> {
        let wd = &self.wd;
        let mut cells = vec![0u32; wd.species.len()];
        for p in &wd.plant {
            cells[*p as usize] += 1;
        }
        let mut out = Vec::new();
        for k in 1..wd.species.len() {
            if cells[k] == 0 {
                continue;
            }
            let s = &wd.species[k];
            let mut r = k;
            for _ in 0..256 {
                if wd.species[r].founder || wd.species[r].parent == 0 {
                    break;
                }
                r = wd.species[r].parent as usize;
            }
            out.push(Kind { id: k, root: r, form: observe::form(s), name: observe::name(s), tall: s.g[HEIGHT] > 0.6, wants_wet: s.g[M_OPT], cells: cells[k] });
        }
        out
    }

    /// The engine's own picture of the world, RGB, `scale` pixels per cell.
    pub fn picture(&mut self, lens: &str, scale: usize) -> (usize, usize, Vec<u8>) {
        let l = match lens {
            "heat" => Lens::Heat,
            "moisture" => Lens::Moisture,
            "nutrients" => Lens::Nutrients,
            "air" => Lens::Air,
            "height" => Lens::PlantHeight,
            "kinds" => Lens::Kinds,
            _ => Lens::Natural,
        };
        render::draw_scaled(&mut self.wd, l, scale);
        let rgb = self.wd.pixels.chunks(4).flat_map(|p| [p[0], p[1], p[2]]).collect();
        (self.wd.w * scale.clamp(1, 4), self.wd.h * scale.clamp(1, 4), rgb)
    }

    /// A copy of this world mirrored left to right: every field and the wind.
    pub fn mirrored(&self) -> Sim {
        let mut wd = self.wd.clone();
        let (w, h) = (wd.w, wd.h);
        fn flip<T: Copy>(v: &mut Vec<T>, w: usize, h: usize) {
            for y in 0..h {
                v[y * w..(y + 1) * w].reverse();
            }
        }
        flip(&mut wd.height, w, h);
        flip(&mut wd.water, w, h);
        flip(&mut wd.heat, w, h);
        flip(&mut wd.moist, w, h);
        flip(&mut wd.nutr, w, h);
        flip(&mut wd.vapor, w, h);
        flip(&mut wd.rain, w, h);
        flip(&mut wd.mat, w, h);
        flip(&mut wd.lat, w, h);
        flip(&mut wd.plant, w, h);
        flip(&mut wd.bio, w, h);
        flip(&mut wd.burn, w, h);
        flip(&mut wd.char, w, h);
        flip(&mut wd.fires, w, h);
        for b in wd.burning.iter_mut() {
            let i = *b as usize;
            *b = ((i / w) * w + (w - 1 - i % w)) as u32;
        }
        wd.wind.0 = -wd.wind.0;
        wd.prevailing.0 = -wd.prevailing.0;
        let mut s = mk(wd);
        s.ctl = self.ctl.clone();
        s
    }

    /// A fingerprint of the whole world (engine's own).
    pub fn fingerprint(&self) -> u64 {
        observe::fingerprint(&self.wd)
    }

    /// Run the plain engine step for `days` with no lab code in between; used to check that the
    /// adapter's own step with no controls is the same as the engine's.
    pub fn engine_step(&mut self, days: u64) {
        self.wd.run(days);
    }

    /// Where the 15 constants that matter most live. They are literals in the rule code, so the lab
    /// cannot change them without editing a rule.
    pub fn key_constants() -> Vec<(&'static str, &'static str, &'static str)> {
        vec![
            ("share of a level difference moved per exchange", "0.25", "core/src/flows.rs rate()"),
            ("ice creep divisor", "25", "core/src/flows.rs rate()"),
            ("ice that stays put", "0.02", "core/src/flows.rs ICE_STAYS"),
            ("soak rate per day (soil, sand, rock, clay)", "0.0010, 0.0030, 0.0001, 0.0003", "core/src/world.rs MATERIALS.porosity"),
            ("soil water capacity (soil, sand, rock, clay)", "0.020, 0.007, 0.002, 0.026", "core/src/world.rs MATERIALS.hold"),
            ("open water evaporation", "0.00045 * T/20 per air step", "core/src/flows.rs air()"),
            ("soil evaporation", "0.00030 * leaf * moist * T/20", "core/src/flows.rs air()"),
            ("air capacity", "(0.010 + 0.0009 (T+10)) (1 - 1.5 above)", "core/src/flows.rs air_capacity()"),
            ("drizzle rate", "0.004 above 30% humidity", "core/src/flows.rs air()"),
            ("sea air at the map edge", "0.012", "core/src/flows.rs air()"),
            ("temperature from sun and height", "-15 + 45 insolation - 55 above", "core/src/world.rs equilibrium()"),
            ("growth rate", "0.09", "core/src/plants.rs plant()"),
            ("plant upkeep", "0.010 + 0.030 height (1 - 0.8 wood) - 0.008 wood", "core/src/plants.rs plant()"),
            ("ignition heat", "150 + 520 moist + bark", "core/src/plants.rs ignition()"),
            ("copying error rate", "0.012 (1 + 10 radiation)", "core/src/plants.rs seed()"),
        ]
    }
}
