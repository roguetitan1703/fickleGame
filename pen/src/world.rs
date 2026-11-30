//! The pen: set-up, growth, the tick loop and what a creature does each tick.

use crate::body::*;
use crate::diary::Diary;
use crate::materials::*;
use crate::meet::Outcome;
use crate::mind::*;
use crate::rng::*;
use crate::things::*;
use std::collections::{BTreeMap, BTreeSet};

/// MEASURING only (supply print): FICKLE_SUPPLY=1 turns it on (see `World::supply_row`).
pub fn supply_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("FICKLE_SUPPLY").map_or(false, |v| v == "1"))
}

thread_local! {
    /// MEASURING only (supply print): kJ grown by material since the last row, in the thread running the world
    static SUP_GROWN: std::cell::RefCell<Vec<f64>> = std::cell::RefCell::new(Vec::new());
}

/// MEASURING only (opening print): FICKLE_OPEN=1 turns it on: `OPN` rows to stderr at each strike, push or grip on a
/// thing (`meet::resolve`), `HLD` rows to stderr at the start of each day (`World::hold_rows`), `hld` rows in the
/// decision print, and brain-a's explain adds each option's record and its totals recounted at other weights of A_F.
pub fn open_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("FICKLE_OPEN").map_or(false, |v| v == "1"))
}

fn sup_book(mat: usize, kj: f64) {
    SUP_GROWN.with(|g| {
        let mut g = g.borrow_mut();
        if g.len() <= mat {
            g.resize(mat + 1, 0.0);
        }
        g[mat] += kj;
    });
}

pub const DAY: i64 = 1440;
/// The body's budget (energy, water, heat, the gut) is in `body.rs` and docs/BODY.md.
pub const HEAL: f64 = 0.1 / 1440.0;
pub const N_CREATURES: usize = 6;
pub const BLOCK: i32 = 8;
/// Days in a year of the big world; four seasons of 15 days, spring first.
pub const YEAR: i64 = 60;
/// Season means (spring, summer, autumn, winter) in degrees, and the swing of a day about its mean.
// Lead, 27 Nov: winter was -2. A bare creature then burned more in a winter than the most fat it can carry.
pub const SEASON_MEAN: [f64; 4] = [12.0, 22.0, 10.0, 2.0];
/// Lead, 27 Nov: a run starts on the first day of summer. Starting in spring starved every founder by day 6.
pub const YEAR_START: i64 = 15;
pub const DAY_SWING: f64 = 6.0;
pub const WET_TICKS: i64 = 60;
pub const TERRAIN_OVERHANG: u8 = 1;
pub const TERRAIN_THICKET: u8 = 2;
pub const COVER_OVERHANG: f64 = 0.8;
pub const COVER_THICKET: f64 = 0.5;
pub const COVER_CAP: f64 = 0.9;
/// Big pen shelters. Lead, A2 fourth pass: 16 rock overhangs (was 6) and 40 thickets (was 8).
pub const BIG_OVERHANGS: u64 = 16;
pub const BIG_THICKETS: u64 = 40;
// Big world plant dials (marked constants, tuned in part 3): the same kinds as the small pen, four times as many.
pub const BIG_BUSHES: u32 = 24;
pub const BIG_TREES: u32 = 16;
pub const BIG_BERRIES: u32 = 12;
pub const BIG_NUT_TREES: u32 = 8;
pub const BIG_SMALL_STONES: u32 = 48;
pub const BIG_MEDIUM_STONES: u32 = 32;
pub const BIG_FLAT_STONES: u32 = 32;
pub const BIG_STICKS: u32 = 32;
pub const BIG_LOGS: u32 = 12;
/// Ticks between fruit on a fruit plant in the big world (240 in the small pen); the tuned dial of part 3.
// Lead, 27 Nov, second pass: 320 offered about what 12 creatures burn (they took in 1,850 kJ a day each and burned 2,130, in
// summer). The design asks for three times that: 24 bushes x 12 fruit a day x 300 kJ is 86,000 kJ within reach.
pub const BIG_FRUIT_EVERY: i64 = 120;
/// Season bits: spring 1, summer 2, autumn 4, winter 8.
pub const S_ALL: u8 = 15;
// Lead, 27 Nov: fruit also grows in spring; a spring with only grubs fed a fifth of what 12 creatures eat.
pub const S_FRUIT: u8 = 1 | 2 | 4;
pub const S_BERRY: u8 = 2;
pub const S_NUT: u8 = 4;
pub const S_GRUB: u8 = 1 | 2 | 4;
pub const S_CAP: u8 = 4;
// Milestone 2, build A2 (big world only): a living place. Numbers from the lead's design note.
/// In autumn each tree and nut tree drops a leaf this often (ticks), within 3 m.
pub const LEAF_EVERY: i64 = 180;
pub const S_LEAF: u8 = 4;
/// Root patches, each growing one tuft; a new tuft this many ticks after the last is gone (broken); a tuft
/// moved off its patch is still the patch's one tuft.
// Lead, second pass: 48 patches and 3 days gave only 427 kJ per creature a day; now 96 and 2 days.
pub const ROOT_PATCHES: u64 = 96;
pub const TUFT_BACK: u32 = 2 * 1440;
/// Hoppers: one appears every HOPPER_EVERY ticks while fewer than HOPPER_MAX are alive, spring to autumn.
pub const HOPPER_MAX: usize = 30;
pub const HOPPER_EVERY: i64 = 60;
pub const S_HOPPER: u8 = 1 | 2 | 4;
/// Chance of rain on a day, by season (spring, summer, autumn, winter); a creature in a cell with cover below
/// RAIN_COVER is wet while it rains.
pub const RAIN_CHANCE: [f64; 4] = [0.4, 0.2, 0.4, 0.3];
pub const RAIN_COVER: f64 = 0.3;
/// Hives: this many, each on a tree's cell at HIVE_HEIGHT; a broken hive is back after HIVE_BACK ticks of summer.
pub const HIVES: usize = 6;
// Lead, second pass: 0.5 m (was 0.8), and guard reach 0.9 m (was 0.6).
pub const HIVE_HEIGHT: f64 = 0.5;
pub const HIVE_BACK: u32 = 10 * 1440;
pub const S_HIVE: u8 = 2;

/// A place that grows one thing again some time after it is gone (a root patch, a hive's tree).
#[derive(Clone)]
pub struct Site {
    pub x: i32,
    pub y: i32,
    pub id: u32,
    pub timer: u32,
}

/// The calendar a world carries (a setting, docs/HAND-DAY.md section 4): days in its year and the first year day of
/// each season (spring, summer, autumn, winter; spring begins on day 0). Every rule keyed to a season reads it, so a
/// season lasts as many days as the calendar gives it; rates per day do not change.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Calendar {
    pub year: i64,
    pub starts: [i64; 4],
}

/// The calendar of the old pen: 60 days, four seasons of 15.
pub const CAL_OLD: Calendar = Calendar { year: YEAR, starts: [0, 15, 30, 45] };
/// World A (docs/LOG.md E10): 160 days; spring days 0-34, summer 35-74, autumn 75-109, hard season 110-159.
pub const CAL_A: Calendar = Calendar { year: 160, starts: [0, 35, 75, 110] };

impl Calendar {
    /// Days in season k.
    pub fn len(&self, k: usize) -> i64 {
        if k == 3 {
            self.year - self.starts[3]
        } else {
            self.starts[k + 1] - self.starts[k]
        }
    }

    /// The middle day of season k: its first day plus half its length, rounded down (day 7 of 15 in the old pen).
    pub fn mid(&self, k: usize) -> i64 {
        self.starts[k] + self.len(k) / 2
    }

    /// The season of a year day.
    pub fn season_of_day(&self, yd: i64) -> usize {
        let mut s = 0;
        for k in 1..4 {
            if yd >= self.starts[k] {
                s = k;
            }
        }
        s
    }

    /// The season of a tick for a run whose first day is year day `start`.
    pub fn season_at(&self, tick: i64, start: i64) -> usize {
        self.season_of_day((tick / DAY + start) % self.year)
    }

    /// Mean air temperature of a run day: each season's mean belongs to its middle day, straight lines between.
    pub fn day_mean(&self, day: i64, start: i64) -> f64 {
        let yd = (day + start) % self.year;
        // the segment from the middle of season a to the middle of the next that holds this day
        let mut a = 3;
        for k in 0..4 {
            let span = (self.mid((k + 1) % 4) - self.mid(k)).rem_euclid(self.year);
            if (yd - self.mid(k)).rem_euclid(self.year) < span {
                a = k;
                break;
            }
        }
        let b = (a + 1) % 4;
        let span = (self.mid(b) - self.mid(a)).rem_euclid(self.year);
        let f = (yd - self.mid(a)).rem_euclid(self.year) as f64 / span as f64;
        SEASON_MEAN[a] * (1.0 - f) + SEASON_MEAN[b] * f
    }

    /// Day length in minutes and whether the days are getting shorter: straight lines from 480 on the middle day of
    /// winter up to 960 on the middle day of summer and back (the middles `day_mean` uses).
    pub fn day_length(&self, big: bool, day: i64, start: i64) -> (f64, bool) {
        if !big {
            return (960.0, false);
        }
        let yd = (day + start) % self.year;
        let u = (yd - self.mid(3)).rem_euclid(self.year); // days since winter's middle day
        let rise = (self.mid(1) - self.mid(3)).rem_euclid(self.year);
        let fall = self.year - rise;
        let tri = if u <= rise { -1.0 + 2.0 * u as f64 / rise as f64 } else { 1.0 - 2.0 * (u - rise) as f64 / fall as f64 };
        (720.0 + 240.0 * tri, u > rise || u == 0)
    }
}

/// How things decay (a setting a world carries; docs/LOG.md E10 step 2). Off is the old pen: only the material
/// changes of the reaction table (sweet pulp to rotten pulp, leaf to leaf mould), nothing removed, every hopper gone
/// at the hard season's first minute. On: a thing lying on the ground (not in water, not attached, not a tuft on its
/// own patch, not a thing that wanders) is removed with its contents once it has lain there for its material's
/// `gone` time (materials.rs); fruit falls after `hang_max` minutes hanging at most; a thing that wanders lives
/// `wander_life` minutes and is no longer cleared at the hard season.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Decay {
    pub on: bool,
    pub hang_max: u32,
    pub wander_life: i64,
}

pub const DECAY_OLD: Decay = Decay { on: false, hang_max: 0, wander_life: 0 };
pub const DECAY_A: Decay = Decay { on: true, hang_max: 5 * 1440, wander_life: 20 * DAY };

/// Food by rate (a setting a world carries; docs/LOG.md E11, docs/HAND-DAY.md sections 2 and 3). Off is the old food.
/// On, set-up and growth read these amounts instead of the old ones: low bushes become scattered stands bearing in
/// turn, with small fruit; fruit trees, nut trees and root patches grow at their own rates. Berries, leaves, hoppers,
/// caps, grubs and hives are as before.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FoodRate {
    pub on: bool,
    /// Fresh weight (kg) of a fruit on a stand (a tree's fruit keeps the prototype's weight).
    pub stand_fruit_kg: f64,
    /// Stands, each placed on a random land cell by seeded draw, no two closer than `stand_gap` cells (straight-line
    /// distance between cell centres).
    pub stands: u32,
    pub stand_gap: i32,
    /// Each stand's cycle in days, with a phase drawn once (whole days, 0 to cycle - 1): it bears on the first `stand_bear`
    /// days of each cycle and is bare for the rest.
    pub stand_cycle: i64,
    pub stand_bear: i64,
    /// While bearing: one fruit every `stand_every` minutes (spring to autumn) or `stand_every_hard` (the hard season)
    /// while fewer than `stand_cap` hang. At the start a bearing stand holds `stand_start`, a bare one none.
    pub stand_every: i64,
    pub stand_every_hard: i64,
    pub stand_cap: usize,
    pub stand_start: usize,
    /// Minutes between fruit on a fruit tree (its cap, seasons, falling and shaking as before).
    pub tree_every: i64,
    /// Minutes between nuts dropped by a nut tree, in autumn.
    pub nut_every: i64,
    /// Root patches (regrowth as before).
    pub patches: u64,
}

pub const FOOD_OLD: FoodRate = FoodRate { on: false, stand_fruit_kg: 0.0, stands: 0, stand_gap: 0, stand_cycle: 0, stand_bear: 0, stand_every: 0, stand_every_hard: 0, stand_cap: 0, stand_start: 0, tree_every: 0, nut_every: 0, patches: 0 };
/// docs/LOG.md E11 (b): the lead's amounts.
pub const FOOD_RATE: FoodRate = FoodRate {
    on: true,
    stand_fruit_kg: 0.0112,
    stands: 120,
    stand_gap: 5,
    stand_cycle: 40,
    stand_bear: 10,
    stand_every: 80,
    stand_every_hard: 400,
    stand_cap: 2,
    stand_start: 1,
    tree_every: 480,
    nut_every: 1440,
    patches: 12,
};

/// What a body perceives and can act on (a setting a world carries; docs/LOG.md E13). Off is the old rule: the 8
/// nearest things and animals in sense range. On: every thing and animal within reach (at most 1 cell away each way,
/// the rule that decides whether an act can target a thing), nearest first, up to `cap`; then the `beyond` nearest of
/// those outside reach and in sense range. The nearest water in range follows, as always.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reach {
    pub on: bool,
    pub cap: usize,
    pub beyond: usize,
}

pub const REACH_OLD: Reach = Reach { on: false, cap: 0, beyond: 8 };
/// docs/LOG.md E13: the lead's amounts.
pub const REACH_A: Reach = Reach { on: true, cap: 24, beyond: 8 };

/// 0 spring, 1 summer, 2 autumn, 3 winter (with the default start day; a world uses its own, `World::season`).
pub fn season_of(tick: i64) -> usize {
    season_at(tick, YEAR_START)
}

/// The season of a tick for a run whose first day is day `start` of the year (docs/TESTS.md T2: a setting).
pub fn season_at(tick: i64, start: i64) -> usize {
    CAL_OLD.season_at(tick, start)
}

/// Mean air temperature of a day: each season's value belongs to its middle day (day 7 of 15), straight lines between.
pub fn day_mean(day: i64) -> f64 {
    day_mean_at(day, YEAR_START)
}

pub fn day_mean_at(day: i64, start: i64) -> f64 {
    CAL_OLD.day_mean(day, start)
}

/// Air temperature: coldest at 05:00 (mean - 6), warmest at 15:00 (mean + 6), straight lines between, wrapping midnight.
pub fn air_at(tick: i64) -> f64 {
    air_at_start(tick, YEAR_START)
}

pub fn air_at_start(tick: i64, start: i64) -> f64 {
    air_at_cal(&CAL_OLD, tick, start)
}

pub fn air_at_cal(cal: &Calendar, tick: i64, start: i64) -> f64 {
    air_shape(cal.day_mean(tick / DAY, start), DAY_SWING, (tick % DAY) as f64)
}

/// The year's signal for a day of the run: day length D in minutes, and whether the days are getting shorter. D runs
/// in straight lines from 960 on the middle day of summer to 480 on the middle day of winter (the middles `day_mean`
/// uses); the small pen has no seasons and keeps 960 (docs/BODY.md section 8).
pub fn day_length_of(big: bool, day: i64) -> (f64, bool) {
    day_length_at(big, day, YEAR_START)
}

pub fn day_length_at(big: bool, day: i64, start: i64) -> (f64, bool) {
    CAL_OLD.day_length(big, day, start)
}

/// The cell to go to for a block: its centre cell, or the nearest walkable cell of the block
/// (ties by lowest y then x). SPEC GAP 1: the centre of an 8 x 8 block is taken as cell (4,4) of it.
pub fn block_goal(w: &World, bx: i32, by: i32) -> Option<(i32, i32)> {
    let (cx, cy) = (bx * BLOCK + 4, by * BLOCK + 4);
    let mut best: Option<(i32, i32, i32)> = None;
    for y in by * BLOCK..(by + 1) * BLOCK {
        for x in bx * BLOCK..(bx + 1) * BLOCK {
            if !w.walkable(x, y) {
                continue;
            }
            let d = (x - cx) * (x - cx) + (y - cy) * (y - cy);
            if best.map_or(true, |b| d < b.0) {
                best = Some((d, x, y));
            }
        }
    }
    best.map(|b| (b.1, b.2))
}

/// docs/LOG.md E15 step 3: the materials' colour numbers permuted among themselves, and their smell numbers among
/// themselves, by seeded draws from the world's seed on a stream of their own (`p::LOOKS`), so no other draw of the world
/// changes. A shuffle from the last row down: row i takes the number of a row drawn from 0..=i. Numbers shared before
/// may be shared after; how many distinct numbers there are stays.
pub fn deal_looks(t: &mut Tables, seed: u64) {
    deal_looks_on(t, seed, p::LOOKS);
}

/// `deal_looks` from the stream of `purpose` (docs/LOG.md E16 change `looks` deals the numbers the world has again, on
/// the stream `p::CHANGE`).
pub fn deal_looks_on(t: &mut Tables, seed: u64, purpose: u64) {
    let n = t.mats.len();
    let mut d = Draw::new(seed, 0, 0, purpose);
    for i in (1..n).rev() {
        let j = d.below(i + 1);
        let c = t.mats[i].colour;
        t.mats[i].colour = t.mats[j].colour;
        t.mats[j].colour = c;
    }
    let mut d = Draw::new(seed, 1, 0, purpose);
    for i in (1..n).rev() {
        let j = d.below(i + 1);
        let s = t.mats[i].smell;
        t.mats[i].smell = t.mats[j].smell;
        t.mats[j].smell = s;
    }
}

/// docs/LOG.md E19, sizes dealt: scale a thing as it is made by the mass factor `f`. Its weight (and so the energy and
/// water it holds) by f; its length, width, thickness and skin by the square root of f; its end area by f. Hardness,
/// toughness, colour, smell and decay belong to its material and do not change; `edge` is a share (sharpness), not a
/// length, and does not change.
pub fn deal_size(t: &mut Thing, f: f64) {
    let r = f.sqrt();
    t.size = f;
    t.weight *= f;
    t.len *= r;
    t.wid *= r;
    t.thick *= r;
    t.skin *= r;
    t.end_area *= f;
}

/// docs/LOG.md E24, the supply held: what a draw of `World::held_draw` is for (its lane): fruit grown at set-up and
/// later; nuts and leaves dropped; hoppers made; caps grown by a log; what grows in or under a thing; a tuft's, a hive's
/// and a root's regrowth time; what is made under a thing with it; a log's grubs at set-up. Caps on how many may hang,
/// stand, wander or lie in or under a holder are not changed.
const L_FRUIT_START: u64 = 1;
const L_FRUIT: u64 = 2;
const L_NUT: u64 = 3;
const L_LEAF: u64 = 4;
const L_HOPPER: u64 = 5;
const L_CAP: u64 = 7;
const L_REGEN: u64 = 10;
const L_TUFT: u64 = 11;
const L_HIVE: u64 = 12;
const L_ROOT: u64 = 13;
const L_UNDER: u64 = 14;
const L_LOG_START: u64 = 15;

pub fn is_day(tick: i64) -> bool {
    let m = tick % DAY;
    (360..1080).contains(&m)
}

