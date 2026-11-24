//! The one door between the lab and the world engine. Everything else in the lab goes through this
//! file, so moving the lab onto a new engine means rewriting this file and nothing else.
//!
//! This version drives the stock-and-flow engine (branch `engine`).
//! Heights, water depths, soil water, vapour and rain are all real metres, one scale for all (the
//! old adapter kept the old engine's separate height and water scales; that is gone). Plant mass is in
//! units of 10 kg/m2, nutrients kg/m2. Amounts summed over cells are in those units per cell.
//!
//! Lab controls are the engine's test hooks (`World::hooks`): no rain, fixed temperature, held
//! wind, plus lab rain and the no-rain vapour removal, which go through the engine's books as flows
//! from and to the hand, so the books stay checkable.

use fickle_core::brush::{self, Tool};
use fickle_core::engine::{self, Group};
use fickle_core::gen::{new_world, Options};
use fickle_core::observe;
use fickle_core::plants::{HEIGHT, M_OPT};
use fickle_core::render::{self, Lens};
use fickle_core::world::{MATERIALS, YEAR_DAYS};
use fickle_core::{Dials, World};

/// Lab units: heights and water are metres (both 1); kg/m2 per lab plant-mass unit.
const HU: f32 = 1.0;
const WU: f32 = 1.0;
const BU: f32 = 10.0;

/// Days in a year.
pub const DAYS_PER_YEAR: u64 = YEAR_DAYS;

/// Below this temperature standing water counts as ice.
pub const FREEZE: f64 = fickle_core::flows::FREEZE as f64;

/// The dials (sea in metres) and any other settings from the engine's table.
#[derive(Clone, Debug)]
pub struct Settings {
    pub sun: f32,
    pub radiation: f32,
    pub oxygen: f32,
    pub sea: f32,
    pub tilt: f32,
    /// Other entries of the engine's settings table, by name.
    pub extra: Vec<(String, f32)>,
}

impl Default for Settings {
    fn default() -> Self {
        let d = Dials::default();
        Settings { sun: d.sun, radiation: d.radiation, oxygen: d.oxygen, sea: d.sea / HU, tilt: d.tilt, extra: Vec::new() }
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
            _ => self.extra.iter().find(|e| e.0 == k).map(|e| e.1).or_else(|| fickle_core::settings::Settings::default().get(k)).unwrap_or_else(|| panic!("no setting {}", k)),
        }
    }
    pub fn set(&mut self, k: &str, v: f32) {
        match k {
            "sun" => self.sun = v,
            "radiation" => self.radiation = v,
            "oxygen" => self.oxygen = v,
            "sea" => self.sea = v,
            "tilt" => self.tilt = v,
            _ => {
                assert!(fickle_core::settings::Settings::default().get(k).is_some(), "no setting {}", k);
                self.extra.retain(|e| e.0 != k);
                self.extra.push((k.to_string(), v));
            }
        }
    }
    pub fn flags(&self) -> String {
        let mut s = format!("--sun {} --radiation {} --oxygen {} --sea {} --tilt {}", self.sun, self.radiation, self.oxygen, self.sea, self.tilt);
        for (k, v) in &self.extra {
            s.push_str(&format!(" --set {}={}", k, v));
        }
        s
    }
    fn options(&self) -> Options {
        let mut set = fickle_core::settings::Settings::default();
        // The lab runs several worlds side by side, so each world gets one thread.
        set.threads = 1.0;
        for (k, v) in &self.extra {
            set.set(k, *v);
        }
        Options { dials: Dials { sun: self.sun, radiation: self.radiation, oxygen: self.oxygen, sea: self.sea * HU, tilt: self.tilt }, set, ..Options::default() }
    }
}

/// What the sweep turns: the five dials and the fifteen settings that matter most.
pub const DIALS: [&str; 20] = [
    "sun", "radiation", "oxygen", "sea", "tilt", "level_spread", "river_speed", "soil_cond", "clay_cond", "field_share", "stream_gap", "evap_water", "evap_soil", "cap_per_deg",
    "edge_vapour", "rain_drizzle", "lapse", "grow", "nutr_hold_depth", "fire_speed",
];

/// Seven values for a table setting: its default times 0.5 to 2.
pub fn table_sweep(name: &str) -> Vec<f32> {
    let d = fickle_core::settings::Settings::default().get(name).unwrap_or_else(|| panic!("no setting {}", name));
    [0.5, 0.67, 0.83, 1.0, 1.25, 1.5, 2.0].iter().map(|f| d * f).collect()
}

