//! Bodies: a list of parts. Everything below is worked out from the part numbers, never declared.

use crate::materials::Tables;

#[derive(Clone, Debug)]
pub struct Part {
    pub mark: u8,
    pub name: &'static str,
    pub len: f64,
    pub wid: f64,
    pub thick: f64,
    pub edge: f64,
    pub freedom: f64,
    pub mover: f64,
    /// strength as a mover at full lean mass; `mover` is this times lean over full lean (docs/BODY.md section 7)
    pub mover0: f64,
    pub lined: bool,
    pub mat: usize,
}

impl Part {
    pub fn weight(&self) -> f64 {
        self.len * self.wid * self.thick * 1000.0
    }
    pub fn push(&self) -> f64 {
        self.mover * self.wid * self.thick * 300000.0
    }
    pub fn stroke(&self, held_len: f64) -> f64 {
        (self.len + held_len) * self.freedom
    }
    pub fn strike_energy(&self, held_len: f64) -> f64 {
        self.push() * self.stroke(held_len)
    }
    pub fn grip(&self) -> f64 {
        self.push() * self.freedom
    }
    pub fn reach(&self, held_len: f64) -> f64 {
        self.len + 0.3 + held_len
    }
    pub fn contact_area(&self) -> f64 {
        self.wid * self.thick * (1.0 - 0.9 * self.edge)
    }
}

#[allow(clippy::too_many_arguments)]
fn part(mark: u8, name: &'static str, len: f64, wid: f64, thick: f64, edge: f64, freedom: f64, mover: f64, lined: bool, mat: usize) -> Part {
    Part { mark, name, len, wid, thick, edge, freedom, mover, mover0: mover, lined, mat }
}

/// The seed creature, hand-made, one kind. Trunk, jaw, two forelimbs, two hindlimbs, tail.
pub fn seed_body(t: &Tables) -> Vec<Part> {
    let flesh = t.id("flesh");
    let tooth = t.id("tooth");
    vec![
        part(1, "trunk", 0.35, 0.12, 0.10, 0.0, 0.0, 0.0, false, flesh),
        part(2, "jaw", 0.10, 0.08, 0.06, 0.6, 0.3, 0.4, true, tooth),
        part(3, "forelimb", 0.25, 0.03, 0.03, 0.1, 0.9, 0.5, false, flesh),
        part(3, "forelimb", 0.25, 0.03, 0.03, 0.1, 0.9, 0.5, false, flesh),
        part(4, "hindlimb", 0.30, 0.05, 0.05, 0.0, 0.5, 0.6, false, flesh),
        part(4, "hindlimb", 0.30, 0.05, 0.05, 0.0, 0.5, 0.6, false, flesh),
        part(5, "tail", 0.40, 0.02, 0.02, 0.0, 1.0, 0.3, false, flesh),
    ]
}

pub fn body_weight(parts: &[Part]) -> f64 {
    parts.iter().map(|p| p.weight()).sum()
}

/// Longest bare reach of any moving part.
pub fn bare_reach(parts: &[Part]) -> f64 {
    let mut r = 0.0;
    for p in parts {
        if p.mover > 0.0 && p.reach(0.0) > r {
            r = p.reach(0.0);
        }
    }
    r
}

// ---------- the body's budget (docs/BODY.md) ----------
//
// Lean tissue and fat, basal rate, heat and cold, overheating, the gut, water, the day-length clock and the coat.
// Only + - * / sqrt min max are used, so every platform gives the same number. Marks: [tune] may be tuned to the
// bench (BODY.md section 9) and nothing else may.

