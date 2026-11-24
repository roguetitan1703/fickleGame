//! The world's state: a grid of quantities in real units, the settings, and the table of plant kinds.
//!
//! Units: a cell is `cell_m` metres across, a step is `dt_days` days. Height, standing water and
//! water in the air are metres; soil moisture is a share of what the ground holds (metres, see the
//! settings); heat is degrees C; plant mass and nutrients are kilograms per square metre.

use crate::engine::{self, Book, Ctx, Slot, P};
use crate::plants::Species;
use crate::rng::Rng;
use crate::settings::Settings;

/// Days in a year.
pub const YEAR_DAYS: u64 = 360;
/// Steps in a year at the reference step of one day. Prefer `World::steps_per_year`.
pub const YEAR: u64 = 360;

/// The world's dials. Everything above reacts to these with no special cases. They are entries in
/// the settings table and are copied out of it when a world is made; the running world reads them
/// here, so they can be turned while it runs.
#[derive(Clone, Debug)]
pub struct Dials {
    /// Strength of the star. 1.0 is Earth-like.
    pub sun: f32,
    /// Hard radiation from the star. 0 is none. Raises copying errors.
    pub radiation: f32,
    /// Share of oxygen in the air. 0.21 is Earth-like. Below about 0.16 nothing burns.
    pub oxygen: f32,
    /// Sea level, in metres above the lowest possible ground.
    pub sea: f32,
    /// Strength of the seasons. 0 is none, 1 is Earth-like.
    pub tilt: f32,
}

impl Dials {
    pub fn from_settings(s: &Settings) -> Dials {
        Dials { sun: s.sun, radiation: s.radiation, oxygen: s.oxygen, sea: s.sea_level, tilt: s.tilt }
    }
}

impl Default for Dials {
    fn default() -> Self {
        Dials::from_settings(&Settings::default())
    }
}

/// Ground materials. The rules read their properties (porosity, hold, weathering, fertility) from
/// the settings table; this is only the name and the colour.
#[derive(Clone, Copy, Debug)]
pub struct Material {
    pub name: &'static str,
    pub color: [u8; 3],
}

pub const MATERIALS: [Material; 4] = [
    Material { name: "soil", color: [122, 102, 72] },
    Material { name: "sand", color: [214, 196, 142] },
    Material { name: "rock", color: [134, 134, 140] },
    Material { name: "clay", color: [168, 112, 78] },
];

/// Switches used only by lab checks (`fickle verify`), never by the rules themselves.
#[derive(Clone, Debug, Default)]
pub struct Hooks {
    /// No rain falls: what would fall stays in the air.
    pub no_rain: bool,
    /// Heat and air do not run at all.
    pub no_weather: bool,
    /// Every cell's temperature is held at this value.
    pub fixed_heat: Option<f32>,
    /// The wind is held at the prevailing wind.
    pub hold_wind: bool,
    /// Record, per cell, the change made by the surface flow and the rain that fell, into
    /// `World::trace_run` and `World::trace_rain` (added to; the caller clears them).
    pub trace: bool,
}

/// Counts kept for observers.
#[derive(Clone, Debug, Default)]
pub struct Ledger {
    /// Cells that caught fire since the world began.
    pub burnt: u64,
    /// New plant kinds that arose by copying error.
    pub mutations: u64,
}

#[derive(Clone)]
pub struct World {
    pub w: usize,
    pub h: usize,
    /// Metres across one cell.
    pub cell_m: f32,
    /// Days per step.
    pub dt_days: f32,
    /// Steps taken.
    pub tick: u64,
    pub seed: u64,
    /// Used only while a world is being made. The step itself draws numbers from the place and time.
    pub rng: Rng,
    pub dials: Dials,
    pub set: Settings,