/// Controls the lab applies on top of the engine. All off by default.
#[derive(Clone, Debug, Default)]
pub struct Controls {
    /// LAB: no rain falls (engine hook), and water in the air is taken out at the start of every
    /// day (booked as a flow to the hand), so evaporation goes on. Measured in `evaporated`.
    pub no_rain: bool,
    /// LAB: every cell's temperature is held at this value (engine hook).
    pub fixed_temp: Option<f32>,
    /// LAB: the wind is held at the prevailing wind (engine hook).
    pub hold_wind: bool,
    /// LAB: this depth (lab units) of water is added to every non-edge cell each day, through the
    /// books, and counted as rain by the fire rule.
    pub lab_rain: f32,
}

/// Totals of the world at this moment, in lab units.
#[derive(Clone, Debug, Default)]
pub struct Totals {
    pub standing_land: f64,
    pub standing_all: f64,
    pub ice_land: f64,
    pub soil: f64,
    pub vapour: f64,
    pub nutr_soil: f64,
    pub nutr_living: f64,
    pub plant_mass: f64,
    pub burning: usize,
    pub burnt_ever: u64,
    pub mutations: u64,
    /// The engine's books now: change in all stocks of the group since opening, over what the map holds.
    pub books_water: f64,
    pub books_nutr: f64,
}

#[derive(Clone, Debug)]
pub struct Kind {
    pub id: usize,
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
    pub lab_water: f64,
    pub lab_nutr: f64,
    pub lab_vapour_removed: f64,
    /// Water given to the ocean by sea cells, by side of the map (left, right, top, bottom) and
    /// inside the map. Positive means water left the land.
    pub edge_out: [f64; 5],
    pub rain_today: f64,
    pub rain_field_today: Vec<f32>,
    pub rain_total: f64,
    pub evaporated: f64,
    pub lab_rain_removed: f64,
    /// Change in each cell's water made by the surface flow alone on the last day.
    pub flow_change: Vec<f32>,
    pub trace_land: bool,
    pub rain_land: f64,
    pub soaked_land: f64,
    pub evaporated_land: f64,
}

fn mk(mut wd: World) -> Sim {
    let n = wd.w * wd.h;
    wd.hooks.trace = true;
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
        evaporated: 0.0,
        lab_rain_removed: 0.0,
        flow_change: vec![0.0; n],
        trace_land: false,
        rain_land: 0.0,
        soaked_land: 0.0,
        evaporated_land: 0.0,
    };
    s.open_books();
    s
}

impl Sim {
    /// Lab units per m3 summed over cells.
    fn per_m3(&self) -> f64 {
        1.0 / (self.wd.book.cell_area * WU as f64)
    }

    pub fn generated(w: usize, h: usize, seed: u64, s: &Settings, bare: bool) -> Sim {
        let o = s.options();
        let cell_m = fickle_core::gen::REF_WIDTH_M / w as f32;
        mk(new_world(Options { w, h, seed, bare, cell_m, ..o }))
    }

    /// A blank bench world: flat ground at `base` (lab units), soil everywhere, latitude 0.6, dry
    /// air and soil, no groundwater, no plants. Cells are 4000 m.
    pub fn blank(w: usize, h: usize, seed: u64, s: &Settings, base: f32) -> Sim {
        let o = s.options();
        let mut wd = new_world(Options { w, h, seed, bare: true, spin_up_days: 0, cell_m: 4000.0, land: false, ..o });
        let n = w * h;
        let fert = fickle_core::gen::fertile(&wd.set, 0);
        for i in 0..n {
            wd.height[i] = base * HU;
            wd.water[i] = 0.0;
            wd.mat[i] = 0;
            wd.lat[i] = 0.6;
            wd.moist[i] = 0.0;
            wd.nutr[i] = fert;
            wd.diss[i] = 0.0;
            wd.gdiss[i] = 0.0;
            wd.vapor[i] = 0.0;
            wd.rain[i] = 0.0;
            wd.plant[i] = 0;
            wd.bio[i] = 0.0;
        }
        let season = wd.season();
        for i in 0..n {
            wd.heat[i] = wd.equilibrium(i, season);
        }
        // Dry ground below: bench pours then measure only what they poured.
        wd.gw.iter_mut().for_each(|v| *v = 0.0);
        mk(wd)
    }

    /// Groundwater at the world's starting share of each cell's room (call after changing height or ground).
    pub fn reset_groundwater(&mut self) {
        let wd = &mut self.wd;
        for i in 0..wd.w * wd.h {
            wd.gw[i] = 0.0;
            let base = wd.table(i);
            let room = fickle_core::gen::gw_room(&wd.set, wd.mat[i]);
            wd.gw[i] = room * wd.set.gw_start * (wd.height[i] - base);
        }
        engine::open_books(wd);
    }