pub const TB: f64 = 38.0;
/// fat holds 33.5 kJ a gram
pub const FAT_KJ_PER_KG: f64 = 33_500.0;
/// lean tissue burned in a shortfall: 4.0 kJ a gram
pub const LEAN_BURN_KJ_PER_KG: f64 = 4_000.0;
/// rebuilding lean tissue costs 13 kJ a gram; at most 1% of full lean mass a day [tune]
pub const LEAN_BUILD_KJ_PER_KG: f64 = 13_000.0;
pub const LEAN_REBUILD_DAY: f64 = 0.01;
/// of a surplus, the share that becomes fat (the rest is lost in laying it down)
pub const FAT_LAID: f64 = 0.73;
/// fat cannot pass this share of full lean mass in kJ/33,500
pub const FAT_CAP_SHARE: f64 = 0.8;
pub const F_LO: f64 = 0.11;
pub const F_HI: f64 = 0.33;
/// lean share of a shortfall while fat is above its line; the line is this share of full lean mass in fat [tune: line and shape]
pub const P_LO: f64 = 0.06;
pub const FAT_LINE_SHARE: f64 = 0.03;
/// death by starving below this share of full lean mass
pub const LEAN_DEATH: f64 = 0.6;
/// the day-length clock: critical length and width, in minutes
pub const D_C: f64 = 720.0;
pub const D_W: f64 = 240.0;
/// the longest day of the calendar, in minutes (the early fat clock runs from it)
pub const D_LONG: f64 = 960.0;
pub const COAT_DROP: f64 = 0.32;
/// the most the coat moves toward its target in a day [tune]
pub const COAT_RATE: f64 = 0.32 / 6.0;
pub const FAT_TARGET_RATE: f64 = (F_HI - F_LO) / 5.0;
/// Kleiber: basal kJ a day per kg^0.75; lowest heat loss per degree per kg^0.5
pub const KLEIBER: f64 = 293.0;
pub const C0_PER_ROOT_KG: f64 = 13.23;
pub const K_ACT: f64 = 1.5;
/// [tune; no source read]
pub const K_WET: f64 = 1.5;
pub const HUDDLE: f64 = 0.12;
/// heat-making stops at this many times basal
pub const COLD_CEILING: f64 = 5.0;
/// damage a day for each basal rate of shortfall [tune]
pub const COLD_DAMAGE: f64 = 0.5;
/// the most heat shed per degree, in times the heat loss per degree [tune]
pub const C_MAX: f64 = 4.3;
/// kJ shed by each ml of water evaporated
pub const PANT_KJ_PER_ML: f64 = 2.43;
/// room in the gut, kg of dry matter per kg of M_ref
pub const GUT_ROOM: f64 = 0.026;
/// litres of water needed per kJ spent, and made by burning fuel
pub const WATER_PER_KJ: f64 = 0.21e-3;
pub const WATER_FROM_FUEL: f64 = 0.03e-3;
pub const WATER_NEED_SHARE: f64 = 0.10;
pub const THIRST_DEATH: f64 = 0.15;
pub const DRINK_MAX: f64 = 0.2;
/// air in the small pen, which has no seasons
pub const SMALL_PEN_AIR: f64 = 20.0;
/// local temperature is the air plus this times the cell's cover [tune]
pub const COVER_WARMTH: f64 = 4.0;
pub const DAY_MIN: f64 = 1440.0;

/// x to the power 0.75 with square roots only
pub fn pow075(x: f64) -> f64 {
    let r = x.sqrt();
    r * r.sqrt()
}

/// What one minute asks of the body.
#[derive(Clone, Copy, Debug)]
pub struct MinuteIn {
    /// local temperature, degrees
    pub temp: f64,
    /// 1 at rest, 2 for any act that is not moving, 3 for moving
    pub k: f64,
    /// weight held, kg (counts only when moving)
    pub held: f64,
    pub wet: bool,
    /// other animals at rest within one cell, at most 3 (counts only while this animal rests)
    pub huddle: u32,
    /// a moving minute's activity is multiplied by this (1 unless tiredness costs, docs/LOG.md E15 step 2b)
    pub effort: f64,
}