    /// Ground height, metres.
    pub height: Vec<f32>,
    /// Standing water, metres. Below freezing it is ice or snow.
    pub water: Vec<f32>,
    /// Temperature, degrees C.
    pub heat: Vec<f32>,
    /// How full the soil is with water, 0..1 of what the material holds.
    pub moist: Vec<f32>,
    /// Nutrients in the soil, kg/m2.
    pub nutr: Vec<f32>,
    /// Nutrients dissolved in the standing water, kg/m2.
    pub diss: Vec<f32>,
    /// Groundwater: metres of water held in the ground below the soil. The water table stands at
    /// (ground - thickness) + groundwater / room, see `World::table`.
    pub gw: Vec<f32>,
    /// Nutrients dissolved in the groundwater, kg/m2.
    pub gdiss: Vec<f32>,
    /// Nutrients laid down on the bed under deep standing water, kg/m2 (a sink; see `flows::ground`).
    pub bed: Vec<f32>,
    /// Water carried in the air above the cell, metres.
    pub vapor: Vec<f32>,
    /// Recent rain, metres per day (a slowly forgetting average). For drawing and for fire.
    pub rain: Vec<f32>,
    pub mat: Vec<u8>,
    /// Latitude of each cell for sunlight: 0 pole (top), 1 warm (bottom).
    pub lat: Vec<f32>,

    /// Index into `species`. 0 means bare.
    pub plant: Vec<u16>,
    /// Living plant mass, kg/m2.
    pub bio: Vec<f32>,
    /// Plant mass still to burn on a burning cell, kg/m2. 0 means not burning.
    pub burn: Vec<f32>,
    /// Recently burnt ground (decays). For drawing.
    pub char: Vec<f32>,
    /// Times each cell has caught fire since the world began (saturating). For observers only.
    pub fires: Vec<u16>,
    pub species: Vec<Species>,
    /// Burning cells, kept sorted.
    pub burning: Vec<u32>,
    /// Slots in `species` that no cell uses any more and can be reused.
    pub free: Vec<u16>,

    /// Wind, metres per day (east, south).
    pub wind: (f32, f32),
    /// The direction the wind returns to. Set once per world.
    pub prevailing: (f32, f32),
    /// Mean temperature of the open ocean beyond the map.
    pub sea_t: f32,
    pub ledger: Ledger,
    pub book: Book,
    /// Length of the last water sub-step, days (for reading speeds from `out8`).
    pub water_sub_days: f32,
    pub(crate) out8: Vec<f32>,
    /// Per cell, in three planes of n: total water sent, total dissolved sent, dissolved per metre of water.
    pub(crate) wsum: Vec<f32>,
    pub(crate) gout8: Vec<f32>,
    pub(crate) gsum: Vec<f32>,
    /// How firmly the ocean holds each cell (see `sea_hold`), refreshed by the ground phase.
    pub(crate) seahold: Vec<f32>,
    /// 1 where the cell and all its neighbours are held fully by the ocean: no water or
    /// groundwater moves there, so the flow phases skip it.
    pub(crate) open: Vec<u8>,
    /// The ground, sea level and `sea_margin` (as bits) that `seahold` and `open` were worked out
    /// from; they are worked out again only when one of these differs.
    pub(crate) sea_key: (Vec<f32>, u32, u32),
    /// Test switches for lab checks. Never set by a rule.
    pub hooks: Hooks,
    pub trace_run: Vec<f32>,
    pub trace_rain: Vec<f32>,
    /// Net water each cell gave the ocean (positive) or took from it, when tracing.
    pub trace_sea: Vec<f32>,
    /// Animals: individuals stepped once an hour, and the observer's chronicle of them.
    pub animals: crate::animals::Animals,
    pub(crate) tmp: Vec<f32>,
    pub(crate) tmp2: Vec<f32>,
    pub pixels: Vec<u8>,
}

/// A pointer to the world handed to the threads of a run.
struct WPtr(*mut World);
unsafe impl Send for WPtr {}
unsafe impl Sync for WPtr {}