#[derive(Clone, Copy)]
pub struct Settings {
    pub hurt_share: f64,
    pub curiosity: f64,
    /// A dial of the world, not of the mind: how many low bushes of easy fruit the pen has (6 in the spec).
    pub bushes: u32,
    /// Discomfort felt per kJ of work beyond resting (tune).
    pub effort: f64,
    /// How far a creature believes what it saw another do: 0 turns watching off (tune).
    pub watch_trust: f64,
    /// A dial of the world: how many creatures (6 in the spec). Food, stones, sticks and logs scale with it.
    pub creatures: u32,
    /// The big pen: 96 x 96, two ponds, seasons, cover, cold and fat. Off is the small pen, as it always was.
    pub big: bool,
    /// A resting creature may skip a full decision on a tick (can change results; off by default).
    pub lazy_rest: bool,
    /// What moving on is worth per unit of discomfort that nothing here eases (tune).
    pub search: f64,
    /// The day of the year (0 = the first day of spring) the run starts on; YEAR_START unless set (docs/TESTS.md T2).
    pub year_start: i64,
    /// The world's calendar (CAL_OLD unless set; read only in the big world).
    pub cal: Calendar,
    /// How things decay (DECAY_OLD unless set).
    pub decay: Decay,
    /// Food by rate (FOOD_OLD unless set; read only in the big world).
    pub food: FoodRate,
    /// What a body perceives and can act on (REACH_OLD unless set).
    pub reach: Reach,
    /// The knower (a measuring tool, docs/LOG.md E13) passes over food that another living animal is nearer to. Read
    /// only by the knower; off unless set.
    pub yields: bool,
    /// docs/LOG.md E15 step 1, a setting of the finder (read only by it): it looks about for at most this many minutes
    /// of moving on a day; 0 = no limit (the default).
    pub look_limit: i64,
    /// docs/LOG.md E15 step 2a: what the body reports to a boundary mind (READINGS_OLD unless set).
    pub readings: Readings,
    /// docs/LOG.md E15 step 2b: what tiredness costs (TIRED_OLD unless set).
    pub tired: TiredCost,
    /// docs/LOG.md E15 step 3: the colour and smell numbers of the materials dealt afresh from the world's seed at set-up
    /// (off unless set).
    pub looks_dealt: bool,
    /// docs/LOG.md E16 (a): a dead animal leaves its body lying on its cell (off unless set).
    pub dead_body: bool,
    /// docs/LOG.md E16 (b): a change of the world on a given day (none unless set).
    pub change: Change,
    /// The contract between body and brain (docs/CONTRACT.md): 1 unless set; 2 (world A, plain readings) is version 2.
    pub contract: u8,
    /// Contract 2: each perceived animal's row carries what it is doing (off unless set; read only under contract 2).
    pub watch: bool,
    /// For diagnosis only (`--contract-off LIST`): under contract 2, the parts named (bits `OFF_*`) behave as under
    /// contract 1. 0 unless set; read only under contract 2.
    pub contract_off: u8,
    /// Contract 3 (`--contract 3`; contract is 2 as well): see `appetite`.
    pub contract3: bool,
    /// docs/LOG.md E18: the most fat a body may hold, as a share of its full lean mass in kJ/33,500 (FAT_CAP_SHARE unless
    /// set).
    pub fat_cap: f64,
    /// The appetite test (off unless set): the finder wants no food while its fat plus gut energy is at or over the
    /// body's fat target; the body's fat clock runs from the longest day; the top share of the fat target.
    pub finder_eats_to_target: bool,
    pub fat_early: bool,
    pub fat_top: f64,
    /// docs/LOG.md E19: sizes dealt per world and per thing (off unless set).
    pub sizes_dealt: bool,
    /// docs/LOG.md E20: the big pen's ponds placed by the seed and the founders' pond drawn (off unless set).
    pub ground_dealt: bool,
    /// docs/LOG.md E24 (review five B1), the supply held when sizes are dealt: a kind dealt by the factor f is grown
    /// proportionally fewer (1/f as many at each growing, as a whole number by a seeded draw; a single thing regrowing at
    /// a site f times as slowly), so that its energy a day is what it is with sizes fixed; caps on how many may hang,
    /// stand or lie are not changed. Read only with `sizes_dealt` (off unless set).
    pub supply_held: bool,
    /// docs/LOG.md E25 (review five B2), shape dealt: each kind's width against its length dealt per world (0.8..1.25)
    /// and each thing's further (0.9..1.1), weight and energy unchanged; each fixed height at which things hang or stand
    /// dealt per world (0.8..1.25) (off unless set).
    pub shape_dealt: bool,
    /// docs/LOG.md E28 (`--told new|old`, new unless set): with old, the finder (a measuring tool) judges what a take-in
    /// gives by the materials as they were before the world's change, from the change day on (`World::mats_before`);
    /// a material made by the change is unknown to it. With new (the behaviour before the switch) it reads them as they
    /// are now. Nothing else in the world reads this.
    pub told_old: bool,
    /// The second re-check of review six (`--change-seed N`, none unless set): `harm` draws the food it makes harmful
    /// by this seed (`World::harm_instance`); none: the fixed swap.
    pub change_seed: Option<u64>,
}

/// `--contract-off` parts (for diagnosis only): the clock given; the plain rows and no spare places; the reserve reading
/// without lean tissue; ties broken by thing number; a part's sort number given; a thing touched by any act made on it,
/// also one that could not reach it (review five A5 item 2).
pub const OFF_CLOCK: u8 = 1;
pub const OFF_ROWS: u8 = 2;
pub const OFF_RESERVE: u8 = 4;
pub const OFF_ORDER: u8 = 8;
pub const OFF_SORT: u8 = 16;
pub const OFF_TOUCH: u8 = 32;
/// Contract 3 only: place 6 of the readings (fat short of the body's target) reads 0 again (the early fat clock stays).
pub const OFF_APPETITE: u8 = 64;
/// The parts' names for `--contract-off`, by bit order.
pub const OFF_NAMES: [&str; 7] = ["clock", "rows", "reserve", "order", "sort", "touch", "appetite"];

impl Settings {
    /// Contract 2 is on and the part `off` (an `OFF_*` bit) has not been turned back to contract 1.
    pub fn c2(&self, off: u8) -> bool {
        self.contract == 2 && self.contract_off & off == 0
    }
    /// Contract 3 (contract 2 plus the early fat clock and place 6 of the readings) is on and place 6 has not been turned back.
    pub fn appetite(&self) -> bool {
        self.contract == 2 && self.contract3 && self.contract_off & OFF_APPETITE == 0
    }
}

/// A change of the world (docs/LOG.md E16 (b)), applied at the first minute of run day `at`, before anything else of
/// that minute. Kinds: CH_LOOKS every material's colour and smell numbers dealt again from a new seeded stream; CH_HARM
/// the stand fruit's material (sweet pulp, which tree fruit is made of too) harmful per gram as bitter pulp; CH_HARM_STAND
/// the stand fruit alone (its fruit moved to a material of its own, `materials::add_stand_pulp_row`); CH_EARLY the hard
/// season of the year holding day `at` begins EARLY_DAYS sooner (every rule keyed to the calendar reads it:
/// `World::cal_at`); CH_MOVE every stand removed with the fruit hanging on it and placed afresh; CH_ROOT root spots.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Change {
    pub kind: u8,
    pub at: i64,
}

/// The second re-check of review six: the days before the change whose take-ins `harm_instance` draws from, and the
/// purpose number of its draw.
pub const HARM_INSTANCE_DAYS: usize = 20;
pub const HARM_INSTANCE_PURPOSE: u64 = 0x4841_524d;
/// docs/LOG.md fourth re-check: a candidate other than the most-eaten needs this many take-ins per animal alive at the
/// change day over the 20 days before.
pub const HARM_FLOOR: u64 = 20;
/// docs/LOG.md E39 (the ruling on Agent A's pages): the damage one take-in of the drawn food's mean weight costs (of the
/// damage that kills, 1). E39 result: 0.05 (0.15 killed a learner that needs three bites).
pub const HARM_BITE: f64 = 0.05;

/// docs/LOG.md fifth re-check: the place among `len` candidates the draw of change seed `n` picks in the world of seed
/// `world` (the world's seed mixed in, so one change seed lands on different places in different worlds).
pub fn harm_position(n: u64, world: u64, len: usize) -> usize {
    if len == 0 {
        0
    } else {
        (h4(n, world, 0, HARM_INSTANCE_PURPOSE) % len as u64) as usize
    }
}
pub const CH_NONE: u8 = 0;
pub const CH_LOOKS: u8 = 1;
pub const CH_HARM: u8 = 2;
pub const CH_EARLY: u8 = 3;
pub const CH_MOVE: u8 = 4;
pub const CH_ROOT: u8 = 5;
pub const CH_HARM_STAND: u8 = 6;
/// The changes' names, by kind (the flag `--change NAME`).
pub const CHANGE_NAMES: [&str; 7] = ["none", "looks", "harm", "early", "move", "root", "harm-stand"];
pub const CHANGE_NONE: Change = Change { kind: CH_NONE, at: 0 };
/// The lead's amounts (docs/LOG.md E16): days the hard season comes early; root spots, the least distance between two
/// (cells, straight line between cell centres) and minutes after its last root is gone that a spot grows a new one.
pub const EARLY_DAYS: i64 = 20;
pub const ROOT_SPOTS: usize = 40;
pub const ROOT_GAP: i32 = 5;
pub const ROOT_BACK: u32 = 2880;
/// Builder's choices (marked): a root's fresh weight (40 g at the tuber's water share and energy per gram: 140 kJ), size
/// (within the jaw's width), the spot's skin thickness and weight.
pub const ROOT_KG: f64 = 0.04;
pub const ROOT_SKIN: f64 = 0.003;
pub const ROOT_SPOT_KG: f64 = 0.02;

pub fn change_kind(name: &str) -> Option<u8> {
    CHANGE_NAMES.iter().position(|n| *n == name).map(|k| k as u8)
}

/// What the body reports to a boundary mind (docs/LOG.md E15 step 2a, docs/HAND-DAY.md section 5). Off: the seven needs
/// of `mind::gaps`. On: six plain amounts, in this order: reserve = (fat kJ + energy in the gut kJ) / `reserve_kj`; water
/// missing (the water need not clipped); damage; tiredness; cold (not clipped); fullness (dry matter in the gut over the
/// room in the gut). No loneliness, and the climbing fat target enters none of them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Readings {
    pub plain: bool,
    /// the reserve's unit, kJ: the founder's starting fat (a world setting)
    pub reserve_kj: f64,
}

pub const READINGS_OLD: Readings = Readings { plain: false, reserve_kj: 22_519.0 };
pub const READINGS_PLAIN: Readings = Readings { plain: true, reserve_kj: 22_519.0 };
/// The number of plain readings.
pub const N_PLAIN: usize = 6;

/// What tiredness costs, by the minute (docs/LOG.md E15 step 2b). On, with t the animal's tiredness (0 to 1) at the
/// minute's start: every part's strength as a mover (so its push, strike and grip) is its strength after the day's
/// reset by lean multiplied by (1 - strength t), and the activity cost of a moving minute is multiplied by
/// (1 + moving t).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TiredCost {
    pub on: bool,
    pub strength: f64,
    pub moving: f64,
}

pub const TIRED_OLD: TiredCost = TiredCost { on: false, strength: 0.0, moving: 0.0 };
/// docs/LOG.md E15: the lead's amounts.
pub const TIRED_COST: TiredCost = TiredCost { on: true, strength: 0.3, moving: 0.3 };

impl Default for Settings {
    fn default() -> Self {
        // Lead, 26 Nov, worked by hand: at 0.25 one bare forelimb strike on wood cost 0.11 of a life; at 0.05 it
        // costs 0.02 and a day heals five such mistakes. Curiosity 0.05 was worth more than a fruit to a hungry
        // creature (a fruit eases D by about 0.04); 0.005 falls below the cost of one act after about 5 tries.
        Settings { hurt_share: 0.05, curiosity: 0.005, bushes: 6, effort: 0.0003, watch_trust: 0.5, creatures: N_CREATURES as u32, big: false, lazy_rest: false, search: 0.1, year_start: YEAR_START, cal: CAL_OLD, decay: DECAY_OLD, food: FOOD_OLD, reach: REACH_OLD, yields: false, look_limit: 0, readings: READINGS_OLD, tired: TIRED_OLD, looks_dealt: false, dead_body: false, change: CHANGE_NONE, contract: 1, watch: false, contract_off: 0, contract3: false, fat_cap: crate::body::FAT_CAP_SHARE, finder_eats_to_target: false, fat_early: false, fat_top: crate::body::F_HI, sizes_dealt: false, ground_dealt: false, supply_held: false, shape_dealt: false, told_old: false, change_seed: None }
    }
}

pub struct Plant {
    pub label: &'static str,
    pub x: i32,
    pub y: i32,
    pub proto: usize,
    pub height: f64,
    pub every: i64,
    pub cap: usize,
    pub fall_after: u32,
    pub shake: f64, // 0 = none
    pub drop_every: i64,
    pub drop_radius: i32,
    pub offset: i64,
    pub fruit: Vec<u32>,
    /// Seasons (bits) in which it fruits or drops; read only in the big world.
    pub seasons: u8,
    /// Big world: ticks between leaves it drops in autumn (0 = none).
    pub leaf_every: i64,
    /// It drops nothing while this many whole things of what it drops lie on the ground (0 = no limit; docs/TESTS.md T34).
    pub drop_cap: usize,
    /// Food by rate: fresh weight (kg) of each fruit it grows (0 = the prototype's).
    pub fruit_kg: f64,
    /// Food by rate, a stand: a cycle of this many days (0 = none), bearing on the first `bear` days of each, with
    /// this phase in days; in the hard season one fruit every `every_hard` minutes instead of `every`.
    pub cycle: i64,
    pub bear: i64,
    pub phase: i64,
    pub every_hard: i64,
}

impl Plant {
    /// Whether it bears on run day `day` (always, for a plant without a cycle).
    pub fn bearing(&self, day: i64) -> bool {
        self.cycle == 0 || (day + self.phase) % self.cycle < self.bear
    }
}

/// Harm that comes later, booked when a food that carries it is eaten (docs/TESTS.md section 4).
#[derive(Clone, Debug)]
pub struct Late {
    /// first tick it arrives
    pub start: i64,
    /// damage a minute
    pub per_min: f64,
    /// minutes still to come
    pub left: u32,
}

#[derive(Clone, Copy)]
pub struct Doing {
    pub opt: Opt,
    pub left: u32,
}

pub struct Pending {
    pub opt: Opt,
    pub tick0: i64,
    pub gaps0: [f64; NN],
    /// Energy and water gaps at the start of the act, not cut off at comfort (may be below zero).
    pub raw0: [f64; 2],
    pub d0: f64,
    pub keys: [Key; 5],
    pub bundle: Option<Bundle>,
    pub held_b: Option<u32>,
    pub ids_before: Vec<u32>,
    pub tpos: (i32, i32),
    pub text: Option<String>,
    pub tlabel: &'static str,
    pub twet: bool,
    pub theight: f64,
    pub hlabel: &'static str,
    pub outcome: Outcome,
    pub gapmax: f64,
    /// Per-tick change of the alone gap if the creature stayed where it is (+1/720 alone, -1/60 with company within 6 m, else 0).
    pub alone_rate: f64,
    /// What was sensed when it was chosen, as one number (for lazy rest).
    pub sig: u64,
    /// kJ a minute it would have spent resting where it began (heat included).
    pub rest_kj: f64,
    /// Where it stood and until when it was wet when the act began, and which needs had no answer there.
    pub pos0: (i32, i32),
    pub wet0: i64,
    /// Dry matter in the gut (kg) and its mean digestion time (minutes) when the act began.
    pub gut0: f64,
    pub tau0: f64,
    pub unmet: [bool; NN],
    /// Every act (as its finest key) that was on offer when this one was chosen.
    pub offer: Vec<Key>,
    /// What the mind believed the chosen act would do to each need (read by reports only).
    pub belief: [f64; NN],
    /// The network's input row of the chosen act (kept only in worlds with a net mind: its own learning and what
    /// watchers learn from it).
    pub net_row: Option<Box<crate::net::Row>>,
}

#[derive(Clone)]
pub struct Budget {
    pub ein: Vec<f64>,
    /// docs/LOG.md E33 result: take-ins of a thing, by its material (counted whatever energy they gave).
    pub nin: Vec<u32>,
    /// docs/LOG.md E39: grams taken in, by material (the weight of each thing taken in; a reading only).
    pub gin: Vec<f64>,
    pub rest: f64,
    pub mv: f64,
    pub act: f64,
    pub win: f64,
    pub wout: f64,
    /// What the cold added to the minute's spending beyond activity.
    pub cold: f64,
    /// Litres lost to overheating.
    pub panted: f64,
    /// Minutes resting, handling and moving (for reports).
    pub mins: [u32; 3],
}