/// What one minute did.
#[derive(Clone, Copy, Debug, Default)]
pub struct MinuteOut {
    /// kJ spent this minute
    pub spent: f64,
    /// the part of it that is activity (k x basal, with the weight carried)
    pub activity: f64,
    /// kJ digested this minute
    pub digested: f64,
    /// the cold need, 0 to 1
    pub cold_need: f64,
    /// the cold need held to 0 from below but not to 1 from above (what a boundary Outcome's change is taken from,
    /// docs/BOUNDARY.md item 10)
    pub cold_unheld: f64,
    /// damage from heat it could not make
    pub cold_dmg: f64,
    /// litres of water lost to overheating
    pub panted: f64,
    /// litres by which the water deficit grew from spending (net of water made by burning fuel)
    pub thirst: f64,
    /// litres of water that came out of the gut with the food
    pub gut_water: f64,
    pub dead: Option<&'static str>,
    // for the ledger only (docs/LOG.md E16; read by nothing that decides): what the minute did to the body's stores
    /// dry matter that left the gut, kg (its energy all digested; the rules keep no dung)
    pub gut_dm_out: f64,
    /// lean built and burned, kg
    pub lean_built: f64,
    pub lean_burned: f64,
    /// fat laid and burned, kJ
    pub fat_laid: f64,
    pub fat_burned: f64,
    /// kJ the rules destroy: lean built at 13 kJ a gram holds the 4 kJ a gram burning it yields (the rest lost); of a
    /// surplus laid as fat, the share 1 - 0.73 is lost; fat above its cap is lost
    pub build_loss: f64,
    pub lay_loss: f64,
    pub cap_loss: f64,
}

/// The state of one animal's budget.
#[derive(Clone, Debug)]
pub struct Body {
    /// lean mass now, kg
    pub lean: f64,
    pub lean_full: f64,
    /// fat, kJ
    pub fat: f64,
    /// gut: dry matter (kg), energy (kJ), water (L), mean digestion time (minutes)
    pub g: f64,
    pub e_g: f64,
    pub w_g: f64,
    pub tau: f64,
    /// water deficit, L
    pub dw: f64,
    /// coat, 0.68 to 1
    pub coat: f64,
    /// fat target share of lean mass
    pub f_now: f64,
    // derived at the first minute of each day from M_ref = lean / 0.9
    pub m_ref: f64,
    pub b: f64,
    pub c0: f64,
    /// docs/LOG.md E18: the most fat the body may hold, as a share of full lean mass in kJ/33,500 (FAT_CAP_SHARE unless
    /// the world sets a fat limit)
    pub cap_share: f64,
    /// the appetite test's settings of the fat clock: the share runs from the longest day (`early`) instead of from
    /// 12 hours, and the top share of the target (F_HI unless set)
    pub early: bool,
    pub top: f64,
}

impl Body {
    pub fn new(lean_full: f64) -> Body {
        let mut b = Body {
            lean: lean_full,
            lean_full,
            fat: F_LO * lean_full * FAT_KJ_PER_KG,
            g: 0.0,
            e_g: 0.0,
            w_g: 0.0,
            tau: 0.0,
            dw: 0.0,
            coat: 1.0,
            f_now: F_LO,
            m_ref: 0.0,
            b: 0.0,
            c0: 0.0,
            cap_share: FAT_CAP_SHARE,
            early: false,
            top: F_HI,
        };
        b.derive();
        b
    }

    /// Basal rate and lowest heat loss per degree, from the lean mass now.
    pub fn derive(&mut self) {
        self.m_ref = self.lean / 0.9;
        self.b = KLEIBER * pow075(self.m_ref);
        self.c0 = C0_PER_ROOT_KG * self.m_ref.sqrt();
    }

    /// Total mass, kg.
    pub fn mass(&self) -> f64 {
        self.lean + self.fat / FAT_KJ_PER_KG
    }
    pub fn room(&self) -> f64 {
        GUT_ROOM * self.m_ref
    }
    pub fn fat_line(&self) -> f64 {
        FAT_LINE_SHARE * self.lean_full * FAT_KJ_PER_KG
    }
    pub fn fat_cap(&self) -> f64 {
        self.cap_share * self.lean_full * FAT_KJ_PER_KG
    }
    /// the fat target, kJ: f_now x full lean x 33,500
    pub fn fat_target(&self) -> f64 {
        self.f_now * self.lean_full * FAT_KJ_PER_KG
    }
    /// (F_t + B - F - e_g) / (4 B), not held to 0..1 (docs/BODY.md section 7)
    pub fn energy_need_raw(&self) -> f64 {
        (self.fat_target() + self.b - self.fat - self.e_g) / (4.0 * self.b)
    }
    /// the change in the raw energy need made by spending this many kJ
    pub fn energy_need_per_kj(&self) -> f64 {
        1.0 / (4.0 * self.b)
    }
    pub fn energy_need(&self) -> f64 {
        self.energy_need_raw().max(0.0).min(1.0)
    }
    /// the energy need when fat is at its cap and the gut is empty
    pub fn energy_need_at_cap(&self) -> f64 {
        (self.fat_target() + self.b - self.fat_cap()) / (4.0 * self.b)
    }
    pub fn water_need_raw(&self) -> f64 {
        self.dw / (WATER_NEED_SHARE * self.m_ref)
    }
    pub fn water_need(&self) -> f64 {
        self.water_need_raw().max(0.0).min(1.0)
    }
    /// the full need for dry matter `g` kg in the gut
    pub fn full_of(&self, g: f64) -> f64 {
        (g / self.room()).max(0.0).min(1.0)
    }
    pub fn full_need(&self) -> f64 {
        self.full_of(self.g)
    }
    /// share of full lean mass
    pub fn lean_share(&self) -> f64 {
        self.lean / self.lean_full
    }
    /// fat as a share of total mass
    pub fn fat_mass_share(&self) -> f64 {
        let f = self.fat / FAT_KJ_PER_KG;
        f / (self.lean + f)
    }