impl World {
    #[inline]
    pub fn idx(&self, x: usize, y: usize) -> usize {
        y * self.w + x
    }
    #[inline]
    pub fn is_edge(&self, i: usize) -> bool {
        let x = i % self.w;
        let y = i / self.w;
        x == 0 || y == 0 || x == self.w - 1 || y == self.h - 1
    }
    /// Cells held level by the ocean: the map's border, and ground well below sea level.
    #[inline]
    pub fn is_sea(&self, i: usize) -> bool {
        self.sea_hold(i) >= 0.5
    }
    /// How firmly the ocean holds this cell at sea level, 0..1: fully on the map border and on
    /// ground `sea_margin` or more below sea level, fading to nothing at sea level.
    #[inline]
    pub fn sea_hold(&self, i: usize) -> f32 {
        if self.is_edge(i) { 1.0 } else { crate::shapes::ramp(self.dials.sea - self.height[i], 0.0, self.set.sea_margin) }
    }
    /// Height of the water table, metres.
    #[inline]
    pub fn table(&self, i: usize) -> f32 {
        let m = self.mat[i] as usize;
        let s = &self.set;
        let (room, depth) = ([s.soil_gw_room, s.sand_gw_room, s.rock_gw_room, s.clay_gw_room][m], [s.soil_gw_depth, s.sand_gw_depth, s.rock_gw_depth, s.clay_gw_depth][m]);
        self.height[i] - depth + self.gw[i] / room
    }
    /// How fast standing water was leaving the cell in the last water sub-step, metres a day
    /// (the depth leaving per day, times the cell width, over the depth). 0 where dry.
    pub fn water_speed(&self, i: usize) -> f32 {
        let wa = self.water[i];
        if wa <= 0.0 {
            return 0.0;
        }
        let out = self.wsum[i];
        if self.water_sub_days <= 0.0 {
            return 0.0;
        }
        out / self.water_sub_days * self.cell_m / wa
    }
    pub fn steps_per_year(&self) -> u64 {
        (YEAR_DAYS as f64 / self.dt_days as f64).round() as u64
    }
    pub fn steps_for_days(&self, days: f64) -> u64 {
        (days / self.dt_days as f64).round().max(1.0) as u64
    }
    /// Days since the world began.
    pub fn day(&self) -> f64 {
        self.tick as f64 * self.dt_days as f64
    }
    pub fn year(&self) -> f32 {
        (self.day() / YEAR_DAYS as f64) as f32
    }
    /// Water a full soil holds here, metres.
    #[inline]
    pub fn hold(&self, i: usize) -> f32 {
        mat_hold(&self.set, self.mat[i])
    }

    /// How much sunlight reaches a cell, 0..~1.3. The top of the map is the pole, the bottom the equator.
    #[inline]
    pub fn insolation(&self, i: usize) -> f32 {
        self.dials.sun * (self.set.insol_base + self.set.insol_lat * self.lat[i])
    }

    /// The temperature a cell would settle at with no fire and no painting.
    #[inline]
    pub fn equilibrium(&self, i: usize, season: f32) -> f32 {
        equilibrium(&self.set, self.insolation(i), self.lat[i], self.height[i] - self.dials.sea, season)
    }

    /// Season signal in degrees: positive in summer, negative in winter.
    #[inline]
    pub fn season(&self) -> f32 {
        season_at(&self.set, self.dials.tilt, self.day())
    }