pub struct Creature {
    pub alive: bool,
    pub death: Option<(i64, &'static str)>,
    pub x: i32,
    pub y: i32,
    pub parts: Vec<Part>,
    pub held: Vec<Option<u32>>,
    pub damage: f64,
    pub tired: f64,
    pub heading: u8,
    pub doing: Option<Doing>,
    pub pending: Option<Pending>,
    pub pic: Picture,
    pub touched: BTreeSet<u32>,
    pub budget: Vec<Budget>,
    pub body_weight: f64,
    /// The budget: lean and fat, gut, water, coat (docs/BODY.md).
    pub body: Body,
    pub ease: Vec<[f64; NN]>,
    /// Blocks (ascending) whose ease was ever written; the rest are all zero.
    pub ease_hot: Vec<u16>,
    /// The fifth need: 0 (company) to 1 (alone for 12 hours).
    pub alone: f64,
    /// The sixth need: 0 (warm) to 1 (cold), as of the last minute (docs/BODY.md section 5).
    pub cold: f64,
    /// The cold need not held to 1 from above, as of the last minute (read only for a boundary Outcome's change,
    /// docs/BOUNDARY.md item 10).
    pub cold_unheld: f64,
    /// Wet until this tick (it stood in water).
    pub wet_until: i64,
    /// 0 to 1 for each need: how often moving on has lately led to an answer to it. Scales the pull to search.
    /// Kept apart for night (0) and day (1): searching in the dark, with 3 m of sight, pays differently.
    pub hope: [[f64; NN]; 2],
    /// Minutes of unbroken rest so far (zero when it did not rest last minute).
    pub rest_run: f64,
    /// Needs that the spot it stands on has eased since it came there.
    pub relief: [bool; NN],
    /// Damage taken, by source (for reports).
    pub dmg_src: BTreeMap<&'static str, f64>,
    /// Last tick this creature changed cell (for the "motion" feature others sense).
    pub moved: i64,
    pub touched_cr: BTreeSet<u32>,
    /// Block of the grid this creature is listed in (-1 when dead).
    pub blk: i32,
    /// A boundary mind, if it has one (docs/BOUNDARY.md); none means the table mind above.
    pub brain: Option<Box<crate::boundary::Brain>>,
    /// The act in progress as the world measures it (boundary minds always; the table mind when the act log is on).
    pub open: Option<Box<crate::boundary::OpenAct>>,
    /// Water cells it has touched (kept only while `open` is in use; for the hardness it senses).
    pub touched_water: BTreeSet<(i32, i32)>,
    /// Harm booked to come later (docs/TESTS.md section 4); empty in the pen today.
    pub late: Vec<Late>,
    /// The cell a boundary mind's go-to walks toward (docs/BOUNDARY.md, settled item 9).
    pub goto_cell: Option<(i32, i32)>,    /// For the test runner: cells with harm entered, and the harm they did.
    pub cell_hits: u32,
    pub cell_harm_sum: f64,
    /// The net mind (docs/CANDIDATES.md section 37): the table mind with its learned table replaced by this network
    /// (`pic` then holds only the inborn entries and is never written).
    pub net: Option<Box<crate::net::Net>>,
    /// Where it entered the world (the origin of its inner sense of its own place).
    pub born: (i32, i32),
    /// Lean over full lean at the day's first minute (the day's strength reset; read by tiredness's cost, E15 step 2b).
    pub lean_day: f64,
}

#[derive(Clone)]
pub struct ActRecord {
    pub ci: u8,
    pub tick: i64,
    pub act: u8,
    pub mark: u8,
    pub tlabel: &'static str,
    pub twet: bool,
    pub theight: f64,
    pub hlabel: &'static str,
    pub took: &'static str,
    pub dd: f64,
    pub broke: bool,
    pub changed: bool,
    pub energy_in: f64,
    pub part: &'static str,
    pub dmg: f64,
    pub dmg_src: &'static str,
}

pub struct PlayRec {
    pub ci: u8,
    pub day: u16,
    pub act: u8,
    pub mark: u8,
    pub sf: u16,
    pub gapmax: f32,
}

pub struct TraceCfg {
    pub ci: usize,
    pub day: i64,
    pub from: i64,
    pub to: i64,
}

pub struct World {
    pub seed: u64,
    pub tick: i64,
    pub tables: Tables,
    pub settings: Settings,
    /// The table mind's settings (docs: mind.rs `Tune`); the defaults unless a genome was given.
    pub tt: crate::mind::Tune,
    /// The net mind's three extra settings (docs: net.rs); read only by net creatures.
    pub nt: [f64; crate::net::N_EXTRA],
    /// Some creature has the net mind (then every old-family creature keeps its chosen act's input row, for watchers).
    pub any_net: bool,
    pub big: bool,
    pub gw: i32,
    pub gh: i32,
    /// Blocks along a side (the grid of 8 m blocks).
    pub nb: i32,
    pub water_mat: usize,
    pub flesh_mat: usize,
    /// ids of the logs, in order (caps grow near them)
    pub logs: Vec<u32>,
    pub terrain: Vec<u8>,
    /// Terrain cover kind per cell (0 none, TERRAIN_OVERHANG, TERRAIN_THICKET); big world only.
    pub tcover: Vec<u8>,
    pub things: Vec<Thing>,
    pub protos: Vec<Thing>,
    pub plants: Vec<Plant>,
    pub creatures: Vec<Creature>,
    pub diary: Diary,
    pub acts: Vec<ActRecord>,
    pub plays: Vec<PlayRec>,
    pub decisions: u64,
    pub trace: Option<TraceCfg>,
    pub trace_lines: Vec<String>,
    /// Grid of 8 m blocks: ids of things on the ground, indices of living creatures, and water cells.
    pub blocks: Vec<Vec<u32>>,
    pub cblocks: Vec<Vec<u32>>,
    pub water_blocks: Vec<Vec<(i32, i32)>>,
    /// Big world (A2): root patches and hive sites, ids of things that wander, whether it rains this tick.
    pub patches: Vec<Site>,
    pub hives: Vec<Site>,
    pub movers: Vec<u32>,
    pub rain_now: bool,
    /// For reports: hives broken by a bare part, by a part holding something, and while themselves held;
    /// things that wander taken in, per day.
    pub hive_broken: [u32; 3],
    pub hop_caught: Vec<u32>,
    /// For reports: guard damage dealt by things with nothing inside (pieces), and by things holding contents.
    pub guard_hits: [u32; 2],
    /// For reports, by season: tubers grown inside tufts, tufts broken whole, empty tuft pieces broken, tubers
    /// set free by a break, tubers taken in.
    pub tuft_log: [[u64; 4]; 5],
    /// The act log (docs/BOUNDARY.md): kept only when asked for.
    pub act_log: Option<Vec<crate::boundary::Row>>,
    /// Harm done to an animal each time it enters a cell (docs/TESTS.md section 4); empty means none anywhere.
    pub cell_harm: Vec<f64>,
    /// The test runner's reasons check (docs/TESTS.md T14): off except in `bench`.
    pub t14: bool,
    /// The alone need held at 0 for every creature (docs/TESTS.md section 18: set by the one-animal test
    /// situations; off in the pens).
    pub alone_off: bool,
    /// Decay's books (decay on only), by material: things removed (contents included) and the food energy (kJ)
    /// they held; and things that wander removed at the end of their life, with their kJ.
    pub decay_n: Vec<u64>,
    pub decay_kj: Vec<f64>,
    pub aged_n: u64,
    pub aged_kj: f64,
    /// docs/LOG.md E30 (a reading only, not in the hash): by run day, take-ins closed and those that gave no energy and no
    /// water
    pub takein_daily: Vec<(u64, u64, u64)>,
    /// docs/LOG.md E16 (a): the books of energy and matter, kept only when asked for (it reads; it changes nothing).
    pub ledger: Option<Box<crate::ledger::Ledger>>,
    /// docs/LOG.md E16 change `root`: the spots (the id held is the spot's last root), each spot's thing, and the
    /// prototypes of a root and of a spot (set when the change happens).
    pub roots: Vec<Site>,
    pub root_spot: Vec<u32>,
    pub p_root: usize,
    pub p_spot: usize,
    /// docs/LOG.md E16 change `harm-stand`: the material the stands' fruit grows of after the change.
    pub stand_mat: Option<usize>,
    /// docs/LOG.md E28 (`Settings::told_old`): the materials as they were just before the change was applied, kept only
    /// when the finder is to be left with the old rules. Nothing but the finder reads it.
    pub mats_before: Option<Vec<crate::materials::Material>>,
    /// docs/LOG.md E17: measures 3, 4 and 6, kept only when asked for (they read; they change nothing).
    pub measures: Option<Box<crate::measures::Rec>>,
    /// docs/LOG.md K6: per-animal readings for `judge --animals-out` (a reading only).
    pub animals_rec: Option<Box<crate::animals::Rec>>,
    /// docs/research/33, brief 1: the decision print for `judge --decisions-out` (a reading only).
    pub decisions_rec: Option<Box<crate::decisions::Rec>>,
    /// docs/LOG.md E17, measure 2's harness: at the first minute of this run day every mind is told to stop learning.
    pub freeze_at: Option<i64>,
    /// `--freeze-learning-at D`: at the first minute of this run day every animal's brain is told `freeze_learning` once.
    pub freeze_learning_at: Option<i64>,
    /// Review four B4's control: at the first minute of this run day every living animal's mind is made afresh.
    pub reborn_at: Option<i64>,
    /// Review five B4, `--hold-at D`: at the first minute of run day D every living animal's mind state is saved, and at
    /// the first minute of every later day loaded back (`boundary::hold_all`).
    pub hold_at: Option<i64>,
    /// The second re-check of review six, `--resave on`: from the first minute of this run day on, at the first minute of
    /// every day every living animal's brain is saved and loaded back (a held brain from the hold's save, any other from
    /// the save just made), so that being loaded tells a brain nothing (`boundary::hold_all`). None: off.
    pub resave_from: Option<i64>,
    /// The second re-check, `--change harm --change-seed N`: the food material the change made harmful, by index (none
    /// for the fixed swap or before the change).
    pub change_drawn: Option<usize>,
    /// docs/LOG.md E33 result: the candidates the draw was made among, each with its take-ins (`harm_candidates`).
    pub change_candidates: Vec<(usize, u64)>,
    /// docs/LOG.md fourth re-check: the three most-eaten harmless foods before the floor, and the animals alive then
    pub change_top3: Vec<(usize, u64)>,
    pub change_alive: u64,
    /// docs/LOG.md E39, `--change-seed N`: the mean grams per take-in of the drawn food over the 20 days before the
    /// change (all animals, the dead included) and the harm per gram that makes one such take-in cost `HARM_BITE`
    /// (set on the food with `--change harm`; worked out and not set with `--change none`). 0 when nothing was drawn.
    pub change_mean_g: f64,
    pub change_harm_g: f64,
    /// docs/LOG.md E39, `--change-seed N` (a reading only): every take-in during the 20 days before the change, by
    /// material and the look a brain's row gives that thing (colour, smell), with its count; in order of first take-in.
    pub change_looks: Vec<(usize, u8, u8, u64)>,
    /// The ponds' centre cells as set up (a corner each unless the ground is dealt, docs/LOG.md E20), and the index of
    /// the pond the founders start within 48 m of (big pen).
    pub ponds: Vec<(i32, i32)>,
    pub founder_pond: usize,
}

pub const DIRS: [(i32, i32); 8] = [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)];

// proto indices (set-up only)
pub const P_FRUIT: usize = 0;
pub const P_BERRY: usize = 1;
pub const P_NUT: usize = 2;
pub const P_KERNEL: usize = 3;
pub const P_SMALL: usize = 4;
pub const P_MEDIUM: usize = 5;
pub const P_FLAT: usize = 6;
pub const P_STICK: usize = 7;
pub const P_LOG: usize = 8;
pub const P_GRUB: usize = 9;
pub const P_CAP: usize = 10;
// big world only (A2)
pub const P_LEAF: usize = 11;
pub const P_TUFT: usize = 12;
pub const P_TUBER: usize = 13;
pub const P_HOPPER: usize = 14;
pub const P_HIVE: usize = 15;
pub const P_COMB: usize = 16;

impl World {
    pub fn bare(tables: Tables, seed: u64, settings: Settings) -> World {
        let (gw, gh) = if settings.big { (96, 96) } else { (48, 48) };
        World::bare_sized(tables, seed, settings, gw, gh)
    }

    /// Bare ground of a given size, with nothing on it (docs/TESTS.md section 2). The grid of 8 m blocks is square,
    /// as many blocks a side as cover the longer side; the height must not exceed the width.
    pub fn bare_sized(tables: Tables, seed: u64, settings: Settings, gw: i32, gh: i32) -> World {
        assert!(gh <= gw, "a pen may not be taller than it is wide");
        let water_mat = tables.id("water");
        let flesh_mat = tables.id("flesh");
        // the same as gw / BLOCK for the pens of 48 and 96
        let nb = (gw + BLOCK - 1) / BLOCK;
        let mut w = World {
            seed,
            tick: 0,
            tables,
            settings,
            tt: crate::mind::tune_for(&settings),
            nt: crate::net::extra_for(),
            any_net: false,
            big: settings.big,
            gw,
            gh,
            nb,
            water_mat,
            flesh_mat,
            logs: vec![],
            terrain: vec![0; (gw * gh) as usize],
            tcover: vec![0; (gw * gh) as usize],
            things: vec![],
            protos: vec![],
            plants: vec![],
            creatures: vec![],
            diary: Diary::new(settings.creatures as usize),
            acts: vec![],
            plays: vec![],
            decisions: 0,
            trace: None,
            trace_lines: vec![],
            blocks: vec![vec![]; (nb * nb) as usize],
            cblocks: vec![vec![]; (nb * nb) as usize],
            water_blocks: vec![vec![]; (nb * nb) as usize],
            patches: vec![],
            hives: vec![],
            movers: vec![],
            rain_now: false,
            hive_broken: [0; 3],
            hop_caught: vec![],
            guard_hits: [0; 2],
            tuft_log: [[0; 4]; 5],
            act_log: None,
            cell_harm: vec![],
            t14: false,
            alone_off: false,
            decay_n: vec![],
            decay_kj: vec![],
            aged_n: 0,
            aged_kj: 0.0,
            takein_daily: vec![],
            ledger: None,
            roots: vec![],
            root_spot: vec![],
            p_root: 0,
            p_spot: 0,
            stand_mat: None,
            mats_before: None,
            measures: None,
            animals_rec: None,
            decisions_rec: None,
            freeze_at: None,
            freeze_learning_at: None,
            reborn_at: None,
            hold_at: None,
            resave_from: None,
            change_drawn: None,
            change_candidates: vec![],
            change_top3: vec![],
            change_alive: 0,
            change_mean_g: 0.0,
            change_harm_g: 0.0,
            change_looks: vec![],
            ponds: vec![],
            founder_pond: 0,
        };
        let nm = w.tables.mats.len();
        w.decay_n = vec![0; nm];
        w.decay_kj = vec![0.0; nm];
        if settings.looks_dealt {
            deal_looks(&mut w.tables, seed);
        }
        w.build_protos();
        w
    }

    /// The season of a tick, from this run's start day.
    pub fn season(&self, tick: i64) -> usize {
        self.cal_at(tick).season_at(tick, self.settings.year_start)
    }

    /// The calendar in force at a tick: the world's own, except under the change `early` (docs/LOG.md E16) from its
    /// day to the end of the year that holds that day, when the hard season begins EARLY_DAYS sooner (not before the
    /// day after autumn's first).
    pub fn cal_at(&self, tick: i64) -> Calendar {
        let c = self.settings.cal;
        let ch = self.settings.change;
        if ch.kind == CH_EARLY && tick >= ch.at * DAY {
            let ys = self.settings.year_start;
            if (tick / DAY + ys) / c.year == (ch.at + ys) / c.year {
                let mut e = c;
                e.starts[3] = (c.starts[3] - EARLY_DAYS).max(c.starts[2] + 1);
                return e;
            }
        }
        c
    }

    /// A cell of shallow water (the test situations' ponds).
    pub fn add_water(&mut self, x: i32, y: i32) {
        let i = (y * self.gw + x) as usize;
        if self.terrain[i] == 0 {
            self.terrain[i] = 1;
            let b = self.bidx(x, y);
            self.water_blocks[b].push((x, y));
            // keep the order a scan by rows gives
            self.water_blocks[b].sort_by_key(|&(x, y)| (y, x));
        }
    }

    /// The cell is dry ground again.
    pub fn remove_water(&mut self, x: i32, y: i32) {
        let i = (y * self.gw + x) as usize;
        self.terrain[i] = 0;
        let b = self.bidx(x, y);
        self.water_blocks[b].retain(|&c| c != (x, y));
    }

    /// Harm done each time an animal enters a cell (docs/TESTS.md section 4).
    pub fn set_cell_harm(&mut self, x: i32, y: i32, h: f64) {
        if self.cell_harm.is_empty() {
            self.cell_harm = vec![0.0; (self.gw * self.gh) as usize];
        }
        self.cell_harm[(y * self.gw + x) as usize] = h;
    }

    /// A creature has just stepped into the cell it stands on: harm from the cell, booked to the act that moved it.
    fn entered(&mut self, ci: usize) {
        if self.cell_harm.is_empty() {
            return;
        }
        let (x, y) = (self.creatures[ci].x, self.creatures[ci].y);
        let h = self.cell_harm[(y * self.gw + x) as usize];
        if h > 0.0 {
            self.hurt(ci, h, "entering a cell");
            let c = &mut self.creatures[ci];
            c.cell_hits += 1;
            c.cell_harm_sum += h;
            if let Some(op) = c.open.as_mut() {
                op.damage += h;
            }
        }
    }

    fn build_protos(&mut self) {
        let t = &self.tables;
        let (sweet, bitter, case, kernel, grub, stone, wood, bark) =
            (t.id("sweet pulp"), t.id("bitter pulp"), t.id("nut case"), t.id("nut kernel"), t.id("grub flesh"), t.id("stone"), t.id("wood"), t.id("bark"));
        let pale = t.id("pale flesh");
        let pi = 3.14159265;
        let mut ps = vec![];
        let mut fruit = Thing::new("fruit", 0.05, 0.05, 0.05, 0.1, sweet);
        fruit.end_area = pi / 4.0 * 0.05 * 0.05;
        ps.push(fruit);
        let mut berry = Thing::new("berry", 0.015, 0.015, 0.015, 0.05, bitter);
        berry.end_area = pi / 4.0 * 0.015 * 0.015;
        ps.push(berry);
        let mut nut = Thing::new("nut", 0.04, 0.04, 0.04, 0.01, case); // SPEC GAP 2: case weight 10 g
        nut.skin = 0.003;
        nut.end_area = pi / 4.0 * 0.04 * 0.04; // SPEC GAP 3: round things' end area is pi/4 d^2
        nut.birth = Some((P_KERNEL, true));
        ps.push(nut);
        ps.push(Thing::new("nut kernel", 0.03, 0.03, 0.03, 0.05, kernel));
        let mut small = Thing::new("small stone", 0.05, 0.05, 0.05, 0.2, stone);
        small.end_area = 0.0002;
        small.edge = 0.3;
        ps.push(small);
        let mut medium = Thing::new("medium stone", 0.10, 0.10, 0.10, 1.0, stone);
        medium.end_area = 0.0004;
        medium.edge = 0.3;
        medium.cover = 0.05;
        ps.push(medium);
        let mut flat = Thing::new("flat stone", 0.30, 0.30, 0.03, 6.0, stone);
        flat.regen = Some(Regen { cap: 1, every: 2880, timer: 0, child: P_GRUB, inside: false, seasons: S_GRUB });
        flat.birth = Some((P_GRUB, false));
        flat.cover = 0.05;
        ps.push(flat);
        let mut stick = Thing::new("stick", 0.8, 0.02, 0.02, 0.15, wood);
        stick.end_area = 0.0003;
        stick.cover = 0.03;
        ps.push(stick);
        let mut log = Thing::new("log", 1.0, 0.2, 0.2, 100.0, bark); // SPEC GAP 4: log width 0.2, weight 100 (fixed)
        log.skin = 0.005;
        log.fixed = true;
        log.attached = true;
        log.hold = f64::INFINITY;
        log.cover = 0.15;
        log.regen = Some(Regen { cap: 6, every: 1440, timer: 0, child: P_GRUB, inside: true, seasons: S_GRUB });
        ps.push(log);
        ps.push(Thing::new("grub", 0.03, 0.03, 0.03, 0.03, grub));
        // Step 2: a cap, 0.02 m round, 20 g, of pale flesh (0.015 harm a gram: 0.30 damage a cap)
        let mut cap = Thing::new("cap", 0.02, 0.02, 0.02, 0.02, pale);
        cap.end_area = pi / 4.0 * 0.02 * 0.02;
        ps.push(cap);
        // Milestone 2, build A2 (big world only). Builder's choices where the design names no number: every
        // width and thickness, the case weights (tuft 20 g, hive 50 g), the lengths of tuft, tuber, hopper, hive
        // and comb. Widths are kept within the jaw's 0.08 m so that what feeds can be taken in.
        if self.big {
            let (leafm, stalk, tuber, hop, wall, comb) = (t.id("leaf"), t.id("tough stalk"), t.id("tuber flesh"), t.id("hopper flesh"), t.id("comb wall"), t.id("comb"));
            let mut leaf = Thing::new("leaf", 0.1, 0.05, 0.002, 0.005, leafm);
            leaf.cover = 0.03;
            ps.push(leaf); // P_LEAF
            let mut tuft = Thing::new("tuft", 0.1, 0.06, 0.06, 0.02, stalk);
            tuft.skin = 0.01;
            tuft.end_area = pi / 4.0 * 0.06 * 0.06;
            tuft.birth = Some((P_TUBER, true));
            ps.push(tuft); // P_TUFT
            ps.push(Thing::new("tuber", 0.08, 0.05, 0.05, 0.08, tuber)); // P_TUBER
            let mut hopper = Thing::new("hopper", 0.04, 0.02, 0.02, 0.015, hop);
            hopper.wander = 0.2;
            hopper.shy = 0.5;
            ps.push(hopper); // P_HOPPER
            let mut hive = Thing::new("hive", 0.2, 0.15, 0.15, 0.05, wall);
            hive.skin = 0.01;
            hive.end_area = pi / 4.0 * 0.15 * 0.15;
            hive.birth = Some((P_COMB, true));
            hive.guard = 0.08;
            hive.guard_reach = 0.9;
            ps.push(hive); // P_HIVE
            ps.push(Thing::new("comb", 0.1, 0.06, 0.04, 0.1, comb)); // P_COMB
        }
        self.protos = ps;
    }

