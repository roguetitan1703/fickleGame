//! The boundary between body and mind (docs/BOUNDARY.md). A boundary mind never sees the world: it gets
//! `Senses`, gives a `Choice`, and gets the `Outcome` of that choice at its next decision. The world does the
//! bodily part: it senses, lists what the body can do now, carries the act out over its minutes, measures
//! what changed and writes the act log (for both kinds of mind).
//!
//! Nothing that crosses holds a label, a material index, a prototype index or a world thing id. Things are
//! named by a token: a hash of the thing's id with the creature's own index and the world seed.

// Fields of the interface that the two proving minds do not read are kept: later minds will.
#![allow(dead_code)]

use crate::body::bare_reach;
use crate::meet;
use crate::mind::{self, act, Opt, Sensed as WorldSensed, Target, CR_BASE, NN};
use crate::rng::h4;
use crate::world::*;
use std::time::Instant;

// ---------- what crosses ----------

/// Inner senses, in this fixed order:
/// 0 light (1 day, 0 night); 1 the inner day length D (docs/BODY.md section 8) / 1440; 2 local temperature in degrees / 40;
/// 3 wet (0 or 1); 4 the full need 0..1; 5 weight held / body weight; 6 minutes rested without a break / 120
/// (capped at 1); 7 own x / 8 and 8 own y / 8, in 8 m blocks from where it was born (fractional).
pub const N_INNER: usize = 9;

/// Props of a sensed thing, in this fixed order:
/// 0 length / own trunk length; 1 distance in cells (the larger of the two offsets); 2 offset east in cells
/// (+x); 3 offset south in cells (+y); 4 height minus own bare reach, in metres; 5 minutes since it last moved,
/// capped at 60, / 60; 6 colour number; 7 smell number; 8 hardness if this animal has touched it, else -1;
/// 9 wet (0 or 1).
pub const N_PROPS: usize = 10;
pub type Props = [f64; N_PROPS];

// ---------- contract 2 (docs/CONTRACT.md version 2; world setting `--contract 2`) ----------

/// Places of a thing's row under contract 2: the ten props, then 10 width / own trunk length; 11 weight (its own with
/// what is inside it) / own body weight, known once this animal has gripped or pushed it; 12 edge (0 to 1) and 13 end
/// area (square metres), known once an act of this animal has reached it; 14 how much it stands out (reserved, reads
/// unknown); 15 to 23 spare (unknown). A place not known reads UNKNOWN.
pub const N_ROW: usize = 24;
pub type Row24 = [f64; N_ROW];
pub const R_WIDTH: usize = 10;
pub const R_WEIGHT: usize = 11;
pub const R_EDGE: usize = 12;
pub const R_END: usize = 13;
/// Review five A3: set aside for how much a thing stands out (not built; reads unknown).
pub const R_STANDOUT: usize = 14;
/// The coding of a place not known (the same as hardness before a touch).
pub const UNKNOWN: f64 = -1.0;
pub const ROW_UNKNOWN: Row24 = [UNKNOWN; N_ROW];
/// Readings under contract 2: the six plain amounts (reserve as `reserve_sum`), then two spare reading 0.
pub const N_READ2: usize = 8;
/// Inner senses under contract 2: the nine, then three spare reading 0.
pub const N_INNER2: usize = 12;

/// Places of the watching block for the parts of the other animal (review five A1).
pub const WATCH_PARTS: usize = 16;
/// Spare places of the watching block (read unknown).
pub const WATCH_SPARE: usize = 8;
/// The block describes the other animal's last strike, push, grip, take in or release for this many minutes after it
/// began.
pub const WATCH_MINUTES: i64 = 60;
/// The value of `Watch::on` that means "me": the act was aimed at the watcher itself.
pub const ME: u64 = u64::MAX;

/// What a perceived animal is doing (contract 2, the world setting `--watch`; review five A1). The block is the same size
/// with watching on or off and on every row; with watching off, and on a row that is not an animal, every place is
/// unknown (`Watch::UNKNOWN`).
///
/// `now`: the act it last began, of any sort. Then its most recent strike, push, grip, take in or release, for up to
/// WATCH_MINUTES minutes after it began (else these read unknown): `act`; `part` (the place in its body of the part doing
/// it); `minutes` since it began (0 to 60); `on` (the watcher's own token for what it was aimed at, when the watcher
/// perceived that when the act began or perceives it now; ME when it was aimed at the watcher; else none); `target`
/// (that thing's 24-place row as it was when the act began, as the watcher then knew it, offsets from where the watcher
/// then stood; unknown if the watcher did not perceive it then); `changed` (whether the act broke, opened, moved or took
/// in its thing; a release never counts); `fed` (whether it took a thing into its gut by that act); `holds` (the row, as
/// the watcher knows it, of what the acting part holds now, at the other animal's offset). `parts_hold`: for each of its
/// parts, whether it holds something now (none beyond its parts). `spare`: unknown.
#[derive(Clone, Debug, PartialEq)]
pub struct Watch {
    pub now: Option<u8>,
    pub act: Option<u8>,
    pub part: Option<u8>,
    pub minutes: f64,
    pub on: Option<u64>,
    pub target: Row24,
    pub changed: Option<bool>,
    pub fed: Option<bool>,
    pub parts_hold: [Option<bool>; WATCH_PARTS],
    pub holds: Row24,
    pub spare: [f64; WATCH_SPARE],
}
impl Watch {
    pub const UNKNOWN: Watch = Watch {
        now: None,
        act: None,
        part: None,
        minutes: UNKNOWN,
        on: None,
        target: ROW_UNKNOWN,
        changed: None,
        fed: None,
        parts_hold: [None; WATCH_PARTS],
        holds: ROW_UNKNOWN,
        spare: [UNKNOWN; WATCH_SPARE],
    };
}

/// What the world keeps of an animal's last strike, push, grip, take in or release, for the watching block (contract 2
/// with watching on): when it began, the act, the part, what it was aimed at, for each other animal the target's row as
/// that animal knew it when the act began (none when it did not perceive the target), and what the act did once it met
/// its thing.
#[derive(Clone, Debug)]
pub struct Shown {
    pub tick0: i64,
    pub act: u8,
    pub part: u8,
    pub target: Target,
    pub rows: Vec<Option<Row24>>,
    pub changed: Option<bool>,
    pub fed: Option<bool>,
}

/// One sensed thing or creature (or the nearest water).
#[derive(Clone, Debug)]
pub struct Seen {
    pub token: u64,
    pub props: Props,
    /// contract 2 only: the 24-place row (its first ten are `props`)
    pub row: Option<Row24>,
    /// contract 2 only: the doing block, on every row (all unknown for a thing that is not an animal or watching off)
    pub doing: Option<Watch>,
}

/// The part that does an act, with its own amounts.
#[derive(Clone, Debug)]
pub struct PartSense {
    /// which part of the body (its place in the body's list of parts)
    pub index: u8,
    /// the part's sort number (reads 0 under contract 2)
    pub mark: u8,
    pub len: f64,
    /// strength as a mover
    pub mover: f64,
    pub lined: bool,
    /// props of what it holds, if anything
    pub holds: Option<Props>,
    /// contract 2 only: the 24-place row of what it holds, every place known (but the spare and reserved places)
    pub holds_row: Option<Row24>,
}

/// One thing the body can do now.
#[derive(Clone, Debug)]
pub struct OptionSense {
    pub act: u8,
    pub part: Option<PartSense>,
    /// an index into `Senses::things`
    pub target: Option<usize>,
}