    fn threads(&self) -> usize {
        let t = self.set.threads as usize;
        let t = if t == 0 { std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1) } else { t };
        t.clamp(1, self.book.bands.len().max(1))
    }

    /// Advance the world by one step.
    pub fn step(&mut self) {
        self.run(1);
    }

    /// Advance the world by `steps` steps, on as many threads as the settings say. The result is
    /// the same for any number of threads.
    pub fn run(&mut self, steps: u64) {
        if steps == 0 {
            return;
        }
        let t = self.threads();
        let bar = engine::Spin::new(t);
        let slot = Slot(std::cell::UnsafeCell::new(None));
        let wp = WPtr(self as *mut World);
        if t == 1 {
            worker(&wp, 0, 1, steps, &bar, &slot);
            return;
        }
        std::thread::scope(|sc| {
            for me in 1..t {
                let (wp, bar, slot) = (&wp, &bar, &slot);
                sc.spawn(move || worker(wp, me, t, steps, bar, slot));
            }
            worker(&wp, 0, t, steps, &bar, &slot);
        });
    }

    /// Build the view the phases work through, and do the small whole-world jobs that come first.
    fn begin_step(&mut self) -> Ctx {
        // The animals live this day's hours in the world as it stands at the start of the day.
        crate::animals::catch_up(self);
        self.book.settle_pools();
        crate::flows::turn_wind(self);
        if self.hooks.hold_wind {
            self.wind = self.prevailing;
        }
        if let Some(t) = self.hooks.fixed_heat {
            self.heat.iter_mut().for_each(|v| *v = t);
        }
        let n = self.w * self.h;
        if self.hooks.trace && self.trace_run.len() != n {
            self.trace_run = vec![0.0; n];
            self.trace_rain = vec![0.0; n];
            self.trace_sea = vec![0.0; n];
        }
        if !self.hooks.trace {
            self.trace_run.clear();
            self.trace_rain.clear();
            self.trace_sea.clear();
        }
        let s = &self.set;
        let mut c = Ctx {
            w: self.w,
            h: self.h,
            cell_m: self.cell_m,
            dt: self.dt_days,
            tick: self.tick,
            seed: self.seed,
            set: &self.set as *const Settings,
            sun: self.dials.sun,
            radiation: self.dials.radiation,
            oxygen: self.dials.oxygen,
            sea: self.dials.sea,
            tilt: self.dials.tilt,
            season: self.season(),
            wind: self.wind,
            sea_t: self.sea_t,
            height: P::of(&mut self.height),
            water: P::of(&mut self.water),
            heat: P::of(&mut self.heat),
            moist: P::of(&mut self.moist),
            nutr: P::of(&mut self.nutr),
            diss: P::of(&mut self.diss),
            gw: P::of(&mut self.gw),
            gdiss: P::of(&mut self.gdiss),
            bed: P::of(&mut self.bed),
            vapor: P::of(&mut self.vapor),
            rain: P::of(&mut self.rain),
            mat: P::of(&mut self.mat),
            lat: P::of(&mut self.lat),
            plant: P::of(&mut self.plant),
            bio: P::of(&mut self.bio),
            burn: P::of(&mut self.burn),
            char: P::of(&mut self.char),
            area_of: P::of(&mut self.book.area_of),
            area_inner: P::of(&mut self.book.area_inner),
            species: P::of(&mut self.species),
            out8: P::of(&mut self.out8),
            wsum: P::of(&mut self.wsum),
            gout8: P::of(&mut self.gout8),
            gsum: P::of(&mut self.gsum),
            seahold: P::of(&mut self.seahold),
            open: P::of(&mut self.open),
            no_rain: self.hooks.no_rain,
            fixed_heat: self.hooks.fixed_heat.unwrap_or(f32::NAN),
            trace_run: P::of(&mut self.trace_run),
            trace_rain: P::of(&mut self.trace_rain),
            trace_sea: P::of(&mut self.trace_sea),
            tmp: P::of(&mut self.tmp),
            tmp2: P::of(&mut self.tmp2),
            accs: P::of(&mut self.book.accs),
            outs: P::of(&mut self.book.outs),
            bands: P::of(&mut self.book.bands),
            hold: [s.soil_hold, s.sand_hold, s.rock_hold, s.clay_hold],
            cond: [s.soil_cond, s.sand_cond, s.rock_cond, s.clay_cond],
            gw_room: [s.soil_gw_room, s.sand_gw_room, s.rock_gw_room, s.clay_gw_room],
            gw_depth: [s.soil_gw_depth, s.sand_gw_depth, s.rock_gw_depth, s.clay_gw_depth],
            weather: [s.soil_weather, s.sand_weather, s.rock_weather, s.clay_weather],
            water_sub: 0,
            dt_water: 0.0,
            dt_air: 0.0,
            dt_life: 0.0,
            air_sub: 1,
        };
        let pw = (s.period_water.max(1.0)) as u64;
        let pa = (s.period_air.max(1.0)) as u64;
        let pl = (s.period_life.max(1.0)) as u64;
        if self.tick % pw == 0 {
            self.refresh_sea();
            c.dt_water = pw as f32 * self.dt_days;
            c.water_sub = crate::flows::water_substeps(&c);
            self.water_sub_days = c.dt_water / c.water_sub as f32;
        }
        if self.tick % pa == 0 && !self.hooks.no_weather {
            c.dt_air = pa as f32 * self.dt_days;
            c.air_sub = crate::flows::air_substeps(&c);
        }
        if self.tick % pl == 0 {
            c.dt_life = pl as f32 * self.dt_days;
        }
        c
    }

    /// Work out `seahold` and `open` again if the ground, the sea level or `sea_margin` changed
    /// since they were last worked out (they used to be worked out by the ground phase every step).
    fn refresh_sea(&mut self) {
        let (ks, km) = (self.dials.sea.to_bits(), self.set.sea_margin.to_bits());
        let k = &self.sea_key;
        if k.1 == ks && k.2 == km && k.0.len() == self.height.len() && k.0.iter().zip(self.height.iter()).all(|(a, b)| a.to_bits() == b.to_bits()) {
            return;
        }
        crate::flows::sea_cells(&self.height, self.w, self.h, self.dials.sea, self.set.sea_margin, &mut self.seahold, &mut self.open);
        self.sea_key.0.clear();
        self.sea_key.0.extend_from_slice(&self.height);
        self.sea_key.1 = ks;
        self.sea_key.2 = km;
    }

    /// The whole-world jobs that come last: lightning, fire, seeds, the census and the books.
    fn end_step(&mut self, c: &Ctx) {
        if c.dt_air > 0.0 {
            crate::flows::follow_sea(self, c.dt_air);
            crate::flows::lightning(self, c.dt_air);
        }
        if c.dt_life > 0.0 {
            crate::plants::after_life(self);
        }
        crate::plants::fire(self);
        self.tick += 1;
        if self.tick % self.steps_per_year() == 0 {
            crate::observe::census(self);
            engine::close_year(self);
        }
    }

    /// Everything that has gone along flow `f` since the books opened, m3 or kg.
    pub fn flow_total(&self, f: usize) -> f64 {
        let closed: f64 = self.book.years.iter().map(|y| y.flow(f)).sum();
        let open: f64 = self.book.accs.iter().map(|a| a.tab[f * engine::NA..(f + 1) * engine::NA].iter().sum::<f64>()).sum();
        closed + open * self.book.cell_area
    }

    /// Move an amount along a flow at one cell, outside the step (brushes, fire, world making).
    pub fn mv(&mut self, f: usize, i: usize, amt: f32) {
        let fd = engine::FLOWS[f];
        let nc = self.set.nutr_content;
        let hold = self.hold(i);
        let pool = |s: usize, v: f32, book: &mut Book| book.serial().pool[s] += v as f64;
        for (s, sign) in [(fd.from, -1.0f32), (fd.to, 1.0f32)] {
            let v = amt * sign;
            match s {
                engine::W_STANDING => self.water[i] += v,
                engine::W_SOIL => self.moist[i] += v / hold,
                engine::W_VAPOUR => self.vapor[i] += v,
                engine::N_SOIL => self.nutr[i] += v,
                engine::N_DISS => self.diss[i] += v,
                engine::W_GROUND => self.gw[i] += v,
                engine::N_GWDISS => self.gdiss[i] += v,
                engine::N_BED => self.bed[i] += v,
                engine::N_LIVING => self.bio[i] += v / nc,
                _ => pool(s, v, &mut self.book),
            }
        }
        let a = self.book.area_of[i] as usize;
        self.book.serial().rec(f, a, amt);
    }
}