    pub fn terr(&self, x: i32, y: i32) -> u8 {
        self.terrain[(y * self.gw + x) as usize]
    }
    pub fn walkable(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && x < self.gw && y < self.gh && self.terr(x, y) != 2
    }
    pub fn hard(&self, t: &Thing) -> f64 {
        self.tables.hardness(t.mat, t.wet)
    }
    pub fn trace_on(&self, ci: usize) -> bool {
        match &self.trace {
            Some(c) => {
                let m = self.tick % DAY;
                c.ci == ci && self.tick / DAY == c.day && m >= c.from && m < c.to
            }
            None => false,
        }
    }

    pub fn add_thing(&mut self, mut t: Thing) -> u32 {
        t.id = self.things.len() as u32;
        t.blk = -1;
        let id = t.id;
        let wanders = t.wander > 0.0;
        self.things.push(t);
        self.reindex(id);
        if wanders {
            self.movers.push(id);
        }
        id
    }

    pub fn bidx(&self, x: i32, y: i32) -> usize {
        ((y / BLOCK) * self.nb + x / BLOCK) as usize
    }

    /// Bring the grid in line with a thing's place and position. Call after any change to either.
    pub fn reindex(&mut self, id: u32) {
        let t = &self.things[id as usize];
        let want = if t.place == Place::Ground { self.bidx(t.x, t.y) as i32 } else { -1 };
        if want == t.blk {
            return;
        }
        let old = t.blk;
        if old >= 0 {
            let l = &mut self.blocks[old as usize];
            if let Some(i) = l.iter().position(|&v| v == id) {
                l.swap_remove(i);
            }
        }
        if want >= 0 {
            self.blocks[want as usize].push(id);
        }
        self.things[id as usize].blk = want;
    }

    pub fn reindex_creature(&mut self, ci: usize) {
        let c = &self.creatures[ci];
        let want = if c.alive { self.bidx(c.x, c.y) as i32 } else { -1 };
        if want == c.blk {
            return;
        }
        let old = c.blk;
        if old >= 0 {
            let l = &mut self.cblocks[old as usize];
            if let Some(i) = l.iter().position(|&v| v == ci as u32) {
                l.swap_remove(i);
            }
        }
        if want >= 0 {
            self.cblocks[want as usize].push(ci as u32);
        }
        self.creatures[ci].blk = want;
    }

    /// Ids (ascending) of the things lying on the ground in one cell.
    pub fn things_at(&self, x: i32, y: i32) -> Vec<u32> {
        let mut v: Vec<u32> = self.blocks[self.bidx(x, y)]
            .iter()
            .cloned()
            .filter(|&id| {
                let t = &self.things[id as usize];
                t.x == x && t.y == y
            })
            .collect();
        v.sort();
        v
    }

    // ---------- big world: cover, felt temperature, fat ----------

    /// Cover of a cell: the sum of what lies within 1 m of it (its own cell and the eight around), at most COVER_CAP.
    /// Lead, 27 Nov, second pass: cover used to belong only to the cell a thing stood in, and a creature that approaches a
    /// thing stops beside it, so no creature was ever under the tree it walked to. A tree, a rock or a heap
    /// now shelters whoever is within 1 m.
    pub fn cell_cover(&self, x: i32, y: i32) -> f64 {
        let mut c = 0.0;
        for by in ((y - 1).max(0) / BLOCK)..=((y + 1).min(self.gh - 1) / BLOCK) {
            for bx in ((x - 1).max(0) / BLOCK)..=((x + 1).min(self.gw - 1) / BLOCK) {
                for &id in self.blocks[(by * self.nb + bx) as usize].iter() {
                    let t = &self.things[id as usize];
                    if (t.x - x).abs() <= 1 && (t.y - y).abs() <= 1 {
                        c += t.cover;
                    }
                }
            }
        }
        c.min(COVER_CAP)
    }

    /// Other living creatures within 1 m of a cell (beside it, as an approach ends), at most 3.
    pub fn company_at(&self, ci: usize, x: i32, y: i32) -> u32 {
        let mut n = 0;
        for (j, o) in self.creatures.iter().enumerate() {
            if j != ci && o.alive && (o.x - x).abs() <= 1 && (o.y - y).abs() <= 1 {
                n += 1;
            }
        }
        n.min(3)
    }

    /// The air now: the day's weather in the big pen; in the small pen, which has no seasons, a fixed mild air
    /// (docs/BODY.md is silent on it; see the report).
    pub fn air_now(&self) -> f64 {
        if self.big {
            air_at_cal(&self.cal_at(self.tick), self.tick, self.settings.year_start)
        } else {
            SMALL_PEN_AIR
        }
    }

    /// Local temperature at a cell: the air plus 4 degrees for each unit of the cell's cover (docs/BODY.md section 5).
    pub fn local_temp(&self, x: i32, y: i32) -> f64 {
        self.air_now() + COVER_WARMTH * self.cell_cover(x, y)
    }

    /// Other living creatures at rest within 1 m of a cell, at most 3 (what a resting animal huddles with).
    pub fn huddle_at(&self, ci: usize, x: i32, y: i32) -> u32 {
        let mut n = 0;
        for (j, o) in self.creatures.iter().enumerate() {
            if j != ci && o.alive && o.rest_run > 0.0 && (o.x - x).abs() <= 1 && (o.y - y).abs() <= 1 {
                n += 1;
            }
        }
        n.min(3)
    }

    /// What resting at a cell would be now: (cold need, kJ spent a minute). The table mind compares places by it.
    pub fn resting_at(&self, ci: usize, x: i32, y: i32, wet: bool) -> (f64, f64) {
        self.creatures[ci].body.resting_here(self.local_temp(x, y), wet, self.huddle_at(ci, x, y))
    }

    /// The day length in minutes and whether the days are getting shorter, for a day of the run.
    pub fn day_length(&self, day: i64) -> (f64, bool) {
        self.cal_at(day * DAY).day_length(self.big, day, self.settings.year_start)
    }

    /// Damage to a creature, with its source for the reports.
    pub fn hurt(&mut self, ci: usize, amount: f64, src: &'static str) {
        let c = &mut self.creatures[ci];
        c.damage += amount;
        if amount > 0.0 {
            *c.dmg_src.entry(src).or_insert(0.0) += amount;
        }
    }

    /// A free thing from a prototype, with its birth child (a kernel inside a nut, a grub under a flat stone).
    pub fn spawn(&mut self, proto: usize, x: i32, y: i32) -> u32 {
        let mut t = self.protos[proto].clone();
        if self.settings.sizes_dealt {
            let f = self.kind_factor(proto) * self.thing_factor(self.things.len() as u32);
            deal_size(&mut t, f);
        }
        self.deal_shape(&mut t, proto);
        t.x = x;
        t.y = y;
        t.place = Place::Ground;
        t.born = self.tick;
        let birth = t.birth;
        let id = self.add_thing(t);
        self.book_new(id);
        if let Some((cp, inside)) = birth {
            if inside {
                // what is made inside a thing is that thing's content: one, scaled by the container
                self.spawn_child(id, cp, inside);
            } else {
                // docs/LOG.md E24: what is made under a thing is of its own kind
                let n = self.held_count(|| self.kind_factor(cp), L_UNDER, id as u64, 0);
                for _ in 0..n {
                    self.spawn_child(id, cp, inside);
                }
            }
        }
        id
    }

    /// docs/LOG.md E19, sizes dealt: a kind's mass factor in this world, uniform in 0.7..1.4, from a draw keyed on the
    /// world's seed and the kind (its prototype); it consumes nothing that another draw reads.
    pub fn kind_factor(&self, proto: usize) -> f64 {
        0.7 + 0.7 * Draw::new(self.seed, proto as u64, 0, p::SIZE).f()
    }

    /// docs/LOG.md E19, sizes dealt: a thing's own mass factor, uniform in 0.8..1.2, keyed on the world's seed and the
    /// number the thing is given when made.
    pub fn thing_factor(&self, id: u32) -> f64 {
        0.8 + 0.4 * Draw::new(self.seed, id as u64, 1, p::SIZE).f()
    }

    /// docs/LOG.md E25, shape dealt: a kind's factor for its width against its length in this world, uniform in
    /// 0.8..1.25, keyed on the world's seed and the kind (its prototype).
    pub fn shape_kind(&self, proto: usize) -> f64 {
        0.8 + 0.45 * Draw::new(self.seed, proto as u64, 0, p::SHAPE).f()
    }

    /// docs/LOG.md E25, shape dealt: a thing's further width factor, uniform in 0.9..1.1, keyed on the number it is given
    /// when made.
    pub fn shape_thing(&self, id: u32) -> f64 {
        0.9 + 0.2 * Draw::new(self.seed, id as u64, 1, p::SHAPE).f()
    }

    /// docs/LOG.md E25, shape dealt: the factor for a fixed height at which things hang or stand, uniform in 0.8..1.25,
    /// keyed on what hangs there (its prototype) and the height it had (in millimetres).
    pub fn height_factor(&self, proto: usize, height: f64) -> f64 {
        let key = proto as u64 * 100_000 + (height * 1000.0 + 0.5) as u64;
        0.8 + 0.45 * Draw::new(self.seed, key, 2, p::SHAPE).f()
    }

    /// docs/LOG.md E25: a thing as it is made gets its width scaled by its kind's and its own shape factor (length,
    /// thickness, end area, weight and energy kept).
    fn deal_shape(&self, t: &mut Thing, proto: usize) {
        if self.settings.shape_dealt {
            t.wid *= self.shape_kind(proto) * self.shape_thing(self.things.len() as u32);
        }
    }

    /// docs/LOG.md E24: the supply is held (sizes dealt, and the supply held).
    pub fn held(&self) -> bool {
        self.settings.sizes_dealt && self.settings.supply_held
    }

    /// docs/LOG.md E24: a draw in 0..1 for the supply held, keyed on what it is for (`lane`, one of `L_*`), a number and a
    /// minute; it consumes nothing that another draw reads. Made only with the supply held.
    fn held_draw(&self, lane: u64, id: u64, t: i64) -> f64 {
        Draw::new(self.seed, id, (t as u64).wrapping_mul(32).wrapping_add(lane), p::SUPPLY).f()
    }

    /// A whole number whose mean is q: q's whole part, and one more when a draw falls below the part left over.
    fn held_whole(&self, q: f64, lane: u64, id: u64, t: i64) -> usize {
        let n = q as usize;
        if self.held_draw(lane, id, t) < q - n as f64 {
            n + 1
        } else {
            n
        }
    }

    /// docs/LOG.md E24: how many things of a kind one growing makes: 1; with the supply held, 1/f as a whole number, f
    /// the factor its energy is scaled by (the kind's world factor, or the container's for what grows inside one).
    pub fn held_count(&self, f: impl FnOnce() -> f64, lane: u64, id: u64, t: i64) -> usize {
        if self.held() {
            self.held_whole(1.0 / f(), lane, id, t)
        } else {
            1
        }
    }

    /// docs/LOG.md E24: a regrowth time counted in steps of `step` minutes: as it is; with the supply held, f times as
    /// long as a whole number of steps, drawn once per regrowth (`id`: the number of the thing that was there before).
    pub fn held_back(&self, back: u32, step: u32, f: impl FnOnce() -> f64, lane: u64, id: u64, t: i64) -> u32 {
        if self.held() {
            self.held_whole(back as f64 * f() / step as f64, lane, id, t) as u32 * step
        } else {
            back
        }
    }

    /// docs/LOG.md E24: the kind factor a thing was made with (its mass factor over its own thing factor).
    fn made_kind_factor(&self, id: usize) -> f64 {
        self.things[id].size / self.thing_factor(id as u32)
    }


    /// Energy (kJ) and dry matter (g) of one thing as it is.
    pub fn em_of(&self, id: u32) -> (f64, f64) {
        let t = &self.things[id as usize];
        let m = &self.tables.mats[t.mat];
        (self.food_kj(id), t.weight * (1.0 - m.water) * 1000.0)
    }

    /// MEASURING only (supply print, FICKLE_SUPPLY=1): one stderr row per food material (kJ a dry gram above 0):
    /// `SUP seed day material kJ-present things-present kJ-grown`. kJ present: every thing not gone and not a body
    /// lying, by its material (hanging, on the ground, inside another, held). kJ grown: what came into the world by
    /// material since the last row (things that appeared by a rule of growth, a stand's fruit as it was made), 0 on the
    /// first row. Written at the start of each day (day 1 is the first) and once at the end of a judge's life (day =
    /// the days lived + 1). Reads only.
    pub fn supply_row(&self) {
        let n = self.tables.mats.len();
        let (mut kj, mut cnt) = (vec![0.0f64; n], vec![0u32; n]);
        for t in self.things.iter() {
            if t.place == Place::Gone || t.label == "body" {
                continue;
            }
            kj[t.mat] += self.food_kj(t.id);
            cnt[t.mat] += 1;
        }
        let grown = SUP_GROWN.with(|g| std::mem::take(&mut *g.borrow_mut()));
        let mut s = String::new();
        for m in 0..n {
            if self.tables.mats[m].kj_dry <= 0.0 {
                continue;
            }
            let gk = if self.tick == 0 { 0.0 } else { grown.get(m).copied().unwrap_or(0.0) };
            s.push_str(&format!("SUP\t{}\t{}\t{}\t{:.3}\t{}\t{:.3}\n", self.seed, self.tick / DAY + 1, self.tables.mats[m].name, kj[m], cnt[m], gk));
        }
        eprint!("{}", s);
    }

    /// MEASURING only (opening print): the (holder, content) pairs of things inside or under another, for the holders
    /// in `want` (sorted) or for every holder; sorted by holder, then content.
    pub fn kid_pairs(&self, want: Option<&[u32]>) -> Vec<(u32, u32)> {
        let mut v = vec![];
        for t in self.things.iter() {
            if let Place::Inside(p) | Place::Under(p) = t.place {
                if want.map_or(true, |w| w.binary_search(&p).is_ok()) {
                    v.push((p, t.id));
                }
            }
        }
        v.sort();
        v
    }

    /// MEASURING only (opening print): the food a thing holds: its contents (inside or under it) of a material that gives
    /// energy, and, for the fixed stem of a plant that a strike can shake (its shake above 0: `meet::strike_shakes`),
    /// that plant's fruit still hanging (attached, on the map) of such a material. (count, kJ, ids); `kids` from
    /// `kid_pairs`.
    pub fn held_food(&self, id: u32, kids: &[(u32, u32)]) -> (u32, f64, Vec<u32>) {
        let mut v = vec![];
        let start = kids.partition_point(|&(p, _)| p < id);
        for &(p, k) in kids[start..].iter() {
            if p != id {
                break;
            }
            if self.tables.mats[self.things[k as usize].mat].kj_dry > 0.0 {
                v.push(k);
            }
        }
        let t = &self.things[id as usize];
        if t.plant >= 0 && t.fixed && self.plants[t.plant as usize].shake > 0.0 {
            for &f in self.plants[t.plant as usize].fruit.iter() {
                let th = &self.things[f as usize];
                if th.attached && th.place == Place::Ground && self.tables.mats[th.mat].kj_dry > 0.0 {
                    v.push(f);
                }
            }
        }
        let kj = v.iter().map(|&k| self.food_kj(k)).sum();
        (v.len() as u32, kj, v)
    }

    /// MEASURING only (opening print): at the start of each day, per material, the things on the map (place ground, not
    /// gone), how many of them hold food (`held_food`), and the kJ they hold: `HLD seed day material things holding kJ`
    /// (materials with at least one thing on the map).
    pub fn hold_rows(&self) {
        let n = self.tables.mats.len();
        let kids = self.kid_pairs(None);
        let (mut cnt, mut hold, mut kj) = (vec![0u32; n], vec![0u32; n], vec![0.0f64; n]);
        for t in self.things.iter() {
            if t.place != Place::Ground {
                continue;
            }
            cnt[t.mat] += 1;
            let (h, k, _) = self.held_food(t.id, &kids);
            if h > 0 {
                hold[t.mat] += 1;
                kj[t.mat] += k;
            }
        }
        let mut s = String::new();
        for m in 0..n {
            if cnt[m] > 0 {
                s.push_str(&format!("HLD\t{}\t{}\t{}\t{}\t{}\t{:.3}\n", self.seed, self.tick / DAY + 1, self.tables.mats[m].name, cnt[m], hold[m], kj[m]));
            }
        }
        eprint!("{}", s);
    }

    /// MEASURING only (supply print): at the end, each day's kJ taken in by all the animals by material, from their
    /// own budgets: `EAT seed day material kJ` (rows with kJ above 0).
    pub fn supply_eaten(&self, days: i64) {
        let n = self.tables.mats.len();
        let mut s = String::new();
        for d in 0..days as usize {
            let mut v = vec![0.0f64; n];
            for c in self.creatures.iter() {
                if let Some(b) = c.budget.get(d) {
                    for (m, k) in b.ein.iter().enumerate() {
                        if m < n {
                            v[m] += *k;
                        }
                    }
                }
            }
            for m in 0..n {
                if v[m] > 0.0 {
                    s.push_str(&format!("EAT\t{}\t{}\t{}\t{:.3}\n", self.seed, d + 1, self.tables.mats[m].name, v[m]));
                }
            }
        }
        eprint!("{}", s);
    }

    /// The ledger (when kept): a thing has come into the world.
    fn book_new(&mut self, id: u32) {
        if supply_on() {
            sup_book(self.things[id as usize].mat, self.food_kj(id));
        }
        if self.ledger.is_some() {
            let (kj, g) = self.em_of(id);
            self.ledger.as_mut().unwrap().new_thing(kj, g);
        }
    }

    pub fn spawn_child(&mut self, parent: u32, proto: usize, inside: bool) -> u32 {
        let mut c = self.protos[proto].clone();
        // docs/LOG.md E19: what is made inside a thing is scaled by that thing's factor; what is made under one is a thing
        // of its own kind
        if self.settings.sizes_dealt {
            let f = if inside { self.things[parent as usize].size } else { self.kind_factor(proto) * self.thing_factor(self.things.len() as u32) };
            deal_size(&mut c, f);
        }
        self.deal_shape(&mut c, proto);
        let (px, py) = (self.things[parent as usize].x, self.things[parent as usize].y);
        c.x = px;
        c.y = py;
        c.place = if inside { Place::Inside(parent) } else { Place::Under(parent) };
        let wgt = c.weight;
        if self.big && proto == P_TUBER {
            self.tuft_log[0][self.season(self.tick)] += 1;
        }
        let id = self.add_thing(c);
        self.book_new(id);
        if inside {
            self.things[parent as usize].payload += wgt;
        }
        id
    }

    fn land_cell(&self, d: &mut Draw) -> (i32, i32) {
        for _ in 0..200 {
            let x = d.below(self.gw as usize) as i32;
            let y = d.below(self.gh as usize) as i32;
            if self.terr(x, y) == 0 {
                return (x, y);
            }
        }
        (0, 0)
    }

    /// Set-up: what a plant kind grows in (season bits) and how much cover its stem gives. Names are fine here.
    fn plant_traits(label: &str) -> (u8, f64) {
        match label {
            "low bush" => (S_FRUIT, 0.15),
            "tree" => (S_FRUIT, 0.3),
            "berry bush" => (S_BERRY, 0.15),
            "nut tree" => (S_NUT, 0.3),
            _ => (S_ALL, 0.0),
        }
    }