    /// Daily rates (kJ a day): activity, heat needed, energy spent.
    pub fn rates(&self, i: &MinuteIn) -> (f64, f64, f64) {
        let moving = i.k >= 3.0;
        let a = i.k * self.b * if moving { (self.mass() + i.held) / self.m_ref * i.effort } else { 1.0 };
        let resting = i.k < 2.0;
        let mut c = self.c0 * self.coat;
        if !resting {
            c *= K_ACT;
        }
        if i.wet {
            c *= K_WET;
        }
        if resting {
            c *= 1.0 - HUDDLE * i.huddle.min(3) as f64;
        }
        let h = c * (TB - i.temp).max(0.0);
        let spend = a.max(h.min(COLD_CEILING * self.b));
        (a, h, spend)
    }

    /// The most heat the body can shed per degree now (`C_MAX` times its heat loss per degree).
    fn shed_per_degree(&self, i: &MinuteIn) -> f64 {
        let resting = i.k < 2.0;
        let mut c = self.c0 * self.coat;
        if !resting {
            c *= K_ACT;
        }
        if i.wet {
            c *= K_WET;
        }
        if resting {
            c *= 1.0 - HUDDLE * i.huddle.min(3) as f64;
        }
        C_MAX * c
    }

    /// The cold need if the animal rested here (what the table mind compares places by), and the kJ a minute it
    /// would spend.
    pub fn resting_here(&self, temp: f64, wet: bool, huddle: u32) -> (f64, f64) {
        let (a, h, spend) = self.rates(&MinuteIn { temp, k: 1.0, held: 0.0, wet, huddle, effort: 1.0 });
        (((h - a) / self.b).max(0.0).min(1.0), spend / DAY_MIN)
    }

    /// The first minute of a day: the clock moves the fat target and the coat, and the derived amounts follow the
    /// lean mass. `d` is the day length in minutes; `shortening` whether the days are getting shorter.
    pub fn new_day(&mut self, d: f64, shortening: bool) {
        self.derive();
        let s = ((D_C - d) / D_W).max(0.0).min(1.0);
        let fs = if self.early { ((D_LONG - d) / (D_LONG - D_C)).max(0.0).min(1.0) } else { s };
        let target = if shortening { F_LO + (self.top - F_LO) * fs } else { F_LO };
        let step = target - self.f_now;
        self.f_now += step.max(-FAT_TARGET_RATE).min(FAT_TARGET_RATE);
        let ct = 1.0 - COAT_DROP * s;
        let cs = ct - self.coat;
        self.coat += cs.max(-COAT_RATE).min(COAT_RATE);
    }

    /// Put food in the gut. Refused (false) when its dry matter does not fit.
    pub fn eat(&mut self, dm: f64, kj: f64, water: f64, tau: f64) -> bool {
        if self.g + dm > self.room() {
            return false;
        }
        let g1 = self.g + dm;
        self.tau = if g1 > 0.0 { (self.g * self.tau + dm * tau) / g1 } else { tau };
        self.g = g1;
        self.e_g += kj;
        self.w_g += water;
        true
    }