#[inline]
pub fn mat_hold(s: &Settings, m: u8) -> f32 {
    match m {
        0 => s.soil_hold,
        1 => s.sand_hold,
        2 => s.rock_hold,
        _ => s.clay_hold,
    }
}

#[inline]
pub fn equilibrium(s: &Settings, insol: f32, lat: f32, above_sea: f32, season: f32) -> f32 {
    s.eq_base + s.eq_sun * insol + season * (1.0 - s.season_lat * lat) - s.lapse * above_sea.max(0.0)
}

#[inline]
pub fn season_at(s: &Settings, tilt: f32, day: f64) -> f32 {
    // A year starts in spring. Triangle wave instead of a sine, so results match bit for bit.
    let d = (day + YEAR_DAYS as f64 / 4.0) % YEAR_DAYS as f64;
    let phase = (d / YEAR_DAYS as f64) as f32;
    let tri = 1.0 - 4.0 * (phase - 0.5).abs();
    s.season_amp * tilt * tri
}

/// Time spent in each phase by the main thread, nanoseconds (index: phase; 15: whole-world jobs).
pub static PROF: [std::sync::atomic::AtomicU64; 16] = [const { std::sync::atomic::AtomicU64::new(0) }; 16];
pub const PROF_NAMES: [&str; 16] = ["ground", "run out", "run in", "heat", "evaporate", "blow", "rain", "seep", "gw out", "gw in", "life", "gw prep", "", "", "begin", "serial"];

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    SeaAndSoil,
    RunOut,
    RunIn,
    HeatSpread,
    Evaporate,
    Blow,
    Rain,
    Seep,
    GwOut,
    GwIn,
    Life,
    GwPrep,
}