    pub fn add_plant(&mut self, label: &'static str, x: i32, y: i32, proto: usize, height: f64, every: i64, cap: usize, fall_after: u32, shake: f64, drop_every: i64, tall: f64) -> usize {
        let idx = self.plants.len();
        // docs/LOG.md E25: with shape dealt each fixed height at which fruit hangs is dealt per world (by the fruit's kind
        // and the height)
        let height = if self.settings.shape_dealt && height > 0.0 { height * self.height_factor(proto, height) } else { height };
        let offset = (h4(self.seed, 3000 + idx as u64, 0, p::GROW) % 240) as i64;
        let (seasons, cover) = World::plant_traits(label);
        self.add_stem(label, x, y, idx, tall, cover);
        // A2: trees and nut trees drop leaves in autumn (big world only; set-up may read names)
        let leaf_every = if self.big && (label == "tree" || label == "nut tree") { LEAF_EVERY } else { 0 };
        self.plants.push(Plant { label, x, y, proto, height, every, cap, fall_after, shake, drop_every, drop_radius: 3, offset, fruit: vec![], seasons, leaf_every, drop_cap: 0, fruit_kg: 0.0, cycle: 0, bear: 0, phase: 0, every_hard: 0 });
        idx
    }

    /// A plant's stem: a fixed thing of wood on its cell (1000 kg, 0.3 m wide), sheltering by its kind's cover.
    fn add_stem(&mut self, label: &'static str, x: i32, y: i32, idx: usize, tall: f64, cover: f64) -> u32 {
        let wood = self.tables.id("wood");
        let mut stem = Thing::new(label, tall, 0.3, 0.3, 1000.0, wood);
        stem.x = x;
        stem.y = y;
        stem.fixed = true;
        stem.attached = true;
        stem.hold = f64::INFINITY;
        stem.plant = idx as i32;
        stem.cover = cover;
        self.add_thing(stem)
    }

    /// A2: a new hive at a hive site, attached at HIVE_HEIGHT. SPEC GAP (builder): its hold is 5 N, as fruit's.
    pub fn spawn_hive(&mut self, si: usize) {
        let (x, y) = (self.hives[si].x, self.hives[si].y);
        let id = self.spawn(P_HIVE, x, y);
        // docs/LOG.md E25: with shape dealt the hives' height is dealt per world
        let height = if self.settings.shape_dealt { HIVE_HEIGHT * self.height_factor(P_HIVE, HIVE_HEIGHT) } else { HIVE_HEIGHT };
        let t = &mut self.things[id as usize];
        t.attached = true;
        t.height = height;
        t.hold = 5.0;
        self.hives[si].id = id;
        self.hives[si].timer = 0;
    }

    /// A2: whether a day rains, and if so the minutes of the day it starts and stops (by the seed and the day).
    pub fn rain_of_day(&self, day: i64) -> Option<(i64, i64)> {
        let s = self.season(day * DAY);
        let mut d = Draw::new(self.seed, day as u64, 0, p::RAIN);
        if d.f() < RAIN_CHANCE[s] {
            let start = d.below(19) as i64 * 60;
            let dur = (3 + d.below(4)) as i64 * 60;
            Some((start, start + dur))
        } else {
            None
        }
    }

    pub fn raining(&self, tick: i64) -> bool {
        if !self.big {
            return false;
        }
        let m = tick % DAY;
        match self.rain_of_day(tick / DAY) {
            Some((a, b)) => m >= a && m < b,
            None => false,
        }
    }

    pub fn spawn_fruit(&mut self, pi: usize) {
        let (proto, x, y, height, fall, kg) = {
            let p = &self.plants[pi];
            (p.proto, p.x, p.y, p.height, p.fall_after, p.fruit_kg)
        };
        // decay on: fruit falls after hang_max minutes hanging at most (trees, which drop sooner, keep their time)
        let dc = self.settings.decay;
        let fall = if dc.on && (fall == 0 || fall > dc.hang_max) { dc.hang_max } else { fall };
        let id = self.spawn(proto, x, y);
        // the ledger booked the prototype as it is; what follows changes the fruit's weight or material
        let before = if self.ledger.is_some() { Some(self.em_of(id)) } else { None };
        // MEASURING only (supply print): the fruit as booked, taken back and booked again as it is made below
        let sup_before = if supply_on() { Some((self.things[id as usize].mat, self.food_kj(id))) } else { None };
        // docs/LOG.md E16 change `harm-stand`: a stand's fruit grows of the stands' own material
        let stand_mat = if self.plants[pi].cycle > 0 { self.stand_mat } else { None };
        let t = &mut self.things[id as usize];
        // food by rate: a stand's small fruit (same size and material, less of it); with sizes dealt (docs/LOG.md E19) its
        // weight scaled by the fruit's own factor (1 otherwise)
        if kg > 0.0 {
            t.weight = kg * t.size;
        }
        if let Some(m) = stand_mat {
            t.mat = m;
        }
        if let Some((k0, g0)) = before {
            let (k1, g1) = self.em_of(id);
            self.ledger.as_mut().unwrap().new_thing(k1 - k0, g1 - g0);
        }
        if let Some((m0, k0)) = sup_before {
            sup_book(m0, -k0);
            sup_book(self.things[id as usize].mat, self.food_kj(id));
        }
        let t = &mut self.things[id as usize];
        t.attached = true;
        t.height = height;
        t.hold = 5.0;
        t.fall_after = fall;
        t.plant = pi as i32;
        self.plants[pi].fruit.push(id);
    }

    /// Food by rate: the stands, placed one by one on random land cells by seeded draw, each at least `stand_gap` cells
    /// (straight line between cell centres) from every stand before it; a drawn cell that fails is drawn again. Each
    /// stand's phase is drawn once. Stands are low bushes that grow in every season while bearing.
    fn place_stands(&mut self, f: &FoodRate) {
        let mut d = Draw::new(self.seed, 9000, 0, p::MAP);
        let cells = self.spaced_cells(&mut d, f.stands as usize, f.stand_gap, "stands");
        for (k, &(x, y)) in cells.iter().enumerate() {
            let pi = self.add_plant("low bush", x, y, P_FRUIT, 0.3, f.stand_every, f.stand_cap, 0, 0.0, 0, 0.6);
            let phase = Draw::new(self.seed, 9100 + k as u64, 0, p::GROW).below(f.stand_cycle as usize) as i64;
            let pl = &mut self.plants[pi];
            pl.seasons = S_ALL;
            pl.fruit_kg = f.stand_fruit_kg;
            pl.cycle = f.stand_cycle;
            pl.bear = f.stand_bear;
            pl.phase = phase;
            pl.every_hard = f.stand_every_hard;
        }
    }

    /// `n` land cells drawn one by one from `d`, each at least `gap` cells (straight line between cell centres) from every
    /// cell before it; a drawn cell that fails is drawn again (the stands' placing rule).
    fn spaced_cells(&self, d: &mut Draw, n: usize, gap: i32, what: &str) -> Vec<(i32, i32)> {
        let mut cells: Vec<(i32, i32)> = vec![];
        let gap2 = gap * gap;
        let mut tries = 0;
        while cells.len() < n && tries < 1_000_000 {
            tries += 1;
            let x = d.below(self.gw as usize) as i32;
            let y = d.below(self.gh as usize) as i32;
            if self.terr(x, y) != 0 || cells.iter().any(|&(a, b)| (a - x) * (a - x) + (b - y) * (b - y) < gap2) {
                continue;
            }
            cells.push((x, y));
        }
        assert!(cells.len() == n, "only {} of {} {} found room", cells.len(), n, what);
        cells
    }

    // ---------- docs/LOG.md E16: a change of the world ----------

    /// Apply the world's change (called at the first minute of its day, before anything else of the minute). What it
    /// puts into the world the ledger books as placed by the change, not as grown.
    pub fn apply_change(&mut self) {
        if let Some(l) = self.ledger.as_mut() {
            l.placing = true;
        }
        // docs/LOG.md E28: the finder left with the old rules reads the materials as they were (a copy; reads only)
        if self.settings.told_old {
            self.mats_before = Some(self.tables.mats.clone());
        }
        match self.settings.change.kind {
            CH_LOOKS => deal_looks_on(&mut self.tables, self.seed, p::CHANGE),
            CH_HARM => {
                let (s, b) = (self.tables.id("sweet pulp"), self.tables.id("bitter pulp"));
                match self.settings.change_seed {
                    // the fixed swap: sweet pulp takes bitter pulp's harm per gram
                    None => self.tables.mats[s].harm = self.tables.mats[b].harm,
                    // docs/LOG.md E33 result: drawn by the seed from the three foods taken in most during the 20 days
                    // before, leaving out those that already harm
                    // docs/LOG.md E39 (Agent A's ruling): its harm per gram is set so that one take-in of the mean
                    // weight taken in over those 20 days costs `HARM_BITE`
                    Some(n) => {
                        self.note_candidates();
                        if let Some(m) = self.harm_instance(n) {
                            self.note_bite(m);
                            self.tables.mats[m].harm = if self.change_harm_g > 0.0 { self.change_harm_g } else { self.tables.mats[b].harm };
                            self.change_drawn = Some(m);
                        }
                    }
                }
            }
            CH_HARM_STAND => {
                let sweet = self.tables.id("sweet pulp");
                let m = add_stand_pulp_row(&mut self.tables);
                for i in 0..self.things.len() {
                    let t = &self.things[i];
                    if t.place != Place::Gone && t.mat == sweet && t.plant >= 0 && self.plants[t.plant as usize].cycle > 0 {
                        self.things[i].mat = m;
                    }
                }
                self.stand_mat = Some(m);
            }
            CH_MOVE => self.move_stands(),
            CH_ROOT => self.place_roots(),
            _ => {}
        }
        if let Some(l) = self.ledger.as_mut() {
            l.placing = false;
        }
    }

    /// docs/LOG.md E33 result, `--change harm --change-seed N`: the (at most) three food materials (energy per gram above
    /// 0, harm per gram 0) with the most take-ins by all animals of this world, the dead included, during the 20 run days
    /// before the change day; most take-ins first, ties by name. Each with its count.
    pub fn harm_top3(&self) -> Vec<(usize, u64)> {
        let at = self.settings.change.at.max(0) as usize;
        let from = at.saturating_sub(HARM_INSTANCE_DAYS);
        let mut n = vec![0u64; self.tables.mats.len()];
        for c in self.creatures.iter() {
            for d in from..at.min(c.budget.len()) {
                for (m, &k) in c.budget[d].nin.iter().enumerate() {
                    if m < n.len() {
                        n[m] += k as u64;
                    }
                }
            }
        }
        let mats = &self.tables.mats;
        let mut c: Vec<(usize, u64)> = (0..mats.len()).filter(|&m| n[m] > 0 && mats[m].kj_dry > 0.0 && mats[m].harm <= 0.0).map(|m| (m, n[m])).collect();
        c.sort_by(|a, b| b.1.cmp(&a.1).then(mats[a.0].name.cmp(mats[b.0].name)).then(a.0.cmp(&b.0)));
        c.truncate(3);
        c
    }

    /// docs/LOG.md E39: grams and take-ins of material `m` by all animals of this world, the dead included, over the same
    /// 20 run days before the change day as `harm_top3`.
    pub fn harm_grams(&self, m: usize) -> (f64, u64) {
        let at = self.settings.change.at.max(0) as usize;
        let from = at.saturating_sub(HARM_INSTANCE_DAYS);
        let (mut g, mut k) = (0.0, 0u64);
        for c in self.creatures.iter() {
            for d in from..at.min(c.budget.len()) {
                g += c.budget[d].gin.get(m).copied().unwrap_or(0.0);
                k += c.budget[d].nin.get(m).copied().unwrap_or(0) as u64;
            }
        }
        (g, k)
    }

    /// docs/LOG.md E39: the mean grams per take-in of the drawn food and the harm per gram that makes such a take-in cost
    /// `HARM_BITE` (0 and 0 when it was never taken in).
    fn note_bite(&mut self, m: usize) {
        let (g, k) = self.harm_grams(m);
        self.change_mean_g = if k > 0 { g / k as f64 } else { 0.0 };
        self.change_harm_g = if self.change_mean_g > 0.0 { HARM_BITE / self.change_mean_g } else { 0.0 };
    }

    /// docs/LOG.md E39, `--change-seed N` (a reading only): book a take-in of material `m` showing the look (colour,
    /// smell) on run day `day`, if the day is one of the 20 before the change.
    pub fn note_look(&mut self, day: usize, m: usize, colour: u8, smell: u8) {
        if self.settings.change_seed.is_none() {
            return;
        }
        let at = self.settings.change.at.max(0) as usize;
        if day >= at || day < at.saturating_sub(HARM_INSTANCE_DAYS) {
            return;
        }
        match self.change_looks.iter_mut().find(|x| x.0 == m && x.1 == colour && x.2 == smell) {
            Some(x) => x.3 += 1,
            None => self.change_looks.push((m, colour, smell, 1)),
        }
    }

    /// For the report: the three before the floor, the animals alive, the candidates of the draw.
    fn note_candidates(&mut self) {
        self.change_top3 = self.harm_top3();
        self.change_alive = self.creatures.iter().filter(|c| c.alive).count() as u64;
        self.change_candidates = self.harm_candidates();
    }

    /// docs/LOG.md fourth re-check: of `harm_top3`, only those taken in at least `HARM_FLOOR` times per animal alive at
    /// this minute (the change day); the most-eaten one always stays. The draw is among these.
    pub fn harm_candidates(&self) -> Vec<(usize, u64)> {
        let mut c = self.harm_top3();
        let alive = self.creatures.iter().filter(|c| c.alive).count() as u64;
        let mut i = 0;
        c.retain(|x| {
            i += 1;
            i == 1 || x.1 >= HARM_FLOOR * alive
        });
        c
    }

    /// Of `harm_candidates`, the one a draw of the seed N alone picks (in their order). None when there are none.
    pub fn harm_instance(&self, n: u64) -> Option<usize> {
        let c = self.harm_candidates();
        if c.is_empty() {
            return None;
        }
        Some(c[harm_position(n, self.seed, c.len())].0)
    }

    /// Change `move`: every stand's stem and the fruit hanging on it leave the world; the stands are placed afresh by
    /// their placing rule on a new seeded stream, each keeping its cycle, phase and growth timing; they start bare.
    fn move_stands(&mut self) {
        let stands: Vec<usize> = (0..self.plants.len()).filter(|&i| self.plants[i].cycle > 0).collect();
        for &pi in stands.iter() {
            let ids: Vec<u32> = self.things.iter().filter(|t| t.place == Place::Ground && t.plant == pi as i32 && (t.fixed || t.attached)).map(|t| t.id).collect();
            for id in ids {
                if self.ledger.is_some() {
                    let (kj, g) = self.em_of(id);
                    self.ledger.as_mut().unwrap().removed_change.add(kj, g);
                }
                self.things[id as usize].place = Place::Gone;
                self.reindex(id);
            }
            self.plants[pi].fruit.clear();
        }
        let mut d = Draw::new(self.seed, 9000, 0, p::CHANGE);
        let gap = self.settings.food.stand_gap;
        let cells = self.spaced_cells(&mut d, stands.len(), gap, "stands");
        for (k, &pi) in stands.iter().enumerate() {
            let (x, y) = cells[k];
            let (label, cover) = (self.plants[pi].label, World::plant_traits(self.plants[pi].label).1);
            self.plants[pi].x = x;
            self.plants[pi].y = y;
            let id = self.add_stem(label, x, y, pi, 0.6, cover);
            self.book_new(id);
        }
    }

    /// Change `root`: the root and skin rows and prototypes, then ROOT_SPOTS spots on land cells drawn from a new seeded
    /// stream, at least ROOT_GAP cells apart, each a fixed thing of root skin holding one root. Builder's choices: a spot is
    /// 0.1 x 0.08 x 0.08 m, 20 g, skin 3 mm; a root 0.06 x 0.04 x 0.04 m, 40 g. What a bare limb drives into the skin is
    /// in the kit check (`kit::root_skin_check`).
    fn place_roots(&mut self) {
        let (root, skin) = add_root_rows(&mut self.tables);
        let pi = 3.14159265;
        let r = Thing::new("root", 0.06, 0.04, 0.04, ROOT_KG, root);
        self.protos.push(r);
        self.p_root = self.protos.len() - 1;
        let mut s = Thing::new("root spot", 0.1, 0.08, 0.08, ROOT_SPOT_KG, skin);
        s.skin = ROOT_SKIN;
        s.end_area = pi / 4.0 * 0.08 * 0.08;
        s.fixed = true;
        s.attached = true;
        s.hold = f64::INFINITY;
        s.birth = Some((self.p_root, true));
        self.protos.push(s);
        self.p_spot = self.protos.len() - 1;
        let mut d = Draw::new(self.seed, 9300, 0, p::CHANGE);
        let cells = self.spaced_cells(&mut d, ROOT_SPOTS, ROOT_GAP, "root spots");
        for &(x, y) in cells.iter() {
            let spot = self.spawn(self.p_spot, x, y);
            let root = self.things.len() as u32 - 1;
            self.roots.push(Site { x, y, id: root, timer: 0 });
            self.root_spot.push(spot);
        }
    }

    /// Big world: a fixed sheltering thing (a rock overhang or a thicket) on a random land cell.
    /// Lead, 27 Nov, second pass: these were marks on the ground that no creature could sense, so none could walk to one.
    /// Each is now a thing like a tree: sensed, approached, and sheltering whoever is within 1 m of it.
    fn shelter_thing(&mut self, kind: u8, id: u64) {
        let mut d = Draw::new(self.seed, id, 0, p::MAP);
        let (x, y) = self.land_cell(&mut d);
        self.tcover[(y * self.gw + x) as usize] = kind;
        let (label, mat, len, cover) = if kind == TERRAIN_OVERHANG { ("rock overhang", self.tables.id("stone"), 2.0, COVER_OVERHANG) } else { ("thicket", self.tables.id("wood"), 1.5, COVER_THICKET) };
        let mut t = Thing::new(label, len, 1.0, 1.0, 1000.0, mat);
        t.x = x;
        t.y = y;
        t.fixed = true;
        t.attached = true;
        t.hold = f64::INFINITY;
        t.cover = cover;
        self.add_thing(t);
    }

    #[allow(dead_code)]
    fn terrain_group(&mut self, kind: u8, id: u64, lo: usize, span: usize) {
        let mut d = Draw::new(self.seed, id, 0, p::MAP);
        let mut start = None;
        for _ in 0..200 {
            let x = d.below(self.gw as usize) as i32;
            let y = d.below(self.gh as usize) as i32;
            if self.terr(x, y) == 0 && self.tcover[(y * self.gw + x) as usize] == 0 {
                start = Some((x, y));
                break;
            }
        }
        let first = match start {
            Some(s) => s,
            None => return,
        };
        let size = lo + d.below(span);
        let mut cells = vec![first];
        self.tcover[(first.1 * self.gw + first.0) as usize] = kind;
        while cells.len() < size {
            let mut cand: Vec<(i32, i32)> = vec![];
            for &(cx, cy) in cells.iter() {
                for (dx, dy) in [(1, 0), (0, 1), (-1, 0), (0, -1)] {
                    let (nx, ny) = (cx + dx, cy + dy);
                    if nx >= 0 && ny >= 0 && nx < self.gw && ny < self.gh && self.terr(nx, ny) == 0 && self.tcover[(ny * self.gw + nx) as usize] == 0 && !cand.contains(&(nx, ny)) {
                        cand.push((nx, ny));
                    }
                }
            }
            if cand.is_empty() {
                break;
            }
            let pick = cand[d.below(cand.len())];
            self.tcover[(pick.1 * self.gw + pick.0) as usize] = kind;
            cells.push(pick);
        }
    }

    pub fn new(seed: u64, table_b: bool, settings: Settings) -> World {
        World::new_with(seed, table_b, settings, &[])
    }