    pub fn w(&self) -> usize {
        self.wd.w
    }
    pub fn h(&self) -> usize {
        self.wd.h
    }
    pub fn day(&self) -> u64 {
        self.wd.day() as u64
    }
    pub fn sea_level(&self) -> f64 {
        (self.wd.dials.sea / HU) as f64
    }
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
        engine::open_books(&mut self.wd);
        self.lab_water = 0.0;
        self.lab_nutr = 0.0;
        self.lab_vapour_removed = 0.0;
        self.edge_out = [0.0; 5];
        self.rain_total = 0.0;
        self.evaporated = 0.0;
        self.lab_rain_removed = 0.0;
        self.rain_land = 0.0;
        self.soaked_land = 0.0;
        self.evaporated_land = 0.0;
    }

    /// Standing plus soil water (lab units) on cells that are not sea and not the map edge.
    pub fn ground_water_land(&self) -> f64 {
        let wd = &self.wd;
        let mut t = 0.0f64;
        for i in 0..wd.w * wd.h {
            if !wd.is_sea(i) {
                t += (wd.water[i] + wd.moist[i] * wd.hold(i)) as f64 / WU as f64;
            }
        }
        t
    }

    fn evap_total(&self) -> f64 {
        [engine::F_EVAP_FRESH, engine::F_EVAP_ICE, engine::F_EVAP_SOIL].iter().map(|&f| self.wd.flow_total(f)).sum()
    }

    /// Advance one day: set the engine's hooks from the controls, run a day of steps, read what
    /// the flow and the rain did from the engine's traces and books.
    pub fn step_day(&mut self) {
        let n = self.wd.w * self.wd.h;
        let k = self.per_m3();
        self.wd.hooks.no_rain = self.ctl.no_rain;
        self.wd.hooks.fixed_heat = self.ctl.fixed_temp;
        self.wd.hooks.hold_wind = self.ctl.hold_wind;
        self.wd.hooks.trace = true;
        if self.ctl.no_rain {
            // LAB: water in the air is taken out, through the books.
            let mut sum = 0.0f64;
            for i in 0..n {
                let v = self.wd.vapor[i];
                if v > 0.0 {
                    self.wd.mv(engine::F_LAB_VAPOUR, i, -v);
                    sum += v as f64;
                }
            }
            self.lab_vapour_removed += sum / WU as f64;
            self.lab_water -= sum / WU as f64;
        }
        if self.ctl.lab_rain > 0.0 {
            // LAB: rain added by hand, and the fire rule's recent-rain reading follows it.
            let r = self.ctl.lab_rain * WU;
            for i in 0..n {
                if !self.wd.is_edge(i) {
                    self.wd.mv(engine::F_HAND_W_IN, i, r);
                    self.wd.rain[i] = self.wd.rain[i].max(r);
                }
            }
            self.lab_water += (r as f64 * n as f64) / WU as f64;
        }
        for v in self.wd.trace_run.iter_mut().chain(self.wd.trace_rain.iter_mut()).chain(self.wd.trace_sea.iter_mut()) {
            *v = 0.0;
        }
        let (r0, s0, e0) = (self.wd.flow_total(engine::F_RAIN_LAND), self.wd.flow_total(engine::F_SOAK), self.evap_total());
        let steps = self.wd.steps_for_days(1.0);
        self.wd.run(steps);
        let (r1, s1, e1) = (self.wd.flow_total(engine::F_RAIN_LAND), self.wd.flow_total(engine::F_SOAK), self.evap_total());
        let (w, h) = (self.wd.w, self.wd.h);
        let mut fell = 0.0f64;
        for i in 0..n {
            let r = if self.wd.trace_rain.len() == n { self.wd.trace_rain[i] / WU } else { 0.0 };
            self.rain_field_today[i] = r;
            fell += r as f64;
            self.flow_change[i] = if self.wd.trace_run.len() == n { self.wd.trace_run[i] / WU } else { 0.0 };
            if self.wd.trace_sea.len() == n {
                let (x, y) = (i % w, i / w);
                let side = if x == 0 { 0 } else if x == w - 1 { 1 } else if y == 0 { 2 } else if y == h - 1 { 3 } else { 4 };
                self.edge_out[side] += (self.wd.trace_sea[i] / WU) as f64;
            }
        }
        self.rain_today = fell;
        self.rain_total += fell;
        self.evaporated += (e1 - e0) * k;
        if self.trace_land {
            self.rain_land += (r1 - r0) * k;
            self.soaked_land += (s1 - s0) * k;
            self.evaporated_land += (e1 - e0) * k;
        }
    }

    pub fn step(&mut self, days: u64) {
        for _ in 0..days {
            self.step_day();
        }
    }

    pub const FIELDS: [&'static str; 17] =
        ["height", "water", "heat", "moist", "soilwater", "nutr", "vapour", "rain", "bio", "burn", "char", "fires", "lat", "mat", "plant", "tall", "wants_wet"];

    /// Read any per-cell field by name, as f64, in lab units.
    pub fn read(&self, name: &str) -> Vec<f64> {
        let wd = &self.wd;
        let n = wd.w * wd.h;
        let sc = |v: &Vec<f32>, k: f32| v.iter().map(|x| (*x / k) as f64).collect::<Vec<f64>>();
        match name {
            "height" => sc(&wd.height, HU),
            "water" => sc(&wd.water, WU),
            "heat" => sc(&wd.heat, 1.0),
            "moist" => sc(&wd.moist, 1.0),
            "soilwater" => (0..n).map(|i| (wd.moist[i] * wd.hold(i) / WU) as f64).collect(),
            "groundwater" => sc(&wd.gw, WU),
            "nutr" => sc(&wd.nutr, 1.0),
            "vapour" => sc(&wd.vapor, WU),
            "rain" => sc(&wd.rain, 1.0),
            "rain_today" => sc(&self.rain_field_today, 1.0),
            "flow_change" => sc(&self.flow_change, 1.0),
            "bio" => sc(&wd.bio, BU),
            "burn" => sc(&wd.burn, BU),
            "char" => sc(&wd.char, 1.0),
            "fires" => wd.fires.iter().map(|x| *x as f64).collect(),
            "lat" => sc(&wd.lat, 1.0),
            "mat" => wd.mat.iter().map(|x| *x as f64).collect(),
            "plant" => wd.plant.iter().map(|x| *x as f64).collect(),
            "tall" => wd.plant.iter().map(|p| if *p != 0 && wd.species[*p as usize].g[HEIGHT] > 0.6 { 1.0 } else { 0.0 }).collect(),
            "wants_wet" => wd.plant.iter().map(|p| if *p != 0 { wd.species[*p as usize].g[M_OPT] as f64 } else { 0.0 }).collect(),
            _ => panic!("no field {}", name),
        }
    }

    pub fn write(&mut self, name: &str, v: &[f64]) {
        let n = self.wd.w * self.wd.h;
        assert_eq!(v.len(), n);
        for i in 0..n {
            self.set(name, i, v[i]);
        }
    }

    /// Write a per-cell field (lab units). Water, soil water, vapour, nutrients and plant mass go
    /// through the books as flows from or to the hand.
    pub fn set(&mut self, name: &str, i: usize, v: f64) {
        let wd = &mut self.wd;
        let x = v as f32;
        let nc = wd.set.nutr_content;
        match name {
            "height" => wd.height[i] = x * HU,
            "water" => {
                let d = x * WU - wd.water[i];
                wd.mv(engine::F_HAND_W_IN, i, d);
                wd.water[i] = x * WU;
                self.lab_water += (d / WU) as f64;
            }
            "heat" => wd.heat[i] = x,
            "moist" => {
                let d = (x - wd.moist[i]) * wd.hold(i);
                wd.mv(engine::F_LAB_SOIL, i, d);
                wd.moist[i] = x;
                self.lab_water += (d / WU) as f64;
            }
            "nutr" => {
                let d = x - wd.nutr[i];
                wd.mv(engine::F_HAND_N_SOIL, i, d);
                wd.nutr[i] = x;
                self.lab_nutr += d as f64;
            }
            "vapour" => {
                let d = x * WU - wd.vapor[i];
                wd.mv(engine::F_LAB_VAPOUR, i, d);
                wd.vapor[i] = x * WU;
                self.lab_water += (d / WU) as f64;
            }
            "lat" => wd.lat[i] = x,
            "mat" => {
                // Keep the same share of fullness; book the change in held water.
                let m = (v as usize).min(MATERIALS.len() - 1) as u8;
                let old = wd.moist[i] * wd.hold(i);
                wd.mat[i] = m;
                let d = wd.moist[i] * wd.hold(i) - old;
                // The water is already where it is; record the change against the hand.
                wd.moist[i] = old / wd.hold(i);
                wd.mv(engine::F_LAB_SOIL, i, d);
                self.lab_water += (d / WU) as f64;
            }
            "bio" => {
                let d = x * BU - wd.bio[i];
                wd.mv(engine::F_HAND_N_PLANT, i, d * nc);
                wd.bio[i] = x * BU;
                self.lab_nutr += (d * nc) as f64;
            }
            "plant" => {
                let k = v as usize;
                assert!(k < wd.species.len());
                wd.plant[i] = k as u16;
                if k == 0 && wd.bio[i] != 0.0 {
                    let b = wd.bio[i];
                    wd.mv(engine::F_HAND_N_OUT, i, b * nc);
                    wd.bio[i] = 0.0;
                    self.lab_nutr -= (b * nc) as f64;
                }
            }
            _ => panic!("cannot write field {}", name),
        }
    }

    /// Plant a stand of kind `k` at a share of its full size.
    pub fn plant(&mut self, i: usize, k: usize, share: f32) {
        let mb = self.wd.species[k].max_bio();
        self.set("plant", i, k as f64);
        self.set("bio", i, (mb * share / BU) as f64);
    }

    /// Apply a player brush by name.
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
        let freeze = wd.set.freeze;
        let nc = wd.set.nutr_content;
        let mut t = Totals::default();
        for i in 0..wd.w * wd.h {
            let wv = (wd.water[i] / WU) as f64;
            t.standing_all += wv;
            if !wd.is_sea(i) {
                t.standing_land += wv;
                if wd.heat[i] < freeze {
                    t.ice_land += wv;
                }
            }
            // "In the soil" for the lab is everything in the ground: soil water and, away from the
            // sea, groundwater.
            t.soil += (wd.moist[i] * wd.hold(i) / WU) as f64;
            if !wd.is_sea(i) {
                t.soil += (wd.gw[i] / WU) as f64;
            }
            t.vapour += (wd.vapor[i] / WU) as f64;
            t.nutr_soil += wd.nutr[i] as f64;
            t.nutr_living += (wd.bio[i] * nc) as f64;
            t.plant_mass += (wd.bio[i] / BU) as f64;
        }
        t.burning = wd.burning.len();
        t.burnt_ever = wd.ledger.burnt;
        t.mutations = wd.ledger.mutations;
        t.books_water = engine::books_now(&self.wd, Group::Water);
        t.books_nutr = engine::books_now(&self.wd, Group::Nutrients);
        t
    }

    /// Ground materials: (index, name, soaking rate per day and soil capacity, in lab units).
    pub fn materials() -> Vec<(usize, &'static str, f64, f64)> {
        let s = fickle_core::settings::Settings::default();
        let cond = [s.soil_cond, s.sand_cond, s.rock_cond, s.clay_cond];
        MATERIALS.iter().enumerate().map(|(k, m)| (k, m.name, (cond[k] / WU) as f64, (fickle_core::world::mat_hold(&s, k as u8) / WU) as f64)).collect()
    }
    pub fn material_index(name: &str) -> usize {
        MATERIALS.iter().position(|m| m.name == name).unwrap()
    }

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
            if v.len() == w * h {
                for y in 0..h {
                    v[y * w..(y + 1) * w].reverse();
                }
            }
        }
        flip(&mut wd.height, w, h);
        flip(&mut wd.water, w, h);
        flip(&mut wd.heat, w, h);
        flip(&mut wd.moist, w, h);
        flip(&mut wd.nutr, w, h);
        flip(&mut wd.diss, w, h);
        flip(&mut wd.gw, w, h);
        flip(&mut wd.gdiss, w, h);
        flip(&mut wd.bed, w, h);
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
        wd.burning.sort();
        wd.wind.0 = -wd.wind.0;
        wd.prevailing.0 = -wd.prevailing.0;
        let mut s = mk(wd);
        s.ctl = self.ctl.clone();
        s
    }

    pub fn fingerprint(&self) -> u64 {
        observe::fingerprint(&self.wd)
    }

    /// Run the plain engine for `days` with no lab code in between.
    pub fn engine_step(&mut self, days: u64) {
        let steps = self.wd.steps_for_days(days as f64);
        self.wd.run(steps);
    }

    /// The 15 settings that matter most, with their values and where they live.
    pub fn key_constants() -> Vec<(&'static str, String, &'static str)> {
        let s = fickle_core::settings::Settings::default();
        DIALS[5..].iter().map(|k| (*k, format!("{}", s.get(k).unwrap()), "core/src/settings.rs")).collect()
    }
}