#[derive(Clone, Debug)]
pub struct Senses {
    /// minute of the world (for the mind's own timing only); 0 under contract 2
    pub tick: i64,
    /// one number per need, 0 (comfortable) to 1; the body gives n (8 places under contract 2)
    pub needs: Vec<f64>,
    /// N_INNER places (N_INNER2 under contract 2)
    pub inner: Vec<f64>,
    /// up to 9: the 8 nearest things and creatures in sense range, then the nearest water in range; with the world's
    /// reach on (docs/LOG.md E13), up to 24 + 8 + 1: every one within reach (up to 24), the 8 nearest beyond, the water
    /// (`mind::nearest`)
    pub things: Vec<Seen>,
    /// exactly what `mind::enumerate` gives, in its order
    pub options: Vec<OptionSense>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Which {
    /// an index into `Senses::options`
    Option(usize),
    /// go to a place: an offset (east, south) from where it stands, in the measure of the inner own place (BLOCK
    /// cells to one, with fractions); it walks toward that cell, held inside the ground, for up to 10 minutes and
    /// stops within 1 cell of it
    GoTo(f64, f64),
}

/// Why, for the act log.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cause {
    /// the need that weighed most, or none
    pub need: Option<u8>,
    /// 0 inborn, 1 learned, 2 trying something out, 3 carrying on, 4 other
    pub kind: u8,
    pub strength: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Choice {
    pub which: Which,
    pub cause: Cause,
}

/// What the chosen act did (handed to the mind at its next decision).
#[derive(Clone, Debug)]
pub struct Outcome {
    pub minutes: i64,
    /// each need after minus before
    pub need_change: Vec<f64>,
    /// kJ taken in
    pub energy_in: f64,
    /// litres taken in
    pub water_in: f64,
    /// damage taken (the harm the act did to the body itself, as the meeting rules measure it)
    pub damage: f64,
    /// whether the thing acted on broke, opened, moved or was taken in
    pub target_changed: bool,
    /// props of anything newly held
    pub now_holding: Option<Props>,
    /// contract 2 only: the 24-place row of anything newly held, every place known (but the spare and reserved places)
    pub now_holding_row: Option<Row24>,
    /// contract 2 only (review five A2), else UNKNOWN: how far the act went as a share of what was needed to change its
    /// thing (`meet::Outcome::share`): a strike on a thing, the depth of the blow over the thickness it had to pass; a push,
    /// its force over what moves the thing (over its hold while it is attached); a grip, its force over what lifts the
    /// thing (and over its hold while it is attached); 0 for one of these that could not reach the thing; UNKNOWN for
    /// every other act and where the rules have no such pair of amounts (a fixed thing, a strike on or a grip of an
    /// animal, a grip by a part that holds something).
    pub share: f64,
    /// contract 2 (review five A2; made true in docs/LOG.md E29): 1 when the act was cut short (`OpenAct::cut`), else 0;
    /// 0 under contract 1
    pub cut_short: f64,
    /// contract 2 (review five A2): spare, UNKNOWN
    pub spare: [f64; 4],
}

/// What a take-in of a sensed thing would do now, as the world knows it (measuring tools only, docs/LOG.md E9).
#[derive(Clone, Copy, Debug)]
pub struct Food {
    /// kJ it would give
    pub kj: f64,
    /// damage it would do, now and later (the material's harm and late harm)
    pub harm: f64,
    /// its dry matter fits in the gut now (the gut would not refuse it)
    pub fits: bool,
}

/// The world's truth about what is sensed, for the measuring tools (`idler`, `grazer`) only.
#[derive(Clone, Debug)]
pub struct Truth {
    /// One per entry of `Senses::things`: some when it is a thing that can be eaten as it is, that is, a take-in on it
    /// now would put it in the gut: no wider than the mouth, not above the mouth's reach, holding no contents, and of a
    /// material that gives energy or does harm (meet.rs `take_in`).
    pub food: Vec<Option<Food>>,
    /// which entry of `Senses::things` is water, if any is sensed
    pub water_seen: Option<usize>,
    /// offset (east, south) in cells from where it stands to the nearest water cell of the whole pen (nearest by
    /// squared distance, ties to the lowest y then x, as sensing ranks water)
    pub water: Option<(i32, i32)>,
}

/// Seeded numbers that depend only on (world seed, creature index, tick, a stream number the mind passes).
pub struct Draws {
    seed: u64,
    ci: u64,
    tick: u64,
}
/// Streams of minds are kept apart from the world's own purposes.
const MIND_STREAMS: u64 = 1 << 40;
impl Draws {
    pub fn new(seed: u64, ci: usize, tick: i64) -> Draws {
        Draws { seed, ci: ci as u64, tick: tick as u64 }
    }
    pub fn u(&self, stream: u64) -> u64 {
        h4(self.seed, self.ci, self.tick, MIND_STREAMS + stream)
    }
    /// 0 <= f < 1
    pub fn f(&self, stream: u64) -> f64 {
        (self.u(stream) >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn below(&self, stream: u64, n: usize) -> usize {
        if n == 0 {
            0
        } else {
            (self.u(stream) % n as u64) as usize
        }
    }
}

/// What a brain says about one option of the decision it has just made (`Mind::explain`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OptionWhy {
    /// an index into the options of the decision just made
    pub option: usize,
    /// the number the brain chose by
    pub total: f64,
    /// name and value of each part of that number
    pub terms: Vec<(String, f64)>,
    /// how many earlier completed trials of this kind the brain counts
    pub trials: u32,
    /// 0 nothing, 1 inborn, 2 the slow learner, 3 memory
    pub source: u8,
}

/// The cost meter: a mind adds one per multiply-add or table read in its inner loops.
#[derive(Default)]
pub struct Meter {
    pub n: u64,
}
impl Meter {
    #[inline]
    pub fn add(&mut self, k: u64) {
        self.n += k;
    }
}

pub trait Mind {
    /// a short name for reports
    fn name(&self) -> &'static str;
    fn decide(&mut self, senses: &Senses, last_outcome: Option<&Outcome>, draws: &Draws, meter: &mut Meter) -> Choice;
    /// the whole state of the mind
    /// the whole state of the mind, beginning with the mind's name (see `header`)
    fn save(&self) -> Vec<u8>;
    fn load(bytes: &[u8]) -> Self
    where
        Self: Sized;
    /// for the cost table
    fn size_bytes(&self) -> usize;
    /// Measuring tools only (docs/LOG.md E9, `scripted.rs`): true asks the world for its `Truth` at each decision,
    /// which is then given to `decide_true` instead of calling `decide`. No candidate mind reads truth.
    fn reads_truth(&self) -> bool {
        false
    }
    fn decide_true(&mut self, senses: &Senses, _truth: &Truth, last_outcome: Option<&Outcome>, draws: &Draws, meter: &mut Meter) -> Choice {
        self.decide(senses, last_outcome, draws, meter)
    }
    /// The knower only (docs/LOG.md E12, `knower.rs`): true asks for the whole world, read-only, at each decision; it is
    /// then given to `decide_world` (with this creature's index) instead of calling `decide` or `decide_true`.
    fn reads_world(&self) -> bool {
        false
    }
    fn decide_world(&mut self, senses: &Senses, _w: &World, _ci: usize, last_outcome: Option<&Outcome>, draws: &Draws, meter: &mut Meter) -> Choice {
        self.decide(senses, last_outcome, draws, meter)
    }
    /// Counts a measuring tool keeps for reports (code, count); none for every other mind.
    fn tallies(&self) -> Vec<(u32, u64)> {
        vec![]
    }
    /// MEASURING only (`judge --harm-rows on`): the last decision was a random pick. Read by the harm rows only; false
    /// for every mind that does not say.
    fn random_pick(&self) -> bool {
        false
    }
    /// MEASURING only (the habits sheet, `judge --habits on`): the record key of the act just chosen; None for a mind
    /// without one.
    fn chosen_key(&self) -> Option<u128> {
        None
    }
    /// MEASURING only (the habits sheet): the tokens the mind's own Make test found takeable after the act that just
    /// closed and not at its decision, when the test ran at this decision; None when it did not or the mind has none.
    fn make_fresh(&self) -> Option<Vec<u64>> {
        None
    }
    /// MEASURING only (the habits sheet): the ten keys chosen most, the times chosen and the blended guess of the change
    /// in reserve, water and damage; empty for a mind without records.
    fn beliefs(&self) -> Vec<(u128, u64, [f64; 3])> {
        vec![]
    }
    /// docs/LOG.md E17, measure 2: learning switched off (false) or on (true) from now on. A mind that does not learn
    /// (every scripted animal) does nothing.
    fn set_learning(&mut self, _on: bool) {}
    /// The judge's `--freeze-learning-at D` (docs/research/33, brief 1): called once, at the start of day D, for every
    /// animal. From then on nothing the brain has learned about what an act is worth or does may change (what it has
    /// perceived where may go on being written). A brain that does not learn does nothing.
    fn freeze_learning(&mut self) {}
    /// Called by the decision recorder right after a decision, for recorded animals only: why each option of that decision
    /// stood where it did. Reads only. Empty for a brain that does not say.
    fn explain(&self) -> Vec<OptionWhy> {
        vec![]
    }
    /// Arm M (`judge --records-out FILE`, a reading only): the different records the mind made by its 40th and 80th day
    /// of life and in all; None for a mind that does not count them.
    fn records_made(&self) -> Option<(Option<usize>, Option<usize>, usize)> {
        None
    }
    /// Review four A6: the mind's inborn numbers, as a plain list (empty for a mind that has none).
    fn inborn(&self) -> Vec<f64> {
        vec![]
    }
    /// Review four A6: the mind is given an inborn list at its making (before its first decision). A mind that has no
    /// inborn numbers ignores it.
    fn set_inborn(&mut self, _list: &[f64]) {}
    /// `judge --look-limit2 M` (a world of two kinds of mind): a look limit of the mind's own, in place of the world's
    /// setting. Only the finder (and the minds built on it) reads a look limit; every other mind ignores it.
    fn set_look_limit(&mut self, _m: i64) {}
    // Watching others (the hook for copying) is the doing block of each perceived animal's row (contract 2, `Watch`).
}

/// A fresh boundary mind by name, given an inborn list at its making (review four A6).
pub fn make_with(name: &str, inborn: &[f64]) -> Option<Box<dyn Mind>> {
    let mut m = make(name)?;
    m.set_inborn(inborn);
    Some(m)
}

/// Review four A8: the only minds a judged run with contract 2 lets ask for the whole world or the truth about what it
/// senses: the scripted measuring animals, never candidates (lead, after review four: the knower, the finder, the idler,
/// the grazer and the thrifty; after review six the sleeper, made by name).
/// The re-check of review six (docs/LOG.md): every tool is made and loaded by its name here (`make_tool`, `load_tool`),
/// never through `brains.rs`, so a tool's name cannot be pointed at another brain. E31 adds the finder that learns.
/// The fourth re-check adds the finder that rests while hurt (a standing wrong answer for item 2); the fifth the slow and
/// the wide learner and the staple-guesser.
pub const TOOLS: [&str; 12] = [
    "knower",
    "finder",
    "idler",
    "grazer",
    "thrifty",
    "sleeper",
    crate::finder::NAME_LEARNS,
    crate::finder::NAME_FLINCH,
    crate::finder::NAME_SLOW,
    crate::finder::NAME_WIDE,
    crate::finder::NAME_MAJORITY,
    crate::finder::NAME_TENDER,
];

/// A fresh tool by its name; none for a name not on `TOOLS`.
fn make_tool(name: &str) -> Option<Box<dyn Mind>> {
    match name {
        "knower" => Some(Box::new(crate::knower::Knower::new())),
        "finder" => Some(Box::new(crate::finder::Finder::new())),
        crate::finder::NAME_LEARNS => Some(Box::new(crate::finder::Finder::new_learns())),
        crate::finder::NAME_FLINCH => Some(Box::new(crate::finder::Flinch::new())),
        crate::finder::NAME_SLOW => Some(Box::new(crate::finder::Finder::new_slow())),
        crate::finder::NAME_WIDE => Some(Box::new(crate::finder::Finder::new_wide())),
        crate::finder::NAME_MAJORITY => Some(Box::new(crate::finder::Majority::new())),
        crate::finder::NAME_TENDER => Some(Box::new(crate::finder::Tender::new())),
        "idler" => Some(Box::new(crate::scripted::Idler::new())),
        "grazer" => Some(Box::new(crate::scripted::Grazer::new())),
        "thrifty" => Some(Box::new(crate::scripted::Thrifty::new())),
        "sleeper" => Some(Box::new(crate::scripted::Sleeper::new())),
        _ => None,
    }
}

/// A tool of a name on `TOOLS`, from what its `save` gave.
fn load_tool(name: &str, bytes: &[u8]) -> Option<Box<dyn Mind>> {
    match name {
        "knower" => Some(Box::new(crate::knower::Knower::load(bytes))),
        "finder" | crate::finder::NAME_LEARNS | crate::finder::NAME_SLOW | crate::finder::NAME_WIDE => Some(Box::new(crate::finder::Finder::load(bytes))),
        crate::finder::NAME_FLINCH => Some(Box::new(crate::finder::Flinch::load(bytes))),
        crate::finder::NAME_MAJORITY => Some(Box::new(crate::finder::Majority::load(bytes))),
        crate::finder::NAME_TENDER => Some(Box::new(crate::finder::Tender::load(bytes))),
        "idler" => Some(Box::new(crate::scripted::Idler::load(bytes))),
        "grazer" => Some(Box::new(crate::scripted::Grazer::load(bytes))),
        "thrifty" => Some(Box::new(crate::scripted::Thrifty::load(bytes))),
        "sleeper" => Some(Box::new(crate::scripted::Sleeper::load(bytes))),
        _ => None,
    }
}

/// A fresh boundary mind by name: a tool (a name on `TOOLS`) is made here; any other name is asked of the registry
/// `brains.rs` (`None` for the table mind or an unknown name). A tool's name written in `brains.rs` has no effect.
pub fn make(name: &str) -> Option<Box<dyn Mind>> {
    make_via(name, crate::brains::make)
}

/// `make` with the registry given (the kit's check of the re-pointing rule passes a registry of its own).
pub fn make_via(name: &str, registry: fn(&str) -> Option<Box<dyn Mind>>) -> Option<Box<dyn Mind>> {
    if TOOLS.contains(&name) {
        make_tool(name)
    } else {
        registry(name)
    }
}

/// A mind of a named kind from what `save` gave: a tool here, any other name through `brains.rs`.
pub fn load_named(name: &str, bytes: &[u8]) -> Option<Box<dyn Mind>> {
    if TOOLS.contains(&name) {
        load_tool(name, bytes)
    } else {
        crate::brains::load_named(name, bytes)
    }
}

/// The minds that run with plain readings (docs/LOG.md E15 step 2a): every tool, and the brains `brains.rs` lists.
pub fn reads_plain(name: &str) -> bool {
    TOOLS.contains(&name) || crate::brains::reads_plain(name)
}

/// Why a mind is refused under contract 2 (review four A8): it asks for the whole world or for the truth about what it
/// senses and its name is not in `TOOLS`. None when it may run.
pub fn contract_refusal(m: &dyn Mind) -> Option<String> {
    contract_refusal_as(m, m.name())
}

/// `contract_refusal` against the name the mind was made under (not the name it gives itself).
pub fn contract_refusal_as(m: &dyn Mind, made: &str) -> Option<String> {
    if (m.reads_world() || m.reads_truth()) && (!TOOLS.contains(&made) || !TOOLS.contains(&m.name())) {
        Some(format!(
            "mind {} (made as {}) is refused under --contract 2: it asks for {} and only the measuring tools {} may (docs/CONTRACT.md)",
            m.name(),
            made,
            if m.reads_world() { "the whole world" } else { "the truth about what it senses" },
            TOOLS.join(", ")
        ))
    } else {
        None
    }
}

// ---------- two minds to prove the boundary ----------

/// Always chooses rest.
pub struct Still;
impl Mind for Still {
    fn name(&self) -> &'static str {
        "still"
    }
    fn decide(&mut self, s: &Senses, _last: Option<&Outcome>, _d: &Draws, meter: &mut Meter) -> Choice {
        let mut pick = 0;
        for (i, o) in s.options.iter().enumerate() {
            meter.add(1);
            if o.act == act::REST {
                pick = i;
                break;
            }
        }
        Choice { which: Which::Option(pick), cause: Cause { need: None, kind: 4, strength: 0.0 } }
    }
    fn save(&self) -> Vec<u8> {
        header("still")
    }
    fn load(bytes: &[u8]) -> Self {
        let _ = strip_header("still", bytes);
        Still
    }
    fn size_bytes(&self) -> usize {
        0
    }
}

/// Chooses evenly among the options with a seeded draw. It counts its decisions and uses the count as the
/// stream number of its draw, so its saved state is real.
pub struct Random {
    count: u64,
}
impl Random {
    pub fn new() -> Random {
        Random { count: 0 }
    }
}
impl Mind for Random {
    fn name(&self) -> &'static str {
        "random"
    }
    fn decide(&mut self, s: &Senses, _last: Option<&Outcome>, d: &Draws, meter: &mut Meter) -> Choice {
        meter.add(1);
        let stream = self.count;
        self.count += 1;
        Choice { which: Which::Option(d.below(stream, s.options.len())), cause: Cause { need: None, kind: 4, strength: 0.0 } }
    }
    fn save(&self) -> Vec<u8> {
        let mut v = header("random");
        v.extend_from_slice(&self.count.to_le_bytes());
        v
    }
    fn load(bytes: &[u8]) -> Self {
        let b = strip_header("random", bytes);
        let mut a = [0u8; 8];
        a.copy_from_slice(&b[..8]);
        Random { count: u64::from_le_bytes(a) }
    }
    fn size_bytes(&self) -> usize {
        8
    }
}

/// Saved bytes begin with the mind's name: one length byte, then the name.
fn header(name: &str) -> Vec<u8> {
    let mut v = vec![name.len() as u8];
    v.extend_from_slice(name.as_bytes());
    v
}

fn strip_header<'a>(name: &str, bytes: &'a [u8]) -> &'a [u8] {
    let h = header(name);
    assert!(bytes.starts_with(&h), "saved bytes do not begin with the name {}", name);
    &bytes[h.len()..]
}

/// The name of the old table mind on the command line and in the act log.
pub const TABLE: &str = "table";

// Review six A1: where a brain is made by name, loaded by name, and allowed with plain readings lives in its own file,
// `brains.rs`, the only existing file a brain's author may edit; it is asked only for names that are not tools (`make`).

/// Why a mind is refused with plain readings.
pub fn plain_refusal(name: &str) -> String {
    format!(
        "mind {} cannot run with plain readings (--readings plain, docs/LOG.md E15 step 2a): it reads the seven old needs by position; only the minds listed in brains.rs (`reads_plain`) are made to read the six plain amounts",
        name
    )
}

pub fn known(name: &str) -> bool {
    name == TABLE || name == crate::net::NAME || make(name).is_some()
}

/// The old mind's family (not boundary minds): the table mind and `net` (the table mind with a network for its table).
pub fn in_world(name: &str) -> bool {
    name == TABLE || name == crate::net::NAME
}