    /// As `new`, with a mind named for each creature in order (`boundary::parse_minds`); creatures past the
    /// list, and those named "table", have the table mind.
    pub fn new_with(seed: u64, table_b: bool, settings: Settings, minds: &[String]) -> World {
        // docs/LOG.md E15 step 2a: the old minds index the seven needs and are not made to read plain amounts
        if settings.readings.plain {
            for ci in 0..settings.creatures as usize {
                let name = minds.get(ci).map_or(crate::boundary::TABLE, |s| s.as_str());
                if !crate::boundary::reads_plain(name) {
                    panic!("{}", crate::boundary::plain_refusal(name));
                }
            }
        }
        let mut tb = table(table_b);
        if settings.big {
            add_big_rows(&mut tb);
        }
        if settings.decay.on {
            add_decay_rows(&mut tb);
        }
        let mut w = World::bare(tb, seed, settings);
        let (gw, gh) = (w.gw, w.gh);
        let big = w.big;
        // ponds: 60 cells each in a corner (small pen: lower right; big pen: lower right and upper left);
        // edge cells shallow, the rest deep
        let mut corners = vec![(gw - 1, gh - 1)];
        if big {
            corners.push((0, 0));
        }
        // docs/LOG.md E20, the ground dealt (big pen): each pond's centre drawn anywhere its 60 cells lie wholly on the
        // ground (the 60 nearest cells to a centre lie within 4 cells of it on each axis), the second at least 30 cells
        // from the first (straight line between centres); a drawn centre that fails is drawn again
        let mut founder_pond = 0;
        if big && settings.ground_dealt {
            let mut d = Draw::new(seed, 0, 0, p::GROUND);
            let mut c: Vec<(i32, i32)> = vec![];
            let mut tries = 0;
            while c.len() < 2 && tries < 1_000_000 {
                tries += 1;
                let x = 4 + d.below((gw - 8) as usize) as i32;
                let y = 4 + d.below((gh - 8) as usize) as i32;
                if c.iter().any(|&(a, b)| (a - x) * (a - x) + (b - y) * (b - y) < 900) {
                    continue;
                }
                c.push((x, y));
            }
            assert!(c.len() == 2, "the ponds found no room");
            corners = c;
            founder_pond = Draw::new(seed, 1, 0, p::GROUND).below(2);
        }
        w.ponds = corners.clone();
        w.founder_pond = founder_pond;
        let mut water = vec![false; (gw * gh) as usize];
        for &(cx, cy) in corners.iter() {
            let mut cells: Vec<(i32, usize)> = vec![];
            for y in 0..gh {
                for x in 0..gw {
                    let d = (x - cx) * (x - cx) + (y - cy) * (y - cy);
                    cells.push((d, (y * gw + x) as usize));
                }
            }
            cells.sort();
            for c in cells.iter().take(60) {
                water[c.1] = true;
            }
        }
        for y in 0..gh {
            for x in 0..gw {
                let i = (y * gw + x) as usize;
                if !water[i] {
                    continue;
                }
                let mut shallow = false;
                for (dx, dy) in DIRS.iter() {
                    let (nx, ny) = (x + dx, y + dy);
                    if nx >= 0 && ny >= 0 && nx < gw && ny < gh && !water[(ny * gw + nx) as usize] {
                        shallow = true;
                    }
                }
                w.terrain[i] = if shallow { 1 } else { 2 };
            }
        }
        for y in 0..gh {
            for x in 0..gw {
                if w.terr(x, y) > 0 {
                    let b = w.bidx(x, y);
                    w.water_blocks[b].push((x, y));
                }
            }
        }
        // big pen: rock overhangs and thickets, one sheltering thing each on a random land cell
        if big {
            for g in 0..BIG_OVERHANGS {
                w.shelter_thing(TERRAIN_OVERHANG, 7000 + g);
            }
            for g in 0..BIG_THICKETS {
                w.shelter_thing(TERRAIN_THICKET, 7100 + g);
            }
        }
        // plants
        let mut pd = 0u64;
        let mut next = |w: &World, pd: &mut u64| -> (i32, i32) {
            *pd += 1;
            let mut d = Draw::new(w.seed, 1000 + *pd, 0, p::MAP);
            w.land_cell(&mut d)
        };
        // Step 2: group size is a dial. Counts scale by creatures / 6, rounded, at least 1 (integer arithmetic).
        // The big pen has four times the base counts whatever the number of creatures.
        let cr = w.settings.creatures;
        let sc = |n: u32| -> u32 { ((n * cr + 3) / 6).max(1) };
        let (n_bush, n_tree, n_berry, n_nut, n_small, n_med, n_flat, n_stick, n_log, nut_every, fruit_every) = if big {
            (w.settings.bushes * 4, BIG_TREES, BIG_BERRIES, BIG_NUT_TREES, BIG_SMALL_STONES, BIG_MEDIUM_STONES, BIG_FLAT_STONES, BIG_STICKS, BIG_LOGS, DAY / 10, BIG_FRUIT_EVERY)
        } else {
            (sc(w.settings.bushes), sc(4), sc(3), 2, sc(12), sc(8), sc(8), sc(8), sc(3), (DAY as u32 / sc(10)) as i64, 240)
        };
        // food by rate (big world only): stands in place of the low bushes; trees and nut trees at their own rates
        let food = if big { w.settings.food } else { FOOD_OLD };
        let (tree_every, nut_every) = if food.on { (food.tree_every, food.nut_every) } else { (fruit_every, nut_every) };
        if food.on {
            // the old bushes' draws are still made, so trees, berry bushes and nut trees keep the cells they have
            for _ in 0..n_bush {
                next(&w, &mut pd);
            }
            w.place_stands(&food);
        } else {
            for _ in 0..n_bush {
                let (x, y) = next(&w, &mut pd);
                w.add_plant("low bush", x, y, P_FRUIT, 0.3, fruit_every, 3, 0, 0.0, 0, 0.6);
            }
        }
        for _ in 0..n_tree {
            let (x, y) = next(&w, &mut pd);
            w.add_plant("tree", x, y, P_FRUIT, 1.2, tree_every, 6, 2880, 40.0, 0, 3.0);
        }
        for _ in 0..n_berry {
            let (x, y) = next(&w, &mut pd);
            w.add_plant("berry bush", x, y, P_BERRY, 0.3, fruit_every, 4, 0, 0.0, 0, 0.6);
        }
        // nut tree by each pond: the land cell whose drop area is about 3 in 10 shallow water (big pen: near that pond)
        let mut pond_trees = 0;
        for &(pcx, pcy) in corners.iter() {
            let mut best = (f64::INFINITY, 0, 0);
            for y in 0..gh {
                for x in 0..gw {
                    if w.terr(x, y) != 0 {
                        continue;
                    }
                    if big && (x - pcx) * (x - pcx) + (y - pcy) * (y - pcy) > 400 {
                        continue;
                    }
                    let (mut sh, mut tot) = (0, 0);
                    for yy in (y - 3).max(0)..=(y + 3).min(gh - 1) {
                        for xx in (x - 3).max(0)..=(x + 3).min(gw - 1) {
                            if (xx, yy) == (x, y) || w.terr(xx, yy) == 2 {
                                continue;
                            }
                            tot += 1;
                            if w.terr(xx, yy) == 1 {
                                sh += 1;
                            }
                        }
                    }
                    let dev = (sh as f64 / tot as f64 - 0.3).abs();
                    if dev < best.0 {
                        best = (dev, x, y);
                    }
                }
            }
            // the daily nuts (10 a tree at 6 creatures) scale; drop interval is a whole number of ticks
            w.add_plant("nut tree", best.1, best.2, P_NUT, 0.0, 0, 0, 0, 0.0, nut_every, 3.0);
            pond_trees += 1;
            if !big {
                break;
            }
        }
        for _ in pond_trees..n_nut {
            let (x, y) = next(&w, &mut pd);
            w.add_plant("nut tree", x, y, P_NUT, 0.0, 0, 0, 0, 0.0, nut_every, 3.0);
        }
        // SPEC GAP 5: each fruit plant starts with half its cap of fruit (rounded up); food by rate: a stand bearing on
        // day 0 holds its start number, a bare one none
        for pi in 0..w.plants.len() {
            let pl = &w.plants[pi];
            let n = if pl.cycle > 0 {
                if pl.bearing(0) {
                    food.stand_start
                } else {
                    0
                }
            } else {
                (pl.cap + 1) / 2
            };
            // docs/LOG.md E24: with the supply held each of these makes 1/f fruit (a whole number), within the plant's cap
            let proto = w.plants[pi].proto;
            let cap = w.plants[pi].cap;
            for k in 0..n {
                let m = w.held_count(|| w.kind_factor(proto), L_FRUIT_START, pi as u64, k as i64);
                for _ in 0..m {
                    if w.plants[pi].fruit.len() < cap {
                        w.spawn_fruit(pi);
                    }
                }
            }
        }
        // loose things
        let mut k = 0u64;
        for (proto, n) in [(P_SMALL, n_small), (P_MEDIUM, n_med), (P_FLAT, n_flat), (P_STICK, n_stick)] {
            for _ in 0..n {
                k += 1;
                let mut d = Draw::new(seed, 2000 + k, 0, p::MAP);
                let (x, y) = w.land_cell(&mut d);
                w.spawn(proto, x, y);
            }
        }
        for _ in 0..n_log {
            k += 1;
            let mut d = Draw::new(seed, 2000 + k, 0, p::MAP);
            let (x, y) = w.land_cell(&mut d);
            let id = w.spawn(P_LOG, x, y);
            w.logs.push(id);
            for k in 0..3 {
                // SPEC GAP 6: a log starts with 3 grubs (docs/LOG.md E24: with the supply held, 1/f each, f the log's)
                let m = w.held_count(|| w.kind_factor(P_LOG), L_LOG_START, id as u64, k);
                for _ in 0..m {
                    w.spawn_child(id, P_GRUB, true);
                }
            }
        }
        // A2 (big world): root patches with a tuft each, and hives on six of the trees
        if big {
            let n_patches = if food.on { food.patches } else { ROOT_PATCHES };
            for i in 0..n_patches {
                let mut d = Draw::new(seed, 8000 + i, 0, p::MAP);
                let (x, y) = w.land_cell(&mut d);
                let id = w.spawn(P_TUFT, x, y);
                w.things[id as usize].site = w.patches.len() as i32;
                w.patches.push(Site { x, y, id, timer: 0 });
            }
            let mut pool: Vec<usize> = (0..w.plants.len()).filter(|&i| w.plants[i].label == "tree").collect();
            let mut d = Draw::new(seed, 8100, 0, p::MAP);
            for _ in 0..HIVES.min(pool.len()) {
                let pi = pool.remove(d.below(pool.len()));
                let (x, y) = (w.plants[pi].x, w.plants[pi].y);
                w.hives.push(Site { x, y, id: 0, timer: 0 });
                let si = w.hives.len() - 1;
                w.spawn_hive(si);
            }
        }
        // creatures
        for ci in 0..cr as usize {
            let mut d = Draw::new(seed, 4000 + ci as u64, 0, p::MAP);
            let (mut x, mut y) = w.land_cell(&mut d);
            // Lead, 27 Nov: big pen founders start within 48 m of the first pond (20 m was tried: too crowded, they ate the place bare). Scattered over 96 m,
            // 27 of 120 died of thirst before finding water.
            if big {
                let (px, py) = corners[founder_pond];
                let mut k = 0;
                while (x - px) * (x - px) + (y - py) * (y - py) > 2304 && k < 2000 {
                    let c = w.land_cell(&mut d);
                    x = c.0;
                    y = c.1;
                    k += 1;
                }
            }
            let ci = w.add_creature(x, y);
            if let Some(n) = minds.get(ci) {
                if let Some(m) = crate::boundary::make(n) {
                    // review five A4: the name it was made under is kept for the truth doors' check
                    w.creatures[ci].brain = Some(Box::new(crate::boundary::Brain::made_as(m, (x, y), n)));
                }
            }
            if minds.get(ci).map_or(false, |n| n == crate::net::NAME) && w.creatures[ci].net.is_none() {
                w.creatures[ci].net = Some(Box::new(crate::net::Net::new(w.seed)));
                w.any_net = true;
            }
        }
        w
    }

    pub fn add_creature(&mut self, x: i32, y: i32) -> usize {
        let parts = seed_body(&self.tables);
        let n = parts.len();
        let bw = body_weight(&parts);
        let mut pic = Picture::new();
        pic.born(water_bundle(self), &self.tt);
        self.creatures.push(Creature {
            alive: true,
            death: None,
            x,
            y,
            parts,
            held: vec![None; n],
            damage: 0.0,
            tired: 0.0,
            heading: 0,
            doing: None,
            pending: None,
            pic,
            touched: BTreeSet::new(),
            budget: vec![],
            body_weight: bw,
            // docs/BODY.md section 4: full lean mass is 0.9 of the parts' weight; founders start at it, fat at f_lo
            body: {
                let mut b = Body::new(0.9 * bw);
                b.cap_share = self.settings.fat_cap;
                b.early = self.settings.fat_early;
                b.top = self.settings.fat_top;
                b
            },
            ease: vec![[0.0; NN]; (self.nb * self.nb) as usize],
            ease_hot: vec![],
            alone: 0.0,
            cold: 0.0,
            cold_unheld: 0.0,
            wet_until: -1,
            hope: [[1.0; NN]; 2],
            rest_run: 0.0,
            relief: [false; NN],
            dmg_src: BTreeMap::new(),
            moved: -1000,
            touched_cr: BTreeSet::new(),
            blk: -1,
            brain: None,
            open: None,
            touched_water: BTreeSet::new(),
            late: vec![],
            goto_cell: None,            cell_hits: 0,
            cell_harm_sum: 0.0,
            net: if crate::net::thread_net() { Some(Box::new(crate::net::Net::new(self.seed))) } else { None },
            born: (x, y),
            lean_day: 1.0,
        });
        if crate::net::thread_net() {
            self.any_net = true;
        }
        let ci = self.creatures.len() - 1;
        self.reindex_creature(ci);
        ci
    }

    // ---------- the tick ----------

    pub fn tick(&mut self) {
        // review four B4's control: every living animal's mind made afresh at the first minute of the day given (before a
        // freeze of the same day, which then reaches the fresh minds)
        if self.reborn_at == Some(self.tick / DAY) && self.tick % DAY == 0 {
            crate::boundary::reborn_all(self);
        }
        // review five B4: a hold the brain's author does not write: saved at the first minute of day D, loaded back at the
        // first minute of every later day
        if let Some(d) = self.hold_at {
            if self.tick % DAY == 0 && self.tick / DAY >= d {
                let resave = self.resave_from.map_or(false, |r| self.tick / DAY >= r);
                crate::boundary::hold_all(self, self.tick / DAY == d, resave);
            }
        } else if let Some(r) = self.resave_from {
            // the second re-check: with no hold, every brain saved and loaded back from that save each morning
            if self.tick % DAY == 0 && self.tick / DAY >= r {
                crate::boundary::hold_all(self, false, true);
            }
        }
        // docs/LOG.md E17, measure 2's harness: every mind is told to stop learning at the first minute of the day given
        if let Some(d) = self.freeze_at {
            if self.tick == d * DAY {
                for c in self.creatures.iter_mut() {
                    if let Some(b) = c.brain.as_mut() {
                        b.mind.set_learning(false);
                    }
                }
            }
        }
        if let Some(d) = self.freeze_learning_at {
            if self.tick == d * DAY {
                for c in self.creatures.iter_mut() {
                    if let Some(b) = c.brain.as_mut() {
                        b.mind.freeze_learning();
                    }
                }
            }
        }
        // docs/LOG.md E16 (b): the world's change, at the first minute of its day
        if self.settings.change.kind != CH_NONE && self.tick == self.settings.change.at * DAY {
            self.apply_change();
        } else if self.settings.change.kind == CH_NONE && self.tick == self.settings.change.at * DAY {
            // docs/LOG.md third re-check: with no change, `--change-seed N` makes harm's draw at the same minute and
            // changes nothing (the unchanged run of item 2 names the same food)
            if let Some(n) = self.settings.change_seed {
                self.note_candidates();
                self.change_drawn = self.harm_instance(n);
                if let Some(m) = self.change_drawn {
                    self.note_bite(m);
                }
            }
        }
        if self.tick % DAY == 0 {
            for c in self.creatures.iter_mut() {
                for e in c.ease.iter_mut() {
                    for v in e.iter_mut() {
                        *v *= 0.9;
                    }
                }
            }
        }
        // MEASURING only (supply print): the row at the start of each day
        if self.tick % DAY == 0 && supply_on() {
            self.supply_row();
        }
        // MEASURING only (opening print): the holders at the start of each day
        if self.tick % DAY == 0 && open_on() {
            self.hold_rows();
        }
        self.growth();
        self.grow_caps();
        self.things_tick();
        if self.big {
            self.a2_tick();
        }
        for ci in 0..self.creatures.len() {
            self.creature_step(ci);
        }
        self.tick += 1;
        // docs/LOG.md E17: the measures read the minute just lived
        if let Some(mut m) = self.measures.take() {
            m.after_tick(self);
            self.measures = Some(m);
        }
    }

    fn growth(&mut self) {
        let t = self.tick;
        for pi in 0..self.plants.len() {
            let (mut every, drop_every, offset) = (self.plants[pi].every, self.plants[pi].drop_every, self.plants[pi].offset);
            let mut in_season = !self.big || self.plants[pi].seasons & (1u8 << self.season(t)) != 0;
            // food by rate, a stand: it grows only on the days of its cycle that it bears, more slowly in the hard season
            if self.plants[pi].cycle > 0 {
                in_season = in_season && self.plants[pi].bearing(t / DAY);
                if self.season(t) == 3 {
                    every = self.plants[pi].every_hard;
                }
            }
            if every > 0 && (t + offset) % every == 0 && in_season {
                let alive: Vec<u32> = self.plants[pi]
                    .fruit
                    .iter()
                    .cloned()
                    .filter(|&f| {
                        let th = &self.things[f as usize];
                        th.attached && th.place == Place::Ground
                    })
                    .collect();
                self.plants[pi].fruit = alive;
                // docs/LOG.md E24: with the supply held, 1/f fruit (a whole number) within the plant's cap
                let cap = self.plants[pi].cap;
                if self.plants[pi].fruit.len() < cap {
                    let proto = self.plants[pi].proto;
                    let n = self.held_count(|| self.kind_factor(proto), L_FRUIT, pi as u64, t);
                    for _ in 0..n {
                        if self.plants[pi].fruit.len() < cap {
                            self.spawn_fruit(pi);
                        }
                    }
                }
            }
            if drop_every > 0 && (t + offset) % drop_every == 0 && in_season && !self.drop_full(pi) {
                let (px, py, r, proto) = (self.plants[pi].x, self.plants[pi].y, self.plants[pi].drop_radius, self.plants[pi].proto);
                let mut cand = vec![];
                for y in (py - r).max(0)..=(py + r).min(self.gh - 1) {
                    for x in (px - r).max(0)..=(px + r).min(self.gw - 1) {
                        if (x, y) != (px, py) && self.terr(x, y) != 2 {
                            cand.push((x, y));
                        }
                    }
                }
                let mut d = Draw::new(self.seed, 5000 + pi as u64, t as u64, p::NUT);
                // docs/LOG.md E24: with the supply held, 1/f of them (a whole number), the cells from the same stream
                let n = self.held_count(|| self.kind_factor(proto), L_NUT, pi as u64, t);
                for j in 0..n {
                    if j > 0 && self.drop_full(pi) {
                        break;
                    }
                    let (x, y) = cand[d.below(cand.len())];
                    self.spawn(proto, x, y);
                }
            }
            // A2: a leaf in autumn, dropped as nuts are
            let leaf_every = self.plants[pi].leaf_every;
            if leaf_every > 0 && (t + offset) % leaf_every == 0 && S_LEAF & (1u8 << self.season(t)) != 0 {
                let (px, py, r) = (self.plants[pi].x, self.plants[pi].y, self.plants[pi].drop_radius);
                let mut cand = vec![];
                for y in (py - r).max(0)..=(py + r).min(self.gh - 1) {
                    for x in (px - r).max(0)..=(px + r).min(self.gw - 1) {
                        if (x, y) != (px, py) && self.terr(x, y) != 2 {
                            cand.push((x, y));
                        }
                    }
                }
                let mut d = Draw::new(self.seed, 5000 + pi as u64, t as u64, p::LEAF);
                let n = self.held_count(|| self.kind_factor(P_LEAF), L_LEAF, pi as u64, t);
                for _ in 0..n {
                    let (x, y) = cand[d.below(cand.len())];
                    self.spawn(P_LEAF, x, y);
                }
            }
        }
    }