    /// A drink: at most 0.2 L and never more than the deficit.
    pub fn drink(&mut self) -> f64 {
        let d = self.dw.min(DRINK_MAX).max(0.0);
        self.dw -= d;
        d
    }

    /// One minute.
    pub fn minute(&mut self, i: &MinuteIn) -> MinuteOut {
        let mut o = MinuteOut::default();
        let g0 = self.g;
        // digesting: the share 1 / tau of the gut leaves it
        if self.g > 0.0 {
            let share = if self.g < 1e-7 || self.tau <= 1.0 { 1.0 } else { 1.0 / self.tau };
            o.digested = self.e_g * share;
            o.gut_water = self.w_g * share;
            self.g -= self.g * share;
            self.e_g -= o.digested;
            self.w_g -= o.gut_water;
            if share >= 1.0 {
                self.g = 0.0;
                self.e_g = 0.0;
                self.w_g = 0.0;
            }
        }
        o.gut_dm_out = g0 - self.g;
        let (a, h, spend_day) = self.rates(i);
        let b = self.b;
        o.activity = a / DAY_MIN;
        o.spent = spend_day / DAY_MIN;
        o.cold_unheld = ((h - a) / b).max(0.0);
        o.cold_need = o.cold_unheld.min(1.0);
        if h > COLD_CEILING * b {
            o.cold_dmg = COLD_DAMAGE * (h - COLD_CEILING * b) / b / DAY_MIN;
        }
        // overheating: the surplus heat leaves as water
        {
            let shed = self.shed_per_degree(i) * (TB - i.temp).max(0.0);
            if a > shed {
                o.panted = (a - shed) / PANT_KJ_PER_ML / 1000.0 / DAY_MIN;
            }
        }
        // the budget
        let net = o.digested - o.spent;
        if net >= 0.0 {
            let mut s = net;
            if self.lean < self.lean_full {
                let kg = (LEAN_REBUILD_DAY * self.lean_full / DAY_MIN).min(s / LEAN_BUILD_KJ_PER_KG).min(self.lean_full - self.lean);
                self.lean += kg;
                s -= kg * LEAN_BUILD_KJ_PER_KG;
                o.lean_built = kg;
                o.build_loss = kg * (LEAN_BUILD_KJ_PER_KG - LEAN_BURN_KJ_PER_KG);
            }
            let f0 = self.fat;
            self.fat = (self.fat + FAT_LAID * s).min(self.fat_cap().max(self.fat));
            o.fat_laid = self.fat - f0;
            o.lay_loss = s - FAT_LAID * s;
            o.cap_loss = FAT_LAID * s - o.fat_laid;
        } else {
            let s = -net;
            let line = self.fat_line();
            let p = if self.fat > line { P_LO } else { 1.0 - (1.0 - P_LO) * self.fat / line };
            let mut from_lean = p * s;
            let mut from_fat = s - from_lean;
            if from_fat > self.fat {
                from_lean += from_fat - self.fat;
                from_fat = self.fat;
            }
            self.fat -= from_fat;
            self.lean -= from_lean / LEAN_BURN_KJ_PER_KG;
            o.fat_burned = from_fat;
            o.lean_burned = from_lean / LEAN_BURN_KJ_PER_KG;
        }
        // water
        o.thirst = (WATER_PER_KJ - WATER_FROM_FUEL) * o.spent;
        self.dw = (self.dw + o.thirst + o.panted - o.gut_water).max(0.0);
        if self.lean < LEAN_DEATH * self.lean_full {
            o.dead = Some("hunger");
        } else if self.dw >= THIRST_DEATH * self.m_ref {
            o.dead = Some("thirst");
        }
        o
    }
}

/// Air of a minute of a day (degrees) with the pen's day shape: coldest at 05:00 (mean - swing), warmest at 15:00
/// (mean + swing), straight lines between, wrapping midnight.
pub fn air_shape(mean: f64, swing: f64, m: f64) -> f64 {
    if m >= 300.0 && m <= 900.0 {
        mean - swing + 2.0 * swing * (m - 300.0) / 600.0
    } else {
        let mm = if m < 300.0 { m + 1440.0 } else { m };
        mean + swing - 2.0 * swing * (mm - 900.0) / 840.0
    }
}