/// The name of a creature's mind for reports and the act log.
pub fn mind_name(c: &Creature) -> &'static str {
    match c.brain.as_ref() {
        Some(b) => b.mind.name(),
        None if c.net.is_some() => crate::net::NAME,
        None => TABLE,
    }
}

/// `--minds NAME` or `--minds a:6,b:6`: one name per creature, in creature order. Creatures past the listed
/// counts keep the table mind.
pub fn parse_minds(spec: &str, creatures: usize) -> Result<Vec<String>, String> {
    let mut out: Vec<String> = vec![];
    if !spec.contains(':') {
        if !known(spec) {
            return Err(format!("unknown mind {}", spec));
        }
        return Ok(vec![spec.to_string(); creatures]);
    }
    for part in spec.split(',') {
        let (name, n) = part.split_once(':').ok_or(format!("bad --minds part {}", part))?;
        let n: usize = n.parse().map_err(|_| format!("bad count in {}", part))?;
        if !known(name) {
            return Err(format!("unknown mind {}", name));
        }
        for _ in 0..n {
            out.push(name.to_string());
        }
    }
    if out.len() > creatures {
        return Err(format!("--minds names {} creatures; the pen has {}", out.len(), creatures));
    }
    while out.len() < creatures {
        out.push(TABLE.to_string());
    }
    Ok(out)
}

// ---------- the world's side ----------

/// What the world keeps for a creature with a boundary mind.
pub struct Brain {
    pub mind: Box<dyn Mind>,
    /// where it was born (the origin of its sense of its own path)
    pub born: (i32, i32),
    pub decisions: u64,
    /// sum of the meter over its decisions
    pub meter: u64,
    /// nanoseconds spent in `decide`, for reports only
    pub ns: u128,
    /// The reasons check (docs/TESTS.md T14), counted only when the world's `t14` is on: decisions sampled whose
    /// cause named a need, of those the ones where the copy chose otherwise, and sampled decisions naming no need.
    pub t14_n: u64,
    pub t14_differ: u64,
    pub t14_no_need: u64,
    /// decisions by the cause kind the mind gave (0 to 4), for reports only
    pub kinds: [u64; 5],
    /// Contract 2: what this animal has gripped or pushed (ids as tokens are made of: thing id, or CR_BASE + animal
    /// index), sorted; its weight is known to it from then on. Kept by the world, never handed to the mind.
    pub handled: Vec<u64>,
    /// The inborn list the mind was given at its making (review four A6), kept for a rebirth (`reborn_all`).
    pub inborn: Vec<f64>,
    /// The mind was just made afresh (`reborn_all`): its first decision is given no outcome, as at birth.
    pub reborn: bool,
    /// The name the mind was made under (`make`), which the truth doors are checked against at every decision under
    /// contract 2 (review five A4); a mind put in by other code is taken under the name it gave itself at its making.
    pub made: String,
    /// Contract 2 with watching on: this animal's last strike, push, grip, take in or release, for others' watching block.
    pub shown: Option<Shown>,
    /// `--hold-at D` (review five B4): the mind's state saved at the first minute of run day D.
    pub held_state: Option<Vec<u8>>,
    /// The push test (`judge --push-test N`, docs/ML-TASK.md section 4.2; 0 off): at every N-th decision a copy of the
    /// mind is asked the same decision with the things swapped among the options (`push_test`); one row a test.
    pub push_every: u64,
    pub push_rows: String,
    /// For the push test's rows only (kept while it is on): this animal's completed acts by (act, material index, or
    /// `usize::MAX` for water), and of them the ones that brought energy or water in.
    pub push_hist: Vec<((u8, usize), (u32, u32))>,
    /// The known-dud count (`judge --measures on`, a reading only; None off): every decision's act on a thing, sorted by
    /// what the world's truth and this animal's own completed acts say of that thing (`known_count`).
    pub known: Option<Box<Known>>,
    /// The bite rows (`judge --bites-out FILE`, a reading only; None off): one row for each chosen take-in (`bite_row`).
    pub bite_rows: Option<String>,
    /// The watching count (`judge --watch-out FILE`, a reading only; None off): what this animal perceived of the animals
    /// in `WatchCount::of` (`watch_minute`, `watch_decision`).
    pub watch_count: Option<Box<WatchCount>>,
    /// `judge --change soft --change-at D` (the lead, 30 Nov; a world change made in the boundary): from minute D x DAY on,
    /// a strike on a thing begun then or later does its striker no damage; the damage the world booked to it is taken back
    /// when the act closes (`close`). None: off.
    pub soft_from: Option<i64>,
}