    /// Whether a plant with a drop cap already has that many whole things of what it drops (its material, with
    /// their contents still in them) lying on the ground. Never true without a cap.
    fn drop_full(&self, pi: usize) -> bool {
        let cap = self.plants[pi].drop_cap;
        if cap == 0 {
            return false;
        }
        let proto = &self.protos[self.plants[pi].proto];
        // a thing made with something inside it is whole while it still holds it
        let inside = proto.birth.map_or(false, |b| b.1);
        let n = self.things.iter().filter(|t| t.place == Place::Ground && t.mat == proto.mat && !t.attached && (!inside || t.payload > 0.0)).count();
        n >= cap
    }

    /// A2, big world only: rain, hoppers (appearing, wandering, shying, gone in winter), tufts and hives
    /// growing back.
    fn a2_tick(&mut self) {
        let t = self.tick;
        let s = self.season(t);
        self.rain_now = self.raining(t);
        // decay on: a thing that wanders is gone at the end of its life, wherever it is
        let dc = self.settings.decay;
        if dc.on {
            for k in 0..self.movers.len() {
                let id = self.movers[k];
                let (place, born) = (self.things[id as usize].place, self.things[id as usize].born);
                if place == Place::Gone || t - born < dc.wander_life {
                    continue;
                }
                if let Place::Held(a, b) = place {
                    self.creatures[a as usize].held[b as usize] = None;
                }
                self.aged_n += 1;
                self.aged_kj += self.remove_with_contents(id, false);
            }
        }
        // the first minute of winter: every thing that wanders is gone (decay off)
        if !dc.on && t > 0 && t % DAY == 0 && s == 3 && self.season(t - 1) != 3 {
            let ids = std::mem::take(&mut self.movers);
            for id in ids {
                match self.things[id as usize].place {
                    Place::Gone => continue,
                    Place::Held(a, b) => self.creatures[a as usize].held[b as usize] = None,
                    _ => {}
                }
                if self.ledger.is_some() {
                    let (kj, g) = self.em_of(id);
                    self.ledger.as_mut().unwrap().cleared.add(kj, g);
                }
                self.things[id as usize].place = Place::Gone;
                self.reindex(id);
            }
        }
        // a new hopper every hour while fewer than HOPPER_MAX are alive, spring to autumn
        if t % HOPPER_EVERY == 0 && S_HOPPER & (1u8 << s) != 0 {
            let things = &self.things;
            self.movers.retain(|&id| things[id as usize].place != Place::Gone);
            // docs/LOG.md E24: with the supply held, how many one hour makes is divided by f
            let max = HOPPER_MAX;
            if self.movers.len() < max {
                let mut d = Draw::new(self.seed, 8200, t as u64, p::HOP);
                let n = self.held_count(|| self.kind_factor(P_HOPPER), L_HOPPER, 0, t);
                for _ in 0..n {
                    if self.movers.len() >= max {
                        break;
                    }
                    let (x, y) = self.land_cell(&mut d);
                    self.spawn(P_HOPPER, x, y);
                }
            }
        }
        // each minute: a thing that wanders moves away from a creature within 1 m (chance `shy`), or else
        // to a random neighbouring land cell (chance `wander`)
        let land = |w: &World, x: i32, y: i32| x >= 0 && y >= 0 && x < w.gw && y < w.gh && w.terr(x, y) == 0;
        for k in 0..self.movers.len() {
            let id = self.movers[k];
            let (place, hx, hy, wander, shy) = {
                let th = &self.things[id as usize];
                (th.place, th.x, th.y, th.wander, th.shy)
            };
            if place != Place::Ground || self.things[id as usize].attached {
                continue;
            }
            let mut near: Option<(i32, usize)> = None;
            for (j, c) in self.creatures.iter().enumerate() {
                if c.alive && (c.x - hx).abs() <= 1 && (c.y - hy).abs() <= 1 {
                    let d2 = (c.x - hx) * (c.x - hx) + (c.y - hy) * (c.y - hy);
                    if near.map_or(true, |n| d2 < n.0) {
                        near = Some((d2, j));
                    }
                }
            }
            let mut d = Draw::new(self.seed, id as u64, t as u64, p::HOP);
            let (mut nx, mut ny) = (hx, hy);
            if near.is_some() && d.f() < shy {
                let j = near.unwrap().1;
                let (cx, cy) = (self.creatures[j].x, self.creatures[j].y);
                let (mut dx, mut dy) = ((hx - cx).signum(), (hy - cy).signum());
                if dx == 0 && dy == 0 {
                    let (a, b) = DIRS[d.below(8)];
                    dx = a;
                    dy = b;
                }
                for _ in 0..2 {
                    if land(self, nx + dx, ny + dy) {
                        nx += dx;
                        ny += dy;
                    } else {
                        break;
                    }
                }
            } else if d.f() < wander {
                let cand: Vec<(i32, i32)> = DIRS.iter().map(|&(dx, dy)| (hx + dx, hy + dy)).filter(|&(x, y)| land(self, x, y)).collect();
                if !cand.is_empty() {
                    let c = cand[d.below(cand.len())];
                    nx = c.0;
                    ny = c.1;
                }
            }
            if (nx, ny) != (hx, hy) {
                let th = &mut self.things[id as usize];
                th.x = nx;
                th.y = ny;
                th.moved = t;
                th.by_creature = false;
                self.reindex(id);
            }
        }
        // docs/LOG.md E16 change `root`: a spot grows a new root ROOT_BACK minutes (counted by the minute) after its last
        // is gone (taken in, or rotted away after being freed), in every season; a root freed and still lying keeps the
        // spot from growing, as a tuft off its patch does
        for i in 0..self.roots.len() {
            if self.things[self.roots[i].id as usize].place != Place::Gone {
                self.roots[i].timer = 0;
                continue;
            }
            self.roots[i].timer += 1;
            // docs/LOG.md E24: with the supply held, f times as long (f the spot's kind's, whose size its root takes)
            let back = self.held_back(ROOT_BACK, 1, || self.kind_factor(self.p_spot), L_ROOT, self.roots[i].id as u64, 0);
            if self.roots[i].timer >= back {
                let nid = self.spawn_child(self.root_spot[i], self.p_root, true);
                self.roots[i].id = nid;
                self.roots[i].timer = 0;
            }
        }
        // tufts and hives grow back (checked hourly)
        if t % 60 == 0 {
            for i in 0..self.patches.len() {
                let (x, y, id) = (self.patches[i].x, self.patches[i].y, self.patches[i].id);
                // a tuft pushed or carried off its patch still holds its tuber: the patch grows anew only once the
                // tuft is gone, as a hive does (review finding H1: moving a thing must not make food)
                if self.things[id as usize].place != Place::Gone {
                    self.patches[i].timer = 0;
                    continue;
                }
                self.patches[i].timer += 60;
                // docs/LOG.md E24: with the supply held, f times as long (f the tuft's kind's, whose size its tuber takes)
                let back = self.held_back(TUFT_BACK, 60, || self.kind_factor(P_TUFT), L_TUFT, id as u64, 0);
                if self.patches[i].timer >= back {
                    let nid = self.spawn(P_TUFT, x, y);
                    self.things[nid as usize].site = i as i32;
                    self.patches[i].id = nid;
                    self.patches[i].timer = 0;
                }
            }
            if S_HIVE & (1u8 << s) != 0 {
                for i in 0..self.hives.len() {
                    if self.things[self.hives[i].id as usize].place != Place::Gone {
                        continue;
                    }
                    self.hives[i].timer += 60;
                    // docs/LOG.md E24: with the supply held, f times as long (f the hive's kind's, whose size its comb takes)
                    let back = self.held_back(HIVE_BACK, 60, || self.kind_factor(P_HIVE), L_HIVE, self.hives[i].id as u64, 0);
                    if self.hives[i].timer >= back {
                        self.spawn_hive(i);
                    }
                }
            }
        }
    }

    /// Step 2: one cap per log every 18 hours (each log on its own phase), within 2 m of it, at most 2 standing per log.
    fn grow_caps(&mut self) {
        let t = self.tick;
        for li in 0..self.logs.len() {
            let off = (h4(self.seed, 6000 + li as u64, 0, p::GROW) % 1080) as i64;
            if (t + off) % 1080 != 0 {
                continue;
            }
            if self.big && S_CAP & (1u8 << self.season(t)) == 0 {
                continue;
            }
            let lid = self.logs[li];
            let (lx, ly) = (self.things[lid as usize].x, self.things[lid as usize].y);
            let standing = self.things.iter().filter(|c| c.mat == self.protos[P_CAP].mat && c.place == Place::Ground && (c.x - lx) * (c.x - lx) + (c.y - ly) * (c.y - ly) <= 4).count();
            // docs/LOG.md E24: with the supply held, how many one growing makes is divided by f
            let most = 2;
            if standing >= most {
                continue;
            }
            let mut cand = vec![];
            for y in (ly - 2).max(0)..=(ly + 2).min(self.gh - 1) {
                for x in (lx - 2).max(0)..=(lx + 2).min(self.gw - 1) {
                    if (x - lx) * (x - lx) + (y - ly) * (y - ly) <= 4 && self.terr(x, y) == 0 {
                        cand.push((x, y));
                    }
                }
            }
            if cand.is_empty() {
                continue;
            }
            let mut d = Draw::new(self.seed, 6000 + li as u64, t as u64, p::NUT);
            let n = self.held_count(|| self.kind_factor(P_CAP), L_CAP, li as u64, t);
            for j in 0..n {
                if standing + j >= most {
                    break;
                }
                let (x, y) = cand[d.below(cand.len())];
                self.spawn(P_CAP, x, y);
            }
        }
    }

    /// Food energy of one thing as it is (kJ): its dry matter times its material's energy per gram.
    pub fn food_kj(&self, id: u32) -> f64 {
        let t = &self.things[id as usize];
        let m = &self.tables.mats[t.mat];
        t.weight * (1.0 - m.water) * 1000.0 * m.kj_dry
    }

    /// Take a thing out of the world with everything inside or under it; the food energy taken out (kJ). With
    /// `book`, each removed thing is entered in decay's books by its material.
    pub fn remove_with_contents(&mut self, id: u32, book: bool) -> f64 {
        let mut todo = vec![id];
        let mut kj = 0.0;
        while let Some(i) = todo.pop() {
            let has_kids = {
                let t = &self.things[i as usize];
                t.payload > 0.0 || t.birth.is_some() || t.regen.is_some()
            };
            if has_kids {
                for th in self.things.iter() {
                    if th.place == Place::Inside(i) || th.place == Place::Under(i) {
                        todo.push(th.id);
                    }
                }
            }
            let e = self.food_kj(i);
            kj += e;
            // the ledger: decay's removals, or (unbooked) things that wander at the end of their life
            if self.ledger.is_some() {
                let g = self.em_of(i).1;
                let l = self.ledger.as_mut().unwrap();
                if book {
                    l.decayed.add(e, g);
                } else {
                    l.aged.add(e, g);
                }
            }
            if book {
                let m = self.things[i as usize].mat;
                if self.decay_n.len() <= m {
                    self.decay_n.resize(m + 1, 0);
                    self.decay_kj.resize(m + 1, 0.0);
                }
                self.decay_n[m] += 1;
                self.decay_kj[m] += e;
            }
            self.things[i as usize].place = Place::Gone;
            self.reindex(i);
        }
        kj
    }

    /// Decay on: whether a thing is still growing where it grew, and so does not decay (a tuft on its own patch).
    fn growing(&self, i: usize) -> bool {
        let t = &self.things[i];
        if t.site < 0 {
            return false;
        }
        let p = &self.patches[t.site as usize];
        p.id == i as u32 && p.x == t.x && p.y == t.y
    }

    pub fn detach(&mut self, id: u32) {
        let t = &mut self.things[id as usize];
        t.attached = false;
        t.height = 0.0;
        t.hold = 0.0;
        t.moved = self.tick;
    }

    pub fn things_tick(&mut self) {
        let tick = self.tick;
        let decay_on = self.settings.decay.on;
        for i in 0..self.things.len() {
            if self.things[i].place == Place::Gone {
                continue;
            }
            let (place, mat, attached, fixed) = {
                let t = &self.things[i];
                (t.place, t.mat, t.attached, t.fixed)
            };
            if place == Place::Ground && attached && !fixed {
                let t = &mut self.things[i];
                t.hang_age += 1;
                if t.fall_after > 0 && t.hang_age >= t.fall_after {
                    self.detach(i as u32);
                }
            }
            let in_water = place == Place::Ground && self.terr(self.things[i].x, self.things[i].y) > 0 && !self.things[i].attached;
            if let Some((_, wt, dt)) = self.tables.soak[mat] {
                let t = &mut self.things[i];
                if in_water {
                    t.wet = (t.wet + 1.0 / wt as f64).min(1.0);
                } else if place == Place::Ground || matches!(place, Place::Held(..)) {
                    t.wet = (t.wet - 1.0 / dt as f64).max(0.0);
                }
            }
            if let Some((to, ticks)) = self.tables.becomes[mat] {
                if place == Place::Ground && !attached && !in_water {
                    let t = &mut self.things[i];
                    t.ground_age += 1;
                    if t.ground_age >= ticks {
                        let before = if self.ledger.is_some() { Some(self.em_of(i as u32)) } else { None };
                        let t = &mut self.things[i];
                        t.mat = to;
                        t.ground_age = 0;
                        if let Some((k0, g0)) = before {
                            let (k1, g1) = self.em_of(i as u32);
                            self.ledger.as_mut().unwrap().spoiled.add(k0 - k1, g0 - g1);
                        }
                    }
                }
            }
            // decay on: a thing lying on the ground, out of water, not attached, not growing on its patch and not one
            // that wanders, is gone with its contents once it has lain for its material's time (0 = never)
            if decay_on && place == Place::Ground && !attached && !in_water {
                let gone = self.tables.mats[self.things[i].mat].gone;
                if gone > 0 && self.things[i].wander == 0.0 && !self.growing(i) {
                    let t = &mut self.things[i];
                    t.lain += 1;
                    if t.lain >= gone {
                        self.remove_with_contents(i as u32, true);
                    }
                }
            }
        }
        if tick % 60 == 0 {
            let mut cnt = vec![0u32; self.things.len()];
            for t in self.things.iter() {
                match t.place {
                    Place::Inside(c) | Place::Under(c) => cnt[c as usize] += 1,
                    _ => {}
                }
            }
            for i in 0..self.things.len() {
                if self.things[i].place == Place::Gone {
                    continue;
                }
                if let Some(r) = self.things[i].regen.clone() {
                    if self.big && r.seasons & (1u8 << self.season(tick)) == 0 {
                        continue;
                    }
                    let mut r = r;
                    // docs/LOG.md E24: with the supply held, the time between growings is f times as long (f the
                    // container's kind's for what grows inside it, the child's own kind's for what grows under it), as a
                    // whole number of hours drawn once per wait (keyed on the minute the wait began); a growing makes one
                    // as before, so the cap on what lies in or under it is kept
                    if cnt[i] < r.cap {
                        r.timer += 60;
                        let f = || if r.inside { self.made_kind_factor(i) } else { self.kind_factor(r.child) };
                        let every = self.held_back(r.every, 60, f, L_REGEN, i as u64, tick - r.timer as i64);
                        if r.timer >= every {
                            r.timer = 0;
                            self.things[i].regen = Some(r.clone());
                            self.spawn_child(i as u32, r.child, r.inside);
                            continue;
                        }
                    } else {
                        r.timer = 0;
                    }
                    self.things[i].regen = Some(r);
                }
            }
        }
    }

    // ---------- creatures ----------

    pub fn budget_mut(&mut self, ci: usize, day: usize) -> &mut Budget {
        let n = self.tables.mats.len();
        let c = &mut self.creatures[ci];
        while c.budget.len() <= day {
            c.budget.push(Budget { ein: vec![0.0; n], nin: vec![0; n], gin: vec![0.0; n], rest: 0.0, mv: 0.0, act: 0.0, win: 0.0, wout: 0.0, cold: 0.0, panted: 0.0, mins: [0; 3] });
        }
        // a change of the world may add materials during a day (docs/LOG.md E16)
        if c.budget[day].ein.len() < n {
            c.budget[day].ein.resize(n, 0.0);
        }
        if c.budget[day].nin.len() < n {
            c.budget[day].nin.resize(n, 0);
        }
        if c.budget[day].gin.len() < n {
            c.budget[day].gin.resize(n, 0.0);
        }
        &mut c.budget[day]
    }

    pub fn held_weight(&self, ci: usize) -> f64 {
        let c = &self.creatures[ci];
        let mut s = 0.0;
        for h in c.held.iter().flatten() {
            s += self.things[*h as usize].total_weight();
        }
        s
    }

    fn move_toward(&mut self, ci: usize, tx: i32, ty: i32) -> bool {
        let mut moved = false;
        for _ in 0..3 {
            let (cx, cy) = (self.creatures[ci].x, self.creatures[ci].y);
            if (tx - cx).abs().max((ty - cy).abs()) <= 1 {
                break;
            }
            let cur = (tx - cx) * (tx - cx) + (ty - cy) * (ty - cy);
            let mut best = (cur, cx, cy);
            for (dx, dy) in DIRS.iter() {
                let (nx, ny) = (cx + dx, cy + dy);
                if !self.walkable(nx, ny) {
                    continue;
                }
                let d = (tx - nx) * (tx - nx) + (ty - ny) * (ty - ny);
                if d < best.0 {
                    best = (d, nx, ny);
                }
            }
            if (best.1, best.2) == (cx, cy) {
                break;
            }
            self.creatures[ci].x = best.1;
            self.creatures[ci].y = best.2;
            self.entered(ci);
            moved = true;
        }
        moved
    }

    fn move_away(&mut self, ci: usize, tx: i32, ty: i32) -> bool {
        let mut moved = false;
        for _ in 0..3 {
            let (cx, cy) = (self.creatures[ci].x, self.creatures[ci].y);
            let cur = (tx - cx) * (tx - cx) + (ty - cy) * (ty - cy);
            let mut best = (cur, cx, cy);
            for (dx, dy) in DIRS.iter() {
                let (nx, ny) = (cx + dx, cy + dy);
                if !self.walkable(nx, ny) {
                    continue;
                }
                let d = (tx - nx) * (tx - nx) + (ty - ny) * (ty - ny);
                if d > best.0 {
                    best = (d, nx, ny);
                }
            }
            if (best.1, best.2) == (cx, cy) {
                break;
            }
            self.creatures[ci].x = best.1;
            self.creatures[ci].y = best.2;
            self.entered(ci);
            moved = true;
        }
        moved
    }