fn plan(c: &Ctx) -> Vec<Phase> {
    let mut p = Vec::with_capacity(16);
    if c.water_sub > 0 {
        p.push(Phase::SeaAndSoil);
        for _ in 0..c.water_sub {
            p.push(Phase::RunOut);
            p.push(Phase::RunIn);
        }
    }
    if c.dt_air > 0.0 {
        p.push(Phase::HeatSpread);
        p.push(Phase::Evaporate);
        for _ in 0..c.air_sub {
            p.push(Phase::Blow);
            p.push(Phase::Rain);
        }
    }
    if c.dt_life > 0.0 {
        p.push(Phase::GwPrep);
        p.push(Phase::GwOut);
        p.push(Phase::GwIn);
        p.push(Phase::Seep);
        p.push(Phase::Life);
    }
    p
}

fn worker(wp: &WPtr, me: usize, t: usize, steps: u64, bar: &engine::Spin, slot: &Slot) {
    for _ in 0..steps {
        if me == 0 {
            let t0 = crate::clock::now_ns();
            let wd = unsafe { &mut *wp.0 };
            let c = wd.begin_step();
            crate::clock::lap(t0, &PROF[14]);
            unsafe { *slot.0.get() = Some(c) };
        }
        if t > 1 {
            bar.wait();
        }
        let c = unsafe { (*slot.0.get()).unwrap() };
        let nb = c.bands.1;
        let p = plan(&c);
        let mut sub = 0;
        for ph in p.iter() {
            let t0 = if me == 0 { crate::clock::now_ns() } else { None };
            let mut b = me;
            while b < nb {
                let (y0, y1) = c.bands.r(b);
                match ph {
                    Phase::SeaAndSoil => crate::flows::ground(&c, b, y0, y1),
                    Phase::RunOut => crate::flows::run_out(&c, b, y0, y1),
                    Phase::RunIn => crate::flows::run_in(&c, b, y0, y1),
                    Phase::HeatSpread => crate::flows::heat_spread(&c, b, y0, y1),
                    Phase::Evaporate => crate::flows::evaporate(&c, b, y0, y1),
                    Phase::Blow => crate::flows::blow(&c, b, y0, y1, sub),
                    Phase::Rain => crate::flows::rain(&c, b, y0, y1),
                    Phase::Seep => crate::plants::seep(&c, b, y0, y1),
                    Phase::GwPrep => crate::flows::gw_prep(&c, b, y0, y1),
                    Phase::GwOut => crate::flows::gw_out(&c, b, y0, y1),
                    Phase::GwIn => crate::flows::gw_in(&c, b, y0, y1),
                    Phase::Life => crate::plants::life(&c, b, y0, y1),
                }
                b += t;
            }
            crate::clock::lap(t0, &PROF[*ph as usize]);
            if *ph == Phase::Rain {
                sub += 1;
            }
            if t > 1 {
                bar.wait();
            }
        }
        if me == 0 {
            let t0 = crate::clock::now_ns();
            let wd = unsafe { &mut *wp.0 };
            wd.end_step(&c);
            crate::clock::lap(t0, &PROF[15]);
        }
    }
}