/// The watching count (`judge --watch-out FILE`, a reading only; never handed to a mind): for one animal, what it
/// perceived of the animals in `of` (the other kind of mind in a world of two). Per run day (index day - 1): minutes in
/// which one of them is among what it senses (counted after every minute of the world), its decisions, and its decisions
/// at which one of them is among what it senses. Every distinct act of theirs whose watching block it received at a
/// decision (the block as `watch_of` makes it for the senses of that decision), keyed by (animal, minute the act began,
/// act): the day first received, and whether at any decision it was received with `fed` true, with `changed` true, with
/// the target row known (not the all-unknown row); the world's material of the act's thing.
#[derive(Clone, Debug, Default)]
pub struct WatchCount {
    pub of: Vec<usize>,
    pub minutes: Vec<u32>,
    pub decs: Vec<u32>,
    pub decs_seen: Vec<u32>,
    /// per run day: the straight-line distance (cells) to the nearest living watched animal summed over the minutes
    /// counted, and those minutes
    pub dist_sum: Vec<f64>,
    pub dist_n: Vec<u32>,
    pub acts: std::collections::BTreeMap<(usize, i64, u8), (i64, bool, bool, bool, &'static str)>,
    /// per material: the minute (world tick) this animal first received a watched act on a thing of it with `fed` true
    pub fed_first: std::collections::BTreeMap<&'static str, i64>,
}

fn day_slot(v: &mut Vec<u32>, day: i64) -> &mut u32 {
    let i = (day.max(1) - 1) as usize;
    if v.len() <= i {
        v.resize(i + 1, 0);
    }
    &mut v[i]
}

/// The watching count's minute: for every living animal with a count, whether one of its watched animals is among what
/// it senses now (reads only). Called by the judge after each minute of the world.
pub fn watch_minute(w: &mut World) {
    for ci in 0..w.creatures.len() {
        if !w.creatures[ci].alive || w.creatures[ci].brain.as_ref().map_or(true, |b| b.watch_count.is_none()) {
            continue;
        }
        let sensed = mind::sense(w, ci);
        let day = w.tick / DAY + 1;
        let (cx, cy) = (w.creatures[ci].x, w.creatures[ci].y);
        let of = w.creatures[ci].brain.as_ref().unwrap().watch_count.as_ref().unwrap().of.clone();
        let mut near: Option<i64> = None;
        for &j in of.iter() {
            let o = &w.creatures[j];
            if o.alive {
                let d2 = ((o.x - cx) as i64).pow(2) + ((o.y - cy) as i64).pow(2);
                near = Some(near.map_or(d2, |n| n.min(d2)));
            }
        }
        let wc = w.creatures[ci].brain.as_mut().unwrap().watch_count.as_mut().unwrap();
        let seen = sensed.iter().any(|s| matches!(s.target, Target::Creature(j) if wc.of.contains(&j)));
        let m = day_slot(&mut wc.minutes, day);
        *m += seen as u32;
        if let Some(d2) = near {
            let i = (day.max(1) - 1) as usize;
            if wc.dist_sum.len() <= i {
                wc.dist_sum.resize(i + 1, 0.0);
            }
            wc.dist_sum[i] += (d2 as f64).sqrt();
            *day_slot(&mut wc.dist_n, day) += 1;
        }
    }
}

/// The watching count at a decision of animal `ci`, right after its senses are made and before its act begins: the
/// watching blocks of the watched animals it senses, as `watch_of` makes them for those senses (reads only).
fn watch_decision(w: &mut World, ci: usize) {
    if w.creatures[ci].brain.as_ref().map_or(true, |b| b.watch_count.is_none()) {
        return;
    }
    let sensed = mind::sense(w, ci);
    let day = w.tick / DAY + 1;
    let of = w.creatures[ci].brain.as_ref().unwrap().watch_count.as_ref().unwrap().of.clone();
    let mut got: Vec<((usize, i64, u8), bool, bool, bool, &'static str)> = vec![];
    let mut any = false;
    for s in sensed.iter() {
        if let Target::Creature(j) = s.target {
            if !of.contains(&j) {
                continue;
            }
            any = true;
            let v = watch_of(w, ci, j, &sensed);
            if let Some(a) = v.act {
                let tick0 = w.tick - v.minutes as i64;
                let mat = match w.creatures[j].brain.as_ref().and_then(|b| b.shown.as_ref()).map(|sh| sh.target) {
                    Some(Target::Thing(id)) => w.tables.mats[w.things[id as usize].mat].name,
                    Some(Target::Water(..)) => "water",
                    Some(Target::Creature(_)) => "an animal",
                    _ => "-",
                };
                got.push(((j, tick0, a), v.fed == Some(true), v.changed == Some(true), v.target != ROW_UNKNOWN, mat));
            }
        }
    }
    let wc = w.creatures[ci].brain.as_mut().unwrap().watch_count.as_mut().unwrap();
    *day_slot(&mut wc.decs, day) += 1;
    *day_slot(&mut wc.decs_seen, day) += any as u32;
    let now = w.tick;
    for (k, fed, ch, tk, mat) in got {
        if fed {
            wc.fed_first.entry(mat).or_insert(now);
        }
        let e = wc.acts.entry(k).or_insert((day, false, false, false, mat));
        e.1 |= fed;
        e.2 |= ch;
        e.3 |= tk;
    }
}

/// The watching count's rows for one world: one row per counted animal per run day, then nothing else.
pub fn watch_rows(w: &World, seed: u64, days: i64) -> String {
    let mut s = String::new();
    for (ci, c) in w.creatures.iter().enumerate() {
        let wc = match c.brain.as_ref().and_then(|b| b.watch_count.as_ref()) {
            Some(x) => x,
            None => continue,
        };
        for d in 1..=days {
            let i = (d - 1) as usize;
            let g = |v: &Vec<u32>| v.get(i).copied().unwrap_or(0);
            let acts: Vec<_> = wc.acts.iter().filter(|(_, e)| e.0 == d).collect();
            let mut mats: std::collections::BTreeMap<&str, u32> = std::collections::BTreeMap::new();
            for (_, e) in acts.iter() {
                if e.1 {
                    *mats.entry(e.4).or_insert(0) += 1;
                }
            }
            let ml: Vec<String> = mats.iter().map(|(m, n)| format!("{}:{}", m, n)).collect();
            s.push_str(&format!(
                "watch\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                seed,
                ci,
                d,
                g(&wc.minutes),
                g(&wc.decs),
                g(&wc.decs_seen),
                acts.len(),
                acts.iter().filter(|(_, e)| e.1).count(),
                acts.iter().filter(|(_, e)| e.2).count(),
                acts.iter().filter(|(_, e)| e.3).count(),
                if ml.is_empty() { "-".to_string() } else { ml.join(",") },
                match (wc.dist_sum.get(i), wc.dist_n.get(i)) {
                    (Some(s), Some(&n)) if n > 0 => format!("{:.2}", s / n as f64),
                    _ => "-".to_string(),
                }
            ));
        }
        for (m, t) in wc.fed_first.iter() {
            s.push_str(&format!("seenfed\t{}\t{}\t{}\t{}\n", seed, ci, m, t));
        }
    }
    s
}

/// The watching count's header.
pub fn watch_header() -> String {
    let mut s = String::new();
    s.push_str("# watching count (judge --watch-out, a reading only): one row per animal of the first mind per run day. minutes: minutes in\n");
    s.push_str("# which an animal of the second mind is among what it senses (after every minute); decs: its decisions; decs_seen: those at\n");
    s.push_str("# which one is sensed; acts: distinct acts of theirs (animal, minute begun, act) whose watching block it received at a\n");
    s.push_str("# decision, by the day first received; fed, changed, target_known: of those, received at least once with fed true, with\n");
    s.push_str("# changed true, with the target row known; fed_materials: the world's material of the fed acts' things, with counts;\n");
    s.push_str("# mean_dist: the mean straight-line distance in cells to the nearest living animal of the second mind over the minutes\n");
    s.push_str("# then per animal, rows seenfed\\tseed\\tanimal\\tmaterial\\tminute: the world minute it first received a watched act on a\n");
    s.push_str("# thing of that material with fed true\n");
    s.push_str("# watch\tseed\tanimal\tday\tminutes\tdecs\tdecs_seen\tacts\tfed\tchanged\ttarget_known\tfed_materials\tmean_dist\n");
    s
}

/// The acts the known-dud count sorts, in its order, and their names in the judge's text.
pub const KNOWN_ACTS: [u8; 6] = [act::TAKEIN, act::APPROACH, act::STRIKE, act::PUSH, act::GRIP, act::RELEASE];
pub const KNOWN_NAMES: [&str; 6] = ["takein", "approach", "strike", "push", "grip", "release"];
/// The known-dud count's cells of one act in one third: uses on a thing (or water); of them (i) the thing brings
/// something to a take-in now, (ii) a known dud, (iii) a dud tried 1 to 4 times, (iv) a dud never tried, (v) a dud of a
/// material that has paid before with that act; uses on no thing (an animal, or none); then the (v) uses split by within
/// reach (r0 no, r1 yes) and fullness reading (f0 under a half, f1 a half or over).
pub const KNOWN_CELLS: [&str; 11] = ["uses", "i", "ii", "iii", "iv", "v", "no_thing", "v_r0f0", "v_r0f1", "v_r1f0", "v_r1f1"];

/// One animal's known-dud count: by act (KNOWN_ACTS), by third of the life (run days 1-13, 14-26, 27-40, 41 on), the
/// cells KNOWN_CELLS; and the days of each third on which it decided.
#[derive(Clone, Default)]
pub struct Known {
    pub days: [u32; 4],
    pub last_day: i64,
    pub n: [[[u64; 11]; 4]; 6],
}

impl Known {
    pub fn new() -> Known {
        Known { last_day: -1, ..Known::default() }
    }
}

impl Brain {
    pub fn new(mind: Box<dyn Mind>, born: (i32, i32)) -> Brain {
        let made = mind.name().to_string();
        Brain::made_as(mind, born, &made)
    }
    /// A brain whose mind was made by name (`make(name)`): the name is kept for the truth doors' check.
    pub fn made_as(mind: Box<dyn Mind>, born: (i32, i32), name: &str) -> Brain {
        Brain {
            mind,
            born,
            decisions: 0,
            meter: 0,
            ns: 0,
            t14_n: 0,
            t14_differ: 0,
            t14_no_need: 0,
            kinds: [0; 5],
            handled: vec![],
            inborn: vec![],
            reborn: false,
            made: name.to_string(),
            shown: None,
            held_state: None,
            push_every: 0,
            push_rows: String::new(),
            push_hist: vec![],
            known: None,
            bite_rows: None,
            watch_count: None,
            soft_from: None,
        }
    }
}

/// Hand every animal's mind the inborn list (judge flag `--inborn FILE`, review four A6), before its first decision.
pub fn give_inborn(w: &mut World, list: &[f64]) {
    for c in w.creatures.iter_mut() {
        if let Some(b) = c.brain.as_mut() {
            b.mind.set_inborn(list);
            b.inborn = list.to_vec();
        }
    }
}

/// `--reborn-at D` (review four B4's control): every living animal's mind is replaced by a fresh one made exactly as at
/// birth (the same name, the same inborn list). The body and what the world keeps for it are unchanged; the act in
/// progress runs on, and the fresh mind's first decision is given no outcome.
pub fn reborn_all(w: &mut World) {
    for c in w.creatures.iter_mut() {
        if !c.alive {
            continue;
        }
        if let Some(b) = c.brain.as_mut() {
            // review six A2: made afresh under the name it was made under (as `hold_all` and the truth doors' check), not
            // the name it gives itself
            let name = if b.made.is_empty() { b.mind.name().to_string() } else { b.made.clone() };
            b.mind = make_with(&name, &b.inborn).unwrap_or_else(|| panic!("mind {} cannot be made afresh by name", name));
            b.reborn = true;
        }
    }
}

/// `--hold-at D` (review five B4, any world): at the first minute of run day D (`save` true) every living animal's mind
/// state is saved; at the first minute of every later day (`save` false) that state is loaded back into its brain, by the
/// name the mind was made under, with the contract's save and load. The body, the act in progress and what the world
/// keeps for the animal are unchanged; an animal with no saved state is left alone.
///
/// The second re-check of review six, `--resave on` (`resave` true): on these mornings every living brain is loaded: a
/// held brain from the hold's saved state (on day D itself from the save just made), any other brain from a save made
/// just now. The load is the same call in both cases; only the bytes differ. With no hold the world calls this with
/// `save` false and `resave` true.
pub fn hold_all(w: &mut World, save: bool, resave: bool) {
    for c in w.creatures.iter_mut() {
        if !c.alive {
            continue;
        }
        if let Some(b) = c.brain.as_mut() {
            if save {
                b.held_state = Some(b.mind.save());
            }
            let bytes = match (&b.held_state, resave, save) {
                (Some(h), true, _) => Some(h.clone()),
                (Some(h), false, false) => Some(h.clone()),
                (None, true, _) => Some(b.mind.save()),
                _ => None,
            };
            if let Some(bytes) = bytes {
                let name = if b.made.is_empty() { b.mind.name().to_string() } else { b.made.clone() };
                b.mind = load_named(&name, &bytes).unwrap_or_else(|| panic!("mind {} cannot be loaded by name for --hold-at or --resave", name));
            }
        }
    }
}

/// One decision in this many is sampled for the reasons check (docs/TESTS.md T14).
pub const T14_EVERY: u64 = 50;
/// The purpose number of the sampling draw (a hash only; nothing in the world reads it).
const T14_PURPOSE: u64 = (1 << 40) - 14;

/// The act a creature is carrying out, as the world measures it (for the Outcome and the act log).
pub struct OpenAct {
    pub tick0: i64,
    pub act: u8,
    /// part mark, 255 for none
    pub mark: u8,
    pub target: Option<Props>,
    pub needs0: [f64; NN],
    /// the needs at the start held to 0 from below but not to 1 from above (docs/BOUNDARY.md item 10)
    pub unheld0: [f64; NN],
    pub held0: Vec<Option<u32>>,
    pub energy_in: f64,
    pub water_in: f64,
    pub damage: f64,
    /// The part of `damage` driven back into the striker's own bare part by its strike (`meet::Outcome::damage`), read
    /// only by `--change soft` (`close`).
    pub own_strike_dmg: f64,
    pub changed: bool,
    /// The act lifted or moved what it was made on (a grip that took hold, a push that moved it): contract 2's weight.
    pub took: bool,
    /// Review five A2: how far the act went as a share of what was needed (`meet::Outcome::share`), none when unknown.
    pub share: Option<f64>,
    pub cause: Cause,
    /// The old mind's family only: what it believed the chosen act would do to each need (for reports only).
    pub belief: Option<[f64; NN]>,
    /// The act as the world carries it out (read by the replay only, never by a mind).
    pub opt: Opt,
    /// With plain readings on (docs/LOG.md E15 step 2a): the plain amounts at the start, which the Outcome's change is
    /// taken from instead of the seven needs.
    pub plain0: Option<Vec<f64>>,
    /// docs/LOG.md E29 item 4: the act was cut short (set by the world as the act runs, `World::creature_step`): a walk
    /// (approach, go to) that ended before it was within 1 cell of where it was aimed because it could not move on
    /// (blocked) or its target was gone; a go-to aimed at a cell outside the ground (held inside it); a move on or retreat
    /// with a minute in which it could not move.
    pub cut: bool,
    /// MEASURING only (`judge --harm-rows on`; read by nothing in the run): `pick` when the act was a random pick, else
    /// `own`
    pub by: &'static str,
}

/// One row of the act log.
pub struct Row {
    pub tick0: i64,
    pub ci: usize,
    pub mind: &'static str,
    pub act: u8,
    pub mark: u8,
    pub target: Option<Props>,
    pub needs0: [f64; NN],
    pub needs1: [f64; NN],
    pub minutes: i64,
    pub energy_in: f64,
    pub water_in: f64,
    pub damage: f64,
    pub changed: bool,
    pub cause: Cause,
    /// what the mind believed the act would do (the old mind's family only) and the change the Outcome reported
    pub belief: Option<[f64; NN]>,
    pub change: [f64; NN],
    /// The old mind's family only, for reports: the quantity its learning step for this act was aimed at (what the act
    /// did, judged against resting, plus gamma x the look-ahead), filled in when it learns; none if it did not learn
    /// from this act (going to a remembered place, death, the run's end).
    pub learn_target: Option<[f64; NN]>,
}

/// How an act came to an end.
#[derive(Clone, Copy, PartialEq)]
pub enum End {
    /// the creature is about to decide again (this tick is not part of the act)
    Next,
    /// the creature died during this tick (this tick is part of the act)
    Death,
    /// the run ended (every tick so far is part of the act)
    RunEnd,
}

/// Minutes an act is carried out for at most (the same as the table mind's `decide` sets).
pub fn act_left(a: u8) -> u32 {
    match a {
        act::APPROACH | act::MOVEON | act::REST => 10,
        act::RETREAT => 5,
        act::GOTO => 10,
        _ => 1,
    }
}

fn token(w: &World, ci: usize, id: u64) -> u64 {
    h4(w.seed, ci as u64, id, TOKEN)
}

/// Creature `ci`'s token for a sensed id (thing id, or CR_BASE + animal index), as its senses name it. Under contract 2
/// the sensing list breaks ties in distance by it (review four A5).
pub fn token_of(w: &World, ci: usize, id: u64) -> u64 {
    token(w, ci, id)
}

/// The id a token is made of, for a target (water cells apart from thing and animal ids).
fn target_id(t: Target) -> u64 {
    match t {
        Target::Thing(id) => id as u64,
        Target::Creature(j) => CR_BASE as u64 + j as u64,
        Target::Water(x, y) => WATER_ID + (y as u64) * 1000 + x as u64,
        Target::None | Target::Block(..) => u64::MAX,
    }
}
const TOKEN: u64 = (1 << 40) - 1;
/// Ids for tokens of creatures and water cells, apart from thing ids (as the table mind's sense signature).
const WATER_ID: u64 = 2_000_000_000;

fn still_of(tick: i64, moved: i64) -> f64 {
    ((tick - moved).min(60).max(0)) as f64 / 60.0
}

/// Props of a thing as this creature senses it now. A held thing is where the creature is.
pub fn thing_props(w: &World, ci: usize, id: u32, held: bool) -> Props {
    let c = &w.creatures[ci];
    let t = &w.things[id as usize];
    let (dx, dy) = if held { (0, 0) } else { (t.x - c.x, t.y - c.y) };
    thing_props_off(w, ci, id, dx, dy)
}

/// `thing_props` with the offset given (a thing held by another animal is where that animal is).
fn thing_props_off(w: &World, ci: usize, id: u32, dx: i32, dy: i32) -> Props {
    let c = &w.creatures[ci];
    let t = &w.things[id as usize];
    let m = &w.tables.mats[t.mat];
    [
        t.len / c.parts[0].len,
        dx.abs().max(dy.abs()) as f64,
        dx as f64,
        dy as f64,
        t.height - bare_reach(&c.parts),
        still_of(w.tick, t.moved),
        m.colour as f64,
        m.smell as f64,
        if c.touched.contains(&id) { w.hard(t) } else { -1.0 },
        if t.wet > 0.0 { 1.0 } else { 0.0 },
    ]
}

/// Props of another creature, sensed as any thing is (its trunk is its length, its body is flesh).
pub fn creature_props(w: &World, ci: usize, j: usize) -> Props {
    let c = &w.creatures[ci];
    let o = &w.creatures[j];
    let m = &w.tables.mats[w.flesh_mat];
    let (dx, dy) = (o.x - c.x, o.y - c.y);
    [
        o.parts[0].len / c.parts[0].len,
        dx.abs().max(dy.abs()) as f64,
        dx as f64,
        dy as f64,
        0.0 - bare_reach(&c.parts),
        still_of(w.tick, o.moved),
        m.colour as f64,
        m.smell as f64,
        if c.touched_cr.contains(&(j as u32)) { m.hardness } else { -1.0 },
        if w.tick <= o.wet_until { 1.0 } else { 0.0 },
    ]
}

/// Props of a water cell: one cell (1 m) long, at ground height, never moving, wet.
pub fn water_props(w: &World, ci: usize, x: i32, y: i32) -> Props {
    let c = &w.creatures[ci];
    let m = &w.tables.mats[w.water_mat];
    let (dx, dy) = (x - c.x, y - c.y);
    [
        1.0 / c.parts[0].len,
        dx.abs().max(dy.abs()) as f64,
        dx as f64,
        dy as f64,
        0.0 - bare_reach(&c.parts),
        1.0,
        m.colour as f64,
        m.smell as f64,
        if c.touched_water.contains(&(x, y)) { w.tables.hardness(w.water_mat, 1.0) } else { -1.0 },
        1.0,
    ]
}

pub fn target_props(w: &World, ci: usize, t: Target) -> Option<Props> {
    match t {
        Target::Thing(id) => Some(thing_props(w, ci, id, false)),
        Target::Creature(j) => Some(creature_props(w, ci, j)),
        Target::Water(x, y) => Some(water_props(w, ci, x, y)),
        Target::None | Target::Block(..) => None,
    }
}

fn seen(w: &World, ci: usize, s: &WorldSensed, sensed: &[WorldSensed]) -> Seen {
    let id = target_id(s.target);
    let props = target_props(w, ci, s.target).unwrap_or([0.0; N_PROPS]);
    // `--contract-off rows` (diagnosis only): the plain rows of contract 1, no doing block
    if !w.settings.c2(OFF_ROWS) {
        return Seen { token: token(w, ci, id), props, row: None, doing: None };
    }
    let row = match s.target {
        Target::Thing(tid) => {
            let t = &w.things[tid as usize];
            let c = &w.creatures[ci];
            thing_row(w, ci, tid, t.x - c.x, t.y - c.y, false)
        }
        Target::Creature(j) => creature_row(w, ci, j, &props),
        Target::Water(..) => water_row(w, ci, &props),
        Target::None | Target::Block(..) => ROW_UNKNOWN,
    };
    let doing = match s.target {
        Target::Creature(j) => watch_of(w, ci, j, sensed),
        _ => Watch::UNKNOWN,
    };
    Seen { token: token(w, ci, id), props, row: Some(row), doing: Some(doing) }
}

/// Contract 2: whether creature `ci` has gripped or pushed the thing or animal with this id.
fn handled(w: &World, ci: usize, id: u64) -> bool {
    w.creatures[ci].brain.as_ref().map_or(false, |b| b.handled.binary_search(&id).is_ok())
}

/// Contract 2: a thing's 24-place row as creature `ci` knows it, at offset (dx, dy) from it. `all_known` for what one of
/// its own parts holds (hardness, weight, edge and end area all known).
pub fn thing_row(w: &World, ci: usize, id: u32, dx: i32, dy: i32, all_known: bool) -> Row24 {
    let c = &w.creatures[ci];
    let t = &w.things[id as usize];
    let p = thing_props_off(w, ci, id, dx, dy);
    let mut r = ROW_UNKNOWN;
    r[..N_PROPS].copy_from_slice(&p);
    let touched = all_known || c.touched.contains(&id);
    if all_known {
        r[8] = w.hard(t);
    }
    r[R_WIDTH] = t.wid / c.parts[0].len;
    if all_known || handled(w, ci, id as u64) {
        r[R_WEIGHT] = t.total_weight() / c.body_weight;
    }
    if touched {
        r[R_EDGE] = t.edge;
        r[R_END] = t.end_area;
    }
    r
}

/// Contract 2: another animal's row (its trunk is its length and width; its edge and end area are never read by the
/// world's rules, since an animal cannot be held, and read unknown).
fn creature_row(w: &World, ci: usize, j: usize, props: &Props) -> Row24 {
    let c = &w.creatures[ci];
    let o = &w.creatures[j];
    let mut r = ROW_UNKNOWN;
    r[..N_PROPS].copy_from_slice(props);
    r[R_WIDTH] = o.parts[0].wid / c.parts[0].len;
    if handled(w, ci, CR_BASE as u64 + j as u64) {
        r[R_WEIGHT] = o.body_weight / c.body_weight;
    }
    r
}

/// Contract 2: a water cell's row: one cell (1 m) wide; it cannot be gripped or pushed and has no edge or end.
fn water_row(w: &World, ci: usize, props: &Props) -> Row24 {
    let c = &w.creatures[ci];
    let mut r = ROW_UNKNOWN;
    r[..N_PROPS].copy_from_slice(props);
    r[R_WIDTH] = 1.0 / c.parts[0].len;
    r
}

/// Contract 2: the watching block of animal `j` as creature `ci` perceives it (all unknown with watching off).
fn watch_of(w: &World, ci: usize, j: usize, sensed: &[WorldSensed]) -> Watch {
    if !w.settings.watch {
        return Watch::UNKNOWN;
    }
    let o = &w.creatures[j];
    let c = &w.creatures[ci];
    let mut v = Watch::UNKNOWN;
    v.now = o.open.as_ref().map(|op| op.opt.act);
    for (p, slot) in v.parts_hold.iter_mut().enumerate() {
        if p < o.parts.len() {
            *slot = Some(o.held.get(p).copied().flatten().is_some());
        }
    }
    let sh = match o.brain.as_ref().and_then(|b| b.shown.as_ref()) {
        Some(sh) if w.tick - sh.tick0 <= WATCH_MINUTES => sh,
        _ => return v,
    };
    v.act = Some(sh.act);
    v.part = if sh.part != 255 { Some(sh.part) } else { None };
    v.minutes = (w.tick - sh.tick0).max(0).min(WATCH_MINUTES) as f64;
    let then = sh.rows.get(ci).copied().flatten();
    v.on = match sh.target {
        Target::None | Target::Block(..) => None,
        Target::Creature(k) if k == ci => Some(ME),
        t => {
            if then.is_some() || sensed.iter().any(|s| s.target == t) {
                Some(token(w, ci, target_id(t)))
            } else {
                None
            }
        }
    };
    v.target = then.unwrap_or(ROW_UNKNOWN);
    v.changed = sh.changed;
    v.fed = sh.fed;
    if let Some(h) = v.part.and_then(|pi| o.held.get(pi as usize).copied().flatten()) {
        v.holds = thing_row(w, ci, h, o.x - c.x, o.y - c.y, false);
    }
    v
}

pub fn inner(w: &World, ci: usize, born: (i32, i32)) -> [f64; N_INNER] {
    let c = &w.creatures[ci];
    [
        if is_day(w.tick) { 1.0 } else { 0.0 },
        w.day_length(w.tick / DAY).0 / DAY as f64,
        w.local_temp(c.x, c.y) / 40.0,
        if w.tick <= c.wet_until { 1.0 } else { 0.0 },
        c.body.full_need(),
        w.held_weight(ci) / c.body_weight,
        (c.rest_run / 120.0).min(1.0),
        (c.x - born.0) as f64 / BLOCK as f64,
        (c.y - born.1) as f64 / BLOCK as f64,
    ]
}

/// Fill the senses of a boundary creature; also the world's options, in the same order.
fn senses(w: &World, ci: usize, born: (i32, i32), want_truth: bool) -> (Senses, Vec<Opt>, Option<Truth>) {
    let sensed = mind::sense(w, ci);
    let opts = mind::enumerate(w, ci, &sensed);
    let things: Vec<Seen> = sensed.iter().map(|s| seen(w, ci, s, &sensed)).collect();
    let c = &w.creatures[ci];
    // each part of contract 2 unless `--contract-off` (diagnosis only) turned it back to contract 1
    let rows2 = w.settings.c2(OFF_ROWS);
    let sort2 = w.settings.c2(OFF_SORT);
    let clock2 = w.settings.c2(OFF_CLOCK);
    let mut options = Vec::with_capacity(opts.len());
    let mut world_opts = Vec::with_capacity(opts.len());
    for (o, _) in opts.iter() {
        let part = if o.part != 255 {
            let pi = o.part as usize;
            let pt = &c.parts[pi];
            Some(PartSense {
                index: o.part,
                // review four A7 item 5: under contract 2 a part carries no number for its sort
                mark: if sort2 { 0 } else { pt.mark },
                len: pt.len,
                mover: pt.mover,
                lined: pt.lined,
                holds: c.held[pi].map(|h| thing_props(w, ci, h, true)),
                holds_row: if rows2 { c.held[pi].map(|h| thing_row(w, ci, h, 0, 0, true)) } else { None },
            })
        } else {
            None
        };
        let target = match o.target {
            Target::None | Target::Block(..) => None,
            t => sensed.iter().position(|s| s.target == t),
        };
        options.push(OptionSense { act: o.act, part, target });
        world_opts.push(*o);
    }
    let truth = if want_truth { Some(truth_of(w, ci, &sensed)) } else { None };
    let mut inn = inner(w, ci, born).to_vec();
    if rows2 {
        inn.resize(N_INNER2, 0.0);
    }
    // review four A1: under contract 2 the world's minute is not given (the time an act took is in its outcome)
    let tick = if clock2 { 0 } else { w.tick };
    (Senses { tick, needs: readings(w, ci), inner: inn, things, options }, world_opts, truth)
}

/// The senses creature `ci` would be given if it decided now (the kit's checks; reads only).
pub fn peek(w: &World, ci: usize) -> Senses {
    let born = w.creatures[ci].brain.as_ref().map_or(w.creatures[ci].born, |b| b.born);
    senses(w, ci, born, false).0
}

/// The body's readings a boundary mind gets as `Senses::needs`: the seven needs of `mind::gaps`, or with the world's plain
/// readings on (docs/LOG.md E15 step 2a) the six plain amounts of `plain_readings`.
pub fn readings(w: &World, ci: usize) -> Vec<f64> {
    if w.settings.readings.plain {
        if w.settings.contract == 2 {
            let mut r = readings2(w, ci).to_vec();
            // `--contract-off` (diagnosis only): reserve as contract 1 gives it (no lean tissue); no spare places
            if !w.settings.c2(OFF_RESERVE) {
                r[0] = plain_readings(w, ci)[0];
            }
            if !w.settings.c2(OFF_ROWS) {
                r.truncate(N_PLAIN);
            }
            r
        } else {
            plain_readings(w, ci).to_vec()
        }
    } else {
        mind::gaps(w, ci).to_vec()
    }
}

/// Review four A4: what the animal lives on, in kJ: fat, the energy in the gut, and lean tissue above the line below
/// which it dies of hunger (at the kJ a gram that lean gives when burned).
pub fn reserve_sum(b: &crate::body::Body) -> f64 {
    use crate::body::{LEAN_BURN_KJ_PER_KG, LEAN_DEATH};
    b.fat + b.e_g + (b.lean - LEAN_DEATH * b.lean_full).max(0.0) * LEAN_BURN_KJ_PER_KG
}

/// The readings under contract 2: reserve = `reserve_sum` over a founder's starting value of the same sum (a founder's
/// body made for this animal's full lean mass); then water missing, damage, tiredness, cold, fullness as the plain
/// readings give them; then two spare reading 0.
pub fn readings2(w: &World, ci: usize) -> [f64; N_READ2] {
    let p = plain_readings(w, ci);
    let b = &w.creatures[ci].body;
    let founder = reserve_sum(&crate::body::Body::new(b.lean_full));
    // contract 3, place 6: fat short of the body's target, over the same unit as reserve (not clipped)
    let short = if w.settings.appetite() { (b.fat_target() - b.fat - b.e_g) / founder } else { 0.0 };
    [reserve_sum(b) / founder, p[1], p[2], p[3], p[4], p[5], short, 0.0]
}

/// The six plain amounts (docs/LOG.md E15 step 2a), in this order: reserve = (fat kJ + energy in the gut kJ) / the world's
/// reserve unit; water missing (the water need, not clipped); damage; tiredness; cold (not clipped); fullness (dry matter
/// in the gut over the room in the gut, not clipped). The fat target enters none of them.
pub fn plain_readings(w: &World, ci: usize) -> [f64; N_PLAIN] {
    let c = &w.creatures[ci];
    let b = &c.body;
    [(b.fat + b.e_g) / w.settings.readings.reserve_kj, b.water_need_raw(), c.damage, c.tired, c.cold_unheld, b.g / b.room()]
}

/// Where water and fullness are among a mind's readings: water is second in both orders; fullness is seventh of the
/// seven needs and sixth of the six plain amounts.
pub const R_WATER: usize = 1;
pub fn r_full(s: &Senses) -> usize {
    if s.needs.len() == NN {
        6
    } else {
        5
    }
}

/// The world's truth about one thing as food for creature `ci` (None if its mouth cannot take it in, or it holds
/// nothing a take-in gives). Reads the world; draws nothing.
fn food_of(w: &World, ci: usize, id: u32) -> Option<Food> {
    let c = &w.creatures[ci];
    // the mouth: the first part that can take in
    let pt = c.parts.iter().find(|p| p.lined)?;
    let t = &w.things[id as usize];
    let m = &w.tables.mats[t.mat];
    if t.height > pt.reach(0.0) || t.wid > pt.wid || t.payload > 0.0 || (m.kj_dry == 0.0 && m.harm == 0.0) {
        None
    } else {
        let dm = t.weight * (1.0 - m.water);
        Some(Food { kj: dm * 1000.0 * m.kj_dry, harm: m.harm * t.weight * 1000.0 + m.late_harm * dm, fits: c.body.g + dm <= c.body.room() })
    }
}

/// The known-dud count at one decision (`Known`): the chosen option's act and thing, sorted by the decision print's
/// marks and this animal's completed acts; `full` the fullness reading at the decision. Reads only.
fn known_count(w: &mut World, ci: usize, o: &Opt, full: f64) {
    let k = match KNOWN_ACTS.iter().position(|&a| a == o.act) {
        Some(k) => k,
        None => return,
    };
    let d = (w.tick / DAY).max(0);
    let third = if d < 13 { 0 } else if d < 26 { 1 } else if d < 40 { 2 } else { 3 };
    let c = &w.creatures[ci];
    // the thing's material key (as the push test's record), whether a take-in on it brings something now, and its distance
    let fact = match o.target {
        Target::Thing(id) => {
            let t = &w.things[id as usize];
            let m = &w.tables.mats[t.mat];
            let f = food_of(w, ci, id);
            let brings = f.map_or(false, |f| (f.kj > 0.0 && f.fits) || (f.fits && t.weight * m.water > 0.0));
            Some((t.mat, brings, (t.x - c.x).abs().max((t.y - c.y).abs())))
        }
        Target::Water(x, y) => Some((usize::MAX, true, (x - c.x).abs().max((y - c.y).abs()))),
        _ => None,
    };
    let b = match w.creatures[ci].brain.as_mut() {
        Some(b) => b,
        None => return,
    };
    let kn = match b.known.as_mut() {
        Some(kn) => kn,
        None => return,
    };
    if d != kn.last_day {
        kn.last_day = d;
        kn.days[third] += 1;
    }
    let cell = &mut kn.n[k][third];
    match fact {
        None => cell[6] += 1,
        Some((mat, brings, cheb)) => {
            cell[0] += 1;
            let (n, got) = b.push_hist.iter().find(|e| e.0 == (o.act, mat)).map_or((0, 0), |e| e.1);
            let class = if brings {
                1
            } else if got > 0 {
                5
            } else if n >= 5 {
                2
            } else if n >= 1 {
                3
            } else {
                4
            };
            cell[class] += 1;
            if class == 5 {
                cell[7 + 2 * (cheb <= 1) as usize + (full >= 0.5) as usize] += 1;
            }
        }
    }
}

/// The header of the bite rows (`judge --bites-out FILE`).
pub fn bites_header() -> String {
    let mut s = String::new();
    s.push_str("# bites (a reading only): one row for each decision whose chosen act is a take-in on a thing or water, in order of\n");
    s.push_str("# decision for each animal. class as the known-dud count (1 a take-in on it brings energy or water now; else 5 a\n");
    s.push_str("# material that paid this animal before with a take-in, 2 known dud (5 or more take-ins on that material, none brought\n");
    s.push_str("# anything), 3 tried 1 to 4 times, 4 never tried); act_n, act_got: this animal's completed take-ins on that material\n");
    s.push_str("# before, and those that brought energy or water; reason: the world's own take-in rules at the decision, the first that\n");
    s.push_str("# holds, in the world's order (beyond 1 cell, above reach, wider than the mouth, has contents, material gives neither\n");
    s.push_str("# energy nor harm, dry matter does not fit the gut; else eaten, gives no energy and no water; else gives energy, gives\n");
    s.push_str("# water only; water: water, deficit above 0 / water, no deficit); full: the fullness reading; cheb: distance in cells\n");
    s.push_str("# bite\tseed\tanimal\tday\tminute\tclass\tmaterial\tact_n\tact_got\treason\tfull\tcheb\tthing\theight\tcontents\n");
    s.push_str("# before each decision's bite row (and at every other decision) a read row: the act chosen (9 a walk) and the reserve\n");
    s.push_str("# and damage readings (the first and third of the mind's readings) to 7 places, the tiredness and cold readings (the\n");
    s.push_str("# fourth and fifth) to 7 places, the light (the first inner place) and the air (the third inner place: the air's\n");
    s.push_str("# warmth where the animal stands, over 40)\n");
    s.push_str("# read\tseed\tanimal\tday\tminute\tact\treserve\tdamage\ttired\tcold\tlight\tair\n");
    s
}

/// One bite row (`bites_header`) for the chosen option, if it is a take-in on a thing or water. Reads only.
fn bite_row(w: &World, ci: usize, o: &Opt, full: f64) -> Option<String> {
    if o.act != act::TAKEIN {
        return None;
    }
    let c = &w.creatures[ci];
    // the known-dud job (a reading): the thing's number, its height and whether it holds anything
    let thing = match o.target {
        Target::Thing(id) => {
            let t = &w.things[id as usize];
            format!("t{}\t{:.4}\t{}", id, t.height, (t.payload > 0.0) as u8)
        }
        _ => "w\t-\t-".to_string(),
    };
    let (mat, name, brings, cheb, reason) = match o.target {
        Target::Thing(id) => {
            let t = &w.things[id as usize];
            let m = &w.tables.mats[t.mat];
            let f = food_of(w, ci, id);
            let brings = f.map_or(false, |f| (f.kj > 0.0 && f.fits) || (f.fits && t.weight * m.water > 0.0));
            let cheb = (t.x - c.x).abs().max((t.y - c.y).abs());
            let reason = match c.parts.iter().find(|p| p.lined) {
                None => "no mouth",
                Some(pt) => {
                    let dm = t.weight * (1.0 - m.water);
                    if cheb > 1 {
                        "beyond 1 cell"
                    } else if t.height > pt.reach(0.0) {
                        "above reach"
                    } else if t.wid > pt.wid {
                        "wider than the mouth"
                    } else if t.payload > 0.0 {
                        "has contents"
                    } else if m.kj_dry == 0.0 && m.harm == 0.0 {
                        "material gives neither energy nor harm"
                    } else if c.body.g + dm > c.body.room() {
                        "dry matter does not fit the gut"
                    } else if dm * m.kj_dry <= 0.0 && t.weight * m.water <= 0.0 {
                        "eaten, gives no energy and no water"
                    } else if dm * m.kj_dry > 0.0 {
                        "gives energy"
                    } else {
                        "gives water only"
                    }
                }
            };
            (t.mat, m.name, brings, cheb, reason)
        }
        Target::Water(x, y) => {
            let reason = if c.body.water_need_raw() > 0.0 { "water, deficit above 0" } else { "water, no deficit" };
            (usize::MAX, "water", true, (x - c.x).abs().max((y - c.y).abs()), reason)
        }
        _ => return None,
    };
    let b = c.brain.as_ref()?;
    let (n, got) = b.push_hist.iter().find(|e| e.0 == (o.act, mat)).map_or((0, 0), |e| e.1);
    let class = if brings {
        1
    } else if got > 0 {
        5
    } else if n >= 5 {
        2
    } else if n >= 1 {
        3
    } else {
        4
    };
    Some(format!("bite\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.4}\t{}\t{}\n", w.seed, ci, w.tick / DAY + 1, w.tick % DAY, class, name, n, got, reason, full, cheb, thing))
}

/// The world's truth about what creature `ci` senses (measuring tools only). Reads the world; draws nothing.
pub(crate) fn truth_of(w: &World, ci: usize, sensed: &[WorldSensed]) -> Truth {
    let c = &w.creatures[ci];
    let mut food = Vec::with_capacity(sensed.len());
    let mut water_seen = None;
    for (i, s) in sensed.iter().enumerate() {
        let f = match s.target {
            Target::Thing(id) => food_of(w, ci, id),
            Target::Water(..) => {
                water_seen = Some(i);
                None
            }
            _ => None,
        };
        food.push(f);
    }
    // the nearest water cell of the whole pen
    let mut best: Option<(i32, i32, i32)> = None;
    for wb in w.water_blocks.iter() {
        for &(x, y) in wb.iter() {
            let d2 = (x - c.x) * (x - c.x) + (y - c.y) * (y - c.y);
            if best.map_or(true, |b| (d2, y, x) < (b.0, b.2, b.1)) {
                best = Some((d2, x, y));
            }
        }
    }
    Truth { food, water_seen, water: best.map(|b| (b.1 - c.x, b.2 - c.y)) }
}

/// Ask a mind, with the world's truth when it reads it.
fn ask(m: &mut dyn Mind, s: &Senses, truth: Option<&Truth>, last: Option<&Outcome>, d: &Draws, meter: &mut Meter) -> Choice {
    match truth {
        Some(t) => m.decide_true(s, t, last, d, meter),
        None => m.decide(s, last, d, meter),
    }
}

/// The push test's draws: a stream of the contract's draws of its own, far from any stream a mind counts up to.
const PUSH_STREAM: u64 = 1 << 36;

/// The header of the push test's rows (`judge --push-test N --push-out FILE`).
pub fn push_header() -> String {
    let mut s = String::new();
    s.push_str("# push test (docs/ML-TASK.md section 4.2): one row per sampled decision. A copy of the mind (its own save and load,\n");
    s.push_str("# loaded under the name it was made under) is asked the same decision (same last outcome, same draws, a meter of its own)\n");
    s.push_str("# with the options' things shuffled among the options that have one (each keeps its act and place, and carries the\n");
    s.push_str("# thing of the option the shuffle names); a second copy is asked the decision unchanged, as a check. Both are thrown away.\n");
    s.push_str("# options: options offered; with_thing: options with a thing; first: index chosen, w for a walk; first_act (9 a walk);\n");
    s.push_str("# first_thing: its thing (index into the things, - none); first_new_thing: the thing that option carries after the shuffle;\n");
    s.push_str("# dest: the option that carries the first option's thing after the shuffle, dest_act its act; kind_n: options of\n");
    s.push_str("# first_act; copy, copy_act, copy_thing: the copy's choice and the thing it carries in the shuffled senses; copy_same:\n");
    s.push_str("# the copy chose the very same option (or walk); copy0_same: the unshuffled copy chose as the mind did\n");
    s.push_str("# then for the first thing (f_) and for the thing the first option was handed (n_), from the world's truth at the decision:\n");
    s.push_str("# material (water for water); brings energy to a take-in now (the decision print's mark: food by the truth, kJ above 0,\n");
    s.push_str("# fits the gut); holds water that can be drunk (water, or a thing a take-in would put in the gut whose water is above 0);\n");
    s.push_str("# within reach (1 cell); this animal's completed acts of the first act's kind on that material before the decision and\n");
    s.push_str("# of them those that brought energy or water in; the same for take-ins on that material. All - with no thing.\n");
    s.push_str("# push\tseed\tanimal\tday\tminute\toptions\twith_thing\tfirst\tfirst_act\tfirst_thing\tfirst_new_thing\tdest\tdest_act\tkind_n\tcopy\tcopy_act\tcopy_thing\tcopy_same\tcopy0_same");
    for p in ["f", "n"] {
        for c in ["mat", "energy", "drink", "reach", "act_n", "act_got", "takein_n", "takein_got"] {
            s.push_str(&format!("\t{}_{}", p, c));
        }
    }
    s.push('\n');
    s
}

/// What the world's truth says of an option's thing, for the push test's rows.
#[derive(Clone, Copy)]
pub struct PushFact {
    key: usize,
    name: &'static str,
    energy: u8,
    drink: u8,
    reach: u8,
}

/// The push test's facts for each option of a decision (reads only; the decision print's marks).
fn push_facts(w: &World, ci: usize, opts: &[Opt]) -> Vec<Option<PushFact>> {
    let sensed = mind::sense(w, ci);
    let truth = truth_of(w, ci, &sensed);
    let c = &w.creatures[ci];
    opts.iter()
        .map(|o| {
            let i = sensed.iter().position(|s| s.target == o.target);
            let cheb = match (i, o.target) {
                (Some(i), _) => Some(sensed[i].cheb),
                (None, Target::Water(x, y)) => Some((x - c.x).abs().max((y - c.y).abs())),
                _ => None,
            };
            let reach = cheb.map_or(0, |d| (d <= 1) as u8);
            match o.target {
                Target::Thing(id) => {
                    let t = &w.things[id as usize];
                    let m = &w.tables.mats[t.mat];
                    let f = i.and_then(|i| truth.food.get(i).copied().flatten());
                    let energy = f.map_or(false, |f| f.kj > 0.0 && f.fits) as u8;
                    let drink = f.map_or(false, |f| f.fits && t.weight * m.water > 0.0) as u8;
                    Some(PushFact { key: t.mat, name: m.name, energy, drink, reach })
                }
                Target::Water(..) => Some(PushFact { key: usize::MAX, name: "water", energy: 0, drink: 1, reach }),
                _ => None,
            }
        })
        .collect()
}

/// A thing's columns of a push row: material, energy, drink, reach, and this animal's record of `act` and of take-ins on
/// its material.
fn push_cols(f: Option<&PushFact>, act: u8, hist: &[((u8, usize), (u32, u32))]) -> String {
    match f {
        Some(f) => {
            let rec = |a: u8| hist.iter().find(|e| e.0 == (a, f.key)).map_or((0, 0), |e| e.1);
            let (an, ag) = rec(act);
            let (tn, tg) = rec(act::TAKEIN);
            format!("\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}", f.name, f.energy, f.drink, f.reach, an, ag, tn, tg)
        }
        None => "\t-\t-\t-\t-\t-\t-\t-\t-".to_string(),
    }
}

/// The push test at one decision: reads the mind's saved state and the senses; changes nothing in the world or the mind.
#[allow(clippy::too_many_arguments)]
fn push_test(name: &str, bytes: &[u8], s: &Senses, truth: Option<&Truth>, last: Option<&Outcome>, d: &Draws, ch: &Choice, seed: u64, ci: usize, tick: i64, facts: &[Option<PushFact>], hist: &[((u8, usize), (u32, u32))]) -> String {
    let with: Vec<usize> = (0..s.options.len()).filter(|&i| s.options[i].target.is_some()).collect();
    // a seeded shuffle (Fisher and Yates) of the options with a thing: option with[k] carries the thing of option src[k]
    let mut src = with.clone();
    for k in (1..src.len()).rev() {
        let j = d.below(PUSH_STREAM + k as u64, k + 1);
        src.swap(k, j);
    }
    let mut s2 = s.clone();
    for (k, &i) in with.iter().enumerate() {
        s2.options[i].target = s.options[src[k]].target;
    }
    let mut copy = load_named(name, bytes).expect("a boundary mind loads what it saved");
    let mut m2 = Meter::default();
    let ch2 = ask(copy.as_mut(), &s2, truth, last, d, &mut m2);
    let mut copy0 = load_named(name, bytes).expect("a boundary mind loads what it saved");
    let mut m0 = Meter::default();
    let ch0 = ask(copy0.as_mut(), s, truth, last, d, &mut m0);
    let dash = || "-".to_string();
    let thing = |t: Option<usize>| t.map_or(dash(), |k| k.to_string());
    let (first, first_act, first_thing, first_new, dest, dest_act, kind_n) = match ch.which {
        Which::Option(i) => {
            let act = s.options[i].act;
            let dest = with.iter().zip(src.iter()).find(|(_, &sr)| sr == i).map(|(&o, _)| o);
            (
                i.to_string(),
                act.to_string(),
                thing(s.options[i].target),
                thing(s2.options[i].target),
                dest.map_or(dash(), |o| o.to_string()),
                dest.map_or(dash(), |o| s.options[o].act.to_string()),
                s.options.iter().filter(|o| o.act == act).count(),
            )
        }
        Which::GoTo(..) => ("w".to_string(), act::GOTO.to_string(), dash(), dash(), dash(), dash(), 0),
    };
    let (copy, copy_act, copy_thing) = match ch2.which {
        Which::Option(i) => (i.to_string(), s2.options[i].act.to_string(), thing(s2.options[i].target)),
        Which::GoTo(..) => ("w".to_string(), act::GOTO.to_string(), dash()),
    };
    // the facts of the first thing and of the thing the first option was handed (that of option src[k], with[k] the first)
    let (ff, nf, fact) = match ch.which {
        Which::Option(i) => {
            let handed = with.iter().position(|&o| o == i).map(|k| src[k]);
            (facts.get(i).copied().flatten(), handed.and_then(|h| facts.get(h).copied().flatten()), s.options[i].act)
        }
        Which::GoTo(..) => (None, None, act::GOTO),
    };
    format!(
        "push\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}{}{}\n",
        seed,
        ci,
        tick / DAY + 1,
        tick % DAY,
        s.options.len(),
        with.len(),
        first,
        first_act,
        first_thing,
        first_new,
        dest,
        dest_act,
        kind_n,
        copy,
        copy_act,
        copy_thing,
        (ch2.which == ch.which) as u8,
        (ch0.which == ch.which) as u8,
        push_cols(ff.as_ref(), fact, hist),
        push_cols(nf.as_ref(), fact, hist)
    )
}

/// The seven needs held to 0 from below but not to 1 from above (docs/BOUNDARY.md item 10), in the order and from
/// the same sources as `mind::gaps`: energy and water from the body before its ceiling, damage as the world keeps it,
/// cold from the last minute before its ceiling. Tired and alone are kept by the world at most 1, and full cannot pass
/// 1 (the gut refuses what does not fit), so for those three this equals the sensed value.
pub fn needs_unheld(w: &World, ci: usize) -> [f64; NN] {
    let c = &w.creatures[ci];
    let b = &c.body;
    [b.energy_need_raw().max(0.0), b.water_need_raw().max(0.0), c.damage.max(0.0), c.tired.max(0.0), c.alone.max(0.0), c.cold_unheld, (b.g / b.room()).max(0.0)]
}

/// Start an act: what the world needs to measure it when it ends.
fn open(w: &mut World, ci: usize, opt: &Opt, target: Option<Props>, needs0: [f64; NN], cause: Cause, belief: Option<[f64; NN]>) {
    let held0 = w.creatures[ci].held.clone();
    let unheld0 = needs_unheld(w, ci);
    let plain0 = if w.settings.readings.plain { Some(readings(w, ci)) } else { None };
    w.creatures[ci].open = Some(Box::new(OpenAct {
        plain0,
        cut: false,
        by: "own",
        tick0: w.tick,
        act: opt.act,
        mark: if opt.part != 255 { opt.mark } else { 255 },
        target,
        needs0,
        unheld0,
        held0,
        energy_in: 0.0,
        water_in: 0.0,
        damage: 0.0,
        own_strike_dmg: 0.0,
        changed: false,
        took: false,
        share: None,
        cause,
        belief,
        opt: *opt,
    }));
}

/// The meeting rules' result of the act in progress (called by the world as the act resolves).
pub fn note_meeting(op: &mut OpenAct, out: &meet::Outcome) {
    op.energy_in += out.energy_in;
    op.water_in += out.water_in;
    op.damage += out.harm;
    op.own_strike_dmg += out.damage;
    // letting go does not change the thing acted on (docs/BOUNDARY.md, settled item 5)
    if op.act != act::RELEASE {
        op.changed |= out.broke || out.changed;
    }
    op.took |= out.took;
    if out.share.is_some() {
        op.share = out.share;
    }
}

/// Contract 2 with watching on (review five A1): what creature `ci`'s act just did once it met its thing, kept for the
/// watching block when the act is the one it shows (it began this minute: the acts it shows last one minute).
pub fn note_shown(w: &mut World, ci: usize, out: &meet::Outcome) {
    let tick = w.tick;
    if let Some(sh) = w.creatures[ci].brain.as_mut().and_then(|b| b.shown.as_mut()) {
        if sh.tick0 == tick {
            sh.changed = Some(sh.act != act::RELEASE && (out.broke || out.changed));
            sh.fed = Some(out.ate);
        }
    }
}

/// Contract 2 with watching on (review five A1): creature `ci` has just begun act `opt`; when it is a strike, push, grip,
/// take in or release, keep it for the watching block, with the target's row as each other living animal with a brain
/// knows it now, if that animal perceives the target now.
fn keep_shown(w: &mut World, ci: usize, opt: &Opt) {
    if !matches!(opt.act, act::STRIKE | act::PUSH | act::GRIP | act::TAKEIN | act::RELEASE) {
        return;
    }
    let at = match opt.target {
        Target::Thing(id) => {
            let t = &w.things[id as usize];
            Some((t.x, t.y))
        }
        Target::Creature(j) => Some((w.creatures[j].x, w.creatures[j].y)),
        Target::Water(x, y) => Some((x, y)),
        Target::None | Target::Block(..) => None,
    };
    let n = w.creatures.len();
    let mut rows: Vec<Option<Row24>> = vec![None; n];
    if let Some((tx, ty)) = at {
        for k in 0..n {
            let ck = &w.creatures[k];
            if k == ci || !ck.alive || ck.brain.is_none() || opt.target == Target::Creature(k) {
                continue;
            }
            // nothing farther than the day's sense range (144 square cells) is ever perceived
            let d2 = (ck.x - tx) * (ck.x - tx) + (ck.y - ty) * (ck.y - ty);
            if d2 > 144 {
                continue;
            }
            let sensed = mind::sense(w, k);
            if !sensed.iter().any(|s| s.target == opt.target) {
                continue;
            }
            let (kx, ky) = (ck.x, ck.y);
            rows[k] = Some(match opt.target {
                Target::Thing(id) => {
                    let t = &w.things[id as usize];
                    thing_row(w, k, id, t.x - kx, t.y - ky, false)
                }
                Target::Creature(j) => creature_row(w, k, j, &creature_props(w, k, j)),
                Target::Water(x, y) => water_row(w, k, &water_props(w, k, x, y)),
                Target::None | Target::Block(..) => ROW_UNKNOWN,
            });
        }
    }
    let tick0 = w.tick;
    if let Some(b) = w.creatures[ci].brain.as_mut() {
        b.shown = Some(Shown { tick0, act: opt.act, part: opt.part, target: opt.target, rows, changed: None, fed: None });
    }
}

/// End the act in progress: write its row (when the log is on) and give its Outcome.
pub fn close(w: &mut World, ci: usize, end: End) -> Option<Outcome> {
    let mut op = w.creatures[ci].open.take()?;
    // `--change soft`: a strike on a thing begun on or after the change minute does its striker no damage; the damage its
    // strike drove back into its own bare part is taken back here, before the outcome and the readings are made (a thing's
    // guard still hurts; an animal killed by the strike's damage before the act closed is not brought back)
    if let Some(t0) = w.creatures[ci].brain.as_ref().and_then(|b| b.soft_from) {
        if op.tick0 >= t0 && op.act == act::STRIKE && matches!(op.opt.target, Target::Thing(_)) && op.own_strike_dmg > 0.0 && w.creatures[ci].alive {
            let d = op.own_strike_dmg;
            let c = &mut w.creatures[ci];
            c.damage = (c.damage - d).max(0.0);
            if let Some(v) = c.dmg_src.get_mut("strike") {
                *v = (*v - d).max(0.0);
            }
            op.damage = (op.damage - d).max(0.0);
            op.own_strike_dmg = 0.0;
        }
    }
    let needs1 = mind::gaps(w, ci);
    let minutes = match end {
        End::Death => w.tick + 1 - op.tick0,
        End::Next | End::RunEnd => w.tick - op.tick0,
    };
    let mut now_holding = None;
    let mut now_holding_row = None;
    {
        let c = &w.creatures[ci];
        for (i, h) in c.held.iter().enumerate() {
            if let Some(id) = *h {
                if op.held0.get(i).copied().flatten() != Some(id) {
                    now_holding = Some(thing_props(w, ci, id, true));
                    if w.settings.c2(OFF_ROWS) {
                        now_holding_row = Some(thing_row(w, ci, id, 0, 0, true));
                    }
                    break;
                }
            }
        }
    }
    // contract 2: a grip that took hold or a push that moved the thing made known the weight of what it was made on (a
    // failed attempt does not)
    if (op.act == act::GRIP || op.act == act::PUSH) && op.took {
        let id = match op.opt.target {
            Target::Thing(_) | Target::Creature(_) => Some(target_id(op.opt.target)),
            _ => None,
        };
        if let (Some(id), Some(b)) = (id, w.creatures[ci].brain.as_mut()) {
            if let Err(k) = b.handled.binary_search(&id) {
                b.handled.insert(k, id);
            }
        }
    }
    // docs/BOUNDARY.md item 10: the change is taken before the ceiling (held to 0 from below only)
    let unheld1 = needs_unheld(w, ci);
    let mut change = vec![0.0; NN];
    for k in 0..NN {
        change[k] = unheld1[k] - op.unheld0[k];
    }
    let name = mind_name(&w.creatures[ci]);
    let mut change_a = [0.0; NN];
    change_a.copy_from_slice(&change[..NN]);
    // plain readings (docs/LOG.md E15 step 2a): the Outcome gives the change in the six plain amounts; the act log keeps
    // the seven needs
    if let Some(p0) = op.plain0.as_ref() {
        let p1 = readings(w, ci);
        change = (0..p0.len()).map(|k| p1[k] - p0[k]).collect();
    }
    // docs/LOG.md E30: the take-ins of each run day, and those that gave no energy and no water (a reading only); E31:
    // and those that did damage (harmful bites)
    if op.act == act::TAKEIN {
        let d = (op.tick0 / DAY).max(0) as usize;
        if w.takein_daily.len() <= d {
            w.takein_daily.resize(d + 1, (0, 0, 0));
        }
        w.takein_daily[d].0 += 1;
        if op.energy_in == 0.0 && op.water_in == 0.0 {
            w.takein_daily[d].1 += 1;
        }
        if op.damage > 0.0 {
            w.takein_daily[d].2 += 1;
        }
    }
    if let Some(a) = w.animals_rec.as_mut() {
        a.closed(ci, &op);
    }
    if let Some(d) = w.decisions_rec.as_mut() {
        d.closed(ci, &op, minutes);
    }
    // the push test's rows and the known-dud count (only while one is on): what this animal's completed acts on each
    // material brought
    if w.creatures[ci].brain.as_ref().map_or(false, |b| b.push_every > 0 || b.known.is_some() || b.bite_rows.is_some()) {
        let key = match op.opt.target {
            Target::Thing(id) => Some(w.things[id as usize].mat),
            Target::Water(..) => Some(usize::MAX),
            _ => None,
        };
        if let (Some(m), Some(b)) = (key, w.creatures[ci].brain.as_mut()) {
            let got = (op.energy_in > 0.0 || op.water_in > 0.0) as u32;
            match b.push_hist.iter_mut().find(|e| e.0 == (op.act, m)) {
                Some(e) => {
                    e.1 .0 += 1;
                    e.1 .1 += got;
                }
                None => b.push_hist.push(((op.act, m), (1, got))),
            }
        }
    }
    if let Some(log) = w.act_log.as_mut() {
        log.push(Row {
            tick0: op.tick0,
            ci,
            mind: name,
            act: op.act,
            mark: op.mark,
            target: op.target,
            needs0: op.needs0,
            needs1,
            minutes,
            energy_in: op.energy_in,
            water_in: op.water_in,
            damage: op.damage,
            changed: op.changed,
            cause: op.cause,
            belief: op.belief,
            change: change_a,
            learn_target: None,
        });
    }
    // docs/LOG.md E17: the measures learn how the act ended
    if let Some(m) = w.measures.as_mut() {
        m.closed(ci, op.tick0, op.tick0 + minutes, op.damage, op.changed);
    }
    // the habits sheet (`judge --habits on`): reads only
    if w.habits.is_some() {
        let r1 = readings(w, ci);
        let e = match end {
            End::Next => "N",
            End::Death => "D",
            End::RunEnd => "R",
        };
        crate::habits::act_row(w, ci, &op, minutes, &change, &r1, e);
    }
    // review five A2: under contract 2 how far the act went as a share of what was needed
    let share = if w.settings.contract == 2 { op.share.unwrap_or(UNKNOWN) } else { UNKNOWN };
    Some(Outcome {
        minutes,
        need_change: change,
        energy_in: op.energy_in,
        water_in: op.water_in,
        damage: op.damage,
        target_changed: op.changed,
        now_holding,
        now_holding_row,
        share,
        // docs/LOG.md E29 item 4: under contract 2, 1 when the world found the act cut short (`OpenAct::cut`), else 0
        cut_short: if w.settings.contract == 2 && op.cut { 1.0 } else { 0.0 },
        spare: [UNKNOWN; 4],
    })
}

/// The nearest whole cell, halves away from zero (by truncation, no rounding function).
fn round_cell(v: f64) -> i32 {
    if v >= 0.0 {
        (v + 0.5) as i32
    } else {
        -((-v + 0.5) as i32)
    }
}

/// A boundary creature with nothing to do: end the last act, sense, ask the mind, start the chosen act.
pub fn decide(w: &mut World, ci: usize) {
    let mut last = close(w, ci, End::Next);
    let contract2 = w.settings.contract == 2;
    let (born, reads, reads_world) = {
        let b = w.creatures[ci].brain.as_mut().unwrap();
        // a mind just made afresh (`reborn_all`) decides first with no outcome, as at birth
        if b.reborn {
            b.reborn = false;
            last = None;
        }
        let (reads, reads_world) = (b.mind.reads_truth(), b.mind.reads_world());
        // review five A4: under contract 2 the truth doors are checked at every decision, against the name the mind was
        // made under (not the name it gives itself)
        if contract2 && (reads || reads_world) && !TOOLS.contains(&b.made.as_str()) {
            panic!(
                "the run stops: the mind made as {} (calling itself {}) asked at a decision for {} under --contract 2; only the measuring tools {} may (docs/CONTRACT.md)",
                b.made,
                b.mind.name(),
                if reads_world { "the whole world" } else { "the truth about what it senses" },
                TOOLS.join(", ")
            );
        }
        (b.born, reads, reads_world)
    };
    let (s, opts, truth) = senses(w, ci, born, reads);
    // the watching count (a reading only)
    watch_decision(w, ci);
    // the push test's facts about the options' things, from the world's truth, at a decision it samples (reads only)
    let pfacts = if !reads_world && w.creatures[ci].brain.as_ref().map_or(false, |b| b.push_every > 0 && (b.decisions + 1) % b.push_every == 0) { Some(push_facts(w, ci, &opts)) } else { None };
    let draws = Draws::new(w.seed, ci, w.tick);
    let mut meter = Meter::default();
    // the reasons check: at one decision in 50, chosen by a seeded draw, the mind is saved before it decides
    let sampled = w.t14 && h4(w.seed, ci as u64, w.tick as u64, T14_PURPOSE) % T14_EVERY == 0;
    let choice = if reads_world {
        // the knower (a measuring tool) reads the whole world: its brain is taken out while it decides, so that the world
        // can be lent to it whole, and put back unchanged
        let mut b = w.creatures[ci].brain.take().unwrap();
        let saved = if sampled { Some(b.mind.save()) } else { None };
        let t0 = Instant::now();
        let ch = b.mind.decide_world(&s, &*w, ci, last.as_ref(), &draws, &mut meter);
        b.ns += t0.elapsed().as_nanos();
        b.meter += meter.n;
        b.decisions += 1;
        b.kinds[(ch.cause.kind as usize).min(4)] += 1;
        if let Some(bytes) = saved {
            match ch.cause.need {
                None => b.t14_no_need += 1,
                Some(k) => {
                    // docs/LOG.md, Agent A's pages: loaded under the name it was made under (as `reborn_all`)
                    let name = if b.made.is_empty() { b.mind.name().to_string() } else { b.made.clone() };
                    let mut copy = load_named(&name, &bytes).expect("a boundary mind loads what it saved");
                    let mut s2 = s.clone();
                    if (k as usize) < s2.needs.len() {
                        s2.needs[k as usize] = 0.0;
                    }
                    let mut m2 = Meter::default();
                    let ch2 = copy.decide_world(&s2, &*w, ci, last.as_ref(), &draws, &mut m2);
                    b.t14_n += 1;
                    if ch2.which != ch.which {
                        b.t14_differ += 1;
                    }
                }
            }
        }
        w.creatures[ci].brain = Some(b);
        ch
    } else {
        let (seed, tick) = (w.seed, w.tick);
        let b = w.creatures[ci].brain.as_mut().unwrap();
        let saved = if sampled { Some(b.mind.save()) } else { None };
        // the push test (`judge --push-test N`): the mind as it stands, before it decides; read only
        let pushed = if b.push_every > 0 && (b.decisions + 1) % b.push_every == 0 { Some(b.mind.save()) } else { None };
        let t0 = Instant::now();
        let ch = ask(b.mind.as_mut(), &s, truth.as_ref(), last.as_ref(), &draws, &mut meter);
        // timed for reports only; never read by the world
        b.ns += t0.elapsed().as_nanos();
        b.meter += meter.n;
        b.decisions += 1;
        b.kinds[(ch.cause.kind as usize).min(4)] += 1;
        if let Some(bytes) = pushed {
            let name = if b.made.is_empty() { b.mind.name().to_string() } else { b.made.clone() };
            let facts = pfacts.unwrap_or_default();
            let row = push_test(&name, &bytes, &s, truth.as_ref(), last.as_ref(), &draws, &ch, seed, ci, tick, &facts, &b.push_hist);
            b.push_rows.push_str(&row);
        }
        if let Some(bytes) = saved {
            match ch.cause.need {
                None => b.t14_no_need += 1,
                Some(k) => {
                    // a copy, asked with the need named in the cause set to 0 in the senses, on a meter of its own;
                    // it is thrown away and the real run is untouched; loaded under the name it was made under (as
                    // `reborn_all`; docs/LOG.md, Agent A's pages), not the name it gives itself
                    let name = if b.made.is_empty() { b.mind.name().to_string() } else { b.made.clone() };
                    let mut copy = load_named(&name, &bytes).expect("a boundary mind loads what it saved");
                    let mut s2 = s.clone();
                    if (k as usize) < s2.needs.len() {
                        s2.needs[k as usize] = 0.0;
                    }
                    let mut m2 = Meter::default();
                    let ch2 = ask(copy.as_mut(), &s2, truth.as_ref(), last.as_ref(), &draws, &mut m2);
                    b.t14_n += 1;
                    if ch2.which != ch.which {
                        b.t14_differ += 1;
                    }
                }
            }
        }
        ch
    };
    let mut goto_held = false;
    let (opt, target) = match choice.which {
        Which::Option(i) => {
            assert!(i < opts.len(), "mind {} chose option {} of {}", w.creatures[ci].brain.as_ref().unwrap().mind.name(), i, opts.len());
            (opts[i], s.options[i].target.map(|k| s.things[k].props))
        }
        Which::GoTo(dx, dy) => {
            // docs/BOUNDARY.md, settled item 9: the offset is in the measure of the inner own place (BLOCK cells to
            // one); held to 64 either way; the target cell is the own cell plus the offset in cells, rounded to the
            // nearest cell (halves away from zero) and held inside the ground. The walk is the world's (act GOTO with
            // no target names this cell).
            let (dx, dy) = (dx.max(-64.0).min(64.0), dy.max(-64.0).min(64.0));
            let c = &mut w.creatures[ci];
            let (ux, uy) = (round_cell(c.x as f64 + BLOCK as f64 * dx), round_cell(c.y as f64 + BLOCK as f64 * dy));
            let tx = ux.max(0).min(w.gw - 1);
            let ty = uy.max(0).min(w.gh - 1);
            // docs/LOG.md E29 item 4: a cell aimed at outside the ground cannot be reached: the walk is cut short
            goto_held = (tx, ty) != (ux, uy);
            c.goto_cell = Some((tx, ty));            (Opt { act: act::GOTO, part: 255, mark: 0, target: Target::None }, None)
        }
    };
    // the act log keeps the seven needs (with plain readings the senses hold the plain amounts instead)
    let needs0 = if s.needs.len() == NN {
        let mut n0 = [0.0; NN];
        n0.copy_from_slice(&s.needs[..NN]);
        n0
    } else {
        mind::gaps(w, ci)
    };
    // the known-dud count (`judge --measures on`): reads only
    if w.creatures[ci].brain.as_ref().map_or(false, |b| b.known.is_some()) {
        let full = s.needs.get(r_full(&s)).copied().unwrap_or(0.0);
        known_count(w, ci, &opt, full);
    }
    // the bite rows (`judge --bites-out`): reads only
    if w.creatures[ci].brain.as_ref().map_or(false, |b| b.bite_rows.is_some()) {
        let full = s.needs.get(r_full(&s)).copied().unwrap_or(0.0);
        // every decision: its act and the reserve and damage readings to 7 places (the print gives 4)
        let read = format!(
            "read\t{}\t{}\t{}\t{}\t{}\t{:.7}\t{:.7}\t{:.7}\t{:.7}\t{:.4}\t{:.4}\n",
            w.seed,
            ci,
            w.tick / DAY + 1,
            w.tick % DAY,
            opt.act,
            s.needs.first().copied().unwrap_or(0.0),
            s.needs.get(2).copied().unwrap_or(0.0),
            s.needs.get(3).copied().unwrap_or(0.0),
            s.needs.get(4).copied().unwrap_or(0.0),
            s.inner.first().copied().unwrap_or(0.0),
            s.inner.get(2).copied().unwrap_or(0.0)
        );
        let row = bite_row(w, ci, &opt, full);
        if let Some(r) = w.creatures[ci].brain.as_mut().and_then(|b| b.bite_rows.as_mut()) {
            r.push_str(&read);
            if let Some(row) = row {
                r.push_str(&row);
            }
        }
    }
    open(w, ci, &opt, target, needs0, choice.cause, None);
    // the harm rows (`judge --harm-rows on`) and the habits sheet (`--habits on`): reads only
    if (w.harm_rows.is_some() || w.habits.is_some()) && w.creatures[ci].brain.as_ref().map_or(false, |b| b.mind.random_pick()) {
        if let Some(op) = w.creatures[ci].open.as_mut() {
            op.by = "pick";
        }
    }
    if w.habits.is_some() {
        crate::habits::decided(w, ci);
    }
    if goto_held {
        if let Some(op) = w.creatures[ci].open.as_mut() {
            op.cut = true;
        }
    }
    // the decision print (`judge --decisions-out`): reads only
    if w.decisions_rec.is_some() {
        let mut rec = w.decisions_rec.take();
        if let Some(r) = rec.as_mut() {
            r.decided(&*w, ci, &s, &opts, &choice);
        }
        w.decisions_rec = rec;
    }
    if contract2 && w.settings.watch {
        keep_shown(w, ci, &opt);
    }
    w.creatures[ci].doing = Some(Doing { opt, left: act_left(opt.act) });
    w.decisions += 1;
}

/// The table mind has just chosen (act log on): note the act it began, as the world sees it.
pub fn opened_by_table(w: &mut World, ci: usize) {
    let opt = match w.creatures[ci].doing {
        Some(d) => d.opt,
        None => return,
    };
    let target = target_props(w, ci, opt.target);
    let g = mind::gaps(w, ci);
    let belief = w.creatures[ci].pending.as_ref().map(|p| p.belief);
    open(w, ci, &opt, target, g, Cause { need: None, kind: 4, strength: 0.0 }, belief);
}

// ---------- the act log as text ----------

const NEED_NAMES: [&str; NN] = ["energy", "water", "damage", "tired", "alone", "cold", "full"];
const PROP_NAMES: [&str; N_PROPS] = ["len", "dist", "east", "south", "height", "still", "colour", "smell", "hard", "wet"];

pub fn log_text(rows: &[Row]) -> String {
    let mut s = String::from("tick,creature,mind,act,part_mark");
    for p in PROP_NAMES.iter() {
        s.push_str(&format!(",target_{}", p));
    }
    for n in NEED_NAMES.iter() {
        s.push_str(&format!(",before_{}", n));
    }
    for n in NEED_NAMES.iter() {
        s.push_str(&format!(",after_{}", n));
    }
    s.push_str(",minutes,energy_in,water_in,damage,target_changed,cause_need,cause_kind,cause_strength\n");
    for r in rows {
        s.push_str(&format!("{},{},{},{},", r.tick0, r.ci, r.mind, r.act));
        if r.mark != 255 {
            s.push_str(&format!("{}", r.mark));
        }
        for k in 0..N_PROPS {
            match r.target {
                Some(p) => s.push_str(&format!(",{}", p[k])),
                None => s.push(','),
            }
        }
        for v in r.needs0.iter().chain(r.needs1.iter()) {
            s.push_str(&format!(",{:.6}", v));
        }
        s.push_str(&format!(",{},{:.3},{:.4},{:.5},{},", r.minutes, r.energy_in, r.water_in, r.damage, r.changed as u8));
        if let Some(n) = r.cause.need {
            s.push_str(&format!("{}", n));
        }
        s.push_str(&format!(",{},{}\n", r.cause.kind, r.cause.strength));
    }
    s
}

/// Check 3 of the specification: for each creature with a boundary mind, rows against decisions; and for every
/// creature, the largest gap between a row's needs after and the next row's needs before.
pub fn log_check(w: &World) -> (u64, u64, f64) {
    let rows = match w.act_log.as_ref() {
        Some(r) => r,
        None => return (0, 0, 0.0),
    };
    let n = w.creatures.len();
    let mut count = vec![0u64; n];
    let mut last: Vec<Option<[f64; NN]>> = vec![None; n];
    let mut worst = 0.0f64;
    for r in rows.iter() {
        count[r.ci] += 1;
        if let Some(prev) = last[r.ci] {
            for k in 0..NN {
                worst = worst.max((prev[k] - r.needs0[k]).abs());
            }
        }
        last[r.ci] = Some(r.needs1);
    }
    let (mut rows_b, mut dec_b) = (0u64, 0u64);
    for ci in 0..n {
        if let Some(b) = w.creatures[ci].brain.as_ref() {
            rows_b += count[ci];
            dec_b += b.decisions;
        }
    }
    (rows_b, dec_b, worst)
}