    /// Moves up to three cells along the heading (turning where it must); false when it could not move at all.
    fn move_on(&mut self, ci: usize) -> bool {
        let mut any = false;
        for _ in 0..3 {
            let (cx, cy) = (self.creatures[ci].x, self.creatures[ci].y);
            let h = self.creatures[ci].heading as i32;
            let mut done = false;
            for off in [0, 1, -1, 2, -2, 3, -3, 4] {
                let k = (h + off).rem_euclid(8);
                let (dx, dy) = DIRS[k as usize];
                if self.walkable(cx + dx, cy + dy) {
                    self.creatures[ci].x = cx + dx;
                    self.creatures[ci].y = cy + dy;
                    self.creatures[ci].heading = k as u8;
                    self.entered(ci);
                    done = true;
                    any = true;
                    break;
                }
            }
            if !done {
                break;
            }
        }
        any
    }

    pub fn creature_step(&mut self, ci: usize) {
        if !self.creatures[ci].alive {
            return;
        }
        // the first minute of a day: the clock moves the fat target and the coat, the derived rates follow the lean
        // mass, and strength as a mover follows lean over full lean (docs/BODY.md sections 4, 7 and 8)
        if self.tick % DAY == 0 {
            let (d, shortening) = self.day_length(self.tick / DAY);
            let c = &mut self.creatures[ci];
            c.body.new_day(d, shortening);
            let share = c.body.lean_share();
            c.lean_day = share;
            for p in c.parts.iter_mut() {
                p.mover = p.mover0 * share;
            }
        }
        // docs/LOG.md E15 step 2b: tiredness costs strength by the minute, on top of the day's reset (before the creature
        // decides, so a what-if made now uses the strength the act will use)
        let tc = self.settings.tired;
        if tc.on {
            let c = &mut self.creatures[ci];
            let f = 1.0 - tc.strength * c.tired;
            let share = c.lean_day;
            for p in c.parts.iter_mut() {
                p.mover = p.mover0 * share * f;
            }
        }
        if self.creatures[ci].doing.is_none() {
            if self.creatures[ci].brain.is_some() {
                crate::boundary::decide(self, ci);
            } else if self.act_log.is_some() {
                // the world writes the act log for the table mind too: end the last act, then note the new one
                crate::boundary::close(self, ci, crate::boundary::End::Next);
                decide(self, ci);
                crate::boundary::opened_by_table(self, ci);
            } else {
                decide(self, ci);
            }
        }
        let doing = self.creatures[ci].doing.unwrap();
        let o = doing.opt;
        let day = (self.tick / DAY) as usize;
        let mut ended = false;
        // what the minute asks of the body (docs/BODY.md section 5): 1 at rest, 2 for an act that is not moving, 3 for moving
        let mut k = 2.0;
        let mut resting = false;
        let pos0 = (self.creatures[ci].x, self.creatures[ci].y);
        // docs/LOG.md E29 item 4: the act was cut short this minute (a reading for the Outcome only; changes nothing here)
        let mut cut = false;
        match o.act {
            act::APPROACH => {
                let mut gone = false;
                let (tx, ty) = match o.target {
                    Target::Thing(id) => {
                        let t = &self.things[id as usize];
                        if t.place != Place::Ground {
                            gone = true;
                            (self.creatures[ci].x, self.creatures[ci].y)
                        } else {
                            (t.x, t.y)
                        }
                    }
                    Target::Creature(j) => {
                        if self.creatures[j].alive {
                            (self.creatures[j].x, self.creatures[j].y)
                        } else {
                            gone = true;
                            (self.creatures[ci].x, self.creatures[ci].y)
                        }
                    }
                    Target::Water(x, y) => (x, y),
                    Target::None | Target::Block(..) => (self.creatures[ci].x, self.creatures[ci].y),
                };
                let moved = self.move_toward(ci, tx, ty);
                let (cx, cy) = (self.creatures[ci].x, self.creatures[ci].y);
                let reached = (tx - cx).abs().max((ty - cy).abs()) <= 1;
                if !moved || reached {
                    ended = true;
                }
                cut = gone || (ended && !reached);
                k = 3.0;
            }
            act::GOTO => {
                // a boundary mind's go-to (docs/BOUNDARY.md, settled item 9): toward a cell, ending within 1 cell of
                // it; already within 1 cell, it ends after this minute without moving
                if o.target == Target::None {
                    let (tx, ty) = self.creatures[ci].goto_cell.unwrap_or((self.creatures[ci].x, self.creatures[ci].y));
                    let near = |s: &World| (tx - s.creatures[ci].x).abs().max((ty - s.creatures[ci].y).abs()) <= 1;
                    if near(self) || !self.move_toward(ci, tx, ty) || near(self) {
                        ended = true;
                    }
                    cut = ended && !near(self);
                }
                if let Target::Block(bx, by) = o.target {
                    let inside = |s: &World| s.creatures[ci].x / BLOCK == bx && s.creatures[ci].y / BLOCK == by;
                    if inside(self) {
                        ended = true;
                    } else {
                        let (tx, ty) = block_goal(self, bx, by).unwrap_or((self.creatures[ci].x, self.creatures[ci].y));
                        let moved = self.move_toward(ci, tx, ty);
                        if !moved || inside(self) {
                            ended = true;
                        }
                    }
                    cut = ended && !inside(self);
                }
                k = 3.0;
            }
            act::RETREAT => {
                if let Target::Thing(id) = o.target {
                    let (tx, ty) = (self.things[id as usize].x, self.things[id as usize].y);
                    cut = !self.move_away(ci, tx, ty);
                }
                if let Target::Creature(j) = o.target {
                    let (tx, ty) = (self.creatures[j].x, self.creatures[j].y);
                    cut = !self.move_away(ci, tx, ty);
                }
                k = 3.0;
            }
            act::MOVEON => {
                if doing.left == 10 {
                    let mut d = Draw::new(self.seed, ci as u64, self.tick as u64, p::DRIFT);
                    let r = d.below(3) as u8; // drift: -1, 0 or +1 step of 45 degrees
                    let c = &mut self.creatures[ci];
                    c.heading = ((c.heading as i32 + r as i32 - 1).rem_euclid(8)) as u8;
                }
                cut = !self.move_on(ci);
                k = 3.0;
            }
            act::REST => {
                resting = true;
                k = 1.0;
            }
            _ => {
                // docs/LOG.md E17: the measures read the act before and after its meeting
                let mut mrec = self.measures.take();
                let pre = mrec.as_mut().and_then(|m| m.pre(self, ci, &o));
                let mut arec = self.animals_rec.take();
                let apre = arec.as_mut().and_then(|a| a.pre(self, &o));
                let out = crate::meet::resolve(self, ci, &o);
                if let Some(mut a) = arec {
                    if let Some(p) = apre {
                        a.post(self, ci, &o, p, &out);
                    }
                    self.animals_rec = Some(a);
                }
                if let Some(mut m) = mrec {
                    if let Some(pre) = pre {
                        m.post(self, ci, &o, pre, &out);
                    }
                    self.measures = Some(m);
                }
                if let Some(op) = self.creatures[ci].open.as_mut() {
                    crate::boundary::note_meeting(op, &out);
                    if let Target::Water(x, y) = o.target {
                        self.creatures[ci].touched_water.insert((x, y));
                    }
                }
                // review five A1: what the act did, for others' watching block
                if self.settings.contract == 2 && self.settings.watch {
                    crate::boundary::note_shown(self, ci, &out);
                }
                if let Some(pd) = self.creatures[ci].pending.as_mut() {
                    pd.outcome = out;
                }
                ended = true;
            }
        }
        if cut {
            if let Some(op) = self.creatures[ci].open.as_mut() {
                op.cut = true;
            }
        }
        if (self.creatures[ci].x, self.creatures[ci].y) != pos0 {
            self.creatures[ci].moved = self.tick;
            self.reindex_creature(ci);
        }
        // the alone gap: rises 1 per 12 hours while no living creature is within sense range, falls 1 per hour
        // while one is within 6 m. SPEC GAP 6: within 6 m wins where both would apply (at night).
        // Held at 0 where the world says so (the one-animal test situations, docs/TESTS.md section 18).
        if self.alone_off {
            self.creatures[ci].alone = 0.0;
        } else {
            let r2 = if is_day(self.tick) { 144 } else { 9 };
            let (cx, cy) = (self.creatures[ci].x, self.creatures[ci].y);
            let (mut near, mut close) = (false, false);
            for (j, o) in self.creatures.iter().enumerate() {
                if j == ci || !o.alive {
                    continue;
                }
                let d2 = (o.x - cx) * (o.x - cx) + (o.y - cy) * (o.y - cy);
                if d2 <= r2 {
                    near = true;
                }
                if d2 <= 36 {
                    close = true;
                }
            }
            let c = &mut self.creatures[ci];
            if close {
                c.alone = (c.alone - 1.0 / 60.0).max(0.0);
            } else if !near {
                c.alone = (c.alone + 1.0 / ALONE_RISE_TICKS).min(1.0);
            }
        }
        // the body's minute (docs/BODY.md): rain wets, then spending and heat, digesting and the budget
        let (cx, cy) = (self.creatures[ci].x, self.creatures[ci].y);
        // A2: rain wets a creature in a cell with cover below RAIN_COVER, as standing in water does
        if (self.terr(cx, cy) > 0 || (self.rain_now && self.cell_cover(cx, cy) < RAIN_COVER)) {
            self.creatures[ci].wet_until = self.tick + WET_TICKS;
        }
        let temp = self.local_temp(cx, cy);
        let wet = self.tick <= self.creatures[ci].wet_until;
        let huddle = if resting { self.huddle_at(ci, cx, cy) } else { 0 };
        let held = if k >= 3.0 { self.held_weight(ci) } else { 0.0 };
        // docs/LOG.md E15 step 2b: a moving minute's activity cost grows with tiredness (as of the minute's start)
        let effort = if tc.on && k >= 3.0 { 1.0 + tc.moving * self.creatures[ci].tired } else { 1.0 };
        let out = self.creatures[ci].body.minute(&MinuteIn { temp, k, held, wet, huddle, effort });
        if let Some(l) = self.ledger.as_mut() {
            l.minute(&out);
        }
        {
            let c = &mut self.creatures[ci];
            c.cold = out.cold_need;
            c.cold_unheld = out.cold_unheld;
            if out.cold_dmg > 0.0 {
                c.damage += out.cold_dmg;
                *c.dmg_src.entry("cold").or_insert(0.0) += out.cold_dmg;
            }
            // harm booked to come later arrives (docs/TESTS.md section 4); nothing is booked in the pen today
            if !c.late.is_empty() {
                let tick = self.tick;
                let mut got = 0.0;
                for l in c.late.iter_mut() {
                    if l.start <= tick && l.left > 0 {
                        got += l.per_min;
                        l.left -= 1;
                    }
                }
                c.late.retain(|l| l.left > 0);
                if got > 0.0 {
                    c.damage += got;
                    *c.dmg_src.entry("later harm").or_insert(0.0) += got;
                }
            }
            c.damage = (c.damage - HEAL).max(0.0);
            // hope creeps back toward 1 over about five days
            for h in c.hope.iter_mut().flatten() {
                *h += (1.0 - *h) / (5 * DAY) as f64;
            }
            c.rest_run = if resting { c.rest_run + 1.0 } else { 0.0 };
            if resting {
                c.tired = (c.tired - 1.0 / 360.0).max(0.0);
            } else {
                c.tired = (c.tired + 1.0 / 960.0).min(1.0);
            }
        }
        {
            let b = self.budget_mut(ci, day);
            if k < 2.0 {
                b.rest += out.activity;
                b.mins[0] += 1;
            } else if k < 3.0 {
                b.act += out.activity;
                b.mins[1] += 1;
            } else {
                b.mv += out.activity;
                b.mins[2] += 1;
            }
            b.cold += out.spent - out.activity;
            b.panted += out.panted;
            b.wout += out.thirst + out.panted;
        }
        // death
        let cause = {
            let c = &self.creatures[ci];
            if let Some(d) = out.dead {
                Some(d)
            } else if c.damage >= 1.0 {
                Some("damage")
            } else {
                None
            }
        };
        if let Some(cause) = cause {
            self.die(ci, cause);
            return;
        }
        if ended || doing.left <= 1 {
            self.creatures[ci].doing = None;
        } else if let Some(d) = self.creatures[ci].doing.as_mut() {
            d.left -= 1;
        }
    }

    /// A creature dies (or is removed): what it held drops where it stood, and it is no longer sensed.
    pub fn die(&mut self, ci: usize, cause: &'static str) {
        // the act in progress ends here (its row is written while the body is still as it died)
        crate::boundary::close(self, ci, crate::boundary::End::Death);
        let tick = self.tick;
        let held: Vec<u32> = self.creatures[ci].held.iter().flatten().cloned().collect();
        let (x, y) = (self.creatures[ci].x, self.creatures[ci].y);
        for h in held {
            let t = &mut self.things[h as usize];
            t.place = Place::Ground;
            t.x = x;
            t.y = y;
            self.reindex(h);
        }
        // docs/LOG.md E16 (a): the body stays where it died, a thing of flesh weighing its lean mass plus its fat mass
        // (fat at 33.5 kJ a gram), rotting as flesh does. Builder's choice: the size of the trunk (0.35 x 0.12 x 0.10 m).
        // Its gut's contents stay with the animal's record. Not for an animal removed by a command.
        if self.settings.dead_body && cause != "removed" {
            let b = &self.creatures[ci].body;
            let (kg, kj) = (b.lean + b.fat / FAT_KJ_PER_KG, b.fat + b.lean * LEAN_BURN_KJ_PER_KG);
            let mut t = Thing::new("body", 0.35, 0.12, 0.10, kg, self.flesh_mat);
            t.x = x;
            t.y = y;
            t.place = Place::Ground;
            t.born = tick;
            self.add_thing(t);
            if let Some(l) = self.ledger.as_mut() {
                l.death_kj += kj;
                l.death_g += kg * 1000.0;
            }
        }
        let c = &mut self.creatures[ci];
        for h in c.held.iter_mut() {
            *h = None;
        }
        c.alive = false;
        c.death = Some((tick, cause));
        c.doing = None;
        if let Some(pd) = c.pending.take() {
            if let Some(mut s) = pd.text {
                s.push_str(&format!(" | result: {}", if cause == "removed" { "removed".to_string() } else { format!("died of {}", cause) }));
                self.trace_lines.push(s);
            }
        }
        self.reindex_creature(ci);
    }

    pub fn finish(&mut self) {
        for ci in 0..self.creatures.len() {
            crate::boundary::close(self, ci, crate::boundary::End::RunEnd);
            if let Some(pd) = self.creatures[ci].pending.take() {
                if let Some(mut s) = pd.text {
                    s.push_str(" | result: (run ended)");
                    self.trace_lines.push(s);
                }
            }
        }
    }

    // ---------- state hash ----------

    pub fn state_hash(&self) -> u64 {
        let mut h = 0x1234_5678_9abc_def0u64;
        let mut u = |v: u64| {
            h = mix(h ^ v);
        };
        u(self.tick as u64);
        for t in self.things.iter() {
            u(t.id as u64);
            u(match t.place {
                Place::Ground => 1,
                Place::Held(a, b) => 2 + ((a as u64) << 8) + ((b as u64) << 16),
                Place::Inside(c) => 3 + ((c as u64) << 8),
                Place::Under(c) => 4 + ((c as u64) << 8),
                Place::Gone => 5,
            });
            u(t.x as u64);
            u(t.y as u64);
            u(t.mat as u64);
            for f in [t.height, t.weight, t.payload, t.wet, t.len, t.hold.min(1e9)] {
                u(f.to_bits());
            }
            u(t.attached as u64);
            u(t.ground_age as u64);
            u(t.hang_age as u64);
            u(t.moved as u64);
            // decay's own count only where decay is on, so every other world's hash stays what it was
            if self.settings.decay.on {
                u(t.lain as u64);
            }
            if let Some(r) = &t.regen {
                u(r.timer as u64);
            }
        }
        for c in self.creatures.iter() {
            u(c.alive as u64);
            u(c.x as u64);
            u(c.y as u64);
            for f in [c.damage, c.tired, c.alone] {
                u(f.to_bits());
            }
            {
                let b = &c.body;
                for f in [b.lean, b.fat, b.g, b.e_g, b.w_g, b.tau, b.dw, b.coat, b.f_now] {
                    u(f.to_bits());
                }
            }
            if self.big {
                u(c.cold.to_bits());
                u(c.rest_run.to_bits());
                for h in c.hope.iter().flatten() {
                    u(h.to_bits());
                }
                u(c.wet_until as u64);
            }
            // the first five needs only in the small pen, so its hash stays what it was
            let nh = if self.big { NN } else { 5 };
            u(c.moved as u64);
            for id in c.touched_cr.iter() {
                u(*id as u64);
            }
            u(c.heading as u64);
            for e in c.ease.iter() {
                for v in e[..nh].iter() {
                    u(v.to_bits());
                }
            }
            for hd in c.held.iter() {
                u(hd.map_or(u64::MAX, |v| v as u64));
            }
            for id in c.touched.iter() {
                u(*id as u64);
            }
            for (k, e) in c.pic.sorted() {
                u(k.grain as u64);
                u(k.act as u64);
                u(k.mark as u64);
                u(k.tgt as u64);
                u(k.held as u64);
                u(e.tried as u64);
                u(e.seen as u64);
                for v in e.own[..nh].iter().chain(e.eventual[..nh].iter()) {
                    u(v.to_bits());
                }
                u(e.dd.to_bits());
                u(e.spread.to_bits());
                for (a, n) in e.after.iter() {
                    u(a.target as u64);
                    u(a.new as u64);
                    u(*n as u64);
                }
            }
            // the net mind's whole state (no other creature has one, so the table mind's hash is as it was)
            if let Some(n) = c.net.as_ref() {
                n.hash_into(&mut u);
            }
            // review four B7: under contract 2 every brain's saved state (no other world's hash changes)
            if self.settings.contract == 2 {
                if let Some(b) = c.brain.as_ref() {
                    let bytes = b.mind.save();
                    u(bytes.len() as u64);
                    for ch in bytes.chunks(8) {
                        let mut a = [0u8; 8];
                        a[..ch.len()].copy_from_slice(ch);
                        u(u64::from_le_bytes(a));
                    }
                    // review five A1: with watching on, the act the watching block shows (no other world's hash changes)
                    if self.settings.watch {
                        if let Some(sh) = b.shown.as_ref() {
                            u(sh.tick0 as u64);
                            u(sh.act as u64 + ((sh.part as u64) << 8));
                            u(sh.changed.map_or(2, |v| v as u64) + (sh.fed.map_or(2, |v| v as u64) << 2));
                            for r in sh.rows.iter() {
                                match r {
                                    Some(r) => r.iter().for_each(|v| u(v.to_bits())),
                                    None => u(u64::MAX),
                                }
                            }
                        }
                    }
                }
            }
            // review five B4: the state a hold loads back each day (only when `--hold-at` is set)
            if self.hold_at.is_some() {
                if let Some(bytes) = c.brain.as_ref().and_then(|b| b.held_state.as_ref()) {
                    u(bytes.len() as u64);
                    for ch in bytes.chunks(8) {
                        let mut a = [0u8; 8];
                        a[..ch.len()].copy_from_slice(ch);
                        u(u64::from_le_bytes(a));
                    }
                }
            }
        }
        for p in self.plants.iter() {
            for f in p.fruit.iter() {
                u(*f as u64);
            }
        }
        // review four B7: under contract 2 the timers of root patches, hives and root spots
        if self.settings.contract == 2 {
            for s in self.patches.iter().chain(self.hives.iter()).chain(self.roots.iter()) {
                u(s.id as u64);
                u(s.timer as u64);
            }
        }
        u(self.decisions);
        u(self.diary.legacy_lines());
        h
    }
}
