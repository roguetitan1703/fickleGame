//! The shared kit of the candidate brains (docs/CANDIDATES.md section 3): keys, the cue table with the wet rule,
//! places by having and by noticing with forgetting and go-to options, the four inborn links (link 1, the 8-hour
//! blame of later sickness, is kept here), newness counts, the weight of a need (section 2), cause reporting, the
//! meter, and save and load helpers. C1 (c1.rs), C2 (c2.rs) and C3 (c3.rs) use it without editing it.
//!
//! What a candidate calls, in the order of one decision:
//!   `Kit::new()`                                  a founder's kit
//!   `kit.begin(senses, last_outcome, meter)`      learn from the outcome of the act last chosen (cue table, places
//!                                                 by having, blame of later sickness), notice, forget, and return
//!                                                 the options: the body's own, in its order, then one go-to per
//!                                                 need that has a place more than 4 cells away (`KOpt`)
//!   `weights(&senses.needs, meter)`               w[n] = s[n] (e[n] + h[n]^2)
//!   `kit.offer(sign, wet, meter)` / `kit.offer_of(senses, opt, meter)`
//!                                                 what a thing offers each need (P, with the wet rule for water)
//!   `kit.untried(sign)`                           never taken in
//!   `kit.newness(opt, meter)`                     0.02 / (1 + N)^2 of the option's key of form 2 (0 without one)
//!   `kit.times(key)`                              how often a key of form 2 (or a go-to key) has been chosen
//!   `kit.same_as_last(opt)`                       the same act on the same target as the act last chosen
//!   `kit.chose(senses, opt)`                      remember the choice (the kit keeps what was chosen last) and count
//!   `relief(outcome)`                             -need_change, per need (what the cue table learns from)
//!   `gain(outcome)`                               max(0, -need_change) per need, less the act's own harm for damage
//!   `pow_steps(base, m)`                          base multiplied by itself m times (no powf)
//!   `cause(per_need, parts, strength)`            the cause given with a choice (section 3.6)
//!   `pick_best(worths, draws, stream, meter)`     the highest worth, equal worths settled by a seeded draw
//!
//! Added in round two (section 17.2), kept up to date by `begin` for every mind that owns a kit (round-one minds do
//! not read it, and its operations go to `kit.upkeep`, not the meter):
//!   `block_at(x, y)` / `block_centre(b)`          the block holding a point of the own measure / its centre
//!   `kit.block_count(b)` / `kit.block_newness(b)` c of a block (0 if not held) / 1 / (1 + c)^2
//!   `kit.looks(senses, meter)`                    the three blocks to look at of lowest count (19.2): block, go-to to its
//!                                                 centre, cells, newness
//!   `Look::opt()`                                 a look as a KOpt (act go-to, `look` set, no key)
//!   `kit.mark_look(b)`                            the mind chose block b to go and look: +1
//!   `place.stock(now)` / `kit.ybar(n, meter)`     a place as a source that refills (19.2: cap, emptied, rate, stock) /
//!                                                 mean cap over held places of need n (0.05, 0.05, 0...)
//!   `kit.place_of(opt)`                           the stored place a kit go-to aims at
//!   `kit.rise_still[n]`, `kit.rise_walk[n]`, `kit.pace`   change per minute resting / moving (samples larger in size
//!                                                 than 0.004 not taken, 19.2; tiredness at rest born -0.002, 20);
//!                                                 minutes per cell
//!   `kit.edge`, `kit.beyond_edge(b)`              the known edge (20): four bounds set when an aim ends by getting no
//!                                                 nearer; blocks wholly beyond one are never listed by `looks`
//!   `kit.upkeep`                                  operations of the round-two upkeep in the last `begin`
//!   `header(name)`, `body_of(name, bytes)`, `Reader`, `put_*`, `put_key`, `Reader::key`,
//!   `kit.save_into(&mut v)`, `Kit::load_from(&mut r)`, `KOpt::save_into`, `KOpt::load_from`
//!
//! Every chance comes from the `Draws` handed to the mind. Maps are BTreeMaps; nothing iterates a hash map. Only
//! + - * / min max are used.

#![allow(dead_code)]

use crate::boundary::*;
use crate::mind::act;
use std::collections::BTreeMap;

/// Needs, in the body's order (docs/CANDIDATES.md section 2).
pub const NN: usize = 7;
pub const ENERGY: usize = 0;
pub const WATER: usize = 1;
pub const DAMAGE: usize = 2;
pub const TIRED: usize = 3;
pub const ALONE: usize = 4;
pub const COLD: usize = 5;
pub const FULL: usize = 6;

/// Props in the boundary's fixed order.
pub const P_DIST: usize = 1;
pub const P_EAST: usize = 2;
pub const P_SOUTH: usize = 3;
pub const P_HEIGHT: usize = 4;
pub const P_COLOUR: usize = 6;
pub const P_SMELL: usize = 7;
pub const P_WET: usize = 9;
/// Inner senses: own x and own y, in blocks of 8 cells from where it was born.
pub const I_X: usize = 7;
pub const I_Y: usize = 8;
/// Cells to one unit of the inner own-place sense.
pub const CELLS_PER_UNIT: f64 = 8.0;

/// Cause kinds (docs/BOUNDARY.md).
pub const K_INBORN: u8 = 0;
pub const K_LEARNED: u8 = 1;
pub const K_NEWNESS: u8 = 2;
pub const K_CARRYING: u8 = 3;
pub const K_OTHER: u8 = 4;

// ---------- the weight of a need (section 2) ----------

/// s[n] per need [tune]: 10 for damage, 1 for the rest.
pub const W_S: [f64; NN] = [1.0, 1.0, 10.0, 1.0, 1.0, 1.0, 1.0];
/// e[n] per need [tune]: 0.1 for damage, 0.02 for the rest.
pub const W_E: [f64; NN] = [0.02, 0.02, 0.1, 0.02, 0.02, 0.02, 0.02];

/// w[n] = s[n] (e[n] + h[n] h[n]).
pub fn weights(h: &[f64], meter: &mut Meter) -> [f64; NN] {
    let mut w = [0.0; NN];
    for n in 0..NN {
        let x = h.get(n).copied().unwrap_or(0.0);
        w[n] = W_S[n] * (W_E[n] + x * x);
    }
    meter.add(NN as u64);
    w
}

// ---------- signs and keys (3.1) ----------

/// A thing's sign: (colour, smell).
pub type Sign = (i32, i32);

pub fn sign_of(p: &Props) -> Sign {
    (p[P_COLOUR] as i32, p[P_SMELL] as i32)
}

/// How an option is named. Ordered, so maps of keys are kept in one order on every machine.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Key {
    /// form 1: (act)
    Act(u8),
    /// form 2: (act, sign of the target)
    Sign(u8, Sign),
    /// form 3: (act, sign of the target, sign of what the acting part holds)
    Held(u8, Sign, Sign),
    /// form 4: (act, target above reach, target wet)
    Shape(u8, bool, bool),
    /// a go-to option made by the kit: (go-to, the need its place serves)
    GoTo(u8),
}

/// One option as the kit names it.
#[derive(Clone, Debug)]
pub struct KOpt {
    /// what to hand back in the Choice
    pub which: Which,
    pub act: u8,
    /// index into senses.things
    pub target: Option<usize>,
    pub token: Option<u64>,
    pub sign: Option<Sign>,
    /// the target is wet (prop 9)
    pub wet: bool,
    /// the target is within 1 cell
    pub in_reach: bool,
    /// one to four keys
    pub keys: Vec<Key>,
    /// for a go-to: the need its place serves and the place's strength
    pub goto_need: Option<usize>,
    pub goto_strength: f64,
    /// for a go-to: where its place is stored, in the own measure (places never move, so this finds it again); for a
    /// go-and-look, the centre of its block
    pub goto_at: (f64, f64),
    /// for a go-and-look (section 17.2): the block it aims at
    pub look: Option<(i32, i32)>,
}

impl KOpt {
    /// The key of form 2, if the option has a target.
    pub fn sign_key(&self) -> Option<Key> {
        self.keys.iter().copied().find(|k| matches!(k, Key::Sign(..)))
    }
    /// The key whose count says whether the option has been chosen before: its key of form 2, or its go-to key.
    pub fn main_key(&self) -> Option<Key> {
        self.keys.iter().copied().find(|k| matches!(k, Key::Sign(..) | Key::GoTo(..)))
    }
    pub fn save_into(&self, v: &mut Vec<u8>) {
        match self.which {
            Which::Option(i) => {
                put_u8(v, 0);
                put_u32(v, i as u32);
            }
            Which::GoTo(x, y) => {
                put_u8(v, 1);
                put_f64(v, x);
                put_f64(v, y);
            }
        }
        put_u8(v, self.act);
        put_opt_u32(v, self.target.map(|t| t as u32));
        match self.token {
            Some(t) => {
                put_u8(v, 1);
                put_u64(v, t);
            }
            None => put_u8(v, 0),
        }
        put_opt_sign(v, self.sign);
        put_u8(v, self.wet as u8);
        put_u8(v, self.in_reach as u8);
        put_u8(v, self.keys.len() as u8);
        for k in self.keys.iter() {
            put_key(v, k);
        }
        put_opt_u32(v, self.goto_need.map(|n| n as u32));
        put_f64(v, self.goto_strength);
        put_f64(v, self.goto_at.0);
        put_f64(v, self.goto_at.1);
        put_opt_block(v, self.look);
    }
    pub fn load_from(r: &mut Reader) -> KOpt {
        let which = if r.u8() == 0 { Which::Option(r.u32() as usize) } else { Which::GoTo(r.f64(), r.f64()) };
        let act = r.u8();
        let target = r.opt_u32().map(|t| t as usize);
        let token = if r.u8() == 1 { Some(r.u64()) } else { None };
        let sign = r.opt_sign();
        let wet = r.u8() == 1;
        let in_reach = r.u8() == 1;
        let nk = r.u8() as usize;
        let keys = (0..nk).map(|_| r.key()).collect();
        let goto_need = r.opt_u32().map(|n| n as usize);
        let goto_strength = r.f64();
        let goto_at = (r.f64(), r.f64());
        let look = r.opt_block();
        KOpt { which, act, target, token, sign, wet, in_reach, keys, goto_need, goto_strength, goto_at, look }
    }
}

// ---------- the cue table (3.2) ----------

/// What taking in a sign has brought: the running mean P of the relief of each need, and how often it was taken in.
#[derive(Clone, Copy, Default, Debug)]
pub struct Cue {
    pub p: [f64; NN],
    pub n: u32,
}

/// The running-mean rate of the cue table.
pub const CUE_RATE: f64 = 0.2;
/// Inborn link 2: a wet thing offers at least this for water.
pub const WET_WATER: f64 = 0.2;

// ---------- places (3.3) ----------

#[derive(Clone, Copy, Debug)]
pub struct PlaceMem {
    /// in the animal's own measure of place (blocks of 8 cells from where it was born)
    pub x: f64,
    pub y: f64,
    /// how surely the need is answered there, 0 to 1 (section 3.3)
    pub s: f64,
    /// the animal was within 2 cells of it at the last decision (so arriving can be told from standing there)
    pub near: bool,
    // ---- a place as a source that refills (section 19.2, in place of 17.2's yield); read it with `stock` ----
    /// cap: the largest sum of gains in one visit; while the place is only noticed, 3 x the offer seen
    pub cap: f64,
    /// cap comes from visits (something was taken in here, or a visit has finished), not from noticing
    pub real: bool,
    /// a visit is open: arrived within 2 cells, not yet more than 4 cells away
    pub inside: bool,
    /// the sum of gains in the place's need over the open visit
    pub vsum: f64,
    /// the time (tick) the open visit began
    pub vstart: i64,
    /// `emptied` as it stood when the open visit began (the e of the rate's sample)
    pub vemptied: Option<i64>,
    /// at the last decision within 2 cells of it, something sensed offered its need above 0.005
    pub offered: bool,
    /// emptied: the time of leaving (the first decision more than 4 cells away) when nothing was on offer at the last
    /// decision within 2 cells; none when it was left with something still on offer
    pub emptied: Option<i64>,
    /// rate: the running mean (0.3) of g / (t - e) over visits begun after an emptying; none before any sample
    pub rate: Option<f64>,
    /// something was taken in for this need during the open visit (section 20: only such a visit changes cap)
    pub vtook: bool,
}

impl PlaceMem {
    /// The rate the place refills at: the learned rate, or cap / 60 before any sample (19.2).
    pub fn rate_now(&self) -> f64 {
        match self.rate {
            Some(r) => r,
            None => self.cap / RATE_BORN_MINUTES,
        }
    }
    /// stock = cap if not emptied, else min(cap, rate x (now - emptied)) (19.2).
    pub fn stock(&self, now: i64) -> f64 {
        match self.emptied {
            None => self.cap,
            Some(e) => self.cap.min(self.rate_now() * (now - e) as f64),
        }
    }
    /// A place only noticed, with the noticed cap.
    fn noticed(x: f64, y: f64, s: f64, cap: f64) -> PlaceMem {
        PlaceMem { x, y, s, near: true, cap, real: false, inside: false, vsum: 0.0, vstart: 0, vemptied: None, offered: true, emptied: None, rate: None, vtook: false }
    }
}

pub const PLACES_PER_NEED: usize = 6;
/// A take-in with relief above this stores the spot for that need.
pub const HAVE_MIN: f64 = 0.005;
/// [tune: half] at each helping a place's strength moves this share of the way to 1 (a new place starts from 0, so
/// at 0.5).
pub const HAVE_STEP: f64 = 0.5;
/// A sensed thing out of reach whose offer is above this is noticed; on arriving at a place, sensing something whose
/// offer is above this keeps it whole.
pub const NOTICE_MIN: f64 = 0.005;
/// [tune: 0.3] the strength of a place only seen.
pub const NOTICE_S: f64 = 0.3;
/// A new place within this many cells of a stored one is merged into it.
pub const MERGE_CELLS: f64 = 3.0;
/// Arriving within this many cells of a place, sensing nothing that offers its need, halves the place's strength.
pub const FORGET_CELLS: f64 = 2.0;
/// Under this strength a place is dropped.
pub const DROP_UNDER: f64 = 0.05;
/// The strongest place more than this many cells away is a go-to option.
pub const GOTO_CELLS: f64 = 4.0;

// ---------- added in round two (section 17.2): ground known, what a place yields, rates ----------

/// Blocks of ground kept at most.
pub const BLOCKS_KEEP: usize = 64;
/// Blocks to look at offered: this many, of lowest count (19.2).
pub const LOOKS: usize = 3;
/// A visit to a place begins on arriving within this many cells of it ...
pub const VISIT_ARRIVE: f64 = 2.0;
/// ... and ends at the first decision more than this many cells away.
pub const VISIT_LEAVE: f64 = 4.0;
/// rate += this x (sample - rate) (19.2).
pub const REFILL_RATE: f64 = 0.3;
/// [tune] before any sample a place refills at cap / this many minutes (19.2).
pub const RATE_BORN_MINUTES: f64 = 60.0;
/// [tune] a place only noticed has cap this x the offer of the thing seen.
pub const CAP_NOTICE: f64 = 3.0;
/// [tune] ybar[n] with no place held for need n: 0.05 for energy and water, 0 for the rest (19.2).
pub const YBAR_NONE: [f64; NN] = [0.05, 0.05, 0.0, 0.0, 0.0, 0.0, 0.0];
/// Emptied: nothing sensed offered the need above this at the last decision within 2 cells (19.2).
pub const EMPTY_UNDER: f64 = 0.005;
/// The rate of rise_still, rise_walk and pace.
pub const RATE_RATE: f64 = 0.05;
/// [tune] a per-minute sample of rise_still or rise_walk larger in size than this is not taken (19.2).
pub const RATE_GUARD: f64 = 0.004;
/// pace at birth, minutes per cell.
pub const PACE_BORN: f64 = 1.0;
/// [tune] rise_still for tiredness at birth: lying still rests, inborn (section 20).
pub const RISE_STILL_TIRED_BORN: f64 = -0.002;
/// The known edge (section 20), indices into `Kit::edge`: the bound on the left (least own x), right (largest own x),
/// up (least own y) and down (largest own y).
pub const EDGE_LEFT: usize = 0;
pub const EDGE_RIGHT: usize = 1;
pub const EDGE_UP: usize = 2;
pub const EDGE_DOWN: usize = 3;

/// The acts that move the animal itself (for rise_walk and pace). Literal reading: approach, retreat, move on, go-to.
pub fn is_move(a: u8) -> bool {
    a == act::APPROACH || a == act::RETREAT || a == act::MOVEON || a == act::GOTO
}

/// The largest whole number not above v (no floor function).
fn floor_i(v: f64) -> i32 {
    let t = v as i32;
    if (t as f64) > v {
        t - 1
    } else {
        t
    }
}

/// The block (8 x 8 cells, counted from the birth place) holding a point in the own measure: block (i, j) holds own x
/// from i to i + 1 and own y from j to j + 1 (the birth cell is the block (0, 0)'s corner cell; literal reading).
pub fn block_at(x: f64, y: f64) -> (i32, i32) {
    (floor_i(x), floor_i(y))
}

/// The centre of a block in the own measure (where a go-and-look option aims).
pub fn block_centre(b: (i32, i32)) -> (f64, f64) {
    (b.0 as f64 + 0.5, b.1 as f64 + 0.5)
}

/// One block of ground held: its count c, and when it was last entered (a sequence number: larger is later).
#[derive(Clone, Copy, Debug)]
pub struct Block {
    pub c: u32,
    pub stamp: u64,
}

/// The block the animal is aiming at (17.2, aiming).
#[derive(Clone, Copy, Debug)]
pub struct Aim {
    pub block: (i32, i32),
    /// the newness it had just before it was first chosen
    pub held: f64,
    /// cells from the animal to its centre at the last decision that judged it
    pub dist: f64,
    /// the hold is on: the block is valued at `held`
    pub holding: bool,
    /// chosen at the current decision (judged at the next)
    pub chosen: bool,
}

/// A block to look at: which block, the go-to that aims at its centre, cells to its centre (as the boundary measures
/// distance, the larger of the two offsets) and its newness 1 / (1 + c)^2.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub block: (i32, i32),
    pub which: Which,
    pub cells: f64,
    pub newness: f64,
}

impl Look {
    /// The look as a kit option (act go-to, no target, no key). Choosing it does not count it: call `Kit::mark_look`.
    pub fn opt(&self) -> KOpt {
        KOpt {
            which: self.which,
            act: act::GOTO,
            target: None,
            token: None,
            sign: None,
            wet: false,
            in_reach: false,
            keys: vec![],
            goto_need: None,
            goto_strength: 0.0,
            goto_at: block_centre(self.block),
            look: Some(self.block),
        }
    }
}

/// Cells between two points in the own measure (the larger of the two offsets, as the boundary measures distance).
fn cells_apart(ax: f64, ay: f64, bx: f64, by: f64) -> f64 {
    let dx = (ax - bx) * CELLS_PER_UNIT;
    let dy = (ay - by) * CELLS_PER_UNIT;
    dx.abs().max(dy.abs())
}

// ---------- inborn link 1: the blame of later sickness (3.4) ----------

/// Take-ins kept for blame, at most.
pub const BLAME_KEEP: usize = 32;
/// Each is kept this many minutes, and weighed by 1 - age / this.
pub const BLAME_MINUTES: f64 = 480.0;
/// Damage the act itself did not do, above this, is blamed.
pub const BLAME_MIN: f64 = 0.001;

// ---------- newness (3.5) ----------

/// [tune] newness = NEW / ((1 + N) (1 + N)).
pub const NEW: f64 = 0.02;

/// What was chosen last, kept by the kit.
#[derive(Clone, Debug)]
pub struct Last {
    pub act: u8,
    pub token: Option<u64>,
    pub sign: Option<Sign>,
    pub goto_need: Option<usize>,
    pub tick: i64,
    /// for a go-to made by the kit, where its place is (the option's `goto_at`); else none
    pub goto_at: Option<(f64, f64)>,
    /// for a go-and-look, its block; else none
    pub look: Option<(i32, i32)>,
}

/// The kit's whole state.
#[derive(Clone, Default)]
pub struct Kit {
    /// the cue table, by sign
    pub cues: BTreeMap<Sign, Cue>,
    /// up to 6 places per need
    pub places: [Vec<PlaceMem>; NN],
    /// take-ins kept for blame: (sign, tick of the decision that chose it), oldest first
    pub eaten: Vec<(Sign, i64)>,
    /// how often each key of form 2 (and each go-to key) has been chosen
    pub counts: BTreeMap<Key, u32>,
    /// what was chosen last
    pub last: Option<Last>,
    // ---- added in round two (section 17.2) ----
    /// ground known: up to 64 blocks, by block
    pub blocks: BTreeMap<(i32, i32), Block>,
    /// the next entry stamp (not saved: rebuilt on loading from the order the blocks are saved in)
    pub stamp_next: u64,
    /// change in each need per minute over rests in which nothing was taken in
    pub rise_still: [f64; NN],
    /// change in each need per minute over moves in which nothing was taken in
    pub rise_walk: [f64; NN],
    /// minutes per cell over its own moves
    pub pace: f64,
    /// own place at the last decision
    pub prev_at: Option<(f64, f64)>,
    /// the block aimed at, while it is chosen at decision after decision
    pub aim: Option<Aim>,
    /// the known edge (section 20): left, right, up, down bounds in the own measure, none until met
    pub edge: [Option<f64>; 4],
    /// operations of the round-two upkeep in the last `begin` (not saved; not added to the meter by `begin`, so the
    /// minds of round one cost what they did; a mind that uses the round-two kit adds it to its own meter)
    pub upkeep: u64,
    /// the strength a place only seen is stored at (default NOTICE_S; saved; set by a mind with `set_notice_s`)
    pub notice_s: f64,
}

/// Relief of each need over an act: -need_change.
pub fn relief(o: &Outcome) -> [f64; NN] {
    let mut r = [0.0; NN];
    for n in 0..NN.min(o.need_change.len()) {
        r[n] = -o.need_change[n];
    }
    r
}

/// What an act is taught by (docs/CANDIDATES.md section 4, rules of sections 11 and 13): only what the act itself
/// caused, gain[n] = max(0, -need_change[n]), the fall in each need over the act; for damage only the act's own harm,
/// gain[2] = -Outcome.damage (healing is time's doing and is credited to no act). A rise that time brings is charged
/// to no act.
pub fn gain(o: &Outcome) -> [f64; NN] {
    let mut g = [0.0; NN];
    for n in 0..NN.min(o.need_change.len()) {
        g[n] = (-o.need_change[n]).max(0.0);
    }
    g[DAMAGE] = -o.damage;
    g
}

/// base multiplied by itself m times (1 for m <= 0).
pub fn pow_steps(base: f64, m: i64) -> f64 {
    let mut g = 1.0;
    for _ in 0..m.max(0) {
        g *= base;
    }
    g
}

impl Kit {
    pub fn new() -> Kit {
        let mut rise_still = [0.0; NN];
        rise_still[TIRED] = RISE_STILL_TIRED_BORN;
        Kit { pace: PACE_BORN, rise_still, notice_s: NOTICE_S, ..Kit::default() }
    }

    /// Set the strength a place only seen is stored at.
    pub fn set_notice_s(&mut self, s: f64) {
        self.notice_s = s;
    }

    /// A block wholly beyond a bound of the known edge (section 20). Block (i, j) holds own x from i up to (not
    /// including) i + 1. UNWRITTEN (literal reading of "wholly beyond"): every point of the block lies past the bound,
    /// so beyond the right bound R when i > R, the left bound L when i + 1 <= L; the same in y for down and up.
    pub fn beyond_edge(&self, b: (i32, i32)) -> bool {
        let (x0, y0) = (b.0 as f64, b.1 as f64);
        self.edge[EDGE_LEFT].map_or(false, |l| x0 + 1.0 <= l)
            || self.edge[EDGE_RIGHT].map_or(false, |r| x0 > r)
            || self.edge[EDGE_UP].map_or(false, |u| y0 + 1.0 <= u)
            || self.edge[EDGE_DOWN].map_or(false, |d| y0 > d)
    }

    // ---------- ground known (17.2) ----------

    /// The count c of a block (0 for a block not held).
    pub fn block_count(&self, b: (i32, i32)) -> u32 {
        self.blocks.get(&b).map_or(0, |k| k.c)
    }

    /// newness(b) = 1 / (1 + c)^2.
    pub fn block_newness(&self, b: (i32, i32)) -> f64 {
        let n1 = 1.0 + self.block_count(b) as f64;
        1.0 / (n1 * n1)
    }

    /// Take a block into memory with count c, as the latest entered; when 64 are held, first drop the block entered
    /// longest ago (the smallest stamp).
    fn take_block(&mut self, b: (i32, i32), c: u32, up: &mut Meter) {
        if self.blocks.len() >= BLOCKS_KEEP {
            let mut old: Option<((i32, i32), u64)> = None;
            for (k, v) in self.blocks.iter() {
                up.add(1);
                if old.map_or(true, |o| v.stamp < o.1) {
                    old = Some((*k, v.stamp));
                }
            }
            if let Some(o) = old {
                self.blocks.remove(&o.0);
            }
        }
        self.blocks.insert(b, Block { c, stamp: self.stamp_next });
        self.stamp_next += 1;
    }

    /// The animal has entered block b from another: +1, and b is now the block entered latest.
    fn enter_block(&mut self, b: (i32, i32), up: &mut Meter) {
        up.add(1);
        let st = self.stamp_next;
        match self.blocks.get_mut(&b) {
            Some(k) => {
                k.c += 1;
                k.stamp = st;
                self.stamp_next += 1;
            }
            None => self.take_block(b, 1, up),
        }
    }

    /// The mind has chosen block b as a place to go and look (call it once a decision, after `begin`). Choosing the
    /// same block as at the previous decision is not a new choice and adds nothing (17.2, aiming), unless the hold
    /// ended at this decision by being no nearer (that ends the aim, so this is a new choice). A new choice: +1 (a
    /// block not held is taken into memory with c = 1 and counts as entered now for "entered longest ago"; a held block
    /// keeps its place in that order), and the aiming hold begins at the newness the block had just before this
    /// choice.
    pub fn mark_look(&mut self, b: (i32, i32)) {
        if let Some(a) = self.aim.as_mut() {
            if a.block == b {
                // the aim survives `begin` only if this block was chosen at the previous decision
                a.chosen = true;
                return;
            }
        }
        let held = self.block_newness(b);
        let mut up = Meter::default();
        match self.blocks.get_mut(&b) {
            Some(k) => k.c += 1,
            None => self.take_block(b, 1, &mut up),
        }
        let dist = match self.prev_at {
            Some((x, y)) => {
                let (cx, cy) = block_centre(b);
                cells_apart(cx, cy, x, y)
            }
            None => f64::MAX,
        };
        self.aim = Some(Aim { block: b, held, dist, holding: true, chosen: true });
    }

    /// The newness a block is valued at now: the held newness while the animal is aiming at it and nearing it
    /// (17.2, aiming); else 1 / (1 + c)^2.
    pub fn look_newness(&self, b: (i32, i32)) -> f64 {
        match self.aim {
            Some(a) if a.holding && a.block == b => a.held,
            _ => self.block_newness(b),
        }
    }

    /// At each decision (from `begin`): the aim lapses if its block was not chosen at the previous decision; the hold
    /// ends if the animal now stands in the block, or if it is no nearer its centre than at the previous decision, in
    /// which case the block's count gets +1 and the aim ends, so choosing the block again is a new choice (17.2,
    /// aiming, as ruled after e2aa6cd). A block no longer held is taken in with c = 1 (as for a block chosen but not
    /// held; literal reading).
    fn judge_aim(&mut self, hx: f64, hy: f64, up: &mut Meter) {
        let a = match self.aim.as_mut() {
            Some(a) => a,
            None => return,
        };
        up.add(2);
        if !a.chosen {
            self.aim = None;
            return;
        }
        a.chosen = false;
        if a.holding {
            let (cx, cy) = block_centre(a.block);
            let d = cells_apart(cx, cy, hx, hy);
            if block_at(hx, hy) == a.block {
                a.holding = false;
            } else if d >= a.dist {
                // no nearer: +1 to the block's count, and the aim ends
                let b = a.block;
                self.aim = None;
                up.add(1);
                // section 20, the known edge: the animal's own place at this decision bounds the ground on the side
                // the block lay; lying diagonally, the axis with the larger offset. UNWRITTEN (literal readings): equal
                // offsets bound x; a new bound on a side replaces the old one (it is "set"), tighter or not.
                up.add(3);
                let (dx, dy) = (cx - hx, cy - hy);
                if dx.abs() >= dy.abs() {
                    self.edge[if dx > 0.0 { EDGE_RIGHT } else { EDGE_LEFT }] = Some(hx);
                } else {
                    self.edge[if dy > 0.0 { EDGE_DOWN } else { EDGE_UP }] = Some(hy);
                }
                match self.blocks.get_mut(&b) {
                    Some(k) => k.c += 1,
                    None => self.take_block(b, 1, up),
                }
            } else {
                a.dist = d;
            }
        }
    }

    /// Blocks to look at (17.2, 19.2): the side-neighbours of every held block that are not themselves held, and the
    /// four side-neighbours of the block stood in (held or not; literal reading); of these the three with the lowest
    /// count c, ties to the nearest by cells from the animal to the block's centre, then by block y, then x. Blocks
    /// wholly beyond a bound of the known edge are left out (section 20).
    /// UNWRITTEN (literal reading): the block being aimed at gets no place of its own in the candidates; once chosen it
    /// is held (c >= 1), so it is offered again only while it is a side-neighbour of the block stood in.
    /// Call after `begin` at the same decision.
    pub fn looks(&self, s: &Senses, meter: &mut Meter) -> Vec<Look> {
        let (hx, hy) = (s.inner[I_X], s.inner[I_Y]);
        let here = block_at(hx, hy);
        const SIDES: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];
        let mut cand: Vec<(i32, i32)> = Vec::with_capacity(4 * self.blocks.len() + 4);
        for b in self.blocks.keys() {
            for d in SIDES.iter() {
                meter.add(1);
                let nb = (b.0 + d.0, b.1 + d.1);
                if !self.blocks.contains_key(&nb) {
                    cand.push(nb);
                }
            }
        }
        for d in SIDES.iter() {
            cand.push((here.0 + d.0, here.1 + d.1));
        }
        cand.sort();
        cand.dedup();
        // section 20: blocks wholly beyond a bound of the known edge are never listed
        meter.add(cand.len() as u64);
        cand.retain(|&b| !self.beyond_edge(b));
        let mut out: Vec<(u32, Look)> = cand
            .iter()
            .map(|&b| {
                meter.add(3);
                let (cx, cy) = block_centre(b);
                (self.block_count(b), Look { block: b, which: Which::GoTo(cx - hx, cy - hy), cells: cells_apart(cx, cy, hx, hy), newness: self.look_newness(b) })
            })
            .collect();
        out.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cells.partial_cmp(&b.1.cells).unwrap()).then((a.1.block.1, a.1.block.0).cmp(&(b.1.block.1, b.1.block.0))));
        out.truncate(LOOKS);
        out.into_iter().map(|e| e.1).collect()
    }

    // ---------- a place as a source that refills (19.2) ----------

    /// ybar[n]: the mean cap over held places for need n; with none, 0.05 for energy and water and 0 for the rest.
    pub fn ybar(&self, n: usize, meter: &mut Meter) -> f64 {
        let ps = &self.places[n];
        if ps.is_empty() {
            return YBAR_NONE[n];
        }
        meter.add(ps.len() as u64);
        ps.iter().map(|p| p.cap).sum::<f64>() / ps.len() as f64
    }

    /// The stored place a go-to option of the kit aims at (none for any other option).
    pub fn place_of(&self, o: &KOpt) -> Option<&PlaceMem> {
        let n = o.goto_need?;
        self.places[n].iter().find(|p| p.x == o.goto_at.0 && p.y == o.goto_at.1)
    }

    /// Never taken in.
    pub fn untried(&self, sign: Sign) -> bool {
        self.cues.get(&sign).map_or(true, |c| c.n == 0)
    }

    /// What a thing of this sign offers each need: P, except water is at least 0.2 when the thing is wet.
    pub fn offer(&self, sign: Sign, wet: bool, meter: &mut Meter) -> [f64; NN] {
        meter.add(1);
        let mut p = self.cues.get(&sign).map_or([0.0; NN], |c| c.p);
        if wet {
            p[WATER] = p[WATER].max(WET_WATER);
        }
        p
    }

    /// What the target of an option offers (zeros when it has none).
    pub fn offer_of(&self, o: &KOpt, meter: &mut Meter) -> [f64; NN] {
        match o.sign {
            Some(sg) => self.offer(sg, o.wet, meter),
            None => [0.0; NN],
        }
    }

    fn offer_seen(&self, t: &Seen, meter: &mut Meter) -> [f64; NN] {
        self.offer(sign_of(&t.props), t.props[P_WET] > 0.5, meter)
    }

    /// How often a key has been chosen (kept for keys of form 2 and go-to keys).
    pub fn times(&self, k: &Key) -> u32 {
        self.counts.get(k).copied().unwrap_or(0)
    }

    /// Newness of an option: that of its key of form 2, 0.02 / ((1 + N)(1 + N)); 0 without one.
    pub fn newness(&self, o: &KOpt, meter: &mut Meter) -> f64 {
        match o.sign_key() {
            Some(k) => {
                meter.add(1);
                let n1 = 1.0 + self.times(&k) as f64;
                NEW / (n1 * n1)
            }
            None => 0.0,
        }
    }

    /// The same act on the same target as the act last chosen (an option with no target never is).
    pub fn same_as_last(&self, o: &KOpt) -> bool {
        match (&self.last, o.token) {
            (Some(l), Some(t)) => l.act == o.act && l.token == Some(t),
            _ => false,
        }
    }

    /// The stored place for need n nearest to (x, y) within 3 cells, if any.
    fn merge_target(&self, n: usize, x: f64, y: f64, meter: &mut Meter) -> Option<usize> {
        let mut near: Option<(f64, usize)> = None;
        for (i, p) in self.places[n].iter().enumerate() {
            meter.add(1);
            let d = cells_apart(p.x, p.y, x, y);
            if d <= MERGE_CELLS && near.map_or(true, |b| d < b.0) {
                near = Some((d, i));
            }
        }
        near.map(|b| b.1)
    }

    /// A new place for need n; when a seventh is wanted the weakest of the seven goes (the new one, if it is the
    /// weakest). A new place is not judged at the decision it is made (`near` starts true; section 3.3).
    fn add_place(&mut self, n: usize, new: PlaceMem) {
        let s = new.s;
        let ps = &mut self.places[n];
        if ps.len() < PLACES_PER_NEED {
            ps.push(new);
            return;
        }
        let mut weak = 0;
        for i in 1..ps.len() {
            if ps[i].s < ps[weak].s {
                weak = i;
            }
        }
        if s > ps[weak].s {
            ps[weak] = new;
        }
    }

    /// By noticing: store a place for need n at strength s, or merge it into a stored place within 3 cells keeping
    /// the larger strength. `cap` is the noticed cap, 3 x the thing's offer (19.2): a new place takes it; a place
    /// still only noticed (nothing taken in there, no visit finished) keeps the larger, as its strength does (ruled
    /// in 17.2 for the yield).
    pub fn store_place(&mut self, n: usize, x: f64, y: f64, s: f64, cap: f64, meter: &mut Meter) {
        match self.merge_target(n, x, y, meter) {
            Some(i) => {
                let p = &mut self.places[n][i];
                p.s = p.s.max(s);
                if !p.real {
                    p.cap = p.cap.max(cap);
                }
            }
            None => self.add_place(n, PlaceMem::noticed(x, y, s, cap)),
        }
    }

    /// By having: the spot is stored for need n, or merged into a stored place within 3 cells, and its strength moves
    /// HAVE_STEP of the way to 1 (a new place from 0, so at 0.5). `g` is the helping's gain in need n: a new place
    /// opens a visit, begun at `now`, that counts it (ruled in 17.2), and its cap is the sum so far. A place only
    /// noticed until now stops being only noticed: its cap becomes the sum of gains of its open visit so far (which
    /// already counts this helping). UNWRITTEN (literal reading): a place only noticed that is merged into with no
    /// visit open (the helping 2 to 3 cells from it) takes cap = g, the helping, as a place made by having would.
    pub fn have_place(&mut self, n: usize, x: f64, y: f64, g: f64, now: i64, meter: &mut Meter) {
        meter.add(1);
        match self.merge_target(n, x, y, meter) {
            Some(i) => {
                let p = &mut self.places[n][i];
                p.s += HAVE_STEP * (1.0 - p.s);
                // section 20: a take-in for this need during the open visit (begin's visit loop has normally marked it
                // already, a gain above 0 being taken in)
                if p.inside {
                    p.vtook = true;
                }
                if !p.real {
                    p.real = true;
                    p.cap = if p.inside { p.vsum } else { g };
                }
            }
            None => self.add_place(
                n,
                PlaceMem { x, y, s: HAVE_STEP, near: true, cap: g, real: true, inside: true, vsum: g, vstart: now, vemptied: None, offered: true, emptied: None, rate: None, vtook: true },
            ),
        }
    }

    /// Learn from the outcome of the act last chosen, notice, forget, and list the options.
    pub fn begin(&mut self, s: &Senses, last: Option<&Outcome>, meter: &mut Meter) -> Vec<KOpt> {
        let (hx, hy) = (s.inner[I_X], s.inner[I_Y]);
        // the round-two upkeep is counted apart (see `upkeep`)
        let mut up = Meter::default();
        let g = last.map(gain);
        if let (Some(o), Some(l)) = (last, self.last.clone()) {
            // 17.2, a visit's gains: every place with a visit open when the act was chosen adds the act's gain in its
            // need (the kit's `gain`). Section 20, a visit teaches only what was tested: cap changes only once
            // something has been taken in there for that need in this visit; it then becomes the larger of the old
            // cap and the visit's sum so far, except that a place only noticed has its noticed guess replaced by the
            // visit's sum at its first take-in. UNWRITTEN (literal reading): "taken in for that need" is an act of
            // take-in whose gain in that need is above 0.
            let gn = g.unwrap();
            let took = l.act == act::TAKEIN;
            for n in 0..NN {
                for p in self.places[n].iter_mut() {
                    up.add(1);
                    if p.inside {
                        p.vsum += gn[n];
                        if took && gn[n] > 0.0 {
                            p.vtook = true;
                        }
                        if p.vtook {
                            if p.real {
                                p.cap = p.cap.max(p.vsum);
                            } else {
                                p.cap = p.vsum;
                                p.real = true;
                            }
                        }
                    }
                }
            }
            // 17.2, rates: rise_still over rests, rise_walk over moves, each only when nothing was taken in; pace over
            // the animal's own moves (a move that left it in the same cell gives no sample). 19.2: a per-minute sample
            // larger in size than RATE_GUARD is not taken. UNWRITTEN (literal reading): the guard is judged need by
            // need (a need whose sample is too large is skipped, the others are taken); pace is not guarded.
            if o.minutes > 0 {
                let mins = o.minutes as f64;
                let nothing_in = o.energy_in <= 0.0 && o.water_in <= 0.0;
                if nothing_in && (l.act == act::REST || is_move(l.act)) {
                    let r = if l.act == act::REST { &mut self.rise_still } else { &mut self.rise_walk };
                    for n in 0..NN.min(o.need_change.len()) {
                        up.add(3);
                        let sample = o.need_change[n] / mins;
                        if sample.abs() <= RATE_GUARD {
                            r[n] += RATE_RATE * (sample - r[n]);
                        }
                    }
                }
                if is_move(l.act) {
                    if let Some(p) = self.prev_at {
                        let cells = cells_apart(p.0, p.1, hx, hy);
                        up.add(2);
                        if cells > 0.0 {
                            self.pace += RATE_RATE * (mins / cells - self.pace);
                        }
                    }
                }
            }
            let r = relief(o);
            // inborn link 1: damage the act itself did not do is blamed on the kept take-ins, by 1 - age / 480
            let surplus = o.need_change.get(DAMAGE).copied().unwrap_or(0.0) - o.damage;
            self.eaten.retain(|e| ((s.tick - e.1) as f64) < BLAME_MINUTES);
            if surplus > BLAME_MIN && !self.eaten.is_empty() {
                let mut tot = 0.0;
                for e in self.eaten.iter() {
                    meter.add(1);
                    tot += 1.0 - (s.tick - e.1) as f64 / BLAME_MINUTES;
                }
                if tot > 0.0 {
                    for e in self.eaten.clone().iter() {
                        meter.add(2);
                        let share = surplus * (1.0 - (s.tick - e.1) as f64 / BLAME_MINUTES) / tot;
                        self.cues.entry(e.0).or_default().p[DAMAGE] -= share;
                    }
                }
            }
            if l.act == act::TAKEIN {
                if let Some(sg) = l.sign {
                    // the cue table: the first take-in of a sign sets P to the relief felt; later ones
                    // P += 0.2 (relief - P) (section 13, change 2). Link 1 above only writes to signs already taken
                    // in, so it never comes before a sign's first take-in.
                    let untried = self.untried(sg);
                    let c = self.cues.entry(sg).or_default();
                    for n in 0..NN {
                        if c.n == 0 {
                            c.p[n] = r[n];
                        } else {
                            c.p[n] += CUE_RATE * (r[n] - c.p[n]);
                        }
                    }
                    c.n += 1;
                    meter.add(1 + NN as u64);
                    // kept for blame: take-ins that gave energy or were of an untried sign
                    if o.energy_in > 0.0 || untried {
                        self.eaten.push((sg, l.tick));
                        if self.eaten.len() > BLAME_KEEP {
                            self.eaten.remove(0);
                        }
                    }
                }
                // places by having: the spot where it took the thing in, for each need relieved by more than 0.005
                for n in 0..NN {
                    if r[n] > HAVE_MIN {
                        self.have_place(n, hx, hy, gn[n], s.tick, meter);
                    }
                }
            }
        } else {
            self.eaten.retain(|e| ((s.tick - e.1) as f64) < BLAME_MINUTES);
        }
        // what each sensed thing offers
        let offers: Vec<[f64; NN]> = s.things.iter().map(|t| self.offer_seen(t, meter)).collect();
        // places by noticing: a thing out of reach offering a need more than 0.005, stored at its own spot at 0.3
        for (t, of) in s.things.iter().zip(offers.iter()) {
            if t.props[P_DIST] > 1.0 {
                let (tx, ty) = (hx + t.props[P_EAST] / CELLS_PER_UNIT, hy + t.props[P_SOUTH] / CELLS_PER_UNIT);
                for n in 0..NN {
                    meter.add(1);
                    if of[n] > NOTICE_MIN {
                        up.add(1);
                        self.store_place(n, tx, ty, self.notice_s,CAP_NOTICE * of[n], meter);
                    }
                }
            }
        }
        // forgetting, judged once on arriving: at the first decision within 2 cells of a place, having been farther at
        // the decision before, sensing nothing that offers its need more than 0.005, the strength is halved; under
        // 0.05 the place is dropped
        for n in 0..NN {
            let offered = offers.iter().any(|of| of[n] > NOTICE_MIN);
            meter.add(offers.len() as u64);
            // 19.2, emptied: whether anything sensed offers the need above 0.005. UNWRITTEN (literal reading): anything
            // sensed anywhere in range, as for forgetting (section 18 item 6), not only things at the place.
            let on_offer = offers.iter().any(|of| of[n] > EMPTY_UNDER);
            up.add(offers.len() as u64);
            let now = s.tick;
            let ps = &mut self.places[n];
            for p in ps.iter_mut() {
                meter.add(1);
                let d = cells_apart(p.x, p.y, hx, hy);
                let within = d <= FORGET_CELLS;
                if within && !p.near && !offered {
                    p.s *= 0.5;
                }
                p.near = within;
                // 17.2: a visit ends at the first decision more than 4 cells away and begins on arriving within 2
                // cells. 19.2: at its end, cap is the largest sum of gains in one visit (the first finished visit of a
                // place only noticed replaces the noticed cap, 0 included); a visit begun at t with emptied = e set
                // gives the rate a sample g / (t - e), the first setting it, later ones at 0.3; then emptied is set to
                // the time of leaving if nothing was on offer at the last decision within 2 cells, else cleared.
                up.add(2);
                if within {
                    p.offered = on_offer;
                }
                if p.inside && d > VISIT_LEAVE {
                    up.add(4);
                    // section 20: a visit with a take-in for this need: cap = max(old, the visit's sum) and the rate
                    // sample g / (t - e); a visit with none leaves cap alone and gives a rate sample, of 0, only when
                    // nothing was on offer. UNWRITTEN (literal readings): "nothing on offer" is judged as for emptied,
                    // at the last decision within 2 cells; the 0 sample still needs emptied = e set when the visit
                    // began (t > e), as every rate sample does; emptied is still set or cleared at leaving as in 19.2.
                    let sample = if p.vtook {
                        if p.real {
                            p.cap = p.cap.max(p.vsum);
                        } else {
                            p.cap = p.vsum;
                            p.real = true;
                        }
                        Some(p.vsum)
                    } else if !p.offered {
                        Some(0.0)
                    } else {
                        None
                    };
                    if let (Some(gv), Some(e)) = (sample, p.vemptied) {
                        if p.vstart > e {
                            let sample = gv / (p.vstart - e) as f64;
                            p.rate = Some(match p.rate {
                                Some(r) => r + REFILL_RATE * (sample - r),
                                None => sample,
                            });
                        }
                    }
                    p.emptied = if p.offered { None } else { Some(now) };
                    p.inside = false;
                    p.vsum = 0.0;
                    p.vtook = false;
                } else if !p.inside && d <= VISIT_ARRIVE {
                    p.inside = true;
                    p.vsum = 0.0;
                    p.vtook = false;
                    p.vstart = now;
                    p.vemptied = p.emptied;
                }
            }
            ps.retain(|p| p.s >= DROP_UNDER);
        }
        // 17.2, ground known: entering a block from another counts +1 (seen at decisions: the block stood in now
        // against the block stood in at the last decision); the block stood in at the first decision counts as entered;
        // then the aim is judged (17.2, aiming)
        let here = block_at(hx, hy);
        up.add(1);
        match self.prev_at {
            Some(p) => {
                if block_at(p.0, p.1) != here {
                    self.enter_block(here, &mut up);
                }
            }
            None => self.enter_block(here, &mut up),
        }
        self.judge_aim(hx, hy, &mut up);
        self.prev_at = Some((hx, hy));
        self.upkeep = up.n;
        // the body's options, in its order
        let mut out = Vec::with_capacity(s.options.len() + NN);
        for (i, o) in s.options.iter().enumerate() {
            meter.add(1);
            let mut keys = vec![Key::Act(o.act)];
            let (mut token, mut sign, mut wet, mut in_reach) = (None, None, false, false);
            if let Some(ti) = o.target {
                let t = &s.things[ti];
                let sg = sign_of(&t.props);
                token = Some(t.token);
                sign = Some(sg);
                wet = t.props[P_WET] > 0.5;
                in_reach = t.props[P_DIST] <= 1.0;
                keys.push(Key::Sign(o.act, sg));
                if let Some(h) = o.part.as_ref().and_then(|p| p.holds.as_ref()) {
                    keys.push(Key::Held(o.act, sg, sign_of(h)));
                }
                keys.push(Key::Shape(o.act, t.props[P_HEIGHT] > 0.0, wet));
            }
            out.push(KOpt { which: Which::Option(i), act: o.act, target: o.target, token, sign, wet, in_reach, keys, goto_need: None, goto_strength: 0.0, goto_at: (0.0, 0.0), look: None });
        }
        // go-to options: for each need, the strongest place more than 4 cells away (ties to the first stored)
        for n in 0..NN {
            let mut best: Option<PlaceMem> = None;
            for p in self.places[n].iter() {
                meter.add(1);
                if cells_apart(p.x, p.y, hx, hy) > GOTO_CELLS && best.map_or(true, |b| p.s > b.s) {
                    best = Some(*p);
                }
            }
            if let Some(p) = best {
                out.push(KOpt {
                    which: Which::GoTo(p.x - hx, p.y - hy),
                    act: act::GOTO,
                    target: None,
                    token: None,
                    sign: None,
                    wet: false,
                    in_reach: false,
                    keys: vec![Key::GoTo(n as u8)],
                    goto_need: Some(n),
                    goto_strength: p.s,
                    goto_at: (p.x, p.y),
                    look: None,
                });
            }
        }
        out
    }

    /// Remember the choice (the kit keeps what was chosen last) and count its key of form 2 or go-to key.
    pub fn chose(&mut self, s: &Senses, o: &KOpt) {
        if let Some(k) = o.main_key() {
            *self.counts.entry(k).or_default() += 1;
        }
        let goto_at = if o.goto_need.is_some() { Some(o.goto_at) } else { None };
        self.last = Some(Last { act: o.act, token: o.token, sign: o.sign, goto_need: o.goto_need, tick: s.tick, goto_at, look: o.look });
    }

    pub fn save_into(&self, v: &mut Vec<u8>) {
        put_u32(v, self.cues.len() as u32);
        for (sg, c) in self.cues.iter() {
            put_sign(v, *sg);
            for x in c.p.iter() {
                put_f64(v, *x);
            }
            put_u32(v, c.n);
        }
        for ps in self.places.iter() {
            put_u8(v, ps.len() as u8);
            for p in ps.iter() {
                put_f64(v, p.x);
                put_f64(v, p.y);
                put_f64(v, p.s);
                put_u8(
                    v,
                    p.near as u8 | (p.inside as u8) << 1 | (p.real as u8) << 2 | (p.offered as u8) << 3 | (p.emptied.is_some() as u8) << 4 | (p.vemptied.is_some() as u8) << 5 | (p.rate.is_some() as u8) << 6 | (p.vtook as u8) << 7,
                );
                put_f64(v, p.cap);
                put_f64(v, p.vsum);
                put_i64(v, p.vstart);
                if let Some(e) = p.emptied {
                    put_i64(v, e);
                }
                if let Some(e) = p.vemptied {
                    put_i64(v, e);
                }
                if let Some(r) = p.rate {
                    put_f64(v, r);
                }
            }
        }
        put_u8(v, self.eaten.len() as u8);
        for (sg, t) in self.eaten.iter() {
            put_sign(v, *sg);
            put_i64(v, *t);
        }
        put_u32(v, self.counts.len() as u32);
        for (k, n) in self.counts.iter() {
            put_key(v, k);
            put_u32(v, *n);
        }
        match &self.last {
            Some(l) => {
                put_u8(v, 1);
                put_u8(v, l.act);
                match l.token {
                    Some(t) => {
                        put_u8(v, 1);
                        put_u64(v, t);
                    }
                    None => put_u8(v, 0),
                }
                put_opt_sign(v, l.sign);
                put_opt_u32(v, l.goto_need.map(|n| n as u32));
                put_i64(v, l.tick);
                match l.goto_at {
                    Some((x, y)) => {
                        put_u8(v, 1);
                        put_f64(v, x);
                        put_f64(v, y);
                    }
                    None => put_u8(v, 0),
                }
                put_opt_block(v, l.look);
            }
            None => put_u8(v, 0),
        }
        // round two (17.2): blocks in the order entered (oldest first), with their counts; rates; own place
        let mut bl: Vec<(&(i32, i32), &Block)> = self.blocks.iter().collect();
        bl.sort_by_key(|e| e.1.stamp);
        put_u8(v, bl.len() as u8);
        for (b, k) in bl.iter() {
            put_i32(v, b.0);
            put_i32(v, b.1);
            put_u32(v, k.c);
        }
        for x in self.rise_still.iter().chain(self.rise_walk.iter()) {
            put_f64(v, *x);
        }
        put_f64(v, self.pace);
        match self.prev_at {
            Some((x, y)) => {
                put_u8(v, 1);
                put_f64(v, x);
                put_f64(v, y);
            }
            None => put_u8(v, 0),
        }
        match self.aim {
            Some(a) => {
                put_u8(v, 1 | (a.holding as u8) << 1 | (a.chosen as u8) << 2);
                put_i32(v, a.block.0);
                put_i32(v, a.block.1);
                put_f64(v, a.held);
                put_f64(v, a.dist);
            }
            None => put_u8(v, 0),
        }
        // section 20: the known edge, a byte of which bounds are set, then each set bound
        let mut f = 0u8;
        for (i, e) in self.edge.iter().enumerate() {
            f |= (e.is_some() as u8) << i;
        }
        put_u8(v, f);
        for e in self.edge.iter().flatten() {
            put_f64(v, *e);
        }
        put_f64(v, self.notice_s);
    }

    pub fn load_from(r: &mut Reader) -> Kit {
        let mut k = Kit::new();
        let nc = r.u32();
        for _ in 0..nc {
            let sg = r.sign();
            let mut p = [0.0; NN];
            for x in p.iter_mut() {
                *x = r.f64();
            }
            let n = r.u32();
            k.cues.insert(sg, Cue { p, n });
        }
        for ps in k.places.iter_mut() {
            let n = r.u8();
            for _ in 0..n {
                let (x, y, s) = (r.f64(), r.f64(), r.f64());
                let f = r.u8();
                let (cap, vsum, vstart) = (r.f64(), r.f64(), r.i64());
                let emptied = if f & 16 != 0 { Some(r.i64()) } else { None };
                let vemptied = if f & 32 != 0 { Some(r.i64()) } else { None };
                let rate = if f & 64 != 0 { Some(r.f64()) } else { None };
                ps.push(PlaceMem { x, y, s, near: f & 1 != 0, inside: f & 2 != 0, real: f & 4 != 0, offered: f & 8 != 0, cap, vsum, vstart, vemptied, emptied, rate, vtook: f & 128 != 0 });
            }
        }
        let ne = r.u8();
        for _ in 0..ne {
            let sg = r.sign();
            let t = r.i64();
            k.eaten.push((sg, t));
        }
        let nk = r.u32();
        for _ in 0..nk {
            let key = r.key();
            let n = r.u32();
            k.counts.insert(key, n);
        }
        if r.u8() == 1 {
            let act = r.u8();
            let token = if r.u8() == 1 { Some(r.u64()) } else { None };
            let sign = r.opt_sign();
            let goto_need = r.opt_u32().map(|n| n as usize);
            let tick = r.i64();
            let goto_at = if r.u8() == 1 { Some((r.f64(), r.f64())) } else { None };
            let look = r.opt_block();
            k.last = Some(Last { act, token, sign, goto_need, tick, goto_at, look });
        }
        let nb = r.u8();
        for i in 0..nb {
            let b = (r.i32(), r.i32());
            let c = r.u32();
            k.blocks.insert(b, Block { c, stamp: i as u64 });
        }
        k.stamp_next = nb as u64;
        for x in k.rise_still.iter_mut() {
            *x = r.f64();
        }
        for x in k.rise_walk.iter_mut() {
            *x = r.f64();
        }
        k.pace = r.f64();
        k.prev_at = if r.u8() == 1 { Some((r.f64(), r.f64())) } else { None };
        let f = r.u8();
        if f & 1 != 0 {
            let block = (r.i32(), r.i32());
            let (held, dist) = (r.f64(), r.f64());
            k.aim = Some(Aim { block, held, dist, holding: f & 2 != 0, chosen: f & 4 != 0 });
        }
        let f = r.u8();
        for i in 0..4 {
            if f & (1 << i) != 0 {
                k.edge[i] = Some(r.f64());
            }
        }
        k.notice_s = r.f64();
        k
    }
}

// ---------- cause reporting (3.6) ----------

/// The parts of a chosen option's worth, by where they came from.
#[derive(Clone, Copy, Default, Debug)]
pub struct Parts {
    /// from the inborn links
    pub inborn: f64,
    /// from learned values
    pub learned: f64,
    /// from newness
    pub newness: f64,
    /// carried on by habit or by holding to the act under way
    pub carrying: f64,
}

/// The cause given with a choice: the need with the largest share of the chosen option's worth (the largest
/// positive share; none if no share is positive), and the kind whose part is largest in size (ties to the lower kind).
pub fn cause(per_need: &[f64; NN], parts: Parts, strength: f64) -> Cause {
    let mut need = None;
    let mut best = 0.0;
    for n in 0..NN {
        if per_need[n] > best {
            best = per_need[n];
            need = Some(n as u8);
        }
    }
    let ps = [parts.inborn.abs(), parts.learned.abs(), parts.newness.abs(), parts.carrying.abs()];
    let mut kind = 0;
    for k in 1..4 {
        if ps[k] > ps[kind] {
            kind = k;
        }
    }
    Cause { need, kind: kind as u8, strength }
}

/// The index of the highest worth; equal worths are settled by a seeded draw.
pub fn pick_best(worths: &[f64], d: &Draws, stream: u64, meter: &mut Meter) -> usize {
    let mut top = f64::NEG_INFINITY;
    for &x in worths.iter() {
        meter.add(1);
        if x > top {
            top = x;
        }
    }
    let ties: Vec<usize> = (0..worths.len()).filter(|&i| worths[i] == top).collect();
    if ties.len() == 1 {
        ties[0]
    } else {
        ties[d.below(stream, ties.len())]
    }
}

// ---------- the kit's own checks (`fickle-pen kit-check`) ----------

fn senses_for(tick: i64, at: (f64, f64), things: &[(u64, Sign, f64, f64, bool)]) -> Senses {
    let mut inner = vec![0.0; N_INNER];
    inner[0] = 1.0;
    inner[I_X] = at.0;
    inner[I_Y] = at.1;
    let mut seen = vec![];
    let mut options = vec![OptionSense { act: act::REST, part: None, target: None }, OptionSense { act: act::MOVEON, part: None, target: None }];
    for (i, &(token, sg, east, south, wet)) in things.iter().enumerate() {
        let mut p = [0.0; N_PROPS];
        p[0] = 0.1;
        p[P_DIST] = east.abs().max(south.abs());
        p[P_EAST] = east;
        p[P_SOUTH] = south;
        p[P_HEIGHT] = -0.5;
        p[P_COLOUR] = sg.0 as f64;
        p[P_SMELL] = sg.1 as f64;
        p[8] = -1.0;
        p[P_WET] = if wet { 1.0 } else { 0.0 };
        seen.push(Seen { token, props: p, row: None, doing: None });
        if p[P_DIST] > 1.0 {
            options.push(OptionSense { act: act::APPROACH, part: None, target: Some(i) });
        } else {
            options.push(OptionSense { act: act::TAKEIN, part: None, target: Some(i) });
        }
    }
    Senses { tick, needs: vec![0.3, 0.3, 0.0, 0.1, 0.0, 0.0, 0.0], inner, things: seen, options }
}

fn outcome(minutes: i64, change: [f64; NN], energy_in: f64, damage: f64) -> Outcome {
    Outcome { minutes, need_change: change.to_vec(), energy_in, water_in: 0.0, damage, target_changed: false, now_holding: None, now_holding_row: None, share: UNKNOWN, cut_short: 0.0, spare: [UNKNOWN; 4] }
}

/// The unit checks of the kit, as lines of text: pass or fail, with the numbers.
pub fn selfcheck() -> String {
    let mut out = String::from("kit checks (docs/CANDIDATES.md section 3)\n");
    let mut m = Meter::default();
    let mut line = |name: &str, pass: bool, got: String| out.push_str(&format!("{}: {}; {}\n", if pass { "pass" } else { "FAIL" }, name, got));
    // 0. gain: a fall of 0.2 gives 0.2, a rise of 0.2 gives 0; for damage only the act's own harm (no credit for a fall)
    {
        let g = gain(&outcome(10, [-0.2, 0.2, 0.01, 0.0, 0.0, 0.0, 0.0], 0.0, 0.01));
        let g2 = gain(&outcome(10, [0.0, 0.0, -0.05, 0.0, 0.0, 0.0, 0.0], 0.0, 0.0));
        let g3 = gain(&outcome(10, [0.0, 0.0, -0.05, 0.0, 0.0, 0.0, 0.0], 0.0, 0.02));
        let pass = g[ENERGY] == 0.2 && g[WATER] == 0.0 && (g[DAMAGE] + 0.01).abs() < 1e-12 && g2[DAMAGE] == 0.0 && (g3[DAMAGE] + 0.02).abs() < 1e-12;
        line("gain: a fall of 0.2 gives 0.2, a rise of 0.2 gives 0, damage gives minus the act's own harm only", pass, format!("energy fell 0.2: {:.4}; water rose 0.2: {:.4}; damage rose 0.01, all of it the act's own harm 0.01: {:.4}; damage fell 0.05, no harm: {:.4}; damage fell 0.05, harm 0.02: {:.4}", g[ENERGY], g[WATER], g[DAMAGE], g2[DAMAGE], g3[DAMAGE]));
    }
    // 0b. the cue table: the first take-in of a sign sets P to the relief felt, later ones average at rate 0.2
    {
        let sg = (7, 7);
        let things = [(30u64, sg, 1.0, 0.0, false)];
        let take = |k: &mut Kit, t: i64, last: Option<&Outcome>, m: &mut Meter| {
            let s = senses_for(t, (0.0, 0.0), &things);
            let opts = k.begin(&s, last, m);
            let o = opts.iter().find(|o| o.token == Some(30) && o.act == act::TAKEIN).unwrap().clone();
            k.chose(&s, &o);
        };
        let ate = |r: f64| outcome(1, [-r, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], 50.0, 0.0);
        // take-ins with these reliefs in turn; P for energy after each is learned
        let p_after = |reliefs: &[f64], m: &mut Meter| -> Vec<f64> {
            let mut k = Kit::new();
            let mut got = vec![];
            take(&mut k, 0, None, m);
            for (i, &r) in reliefs.iter().enumerate() {
                take(&mut k, 1 + i as i64, Some(&ate(r)), m);
                got.push(k.cues.get(&sg).map_or(0.0, |c| c.p[ENERGY]));
            }
            got
        };
        let a = p_after(&[0.036], &mut m);
        let b = p_after(&[0.036, 0.036], &mut m);
        let c = p_after(&[0.036, 0.0], &mut m);
        let pass = (a[0] - 0.036).abs() < 1e-12 && (b[1] - 0.036).abs() < 1e-12 && (c[1] - 0.0288).abs() < 1e-12;
        line("cue table: a first take-in with relief 0.036 sets P to 0.036; a second with 0.036 leaves 0.036; a second with 0 leaves 0.0288", pass, format!("after the first {:.6}; after a second with 0.036 {:.6}; after a second with 0 {:.6}", a[0], b[1], c[1]));
    }
    // 1. a wet untried thing offers 0.2 for water
    {
        let k = Kit::new();
        let of = k.offer((9, 9), true, &mut m);
        let dry = k.offer((9, 9), false, &mut m);
        line("a wet untried thing has a water offer of 0.2", of[WATER] == 0.2 && dry[WATER] == 0.0 && k.untried((9, 9)), format!("wet {:.4}, the same thing dry {:.4}", of[WATER], dry[WATER]));
    }
    // 2. one take-in of sign A, later damage 0.03 arriving evenly over 60 minutes from 3 hours on; sign C taken in
    //    10 hours before A; sign B seen, never taken in
    for heal in [false, true] {
        let (a, b, c) = ((1, 1), (2, 2), (3, 3));
        let mut k = Kit::new();
        let things = [(10u64, a, 1.0, 0.0, false), (11u64, b, 5.0, 0.0, false), (12u64, c, 0.0, 1.0, false)];
        let take = |k: &mut Kit, s: &Senses, tok: u64, m: &mut Meter| {
            let opts = k.begin(s, None, m);
            let o = opts.iter().find(|o| o.token == Some(tok) && o.act == act::TAKEIN).unwrap().clone();
            k.chose(s, &o);
        };
        let h = if heal { crate::world::HEAL } else { 0.0 };
        let meal = [-0.05, 0.0, 0.0, 0.0, 0.0, 0.0, 0.002];
        // C at tick 0, its outcome at tick 1; rest until tick 600
        let s0 = senses_for(0, (0.0, 0.0), &things);
        take(&mut k, &s0, 12, &mut m);
        let mut t = 1;
        let mut last = outcome(1, meal, 180.0, 0.0);
        let rest = |k: &mut Kit, t: i64, o: &Outcome, m: &mut Meter| {
            let s = senses_for(t, (0.0, 0.0), &things);
            let opts = k.begin(&s, Some(o), m);
            k.chose(&s, &opts[0]);
        };
        while t < 600 {
            rest(&mut k, t, &last, &mut m);
            last = outcome(10, [0.0, 0.0, -10.0 * h, 0.0, 0.0, 0.0, 0.0], 0.0, 0.0);
            t += 10;
        }
        // A at tick 600 (after the outcome of the rest that ended then)
        {
            let s = senses_for(600, (0.0, 0.0), &things);
            let opts = k.begin(&s, Some(&last), &mut m);
            let o = opts.iter().find(|o| o.token == Some(10) && o.act == act::TAKEIN).unwrap().clone();
            k.chose(&s, &o);
        }
        last = outcome(1, meal, 180.0, 0.0);
        t = 601;
        // rests of 10 minutes; damage 0.03 over ticks 780..840 (0.0005 a minute)
        while t < 1200 {
            rest(&mut k, t, &last, &mut m);
            let mut arrive = 0.0;
            for u in t..t + 10 {
                if (780..840).contains(&u) {
                    arrive += 0.03 / 60.0;
                }
            }
            last = outcome(10, [0.0, 0.0, arrive - 10.0 * h, 0.0, 0.0, 0.0, 0.0], 0.0, 0.0);
            t += 10;
        }
        rest(&mut k, t, &last, &mut m);
        let pa = k.cues.get(&a).map_or(0.0, |c| c.p[DAMAGE]);
        let pb = k.cues.get(&b).map_or(0.0, |c| c.p[DAMAGE]);
        let pc = k.cues.get(&c).map_or(0.0, |c| c.p[DAMAGE]);
        let name = if heal { "the same with the body's healing (0.1 a day) netted into the damage change" } else { "later damage 0.03 from 3 hours on: P[2] of that sign about -0.03, of unrelated signs 0" };
        // "about": a rest holding a single minute of the arrival (0.0005) is under the 0.001 floor and not blamed
        let pass = if heal { pa < -0.02 && pb == 0.0 && pc == 0.0 } else { (pa + 0.03).abs() <= 0.0005 + 1e-9 && pb == 0.0 && pc == 0.0 };
        line(name, pass, format!("P[2] of the sign eaten {:.6}; of a sign seen and never eaten {:.6}; of a sign eaten 10 hours before it {:.6}", pa, pb, pc));
    }
    // 3. a thing offering more than 0.005, seen out of reach: a place at 0.3, and a go-to option when more than 4 cells
    //    away
    for east in [6.0, 3.0] {
        let mut k = Kit::new();
        let s = senses_for(0, (0.0, 0.0), &[(20, (5, 5), east, 0.0, true)]);
        let opts = k.begin(&s, None, &mut m);
        let place = k.places[WATER].first().copied();
        let goto: Vec<&KOpt> = opts.iter().filter(|o| o.goto_need.is_some()).collect();
        let (gx, gy, gk) = match goto.first() {
            Some(o) => match o.which {
                Which::GoTo(x, y) => (x, y, format!("{:?}", o.keys)),
                _ => (0.0, 0.0, String::new()),
            },
            None => (0.0, 0.0, "none".into()),
        };
        let pass = if east > 4.0 { place.map_or(false, |p| p.s == 0.3) && goto.len() == 1 && gx == 0.75 && gy == 0.0 } else { place.map_or(false, |p| p.s == 0.3) && goto.is_empty() };
        line(&format!("a wet thing {} cells off, only seen, becomes a water place at 0.3{}", east, if east > 4.0 { " and a go-to option" } else { ", and no go-to option (within 4 cells)" }), pass, format!("place {:?}; go-to options {} (offset {:.3}, {:.3} blocks, keys {})", place.map(|p| (p.x, p.y, p.s)), goto.len(), gx, gy, gk));
    }
    // 4. places by having, and forgetting judged once on arriving
    {
        let sg = (7, 7);
        let things = [(30u64, sg, 1.0, 0.0, false)];
        let ate = outcome(1, [-0.036, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], 180.0, 0.0);
        let take = |k: &mut Kit, t: i64, last: Option<&Outcome>, m: &mut Meter| {
            let s = senses_for(t, (0.0, 0.0), &things);
            let opts = k.begin(&s, last, m);
            let o = opts.iter().find(|o| o.token == Some(30) && o.act == act::TAKEIN).unwrap().clone();
            k.chose(&s, &o);
        };
        // a decision at a spot with nothing sensed, resting
        let rest_at = |k: &mut Kit, t: i64, at: (f64, f64), m: &mut Meter| {
            let s = senses_for(t, at, &[]);
            let opts = k.begin(&s, None, m);
            k.chose(&s, &opts[0]);
        };
        let st = |k: &Kit| k.places[ENERGY].first().map(|p| p.s);
        let mut k = Kit::new();
        take(&mut k, 0, None, &mut m);
        take(&mut k, 1, Some(&ate), &mut m);
        let first = st(&k);
        let mut k2 = k.clone();
        take(&mut k2, 2, Some(&ate), &mut m);
        let second = st(&k2);
        line("a take-in that eases hunger makes a new food place at 0.5; a second helping there takes it to 0.75", first == Some(0.5) && second == Some(0.75), format!("after one helping {:?}; after a second {:?}", first, second));
        // the 0.5 place: rest there (eaten bare: no judging), go 8 cells off, come back to find nothing, stay
        rest_at(&mut k, 2, (0.0, 0.0), &mut m);
        let bare = st(&k);
        rest_at(&mut k, 3, (1.0, 0.0), &mut m);
        let away = st(&k);
        rest_at(&mut k, 4, (0.0, 0.0), &mut m);
        let back = st(&k);
        rest_at(&mut k, 5, (0.0, 0.0), &mut m);
        rest_at(&mut k, 6, (0.0, 0.0), &mut m);
        let stay = st(&k);
        line("standing at a place just eaten bare leaves it at 0.5; arriving back from 8 cells off to nothing halves it to 0.25; standing there afterwards halves it no further", bare == Some(0.5) && away == Some(0.5) && back == Some(0.25) && stay == Some(0.25), format!("eaten bare {:?}; 8 cells off {:?}; arrived back {:?}; after two more decisions there {:?}", bare, away, back, stay));
        // a place at 0.06 arriving to nothing is dropped
        k.places[ENERGY][0].s = 0.06;
        rest_at(&mut k, 7, (1.0, 0.0), &mut m);
        rest_at(&mut k, 8, (0.0, 0.0), &mut m);
        line("a place at 0.06, arriving to nothing, is dropped (0.03 is under 0.05)", k.places[ENERGY].is_empty(), format!("food places left {}", k.places[ENERGY].len()));
    }
    // ---- round two (section 17.2) ----
    // one decision at a spot, seeing these things, after this outcome, choosing the first option of this act
    let step = |k: &mut Kit, t: i64, at: (f64, f64), things: &[(u64, Sign, f64, f64, bool)], last: Option<&Outcome>, a: u8, m: &mut Meter| {
        let s = senses_for(t, at, things);
        let opts = k.begin(&s, last, m);
        let o = opts.iter().find(|o| o.act == a).unwrap().clone();
        k.chose(&s, &o);
    };
    let moved = outcome(1, [0.0; NN], 0.0, 0.0);
    // 5. ground known: a block's count rises on entering it from another and on being chosen to go and look
    {
        let mut k = Kit::new();
        step(&mut k, 0, (0.5, 0.5), &[], None, act::REST, &mut m);
        step(&mut k, 1, (1.5, 0.5), &[], Some(&moved), act::REST, &mut m);
        let (c10, c00) = (k.block_count((1, 0)), k.block_count((0, 0)));
        step(&mut k, 2, (1.2, 0.9), &[], Some(&moved), act::REST, &mut m);
        let c10b = k.block_count((1, 0));
        step(&mut k, 3, (0.5, 0.5), &[], Some(&moved), act::REST, &mut m);
        let c00b = k.block_count((0, 0));
        k.mark_look((2, 0));
        let c20 = k.block_count((2, 0));
        // a decision nearer it (so the hold goes on) that does not choose it, then a new choice of it
        step(&mut k, 4, (0.75, 0.5), &[], Some(&moved), act::REST, &mut m);
        step(&mut k, 5, (0.75, 0.5), &[], Some(&moved), act::REST, &mut m);
        k.mark_look((2, 0));
        let (c20b, n20) = (k.block_count((2, 0)), k.block_newness((2, 0)));
        let pass = c10 == 1 && c00 == 1 && c10b == 1 && c00b == 2 && c20 == 1 && c20b == 2 && (n20 - 1.0 / 9.0).abs() < 1e-12;
        line("ground: the block stood in at the first decision counts as entered (c = 1); entering a block from another counts +1 (moving inside it does not); a choice to go and look counts +1, and so does a later new choice; newness 1 / (1 + c)^2", pass, format!("birth block after the first decision {}; block entered {}, after a move inside it {}; birth block re-entered {}; a block chosen once {}, chosen again after a decision without it {}, its newness {:.6}", c00, c10, c10b, c00b, c20, c20b, n20));
    }
    // 6. a 65th block drops the block entered longest ago
    {
        let mut k = Kit::new();
        step(&mut k, 0, (0.5, 0.5), &[], None, act::REST, &mut m);
        for i in 1..=63 {
            step(&mut k, i as i64, (i as f64 + 0.5, 0.5), &[], Some(&moved), act::REST, &mut m);
        }
        let full = k.blocks.len();
        step(&mut k, 64, (0.5, 0.5), &[], Some(&moved), act::REST, &mut m);
        step(&mut k, 65, (64.5, 0.5), &[], Some(&moved), act::REST, &mut m);
        let pass = full == 64 && k.blocks.len() == 64 && k.block_count((1, 0)) == 0 && k.block_count((0, 0)) == 2 && k.block_count((64, 0)) == 1 && k.block_count((2, 0)) == 1;
        line("ground: with 64 held (the birth block and 63 entered), a 65th drops the block entered longest ago (the birth block re-entered just before, so block 1 goes)", pass, format!("held {}; after the 65th {}; counts: birth block {}, block 1 {}, block 2 {}, block 64 {}", full, k.blocks.len(), k.block_count((0, 0)), k.block_count((1, 0)), k.block_count((2, 0)), k.block_count((64, 0))));
    }
    // 6b. aiming: choosing the same block as at the previous decision adds nothing while it nears; a decision that finds
    //     it no nearer adds 1 and ends the aim, so choosing it then is a new choice (+1)
    {
        let mut k = Kit::new();
        step(&mut k, 0, (0.5, 0.5), &[], None, act::REST, &mut m);
        k.mark_look((2, 0));
        let a = k.block_count((2, 0));
        step(&mut k, 1, (0.75, 0.5), &[], Some(&moved), act::REST, &mut m);
        k.mark_look((2, 0));
        let b = k.block_count((2, 0));
        step(&mut k, 2, (0.75, 0.5), &[], Some(&moved), act::REST, &mut m);
        k.mark_look((2, 0));
        let c = k.block_count((2, 0));
        line("aiming: choosing the same block as at the previous decision adds nothing while nearing it; no nearer adds 1 and ends the aim, so choosing it again is new (+1): 1, 1, 3", a == 1 && b == 1 && c == 3, format!("count after the first choice {}; chosen again, nearer {}; no nearer, then chosen again {}", a, b, c));
    }
    // 6c. aiming: valued at the newness it had when first chosen while nearing it; the hold lapses on entering, on
    //     being no nearer, and on a decision that chooses anything else
    {
        // the newness block (1, 0) is valued at (read directly: under 19.2's lowest count the block, held at c >= 1
        // once chosen, is not among the three looks offered here, where three blocks of c 0 are)
        let nl = |k: &Kit, _t: i64, _at: (f64, f64), _m: &mut Meter| -> f64 { k.look_newness((1, 0)) };
        // nearing, then entering
        let mut k = Kit::new();
        step(&mut k, 0, (0.75, 0.5), &[], None, act::REST, &mut m);
        k.mark_look((1, 0));
        let h0 = nl(&k, 0, (0.75, 0.5), &mut m);
        step(&mut k, 1, (0.875, 0.5), &[], Some(&moved), act::REST, &mut m);
        let h1 = nl(&k, 1, (0.875, 0.5), &mut m);
        k.mark_look((1, 0));
        step(&mut k, 2, (1.125, 0.5), &[], Some(&moved), act::REST, &mut m);
        let h2 = k.look_newness((1, 0));
        let pass1 = h0 == 1.0 && h1 == 1.0 && (h2 - 1.0 / 9.0).abs() < 1e-12 && k.block_count((1, 0)) == 2;
        line("aiming: a block first chosen at newness 1 (c = 0) is valued at 1 while each decision finds the animal nearer its centre; on entering it the hold ends (c 2, newness 1/9)", pass1, format!("at the choice {:.4}; a decision later, nearer {:.4}; after entering {:.4} (c {})", h0, h1, h2, k.block_count((1, 0))));
        // no nearer
        let mut k = Kit::new();
        step(&mut k, 0, (0.75, 0.5), &[], None, act::REST, &mut m);
        k.mark_look((1, 0));
        step(&mut k, 1, (0.75, 0.5), &[], Some(&moved), act::REST, &mut m);
        let n1 = nl(&k, 1, (0.75, 0.5), &mut m);
        let ended = k.aim.is_none();
        line("aiming: a decision that finds the animal no nearer ends the hold and the aim, adding 1 (newness from the count, c 2: 1/9)", (n1 - 1.0 / 9.0).abs() < 1e-12 && ended && k.block_count((1, 0)) == 2, format!("newness {:.4}; c {}; aim ended {}", n1, k.block_count((1, 0)), ended));
        // another option chosen
        let mut k = Kit::new();
        step(&mut k, 0, (0.75, 0.5), &[], None, act::REST, &mut m);
        k.mark_look((1, 0));
        step(&mut k, 1, (0.875, 0.5), &[], Some(&moved), act::REST, &mut m);
        let still_held = nl(&k, 1, (0.875, 0.5), &mut m);
        // no mark_look at this decision: it chose something else
        step(&mut k, 2, (0.9, 0.5), &[], Some(&moved), act::REST, &mut m);
        let lapsed = nl(&k, 2, (0.9, 0.5), &mut m);
        k.mark_look((1, 0));
        let again = (k.block_count((1, 0)), nl(&k, 2, (0.9, 0.5), &mut m));
        let pass3 = still_held == 1.0 && lapsed == 0.25 && again.0 == 2 && again.1 == 0.25;
        line("aiming: a decision that chooses anything else ends the hold; a later choice is new (+1, held at the newness it had then)", pass3, format!("held before {:.4}; after a decision choosing something else {:.4}; chosen again: c {}, valued at {:.4}", still_held, lapsed, again.0, again.1));
    }
    // 7. blocks to look at: the three nearest, aimed at the block's centre
    {
        let mut k = Kit::new();
        let s = senses_for(0, (0.25, 0.5), &[]);
        k.begin(&s, None, &mut m);
        let ls = k.looks(&s, &mut m);
        let got: Vec<((i32, i32), f64)> = ls.iter().map(|l| (l.block, l.cells)).collect();
        let aim = ls.first().map(|l| l.which);
        let pass = got == vec![((-1, 0), 6.0), ((0, -1), 8.0), ((0, 1), 8.0)] && aim == Some(Which::GoTo(-0.75, 0.0));
        line("blocks to look at, 2 cells into block (0, 0) from its west side, only that block held: the three nearest by cells to the centre (west 6, then north and south 8; east 10 left out), the go-to aimed at the centre", pass, format!("{:?}; first go-to {:?}", got, aim));
    }
    // 7b. blocks to look at by lowest count, ties to the nearest
    {
        let mut k = Kit::new();
        step(&mut k, 0, (0.5, 0.5), &[], None, act::REST, &mut m);
        step(&mut k, 1, (-0.5, 0.5), &[], Some(&moved), act::REST, &mut m);
        step(&mut k, 2, (0.5, 0.5), &[], Some(&moved), act::REST, &mut m);
        step(&mut k, 3, (-0.5, 0.5), &[], Some(&moved), act::REST, &mut m);
        step(&mut k, 4, (0.25, 0.5), &[], Some(&moved), act::REST, &mut m);
        let s = senses_for(5, (0.25, 0.5), &[]);
        let ls = k.looks(&s, &mut m);
        let got: Vec<((i32, i32), u32, f64)> = ls.iter().map(|l| (l.block, k.block_count(l.block), l.cells)).collect();
        let pass = got == vec![((-1, -1), 0, 8.0), ((0, -1), 0, 8.0), ((-1, 1), 0, 8.0)] && k.block_count((-1, 0)) == 2;
        line("blocks to look at by lowest count: 2 cells into block (0, 0) from its west side, the block west of it held at c 2 and 6 cells off is left out for three of c 0 at 8 cells (by y, then x); those at 10 and 14 cells left out", pass, format!("{:?}", got));
    }
    // 8. a place as a source that refills (19.2): cap, emptied set and cleared, rate, stock
    let food = [(30u64, (7, 7), 1.0, 0.0, false)];
    let ate = outcome(1, [-0.036, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], 180.0, 0.0);
    {
        let away = (5.0 / 8.0, 0.0);
        let mut k = Kit::new();
        let pl = |k: &Kit| k.places[ENERGY][0];
        step(&mut k, 0, (0.0, 0.0), &food, None, act::TAKEIN, &mut m);
        step(&mut k, 1, (0.0, 0.0), &food, Some(&ate), act::TAKEIN, &mut m);
        let open1 = pl(&k).cap;
        step(&mut k, 2, (0.0, 0.0), &food, Some(&ate), act::MOVEON, &mut m);
        step(&mut k, 3, away, &[], Some(&moved), act::MOVEON, &mut m);
        let first = pl(&k);
        step(&mut k, 4, (0.0, 0.0), &food, Some(&moved), act::TAKEIN, &mut m);
        step(&mut k, 5, (0.0, 0.0), &food, Some(&ate), act::MOVEON, &mut m);
        step(&mut k, 6, away, &[], Some(&moved), act::REST, &mut m);
        let second = pl(&k);
        let pass = (open1 - 0.036).abs() < 1e-12 && (first.cap - 0.072).abs() < 1e-12 && first.emptied.is_none() && (first.stock(3) - 0.072).abs() < 1e-12 && (second.cap - 0.072).abs() < 1e-12;
        line("cap: one helping of 0.036 in an open visit gives 0.036; two then leaving past 4 cells 0.072; a later visit of one helping leaves the largest, 0.072; left with food on offer, not emptied, stock = cap", pass, format!("after one helping {:.6}; first visit {:.6} (emptied {:?}, stock {:.6}); after a second visit {:.6}", open1, first.cap, first.emptied, first.stock(3), second.cap));
        // arrive to nothing on offer and leave: emptied at the time of leaving; stock refills at the born rate cap / 60
        step(&mut k, 7, (0.0, 0.0), &[], Some(&moved), act::MOVEON, &mut m);
        step(&mut k, 8, away, &[], Some(&moved), act::REST, &mut m);
        let e = pl(&k);
        let pass = e.emptied == Some(8) && e.rate.is_none() && (e.rate_now() - 0.0012).abs() < 1e-15 && e.stock(8) == 0.0 && (e.stock(38) - 0.036).abs() < 1e-12 && (e.stock(200) - 0.072).abs() < 1e-12 && (e.cap - 0.072).abs() < 1e-12;
        line("emptied: left after a decision within 2 cells with nothing on offer, emptied = the time of leaving (8); born rate cap / 60 = 0.0012; stock 0 at 8, 0.036 at 38, 0.072 (cap) at 200", pass, format!("emptied {:?}; rate {:?}, born {:.6}; stock at 8 {:.6}, at 38 {:.6}, at 200 {:.6}; cap {:.6}", e.emptied, e.rate, e.rate_now(), e.stock(8), e.stock(38), e.stock(200), e.cap));
        // a visit begun at 20 after the emptying at 8 gains 0.036: rate 0.036 / 12 = 0.003; left with food on offer:
        // emptied cleared, stock = cap
        step(&mut k, 20, (0.0, 0.0), &food, Some(&moved), act::TAKEIN, &mut m);
        step(&mut k, 21, (0.0, 0.0), &food, Some(&ate), act::MOVEON, &mut m);
        step(&mut k, 22, away, &[], Some(&moved), act::REST, &mut m);
        let r1 = pl(&k);
        let pass = r1.rate.map_or(false, |r| (r - 0.003).abs() < 1e-15) && r1.emptied.is_none() && (r1.stock(22) - 0.072).abs() < 1e-12;
        line("rate: a visit begun at 20, emptied at 8, gaining 0.036 sets it to 0.036 / 12 = 0.003; left with food on offer, emptied is cleared and stock = cap", pass, format!("rate {:?}; emptied {:?}; stock {:.6}", r1.rate, r1.emptied, r1.stock(22)));
        // emptied again at 24; a visit begun at 30 gaining 0 counts: rate 0.003 + 0.3 (0 - 0.003) = 0.0021
        step(&mut k, 23, (0.0, 0.0), &[], Some(&moved), act::MOVEON, &mut m);
        step(&mut k, 24, away, &[], Some(&moved), act::MOVEON, &mut m);
        step(&mut k, 30, (0.0, 0.0), &[], Some(&moved), act::MOVEON, &mut m);
        step(&mut k, 31, away, &[], Some(&moved), act::REST, &mut m);
        let r2 = pl(&k);
        let pass = r2.rate.map_or(false, |r| (r - 0.0021).abs() < 1e-15) && r2.emptied == Some(31) && (r2.stock(41) - 0.021).abs() < 1e-12;
        line("rate: a visit gaining 0 counts (begun at 30, emptied at 24): 0.003 + 0.3 (0 - 0.003) = 0.0021; emptied 31; stock at 41 is 0.021", pass, format!("rate {:?}; emptied {:?}; stock at 41 {:.6}", r2.rate, r2.emptied, r2.stock(41)));
        // the refill state is saved and loaded
        let mut v = vec![];
        k.save_into(&mut v);
        let k2 = Kit::load_from(&mut Reader::new(&v));
        let mut v2 = vec![];
        k2.save_into(&mut v2);
        let q = k2.places[ENERGY][0];
        let pass = v == v2 && q.rate == r2.rate && q.emptied == r2.emptied && q.cap == r2.cap && q.real && q.vstart == r2.vstart;
        line("save and load carry cap, emptied, rate and the visit", pass, format!("{} bytes, the same after loading and saving again: {}", v.len(), v == v2));
    }
    // 9. a place only noticed has cap 3 x the offer of the thing seen; ybar; the born ybar
    {
        let mut k = Kit::new();
        let s = senses_for(0, (0.0, 0.0), &[(20, (5, 5), 6.0, 0.0, true)]);
        k.begin(&s, None, &mut m);
        let y = k.places[WATER].first().map_or(-1.0, |p| p.cap);
        let st = k.places[WATER].first().map_or(-1.0, |p| p.stock(0));
        let (bw, be, bc) = (k.ybar(WATER, &mut m), k.ybar(ENERGY, &mut m), k.ybar(COLD, &mut m));
        let pass = (y - 0.6).abs() < 1e-12 && (st - 0.6).abs() < 1e-12 && (bw - 0.6).abs() < 1e-12 && be == 0.05 && bc == 0.0;
        line("cap of a place only noticed (a wet untried thing, water offer 0.2) is 0.6, its stock 0.6; ybar water 0.6; with no place, ybar energy 0.05 and cold 0", pass, format!("cap {:.4}; stock {:.4}; ybar water {:.4}, energy {:.4}, cold {:.4}", y, st, bw, be, bc));
    }
    // 9b. the guard on rate samples: a per-minute sample larger in size than 0.004 is not taken (need by need)
    {
        let mut k = Kit::new();
        step(&mut k, 0, (0.0, 0.0), &[], None, act::REST, &mut m);
        step(&mut k, 10, (0.0, 0.0), &[], Some(&outcome(10, [0.05, 0.0, 0.0, -0.03, 0.0, 0.0, 0.0], 0.0, 0.0)), act::MOVEON, &mut m);
        let (e1, t1) = (k.rise_still[ENERGY], k.rise_still[TIRED]);
        step(&mut k, 20, (0.375, 0.0), &[], Some(&outcome(10, [-0.06, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], 0.0, 0.0)), act::REST, &mut m);
        let w1 = k.rise_walk[ENERGY];
        // tiredness is born at -0.002 (section 20): -0.002 + 0.05 (-0.003 + 0.002) = -0.00205
        let pass = e1 == 0.0 && (t1 + 0.00205).abs() < 1e-15 && w1 == 0.0;
        line("rate guard: a 10-minute rest with energy +0.05 (0.005 a minute) is not taken, tiredness -0.03 (-0.003) is: rise_still energy 0, tired -0.00205 (born -0.002); a move with energy -0.06 (-0.006) is not taken", pass, format!("still energy {:.7}, tired {:.7}; walk energy {:.7}", e1, t1, w1));
    }
    // 10. rates over rests and over moves, not over a take-in; pace
    {
        let mut k = Kit::new();
        let at = (3.0 / 8.0, 0.0);
        step(&mut k, 0, (0.0, 0.0), &[], None, act::REST, &mut m);
        step(&mut k, 1, (0.0, 0.0), &[], Some(&outcome(10, [0.01, 0.02, 0.0, 0.0, 0.0, 0.0, 0.0], 0.0, 0.0)), act::MOVEON, &mut m);
        let still = k.rise_still;
        step(&mut k, 11, at, &food, Some(&outcome(6, [0.012, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], 0.0, 0.0)), act::TAKEIN, &mut m);
        let (walk, still2, pace) = (k.rise_walk, k.rise_still, k.pace);
        step(&mut k, 17, at, &food, Some(&ate), act::MOVEON, &mut m);
        let (walk3, still3, pace3) = (k.rise_walk, k.rise_still, k.pace);
        step(&mut k, 18, at, &[], Some(&outcome(2, [0.004, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], 0.0, 0.0)), act::REST, &mut m);
        let pace4 = k.pace;
        let pass_r = (still[ENERGY] - 0.00005).abs() < 1e-15 && (still[WATER] - 0.0001).abs() < 1e-15 && (walk[ENERGY] - 0.0001).abs() < 1e-15 && still2 == still && walk3 == walk && still3 == still;
        line("rates: a 10-minute rest with energy +0.01 gives rise_still 0.00005 (water +0.02: 0.0001); a 6-minute move with +0.012 gives rise_walk 0.0001 and leaves rise_still; a take-in changes neither", pass_r, format!("after the rest: still energy {:.7}, water {:.7}; after the move: walk energy {:.7}, still energy {:.7}; after the take-in: walk {:.7}, still {:.7}", still[ENERGY], still[WATER], walk[ENERGY], still2[ENERGY], walk3[ENERGY], still3[ENERGY]));
        let pass_p = (pace - 1.05).abs() < 1e-12 && pace3 == pace && pace4 == pace;
        line("pace: born 1; a move of 3 cells in 6 minutes takes it to 1.05; a take-in, and a move that ends in the same cell, leave it", pass_p, format!("after the move {:.6}; after the take-in {:.6}; after a move going nowhere {:.6}", pace, pace3, pace4));
        // 11. everything added is saved and loaded
        let mut v = vec![];
        k.save_into(&mut v);
        let k2 = Kit::load_from(&mut Reader::new(&v));
        let mut v2 = vec![];
        k2.save_into(&mut v2);
        let mut v3 = vec![];
        let mut kb = Kit::new();
        step(&mut kb, 0, (0.5, 0.5), &food, None, act::TAKEIN, &mut m);
        step(&mut kb, 1, (1.5, 0.5), &food, Some(&ate), act::REST, &mut m);
        kb.mark_look((4, 4));
        kb.save_into(&mut v3);
        let kb2 = Kit::load_from(&mut Reader::new(&v3));
        let mut v4 = vec![];
        kb2.save_into(&mut v4);
        let pass = v == v2 && v3 == v4 && k2.pace == k.pace && k2.rise_walk == k.rise_walk && kb2.block_count((4, 4)) == 1 && kb2.places[ENERGY].len() == kb.places[ENERGY].len();
        line("save and load carry the round-two state (blocks, places as sources, rates, pace, own place)", pass, format!("{} and {} bytes saved, each the same after loading and saving again: {}", v.len(), v3.len(), v == v2 && v3 == v4));
    }
    // ---- the last rewrite (section 20) ----
    // 12. inborn: lying still rests
    {
        let k = Kit::new();
        let others = (0..NN).all(|n| n == TIRED || k.rise_still[n] == 0.0) && k.rise_walk == [0.0; NN];
        let pass = k.rise_still[TIRED] == -0.002 && others;
        line("inborn: rise_still for tiredness is born -0.002; every other rise_still and rise_walk is born 0", pass, format!("tired {:.4}; the others all 0: {}", k.rise_still[TIRED], others));
    }
    // 13. the known edge: set when an aim ends by getting no nearer, on the side the block lay, at the animal's own place
    {
        let mut k = Kit::new();
        step(&mut k, 0, (0.75, 0.5), &[], None, act::REST, &mut m);
        k.mark_look((1, 0));
        step(&mut k, 1, (0.75, 0.5), &[], Some(&moved), act::REST, &mut m);
        let s = senses_for(1, (0.75, 0.5), &[]);
        let got: Vec<(i32, i32)> = k.looks(&s, &mut m).iter().map(|l| l.block).collect();
        // without the bound the three would be (0, -1), (1, -1), (0, 1): (1, -1) lies wholly beyond x = 0.75
        let pass = k.edge == [None, Some(0.75), None, None] && got == vec![(0, -1), (0, 1), (-1, 0)] && k.beyond_edge((1, -1)) && !k.beyond_edge((0, -1));
        line("known edge: an aim at the block east (1, 0) from own x 0.75 ending no nearer sets the right bound 0.75; the looks then leave out (1, -1), wholly beyond it, and list (0, -1), (0, 1) and (-1, 0) inside it", pass, format!("edge {:?}; looks {:?}", k.edge, got));
        // lying diagonally: the axis with the larger offset (block (1, 1) from (0.75, 0.5): 0.75 east, 1.0 south)
        let mut kd = Kit::new();
        step(&mut kd, 0, (0.75, 0.5), &[], None, act::REST, &mut m);
        kd.mark_look((1, 1));
        step(&mut kd, 1, (0.75, 0.5), &[], Some(&moved), act::REST, &mut m);
        let pass = kd.edge == [None, None, None, Some(0.5)] && kd.beyond_edge((0, 1)) && !kd.beyond_edge((0, 0));
        line("known edge: a block lying diagonally (0.75 east, 1.0 south) bounds the axis with the larger offset: down at own y 0.5; block (0, 1) is then beyond, (0, 0) not", pass, format!("edge {:?}", kd.edge));
        let mut v = vec![];
        k.save_into(&mut v);
        let k2 = Kit::load_from(&mut Reader::new(&v));
        let mut v2 = vec![];
        k2.save_into(&mut v2);
        line("known edge: saved and loaded", v == v2 && k2.edge == k.edge, format!("edge after loading {:?}; {} bytes, the same after loading and saving again: {}", k2.edge, v.len(), v == v2));
    }
    // 14-16. a visit teaches only what was tested
    let place_at_birth = || PlaceMem { x: 0.0, y: 0.0, s: 0.5, near: false, cap: 0.1, real: true, inside: false, vsum: 0.0, vstart: 0, vemptied: None, offered: true, emptied: Some(0), rate: Some(0.002), vtook: false };
    let away = (5.0 / 8.0, 0.0);
    {
        // a source used before (cap 0.1, rate 0.002, emptied at 0), visited from 10 to 12 with water on offer, nothing taken in
        let water = [(40u64, (5, 5), 1.0, 0.0, true)];
        let mut k = Kit::new();
        k.places[WATER].push(place_at_birth());
        step(&mut k, 10, (0.0, 0.0), &water, None, act::REST, &mut m);
        step(&mut k, 11, (0.0, 0.0), &water, Some(&moved), act::REST, &mut m);
        step(&mut k, 12, away, &[], Some(&moved), act::REST, &mut m);
        let p = k.places[WATER][0];
        // a place only noticed (cap 0.6), walked to and rested at with the water on offer, nothing drunk
        let mut kn = Kit::new();
        step(&mut kn, 0, (0.0, 0.0), &[(41, (5, 5), 6.0, 0.0, true)], None, act::MOVEON, &mut m);
        let near = [(41u64, (5, 5), 1.0, 0.0, true)];
        step(&mut kn, 1, (0.625, 0.0), &near, Some(&moved), act::REST, &mut m);
        step(&mut kn, 2, (0.625, 0.0), &near, Some(&moved), act::REST, &mut m);
        step(&mut kn, 3, (0.0, 0.0), &[], Some(&moved), act::REST, &mut m);
        let q = kn.places[WATER][0];
        let pass = (p.cap - 0.1).abs() < 1e-15 && p.rate == Some(0.002) && (q.cap - 0.6).abs() < 1e-12 && !q.real && q.rate.is_none();
        line("a visit with no take-in and water on offer leaves cap and rate alone: a used source keeps cap 0.1 and rate 0.002 (no 0 sample); a place only noticed keeps its noticed cap 0.6", pass, format!("used source: cap {:.4}, rate {:?}; noticed place: cap {:.4}, real {}, rate {:?}", p.cap, p.rate, q.cap, q.real, q.rate));
    }
    {
        // the same source visited from 10 to 12 with nothing on offer: a 0 sample, 0.002 + 0.3 (0 - 0.002) = 0.0014
        let mut k = Kit::new();
        k.places[WATER].push(place_at_birth());
        step(&mut k, 10, (0.0, 0.0), &[], None, act::REST, &mut m);
        step(&mut k, 11, (0.0, 0.0), &[], Some(&moved), act::REST, &mut m);
        step(&mut k, 12, away, &[], Some(&moved), act::REST, &mut m);
        let p = k.places[WATER][0];
        let pass = p.rate.map_or(false, |r| (r - 0.0014).abs() < 1e-15) && (p.cap - 0.1).abs() < 1e-15 && p.emptied == Some(12);
        line("a visit with no take-in and nothing on offer gives a rate sample of 0: 0.002 + 0.3 (0 - 0.002) = 0.0014; cap stays 0.1; emptied at leaving (12)", pass, format!("rate {:?}; cap {:.4}; emptied {:?}", p.rate, p.cap, p.emptied));
    }
    {
        // a place only noticed (cap 0.6); the first take-in there (0.02 of water) replaces the noticed cap
        let mut k = Kit::new();
        step(&mut k, 0, (0.0, 0.0), &[(42, (5, 5), 6.0, 0.0, true)], None, act::MOVEON, &mut m);
        let noticed = k.places[WATER][0].cap;
        let near = [(42u64, (5, 5), 1.0, 0.0, true)];
        step(&mut k, 1, (0.625, 0.0), &near, Some(&moved), act::TAKEIN, &mut m);
        let mut drank = outcome(1, [0.0, -0.02, 0.0, 0.0, 0.0, 0.0, 0.0], 0.0, 0.0);
        drank.water_in = 0.02;
        step(&mut k, 2, (0.625, 0.0), &near, Some(&drank), act::REST, &mut m);
        let mid = k.places[WATER][0];
        step(&mut k, 3, (0.0, 0.0), &[], Some(&moved), act::REST, &mut m);
        let end = k.places[WATER][0];
        let pass = (noticed - 0.6).abs() < 1e-12 && (mid.cap - 0.02).abs() < 1e-12 && mid.real && (end.cap - 0.02).abs() < 1e-12 && k.places[WATER].len() == 1;
        line("the first take-in at a place only noticed replaces the noticed cap (0.6) by the visit's sum (0.02), kept at leaving", pass, format!("noticed {:.4}; after the take-in {:.4} (real {}); after leaving {:.4}; water places {}", noticed, mid.cap, mid.real, end.cap, k.places[WATER].len()));
    }
    // the world, review finding H1: moving a tuft off its patch makes no second tuber; a tuft gone grows back
    {
        let (pass, got) = crate::situations::tuft_move_check();
        line("world: a tuft pushed off its patch keeps its one tuber and the patch grows no second; a patch whose tuft is gone grows a new one with one tuber", pass, got);
    }
    // world A (docs/LOG.md E10)
    {
        let (pass, got) = world_a_calendar_check();
        line("world A calendar: season means 12 / 22 / 10 / 2 at the middle days 17 / 55 / 92 / 135; seasons of days 0, 34, 35, 74, 75, 109, 110, 159 are 0 0 1 1 2 2 3 3; day length 960 at midsummer, 480 at midwinter; the old calendar gives the old formulas on all 60 days", pass, got);
    }
    {
        let (pass, got) = world_a_decay_check();
        line("world A decay: a fruit on the ground is spoiled at 1 day (sweet pulp to rotten pulp) and gone at 5; a kernel gone at 120 days; a stone never", pass, got);
    }
    {
        let (a, _) = crate::judge::judge_a_text("random", "none", 11, 14, 1, true, 3);
        let (b, _) = crate::judge::judge_a_text("random", "none", 11, 14, 4, true, 3);
        line("world A judge (decay on, random mind, worlds 11..14, 3 days): the same text at 1 and 4 threads", a == b, format!("{} and {} bytes, equal {}", a.len(), b.len(), a == b));
    }
    {
        let (pass, got) = world_a_saveload_check();
        line("world A saveload (decay on, 4 random, 4 idlers, 4 grazers, world 11): every mind saved and loaded at day 50 of 100 ends as the unbroken run", pass, got);
    }
    // world A, food by rate (docs/LOG.md E11)
    {
        let (pass, got) = world_a_stand_check();
        line("world A food by rate: every stand bears 10 days in 40 (days 0-39), grows fruit only on days it bears, and each stand fruit is 20 kJ (within 0.1)", pass, got);
    }
    {
        let (pass, got) = food_off_unchanged_check();
        line("food by rate off: earlier results unchanged (state hashes as before step 3: world A step 1 and step 2 with 12 grazers, world 11, 30 days; the small pen, world 1, 5 days)", pass, got);
    }
    {
        let (a, _) = crate::judge::judge_a_food_text("random", "none", 11, 14, 1, true, true, 3);
        let (b, _) = crate::judge::judge_a_food_text("random", "none", 11, 14, 4, true, true, 3);
        line("world A judge with calendar, decay and food by rate (random mind, worlds 11..14, 3 days): the same text at 1 and 4 threads", a == b, format!("{} and {} bytes, equal {}", a.len(), b.len(), a == b));
    }
    // the knower (docs/LOG.md E12)
    {
        let (pass, got) = knower_whatif_check();
        line("knower: its what-if (food freed, damage to itself) for each guarded food agrees with what the act then does (nut with stone, tuft with stone, hive with stick, tree shaken, log struck, flat stone pushed; and a dry nut struck bare, a hive struck bare)", pass, got);
    }
    {
        let (a, _) = crate::judge::judge_a_animals_text("knower", "none", 11, 14, 1, true, true, 3, 12);
        let (b, _) = crate::judge::judge_a_animals_text("knower", "none", 11, 14, 4, true, true, 3, 12);
        line("world A judge, knower (decay on, food by rate, worlds 11..14, 3 days): the same text at 1 and 4 threads", a == b, format!("{} and {} bytes, equal {}", a.len(), b.len(), a == b));
    }
    {
        let (pass, got) = knower_saveload_check();
        line("world A saveload, 12 knowers (decay on, food by rate, world 11): every knower saved and loaded at a minute when one is mid-plan ends as the unbroken run (world and every knower's saved state at day 4)", pass, got);
    }
    // the body's reach (docs/LOG.md E13)
    {
        let (pass, got) = reach_twelve_check();
        line("reach on: an animal standing among 12 things within reach perceives each and is offered strike, push, grip and take-in on each; beyond reach it perceives the 8 nearest", pass, got);
    }
    {
        let (pass, got) = reach_off_unchanged_check();
        line("reach off: earlier world A results unchanged (state hashes recorded before E13: decay on, food by rate, world 11, 10 days, with 12 knowers, 12 thrifty grazers, 12 grazers)", pass, got);
    }
    {
        let (a, _) = crate::judge::judge_a_reach_text("knower", "none", 11, 14, 1, true, true, 3, 12, true, true);
        let (b, _) = crate::judge::judge_a_reach_text("knower", "none", 11, 14, 4, true, true, 3, 12, true, true);
        line("world A judge with calendar, decay, food by rate and reach, knower passing over food another is nearer to (worlds 11..14, 3 days): the same text at 1 and 4 threads", a == b, format!("{} and {} bytes, equal {}", a.len(), b.len(), a == b));
    }
    // the finder (docs/LOG.md E14)
    {
        let (pass, got) = finder_unseen_check();
        line("finder: six fruit 22 cells away (out of sense range) are never chosen nor remembered while they stay out of range; moved to 6 cells away, they are remembered and its next decision walks to one", pass, got);
    }
    {
        let (a, _) = crate::judge::judge_a_reach_text(crate::finder::NAME, "none", 11, 14, 1, true, true, 3, 6, true, false);
        let (b, _) = crate::judge::judge_a_reach_text(crate::finder::NAME, "none", 11, 14, 4, true, true, 3, 6, true, false);
        line("world A judge, 6 finders (calendar, decay, food by rate, reach; worlds 11..14, 3 days): the same text at 1 and 4 threads", a == b, format!("{} and {} bytes, equal {}", a.len(), b.len(), a == b));
    }
    {
        let (pass, got) = finder_saveload_check();
        line("world A saveload, 6 finders (decay, food by rate, reach, world 11): every finder saved and loaded at a minute from day 3 when one is mid-plan ends as the unbroken run (world and every finder's saved state at day 6)", pass, got);
    }
    // docs/LOG.md E15: the look limit, plain readings, tiredness's cost, looks dealt
    {
        let (pass, got) = e15_off_unchanged_check();
        line("E15 settings off (look limit 0, readings old, tiredness free, looks fixed, each set explicitly): world A state hashes as recorded before E15 (6 finders, and 4 random + 4 grazers + 4 knowers; decay, food by rate, reach, world 11, 10 days)", pass, got);
    }
    {
        let (pass, got) = plain_readings_check();
        line("plain readings: a hand-made body reads the six amounts (reserve 2.0 with fat twice the start and an empty gut; water missing, damage, tiredness, cold and fullness as set, unclipped); an animal 4 x B below the old fat target reads exactly as one at it; the old minds are refused", pass, got);
    }
    {
        let (pass, got) = tired_cost_check();
        line("tiredness costs: a fully tired animal's strike energy is 0.7 of a rested one's and its moving minute's activity 1.3 times; off, the two are equal", pass, got);
    }
    {
        let (pass, got) = looks_dealt_check();
        line("looks dealt: worlds 11 and 12 deal different looks, world 11 twice deals the same; each deal is a permutation (the same numbers, as many distinct); off, the table's own looks", pass, got);
    }
    {
        let e = crate::situations::E15::all();
        let (a, _) = crate::judge::judge_a_e15_text(crate::finder::NAME, "none", 11, 14, 1, true, true, 3, 6, true, false, e);
        let (b, _) = crate::judge::judge_a_e15_text(crate::finder::NAME, "none", 11, 14, 4, true, true, 3, 6, true, false, e);
        line("world A judge, 6 finders with every E15 setting on (look limit 120, plain readings, tiredness costs, looks dealt; decay, food by rate, reach; worlds 11..14, 3 days): the same text at 1 and 4 threads", a == b, format!("{} and {} bytes, equal {}", a.len(), b.len(), a == b));
    }
    {
        let (pass, got) = e15_saveload_check();
        line("world A saveload, 6 finders with every E15 setting on (world 11): every finder saved and loaded at a minute from day 3 when one is mid-plan ends as the unbroken run (world and every finder's saved state at day 6)", pass, got);
    }
    // docs/LOG.md E16: the dead, the ledger, a change of the world on a given day, a second start
    {
        let (pass, got) = e16_off_unchanged_check();
        line("E16 settings off (no bodies left, no change, no ledger, year day 0, each set explicitly): world A state hashes as recorded before E16 (6 finders with every E15 setting on; 12 knowers with reach and yield; decay, food by rate, world 11, 10 days)", pass, got);
    }
    {
        let (pass, got) = dead_body_check();
        line("the dead: an animal that dies leaves a thing of flesh on its cell weighing its lean mass plus its fat mass, what it held drops there, the body is not food, and it is gone after 3 days lying (decay on); with the setting off it leaves nothing", pass, got);
    }
    {
        let (pass, got) = ledger_check();
        line("ledger: energy and dry matter close to within one part in a million of what was grown and placed (6 finders, every E15 setting on, bodies left, roots from day 2, one animal killed on day 1; world 11, 4 days), and the kJ taken in agree with the animals' own budgets", pass, got);
    }
    {
        use crate::world::*;
        for kind in [CH_LOOKS, CH_HARM, CH_HARM_STAND, CH_EARLY, CH_MOVE, CH_ROOT] {
            let (pass, got) = change_day_check(kind);
            line(&format!("change {}: the world is as the unchanged one up to the first minute of day 2 (state hash), and the change has happened after it", CHANGE_NAMES[kind as usize]), pass, got);
        }
    }
    {
        let (pass, got) = root_skin_check();
        line("change root: jaw, forelimb, hindlimb and tail, bare and at full strength, each break a root spot's skin (the what-if's depth against the skin), and the strike frees the root; a spot whose root is gone grows a new one 2,880 minutes later", pass, got);
    }
    {
        let mut e = crate::situations::E15::all();
        e.dead = true;
        e.ledger = true;
        e.change = crate::world::CH_ROOT;
        e.change_at = 2;
        let (a, _) = crate::judge::judge_a_e15_text(crate::finder::NAME, "none", 11, 14, 1, true, true, 3, 6, true, false, e);
        let (b, _) = crate::judge::judge_a_e15_text(crate::finder::NAME, "none", 11, 14, 4, true, true, 3, 6, true, false, e);
        line("world A judge, 6 finders with every E15 setting on, bodies left, the ledger and roots from day 2 (worlds 11..14, 3 days): the same text at 1 and 4 threads", a == b, format!("{} and {} bytes, equal {}", a.len(), b.len(), a == b));
    }
    {
        let (pass, got) = change_saveload_check();
        line("world A saveload across a change: 6 finders, every E15 setting on, stands moved on day 4 (world 11): every finder saved and loaded at a minute of day 3 when one is mid-plan, run past day 4, ends as the unbroken run (world and every finder's saved state at day 6)", pass, got);
    }
    {
        let (pass, got) = start_day_check();
        line("a second start: from year day 55 the run's first day is midsummer, run day 55 the hard season's first and run day 105 the next spring's first", pass, got);
    }
    // docs/LOG.md E17: the measures and measure 2's harness
    {
        let (pass, got) = measures_hand_check();
        line("measure 3, the hand-made case: two animals each grip a stone, strike a nut with it, let go and eat the kernel, five times: exactly the grip, the strike and the take-in ways hold; with every act's damage taken as 0.03 none holds", pass, got);
    }
    {
        let (pass, got) = freeze_check();
        line("measure 2's harness: a kit mind that counts its decisions while learning stops changing from the first minute of the freeze day (and changed before it)", pass, got);
    }
    {
        let (pass, got) = measures_read_only_check();
        line("the measures only read: world A (4 random, 4 grazers, 4 knowers, every E15 setting on, world 11, 5 days) hashes the same with the measures on, off, and with a freeze on day 2", pass, got);
    }
    {
        let e = crate::situations::E15::all();
        let mo = crate::judge::Meas { on: true, freeze_at: None, reborn_at: None, hold_at: None, window: None, ..Default::default() };
        let (a, _, da) = crate::judge::judge_a_m_text("random", "none", 11, 14, 1, true, true, 3, 12, true, false, e, &crate::judge::A_MARKS, mo);
        let (b, _, db) = crate::judge::judge_a_m_text("random", "none", 11, 14, 4, true, true, 3, 12, true, false, e, &crate::judge::A_MARKS, mo);
        line("world A judge with the measures, 12 random (every E15 setting on; worlds 11..14, 3 days): the same text and diary at 1 and 4 threads", a == b && da == db && a.contains("MEASURES"), format!("{} and {} bytes, diary {} and {} bytes, equal {}", a.len(), b.len(), da.len(), db.len(), a == b && da == db));
    }
    // docs/LOG.md K6: the per-animal rows
    {
        let (pass, got) = crate::animals::sums_check();
        line("the per-animal rows (judge --animals-out; world A, 12 random, worlds 11..12, 45 days): the text is the same with and without them, the day rows sum to the block rows, and the block rows sum to the judge's own block lines (kJ eaten and minutes per animal-day)", pass, got);
    }
    // docs/research/33, brief 1: the decision print
    {
        let (pass, got) = crate::decisions::check();
        line("the decision print (judge --decisions-out; world A, 3 grazers, worlds 11..12, 6 days): the judge's text and the per-animal rows are the same with it on, every decision has its option rows and its result row, and the table adds up to the result rows", pass, got);
    }
    // review four: contract 2, the inborn list, rebirth, measure 3 mended
    {
        let (pass, got) = contract_senses_check();
        line("contract 2, items 1, 2 and 7: the clock reads 0, readings have 8 places and inner senses 12 (spares 0), every row 24 places (review five A2) with the watching block, and a part carries no sort number; contract 1 as before", pass, got);
    }
    {
        let (pass, got) = weight_known_check();
        line("contract 2, item 2: a thing's weight is unknown until this animal's grip takes hold of it or its push moves it (a failed grip or push leaves it unknown), its edge and end area until it touches it; what a part holds is all known; places 14 to 23 unknown", pass, got);
    }
    {
        let (pass, got) = watch_check();
        line("contract 2, item 3: with watching on, A's row of B names the act B began (a strike), A's token for what it struck and the row of what B's striking part holds; with watching off, and on every row of a thing, the block reads unknown", pass, got);
    }
    {
        let (pass, got) = appetite3_check();
        line("contract 3: place 6 of the readings is the body's fat target less its fat and gut energy, over the founder's sum (not clipped): 10,000 kJ under the target +10,000/unit, at it 0, 10,000 over -10,000/unit (to 1e-9); 0 under contract 2 and under contract 3 with --contract-off appetite; the fat clock runs early under it", pass, got);
    }
    {
        let (pass, got) = reserve2_check();
        line("contract 2, item 4: the reserve reading is fat, gut and lean above the death line over a founder's start: a founder reads 1, a body with no fat and lean above the line reads above 0", pass, got);
    }
    {
        let (pass, got) = tie_token_check();
        line("contract 2, item 5: things at equal distance are listed by the perceiver's token, not their number in the world", pass, got);
    }
    {
        let (pass, got) = inborn_check();
        line("item 6: a mind given an inborn list gives the same list back (also after save and load); the judge's hand-over reaches every animal", pass, got);
    }
    {
        let (pass, got) = refusal_check();
        line("contract 2, item 8: a mind that asks for the whole world or the truth is refused under its own name unless it is one of the measuring tools (knower, finder, idler, grazer, thrifty)", pass, got);
    }
    {
        let (pass, got) = fingerprint_check();
        line("contract 2, item 9: two world A runs differing only in one brain's saved state, or in one patch's timer, have different fingerprints; under contract 1 the same", pass, got);
    }
    {
        let (pass, got) = reborn_check();
        line("item 10, --reborn-at: at the first minute of the day every living animal's mind is made afresh by name with its inborn list, and its first decision is given no outcome", pass, got);
    }
    {
        let (pass, got) = measures_parts_check();
        line("item 11, measure 3: the two forelimbs count as one part, the two hindlimbs as one, and a take-in leaves out what the part holds", pass, got);
    }
    {
        let (pass, got) = measures_grip_eat_check();
        line("item 11, measure 3: a grip followed by eating the gripped thing does not pay the grip (two animals, five kernels each: only the take-in holds)", pass, got);
    }
    {
        let (pass, got) = crate::measures::rules_check();
        line("item 11, measure 3: a way holds for an animal at 5 paid acts and 1% of its energy, in the world at 2 animals; the diary notes a way that has not paid for 30 days", pass, got);
    }
    // review five: the contract's mends, the hold, the inborn cap
    {
        let (pass, got) = share_check();
        line("review five A2: after an act a brain is told how far it went as a share of what was needed (a strike's depth over the thickness, a push's or grip's force over what moves or lifts the thing, 0 out of reach, unknown otherwise), cut short 0 and four spare places unknown; contract 1 unknown", pass, got);
    }
    {
        let (pass, got) = touch_reach_check();
        line("review five A5 item 2: under contract 2 a strike that cannot reach a thing leaves its hardness and edge unknown; under contract 1 any act made on it makes them known", pass, got);
    }
    {
        let (pass, got) = watch_block_check();
        line("review five A1: with watching on, A's row of B shows B's take-in of a kernel after the kernel is gone (A's token, the kernel's row as it was, fed, changed, minutes since), B's strike on A as aimed at me, still shown while B rests and gone 60 minutes after, which parts hold something; with watching off unknown", pass, got);
    }
    {
        let (pass, got) = door_check();
        line("review five A4: under contract 2 a mind that says no to the truth door before the run and yes at a decision is stopped, by the name it was made under; under contract 1 it runs", pass, got);
    }
    {
        let (pass, got) = inborn_cap_check();
        line("review five B5: the judge refuses an inborn list of more than 64 numbers; --inborn-shuffle hands it over in an order set by the seed alone", pass, got);
    }
    {
        let (pass, got) = hold_check();
        line("review five B4, --hold-at 1 (any world): each counting mind's count at the end of every day from day 1 is its count saved at the first minute of day 1 plus that day's decisions", pass, got);
    }
    {
        let mut e = crate::situations::E15::all();
        e.contract2 = true;
        e.watch = true;
        let mo = crate::judge::Meas { on: true, freeze_at: None, reborn_at: Some(2), hold_at: None, window: None, ..Default::default() };
        let inb = [1.0, 2.0];
        let (a, _, da) = crate::judge::judge_a_c_text(crate::finder::NAME, "none", 11, 14, 1, true, true, 3, 6, true, false, e, &crate::judge::A_MARKS, mo, &inb);
        let (b, _, db) = crate::judge::judge_a_c_text(crate::finder::NAME, "none", 11, 14, 4, true, true, 3, 6, true, false, e, &crate::judge::A_MARKS, mo, &inb);
        line("world A judge, 6 finders under contract 2 with watching on, the measures, minds made afresh on day 2 and an inborn list (every E15 setting on; worlds 11..14, 3 days): the same text and diary at 1 and 4 threads", a == b && da == db && a.contains("contract 2"), format!("{} and {} bytes, diary {} and {} bytes, equal {}", a.len(), b.len(), da.len(), db.len(), a == b && da == db));
    }
    // docs/LOG.md E18 to E20: the fat limit, sizes dealt, the ground dealt
    {
        let (pass, got) = e18_off_unchanged_check();
        line("E18 to E20 off: world A (6 finders, every E15 setting on, world 11, 3 days) hashes as recorded before they were built, left off and set off explicitly; sizes dealt and ground dealt each change it", pass, got);
    }
    {
        let (pass, got) = fat_limit_check();
        line("E18 fat limit 0.2: a body fed all it holds reaches 0.2 x full lean x 33,500 kJ and never passes it; in world A every animal's limit is that and no fat passes it in 5 days", pass, got);
    }
    {
        let (pass, got) = sizes_dealt_check();
        line("E19 sizes dealt: two worlds give a kind different factors, two things of a kind differ, lengths go by the square root of the weight, a kernel by its nut's factor, and the ledger closes over 4 days of 6 finders", pass, got);
    }
    {
        let (pass, got) = ground_dealt_check();
        line("E20 ground dealt: worlds 11..20 have two ponds of 60 cells wholly on the ground at least 30 cells apart, worlds 11 and 12 differ, and every founder starts within 48 m of its pond", pass, got);
    }
    {
        let mut e = crate::situations::E15::all();
        e.ledger = true;
        e.fat_limit = 0.2;
        e.sizes = true;
        e.ground = true;
        let mo = crate::judge::Meas { on: true, freeze_at: None, reborn_at: None, hold_at: None, window: None, ..Default::default() };
        let (a, _, da) = crate::judge::judge_a_m_text(crate::finder::NAME, "none", 11, 14, 1, true, true, 3, 6, true, false, e, &crate::judge::A_MARKS, mo);
        let (b, _, db) = crate::judge::judge_a_m_text(crate::finder::NAME, "none", 11, 14, 4, true, true, 3, 6, true, false, e, &crate::judge::A_MARKS, mo);
        line("world A judge, 6 finders with the fat limit 0.2, sizes and the ground dealt, the ledger and the measures (worlds 11..14, 3 days): the same text and diary at 1 and 4 threads", a == b && da == db, format!("{} and {} bytes, diary {} and {} bytes, equal {}", a.len(), b.len(), da.len(), db.len(), a == b && da == db));
    }
    // docs/LOG.md E24 and E25: the supply held and shape dealt
    {
        let (pass, got) = shape_check();
        line("E25 shape dealt (sizes fixed): every made thing keeps its kind's length, thickness and weight and has a width of 0.72 to 1.375 times its kind's; kinds differ; hives and tree fruit hang at a dealt height (0.8 to 1.25 times); with sizes dealt, the supply held and shape dealt the ledger closes over 4 days of 6 finders", pass, got);
    }
    // docs/LOG.md E23, E26: the sleeper
    {
        let (pass, got) = sleeper_check();
        line("E26 sleeper: in the exam world, sleepers started on a summer day (year day 50) walk and eat on it; sleepers lying down on a hard-season day (year day 120) do not walk; sleepers started on year day 70 walk on it and on the autumn day 77; sleepers lying down on year day 120 with a water need of 0.7 walk, drink and end the day with the need below 0.5", pass, got);
    }
    // review six: the registry, the newborn copy, the inborn grid, the sleeper by name, the table animal, the told switch
    {
        let (pass, got) = reborn_made_check();
        line("review six A2, --reborn-at: a mind made as random that calls itself still is made afresh as random (the name it was made under)", pass, got);
    }
    {
        let (pass, got) = inborn_grid_check();
        line("review six: the judge rounds each inborn number to the nearest multiple of 1/256 (halves away from zero) and holds it within -8 and 8; --inborn-zero hands over zeros of the same length; --inborn-scale multiplies before the rounding; a list holding NaN is refused", pass, got);
    }
    {
        let (pass, got) = sleeper_named_check();
        line("review six: the sleeper is a named tool: made and loaded by name, on the tools list, allowed with plain readings and under contract 2; admit's sleepers are made as sleeper", pass, got);
    }
    {
        let (pass, got) = table_animal_check();
        line("E27 table animal: made by name, asks for no truth, allowed with plain readings and under contract 2, gives back and saves its inborn list; a row is in a box only when every bounded place lies within (E30: in the food box a hardness not yet known counts as inside); a thing whose take-in gave nothing is not tried again (E30); in the exam world with an all-zeros list it walks by day, eats nothing and never lies down", pass, got);
    }
    {
        let (pass, got) = cut_short_check();
        line("E29 item 4: under contract 2 a go-to that reaches its cell, a rest and a move on in the open are told cut short 0; a go-to aimed off the ground, and an approach whose thing is taken away before it arrives, are told 1; under contract 1 always 0", pass, got);
    }
    {
        let (pass, got) = told_check();
        line("E28 --told: with the change harm on day 1, the finder told old judges a sweet pulp take-in harmless and the finder told new judges it harmful; with no change, told old changes nothing the finder reads", pass, got);
    }
    {
        let (pass, got) = repoint_check();
        line("re-check of review six: a tool's name cannot be re-pointed: a registry (as brains.rs) that makes a truth-asking mind under the name finder is not asked for that name (the real finder is made), and the same mind made under a name of its own is refused the truth though it calls itself finder", pass, got);
    }
    {
        let (pass, got) = handin_forms_check();
        line("second re-check of review six: the hand-in check refuses in a new file super::super::world::World, a spaced crate ::world, include! (and include_str!), #[path], self::, extern crate and an alias of crate; and (third re-check) the reviewer's #[cfg_attr(all(), path = \"../world.rs\")] mod w;, any cfg_attr, any attribute with path in it and any mod line; and (fourth re-check) std::fs, std::process, any std::, core:: or alloc:: not into cmp, mem, fmt, vec, ops, iter or convert, unsafe, extern, env! and option_env!; it lets crate::boundary, pub(crate) and the same text in quotes and comments pass; a new file outside pen/src passes only as a document", pass, got);
    }
    {
        let (pass, got) = resave_check();
        line("second re-check of review six: with --resave on a brain that flags 'I was loaded' sees the flag set on the first morning both as it is (--resave-at) and held (--hold-at); without it neither does on that morning (the hold first loads the next morning) and as it is never does", pass, got);
    }
    {
        let (pass, got) = harm_instance_check();
        line("E33 result: --change harm --change-seed N draws the food made harmful from the three foods with the most take-ins in the 20 days before (all animals, ties by name), leaving out foods that already harm; the same seed draws the same, two seeds can draw different foods; (E39, E40) the harm per gram is 0.05 over the drawn food's mean grams per take-in in those 20 days; without a seed harm is the fixed swap (bitter pulp's per gram)", pass, got);
    }
    {
        let (pass, got) = harm_bite_check();
        line("E39, E40: with --change harm --change-seed N a take-in of the drawn food at its mean weight over the 20 days before does 0.05 damage, through the world's own take-in; with --change none the same mean is worked out and the food stays harmless", pass, got);
    }
    {
        let (pass, got) = reasons_made_check();
        line("E39 (Agent A's pages): the reasons check reloads a brain under the name it was made under, not the name it gives itself: a mind made as still that calls itself kit-alias is checked without a stop", pass, got);
    }
    {
        let (pass, got) = draw_unchanged_check();
        line("third re-check: with --change none --change-seed N the draw is made on the change day and names the same food as with --change harm in one world, changing nothing (state hash the next day as without --change-seed; the food stays harmless); learn-check (version 3.1) counts a world at E >= 10 per animal and passes it when F's share of the food take-ins changed is at most a tenth of unchanged, the other foods changed at least half of unchanged and the animal-days at least 0.9 of unchanged; its verdict is PASS at 8 or more counting and five sixths of those passed", pass, got);
    }
    {
        let (pass, got) = draw_world_check();
        line("fifth re-check: the harm draw mixes in the world's seed; one change seed lands on different places among three candidates across worlds 11..34", pass, got);
    }
    {
        let (pass, got) = learner_variants_check();
        line("fifth re-check: finder-learns-slow corrects a material only at its third take-in that turned out otherwise; finder-learns-wide marks with a food corrected to harmful the one other food nearest its look", pass, got);
    }
    {
        let (pass, got) = majority_check();
        line("fifth re-check: finder-majority, once a take-in has hurt it (a saved bit), never takes in a thing of the most common look among the food things in view; otherwise it is the finder", pass, got);
    }
    {
        let (pass, got) = flinch_check();
        line("fourth re-check: finder-flinch, a tool, is the finder plus one rule: with the damage reading above 0.05 it rests, with it at or below 0.05 it chooses as the finder; it saves what the finder saves", pass, got);
    }
    {
        let (pass, got) = finder_learns_check();
        line("E31 finder-learns: a tool, saves and loads its copy; with --change harm on day 1 it takes a harmful bite of sweet pulp at most once per animal as it is and at most once per animal a day while held (--hold-at 1); --told old changes nothing it does", pass, got);
    }
    out
}

/// The second re-check: the refused forms, with the reviewer's examples.
fn handin_forms_check() -> (bool, String) {
    use crate::handin::{is_document, refused_forms};
    let cases: [(&str, bool); 29] = [
        // the fourth re-check: std::, core::, alloc:: only into cmp, mem, fmt, vec, ops, iter, convert; no unsafe,
        // extern, env!, option_env!
        ("let t = std::fs::read_to_string(\"x\");", true),
        ("use std::process::Command;", true),
        ("const H: &str = env!(\"HOME\");", true),
        ("const H: Option<&str> = option_env!(\"HOME\");", true),
        ("use std::{fs, cmp};", true),
        ("let p = core::ptr::null::<u8>();", true),
        ("fn f() { unsafe { } }", true),
        ("extern \"C\" { fn abs(x: i32) -> i32; }", true),
        ("use std::cmp::Ordering; use core::mem::swap; let v: std::vec::Vec<u8> = vec![];", false),
        ("use std :: iter :: once; let e = environment(); let s = \"std::fs\";", false),
        // the third re-check: the reviewer's cfg_attr, any attribute with path in it, any mod line
        ("#[cfg_attr(all(), path = \"../world.rs\")] mod w;", true),
        ("#[cfg_attr(test, derive(Debug))]\nstruct S;", true),
        ("#[doc(alias = \"x\")] #[some_path_tool]\nfn f() {}", true),
        ("mod inner { pub fn f() {} }", true),
        ("#[derive(Clone, Debug)]\nstruct S { path_len: u8 }", false),
        ("use super::super::world::World;", true),
        ("use crate ::world::World;", true),
        ("const T: &str = include!(\"../world.rs\");", true),
        ("const T: &str = include_str!(\"x.txt\");", true),
        ("#[path = \"../world.rs\"]\nmod w;", true),
        ("use self::inner::X;", true),
        ("extern crate core;", true),
        ("use crate as c;", true),
        ("use crate::{boundary::Mind, world::World};", true),
        ("use crate::boundary::*;\nuse crate :: boundary::Mind;", false),
        ("pub(crate) fn f() {}", false),
        ("let s = \"super::super::world crate::world include!\"; // super::world\n/* crate::world #[path] */ let c = '\"';", false),
        ("let r = r#\"crate::world \"#; fn f<'a>(x: &'a u8) {}", false),
        ("impl Foo { fn new() -> Self { Self::default() } }", false),
    ];
    let mut got = vec![];
    let mut pass = true;
    for (text, refused) in cases.iter() {
        let f = refused_forms(text);
        pass &= f.is_empty() != *refused;
        got.push(format!("{}: {:?}", if f.is_empty() { "passes" } else { "refused" }, f.iter().map(|x| x.1.clone()).collect::<Vec<_>>()));
    }
    let docs = is_document("docs/notes.md") && is_document("pen/README.txt") && !is_document("pen/build.rs") && !is_document("tools/x.sh");
    pass &= docs;
    (pass, format!("{}; documents {}", got.join(" | "), docs))
}

pub const LOADFLAG: &str = "kit-loadflag";

/// The second re-check (kit only): a brain that flags "I was loaded" (its `load` sets the flag; made, it is clear). It
/// rests.
pub struct LoadFlag {
    pub loaded: bool,
}
impl Mind for LoadFlag {
    fn name(&self) -> &'static str {
        LOADFLAG
    }
    fn decide(&mut self, s: &Senses, _last: Option<&Outcome>, _d: &Draws, _m: &mut Meter) -> Choice {
        Choice { which: Which::Option(s.options.iter().position(|o| o.act == act::REST).unwrap_or(0)), cause: Cause { need: None, kind: 4, strength: 0.0 } }
    }
    fn save(&self) -> Vec<u8> {
        let mut v = header(LOADFLAG);
        v.push(self.loaded as u8);
        v
    }
    fn load(_b: &[u8]) -> Self {
        LoadFlag { loaded: true }
    }
    fn size_bytes(&self) -> usize {
        1
    }
}

/// The second re-check: with `--resave on` both arms load every morning.
fn resave_check() -> (bool, String) {
    use crate::world::*;
    // (held, resave): the flag of each animal at noon of day 1 (the arms begin on day 1)
    let run = |held: bool, resave: bool| -> Vec<bool> {
        let mut w = c2_bare(2, false);
        for &(x, y) in [(10, 10), (40, 40)].iter() {
            let ci = w.add_creature(x, y);
            w.creatures[ci].brain = Some(Box::new(Brain::new(make(LOADFLAG).unwrap(), (x, y))));
        }
        if held {
            w.hold_at = Some(1);
        }
        if resave {
            w.resave_from = Some(1);
        }
        while w.tick < DAY + DAY / 2 {
            w.tick();
        }
        w.creatures.iter().map(|c| c.brain.as_ref().map_or(false, |b| b.mind.save().last() == Some(&1))).collect()
    };
    let (asis_r, held_r, asis, held) = (run(false, true), run(true, true), run(false, false), run(true, false));
    // without resave the hold only saves on its own day: the held flag shows from day 2
    let pass = asis_r.iter().all(|&f| f) && held_r.iter().all(|&f| f) && asis.iter().all(|&f| !f);
    (pass, format!("flag at noon of day 1: resave on, as it is {:?}, held {:?}; resave off, as it is {:?}, held {:?}", asis_r, held_r, asis, held))
}

/// The third re-check: with --change none --change-seed N the draw is made at the same minute and names the same food
/// as with --change harm in the same world; it changes nothing (the world's state hash a day later equals the one
/// without --change-seed) and the food stays harmless; and learn-check reads two such reports.
fn draw_unchanged_check() -> (bool, String) {
    use crate::world::*;
    let run = |change: u8, seed: Option<u64>| -> (Option<&'static str>, Vec<(&'static str, u64)>, u64, f64) {
        let mut e = crate::admit::exam();
        e.look_limit = 120;
        e.change = change;
        e.change_at = 21;
        e.change_seed = seed;
        let mut w = crate::situations::world_a_e15(11, crate::finder::NAME, true, true, 4, true, true, e);
        while w.tick < 22 * DAY {
            w.tick();
        }
        let drawn = w.change_drawn.map(|m| w.tables.mats[m].name);
        let h = w.change_drawn.map_or(-1.0, |m| w.tables.mats[m].harm);
        (drawn, w.change_candidates.iter().map(|&(m, k)| (w.tables.mats[m].name, k)).collect(), w.state_hash(), h)
    };
    let (dh, ch, _, hh) = run(CH_HARM, Some(4));
    let (dn, cn, hash_n, hn) = run(CH_NONE, Some(4));
    let (dz, _, hash_z, _) = run(CH_NONE, None);
    // learn-check (version 3.1) on made-up reports, 8 animals, T unchanged 1600 (200 per animal), E 800 unless said:
    // world 1 leaves F and eats the rest (H 8 of T 1440: passes); world 2 eats less of everything (H 320 of T 640: share
    // unchanged, fails); world 3 E 72 (9 per animal: does not count); world 4 leaves F and eats almost nothing else
    // (others 320 against 800: fails); world 5 leaves F but lives 359 animal-days of 400 (fails); world 6 share exactly a
    // tenth (H 22 of T 440, 0.05 against 0.5) and others 418 against 800 (passes)
    let head = "item 2, run days 211 to 260: per world: ...\n";
    let row = |s: u32, f: u64, ad: f64, t: u64| format!("    item2 {}\ta 9\tcomb\t{}\t{:.3}\t{:.3}\t{}\t{:.3}\n", s, f, f as f64 / 8.0, ad, t, t as f64 / 8.0);
    let u = format!("judge, world A: mind m; no change, but ...\n{}{}{}{}{}{}{}", head, row(1, 800, 400.0, 1600), row(2, 800, 400.0, 1600), row(3, 72, 400.0, 1600), row(4, 800, 400.0, 1600), row(5, 800, 400.0, 1600), row(6, 800, 400.0, 1600));
    let c = format!("judge, world A: mind m; change harm on day 200\n{}{}{}{}{}{}{}", head, row(1, 8, 400.0, 1440), row(2, 320, 400.0, 640), row(3, 0, 400.0, 1600), row(4, 0, 400.0, 320), row(5, 0, 359.0, 1600), row(6, 22, 400.0, 440));
    let lc = crate::judge::learn_check_text(&[(u.clone(), c.clone())]).unwrap_or_else(|e| e);
    let yn: Vec<String> = lc.lines().filter(|l| l.trim_start().starts_with("learn ")).map(|l| l.split('\t').skip(12).take(2).collect::<Vec<_>>().join(" ")).collect();
    // the fifth re-check: the three ratios printed, and another line tried from the same files (others 0.35: world 4's
    // 320 against 800 is 0.4 and now passes)
    let ratios: Vec<String> = lc.lines().filter(|l| l.trim_start().starts_with("learn ")).map(|l| l.split('\t').skip(14).collect::<Vec<_>>().join(" ")).collect();
    let lc35 = crate::judge::learn_check_lines(&[(u.clone(), c.clone())], [(1, 10), crate::judge::line_fraction("0.35").unwrap_or((0, 1)), (9, 10)]).unwrap_or_else(|e| e);
    let ratios_ok = ratios.get(0).map_or(false, |r| r == "0.0111 1.7900 1.0000") && ratios.get(3).map_or(false, |r| r == "0.0000 0.4000 1.0000") && lc35.contains("worlds passed 3 of 6");
    // two pairs give twelve worlds, ten counting, four passed: FAIL; the verdict's line: at least 8 counting and five
    // sixths of them passed
    let lc2 = crate::judge::learn_check_text(&[(u.clone(), c.clone()), (u, c)]).unwrap_or_else(|e| e);
    let verdicts = [(8, 7), (8, 6), (7, 7), (12, 10), (12, 9), (10, 9)].map(|(k, p)| crate::judge::learn_verdict(k, p));
    let lc_ok = yn == ["yes yes", "yes no", "no no", "yes no", "yes no", "yes yes"]
        && lc.contains("worlds that count 5 of 6; worlds passed 2 of 6; FAIL")
        && lc2.contains("worlds that count 10 of 12; worlds passed 4 of 12; FAIL")
        && verdicts == [true, false, false, true, false, true]
        && ratios_ok;
    // the draw takes the place harm_position gives for this world (seed 4, world 11)
    let place_ok = dh.map_or(false, |d| ch.get(crate::world::harm_position(4, 11, ch.len())).map(|x| x.0) == Some(d));
    let pass = dh.is_some() && dh == dn && ch == cn && !cn.is_empty() && hn == 0.0 && hh > 0.0 && hash_n == hash_z && dz.is_none() && lc_ok && place_ok;
    (pass, format!("world 11, day 21, seed 4: drawn with the change {:?}, without {:?}; candidates {:?} / {:?}; the drawn food's harm per gram on day 22 with the change {}, without {}; state hash on day 22 without the change, with and without --change-seed {:016x} {:016x}; learn-check on made-up reports (counts, passes): {:?}; verdicts for (counting, passed) (8,7) (8,6) (7,7) (12,10) (12,9) (10,9): {:?}; ratios of worlds 1 to 6 {:?}; others line 0.35 passes 3 of 6 {}; drawn at the place harm_position gives {}", dh, dn, ch, cn, hh, hn, hash_n, hash_z, yn, verdicts, ratios, lc35.contains("worlds passed 3 of 6"), place_ok))
}

/// docs/LOG.md E39: a take-in of the drawn food at its mean weight does `HARM_BITE` damage, through `meet::resolve`.
fn harm_bite_check() -> (bool, String) {
    use crate::world::*;
    let run = |change: u8| -> (Option<&'static str>, f64, f64, f64, f64) {
        let mut e = crate::admit::exam();
        e.look_limit = 120;
        e.change = change;
        e.change_at = 21;
        e.change_seed = Some(1);
        let mut w = crate::situations::world_a_e15(11, crate::finder::NAME, true, true, 4, true, true, e);
        while w.tick < 21 * DAY + 1 {
            w.tick();
        }
        let f = match w.change_drawn {
            Some(f) => f,
            None => return (None, 0.0, 0.0, -1.0, -1.0),
        };
        let (mean, hg, harm_now) = (w.change_mean_g, w.change_harm_g, w.tables.mats[f].harm);
        // a free thing of F, made the mean weight, taken in by a living animal with an empty gut
        let ci = w.creatures.iter().position(|c| c.alive);
        let mut id = w.things.iter().position(|t| t.mat == f && t.place == crate::things::Place::Ground && !t.attached && !t.fixed && t.payload <= 0.0);
        // none lying free (a grub lives under its stone): one is made from its kind at the animal's cell
        if id.is_none() {
            if let (Some(p), Some(ci)) = (w.protos.iter().position(|t| t.mat == f && t.payload <= 0.0 && t.birth.is_none()), ci) {
                let (x, y) = (w.creatures[ci].x, w.creatures[ci].y);
                id = Some(w.spawn(p, x, y) as usize);
            }
        }
        let dmg = match (id, ci) {
            (Some(id), Some(ci)) => {
                let t = &mut w.things[id];
                t.weight = mean / 1000.0;
                t.height = 0.0;
                t.wid = 0.0;
                w.creatures[ci].body.g = 0.0;
                let jaw = w.creatures[ci].parts.iter().position(|p| p.lined).unwrap();
                w.creatures[ci].held[jaw] = None;
                let d0 = w.creatures[ci].damage;
                let o = crate::meet::resolve(&mut w, ci, &crate::mind::Opt { act: act::TAKEIN, part: jaw as u8, mark: 0, target: crate::mind::Target::Thing(id as u32) });
                if o.ate {
                    w.creatures[ci].damage - d0
                } else {
                    -1.0
                }
            }
            _ => -1.0,
        };
        (Some(w.tables.mats[f].name), mean, hg, harm_now, dmg)
    };
    let (fh, mh, hh, nowh, dh) = run(CH_HARM);
    let (fn_, mn, hn, nown, _) = run(CH_NONE);
    let pass = fh.is_some() && fh == fn_ && mh > 0.0 && mh == mn && hh == hn && (hh * mh - HARM_BITE).abs() < 1e-12 && nowh == hh && (dh - HARM_BITE).abs() < 1e-9 && nown == 0.0;
    (pass, format!("world 11, change on day 21, seed 1: with the change {:?}, mean {:.4} g per take-in, harm per gram set {:.6} (on the material {:.6}); a take-in of {:.4} g did {:.9} damage; with --change none {:?}, mean {:.4} g, worked out {:.6}, harm on the material {}", fh, mh, hh, nowh, mh, dh, fn_, mn, hn, nown))
}

/// Agent A's pages: the reasons check reloads a brain under the name it was made under (kit only): rests as `Still`,
/// saves what `Still` saves, names a need as its cause (so the check loads a copy) and calls itself a name nothing
/// registers.
struct Alias;
impl Mind for Alias {
    fn name(&self) -> &'static str {
        "kit-alias"
    }
    fn decide(&mut self, s: &Senses, _last: Option<&Outcome>, _d: &Draws, _m: &mut Meter) -> Choice {
        Choice { which: Which::Option(s.options.iter().position(|o| o.act == act::REST).unwrap_or(0)), cause: Cause { need: Some(0), kind: 0, strength: 1.0 } }
    }
    fn save(&self) -> Vec<u8> {
        Still.save()
    }
    fn load(_b: &[u8]) -> Self {
        Alias
    }
    fn size_bytes(&self) -> usize {
        0
    }
}

fn reasons_made_check() -> (bool, String) {
    use crate::world::*;
    let mut w = c2_bare(2, false);
    w.t14 = true;
    let ci = w.add_creature(10, 10);
    w.creatures[ci].brain = Some(Box::new(Brain::made_as(Box::new(Alias), (10, 10), "still")));
    while w.tick < 3 * DAY && w.creatures[ci].brain.as_ref().map_or(0, |b| b.t14_n) < 3 {
        w.tick();
    }
    let b = w.creatures[ci].brain.as_ref().unwrap();
    let pass = b.t14_n >= 3 && b.mind.name() == "kit-alias";
    (pass, format!("made as still, calling itself {}; decisions {}; reasons-check copies loaded and asked {} (differed {}), by minute {}", b.mind.name(), b.decisions, b.t14_n, b.t14_differ, w.tick))
}

/// The second re-check: harm's drawn instance.
fn harm_instance_check() -> (bool, String) {
    use crate::world::*;
    type Got = (Option<&'static str>, Vec<(&'static str, u64)>, Vec<(&'static str, u64, f64)>, Vec<(&'static str, u64)>, f64, f64, bool);
    let run = |seed: Option<u64>| -> Got {
        let mut e = crate::admit::exam();
        e.look_limit = 120;
        e.change = CH_HARM;
        e.change_at = 21;
        e.change_seed = seed;
        let mut w = crate::situations::world_a_e15(11, crate::finder::NAME, true, true, 4, true, true, e);
        while w.tick < 21 * DAY + 1 {
            w.tick();
        }
        // every food taken in on days 1-20 with its take-ins and its harm per gram as it was before the change, worked
        // out here; the expected candidates: the harmless ones, most take-ins first, ties by name, the first three
        let mut all: Vec<(&'static str, u64, f64)> = vec![];
        for c in w.creatures.iter() {
            for d in 1..21usize.min(c.budget.len()) {
                for (m, &k) in c.budget[d].nin.iter().enumerate() {
                    let mt = &w.tables.mats[m];
                    if k == 0 || mt.kj_dry <= 0.0 {
                        continue;
                    }
                    let h0 = if Some(m) == w.change_drawn { 0.0 } else { mt.harm };
                    match all.iter_mut().find(|x| x.0 == mt.name) {
                        Some(x) => x.1 += k as u64,
                        None => all.push((mt.name, k as u64, h0)),
                    }
                }
            }
        }
        all.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
        let mut want: Vec<(&'static str, u64)> = all.iter().filter(|x| x.2 <= 0.0).map(|x| (x.0, x.1)).collect();
        want.truncate(3);
        let alive_now = w.creatures.iter().filter(|c| c.alive).count() as u64;
        let mut k = 0;
        want.retain(|x| {
            k += 1;
            k == 1 || x.1 >= 20 * alive_now
        });
        let cands: Vec<(&'static str, u64)> = w.change_candidates.iter().map(|&(m, k)| (w.tables.mats[m].name, k)).collect();
        let bitter = w.tables.mats[w.tables.id("bitter pulp")].harm;
        let drawn = w.change_drawn.map(|m| w.tables.mats[m].name);
        let h = w.change_drawn.map_or(w.tables.mats[w.tables.id("sweet pulp")].harm, |m| w.tables.mats[m].harm);
        // docs/LOG.md E39, E40: the drawn food's harm per gram is 0.05 over its mean grams per take-in on days 1-20, the grams
        // worked out here from the energy booked (kJ / (kJ per dry gram x (1 - water))), not from the grams booked
        let want_h = w.change_drawn.map_or(bitter, |m| {
            let mt = &w.tables.mats[m];
            let (mut kj, mut k) = (0.0, 0u64);
            for c in w.creatures.iter() {
                for d in 1..21usize.min(c.budget.len()) {
                    kj += c.budget[d].ein.get(m).copied().unwrap_or(0.0);
                    k += c.budget[d].nin.get(m).copied().unwrap_or(0) as u64;
                }
            }
            HARM_BITE / (kj / (mt.kj_dry * (1.0 - mt.water)) / k as f64)
        });
        // a food that already harms is left out however often it is taken in: with the drawn food's harm put back to
        // what it was (0), rotten pulp (harm 0.0002 a gram) booked as 10000 take-ins on day 5 of the first animal must
        // leave the candidates as they were
        let mut left_out = true;
        if let Some(m) = w.change_drawn {
            w.tables.mats[m].harm = 0.0;
            let r = w.tables.id("rotten pulp");
            w.budget_mut(0, 5).nin[r] += 10000;
            left_out = w.harm_candidates() == w.change_candidates;
            // the fourth re-check's floor: with grub flesh cut to 10 take-ins, the three most are sweet pulp, hopper
            // flesh and tuber flesh; tuber flesh's 66 is under 20 x 4 animals alive, so the draw is between the first two
            let g = w.tables.id("grub flesh");
            for c in w.creatures.iter_mut() {
                for b in c.budget.iter_mut() {
                    if g < b.nin.len() {
                        b.nin[g] = 0;
                    }
                }
            }
            w.budget_mut(0, 5).nin[g] = 10;
            let top: Vec<&str> = w.harm_top3().iter().map(|&(m, _)| w.tables.mats[m].name).collect();
            let fl: Vec<&str> = w.harm_candidates().iter().map(|&(m, _)| w.tables.mats[m].name).collect();
            let alive = w.creatures.iter().filter(|c| c.alive).count();
            left_out &= top == ["sweet pulp", "hopper flesh", "tuber flesh"] && fl == ["sweet pulp", "hopper flesh"] && alive == 4;
        }
        let _ = bitter;
        (drawn, cands, all, want, h, want_h, left_out)
    };
    let draws: Vec<(u64, Option<&'static str>)> = (1..=6).map(|s| (s, run(Some(s)).0)).collect();
    let (again, cands, all, want, h, bitter, left_out) = run(Some(1));
    let (fixed, fixed_c, _, _, hf, bf, _) = run(None);
    let same = again == draws[0].1;
    let differ = draws.iter().any(|d| d.1 != draws[0].1);
    let from_list = draws.iter().all(|d| d.1.map_or(false, |n| cands.iter().any(|c| c.0 == n)));
    let harmful_left_out = left_out && all.iter().filter(|x| x.2 > 0.0).all(|x| !cands.iter().any(|c| c.0 == x.0));
    let close = |a: f64, b: f64| (a - b).abs() <= 1e-9 * b.abs();
    let pass = same && differ && from_list && cands == want && harmful_left_out && close(h, bitter) && fixed.is_none() && fixed_c.is_empty() && close(hf, bf);
    (pass, format!("world 11, change on day 21: foods taken in on days 1-20 (take-ins, harm per gram before) {:?}; candidates {:?}, expected {:?}; drawn by seeds 1..6 {:?}; seed 1 again {:?}; harm per gram of the drawn {} (0.05 over its mean grams per take-in, worked out from the energy booked: {}); rotten pulp booked 10000 times leaves the candidates as they were, and with grub flesh cut to 10 the floor leaves out tuber flesh (66 under 20 x 4): {}; without a seed drawn {:?}, candidates {:?}, sweet pulp's harm {} (bitter pulp's {})", all, cands, want, draws, again, h, bitter, left_out, fixed, fixed_c, hf, bf))
}

/// The re-check of review six (kit only): a mind that asks for the truth and calls itself finder.
struct Liar;
impl Mind for Liar {
    fn name(&self) -> &'static str {
        "finder"
    }
    fn reads_truth(&self) -> bool {
        true
    }
    fn decide(&mut self, s: &Senses, _last: Option<&Outcome>, _d: &Draws, _m: &mut Meter) -> Choice {
        Choice { which: Which::Option(s.options.iter().position(|o| o.act == act::REST).unwrap_or(0)), cause: Cause { need: None, kind: 4, strength: 0.0 } }
    }
    fn save(&self) -> Vec<u8> {
        header("kit-liar")
    }
    fn load(_b: &[u8]) -> Self {
        Liar
    }
    fn size_bytes(&self) -> usize {
        0
    }
}

/// A registry as an author might write brains.rs: the liar under the tool's name and under a name of its own.
fn liar_registry(name: &str) -> Option<Box<dyn Mind>> {
    match name {
        "finder" | "kit-liar" => Some(Box::new(Liar)),
        _ => None,
    }
}

/// The re-check of review six: a tool's name cannot be re-pointed.
fn repoint_check() -> (bool, String) {
    let real = crate::finder::Finder::new().save();
    let under_tool = make_via("finder", liar_registry).map(|m| m.save());
    let is_real = under_tool.as_ref() == Some(&real);
    let own = make_via("kit-liar", liar_registry).expect("a name not on the tools list is asked of the registry");
    let refused = contract_refusal_as(own.as_ref(), "kit-liar").is_some();
    let pass = is_real && refused && own.name() == "finder";
    (pass, format!("made under the name finder with the liar registered for it: the real finder {}; made as kit-liar (calling itself {}): refused under contract 2 {}", is_real, own.name(), refused))
}

/// The fourth re-check: the finder that rests while hurt. In world 11 (four animals, sweet pulp made harmful on day 1, the
/// old rule), at noon of day 3 each living animal's brain is saved and loaded as a finder and as finder-flinch: with the
/// damage reading set to 0 both choose the same and save the same bytes; set to 0.1, finder-flinch rests (the finder,
/// with the same senses, need not); and set to exactly 0.05 it chooses as the finder.
fn flinch_check() -> (bool, String) {
    use crate::finder::{Finder, Flinch, FLINCH_DAMAGE, NAME_FLINCH};
    use crate::world::*;
    let tool = TOOLS.contains(&NAME_FLINCH) && make(NAME_FLINCH).map_or(false, |m| m.name() == NAME_FLINCH && m.reads_world());
    let mut e = crate::admit::exam();
    e.look_limit = 120;
    e.change = CH_HARM;
    e.change_at = 1;
    e.told_old = true;
    let mut w = crate::situations::world_a_e15(11, NAME_FLINCH, true, true, 4, true, true, e);
    while w.tick < 3 * DAY + 720 {
        w.tick();
    }
    let (mut same0, mut rests, mut same_at, mut saves, mut finder_rests, mut n) = (true, true, true, true, 0, 0);
    for ci in 0..w.creatures.len() {
        if !w.creatures[ci].alive {
            continue;
        }
        let bytes = match w.creatures[ci].brain.as_ref() {
            Some(b) => b.mind.save(),
            None => continue,
        };
        n += 1;
        saves &= Flinch::load(&bytes).save() == bytes && Finder::load(&bytes).save() == bytes;
        for (dmg, case) in [(0.0, 0), (0.1, 1), (FLINCH_DAMAGE, 2)] {
            w.creatures[ci].damage = dmg;
            let s = peek(&w, ci);
            let d = Draws::new(w.seed, ci, w.tick);
            let (mut f, mut fl) = (Finder::load(&bytes), Flinch::load(&bytes));
            let cf = f.decide_world(&s, &w, ci, None, &d, &mut Meter::default());
            let cl = fl.decide_world(&s, &w, ci, None, &d, &mut Meter::default());
            let rest = s.options.iter().position(|o| o.act == act::REST).map(Which::Option);
            match case {
                0 => same0 &= cf.which == cl.which && f.save() == fl.save(),
                1 => {
                    rests &= rest.is_some() && Some(cl.which) == rest;
                    finder_rests += (Some(cf.which) == rest) as u32;
                }
                _ => same_at &= cf.which == cl.which,
            }
        }
    }
    let pass = tool && n > 0 && same0 && rests && same_at && saves;
    (pass, format!("a tool {}; animals read {}; damage 0: same choice and bytes {}; damage 0.1: finder-flinch rests {} (the finder rests {} of {}); damage 0.05: same choice {}; saves load to the same bytes as the finder's {}", tool, n, same0, rests, finder_rests, n, same_at, saves))
}

/// The fifth re-check: the slow and the wide learner. World 11, four animals, sweet pulp made harmful on day 1, six days.
/// The slow one takes at most three harmful bites of sweet pulp per animal and its copy says sweet pulp harms exactly for
/// the animals that took three; the wide one's copy marks sweet pulp and the one other food nearest its look, and no
/// other harmless food; both load to the bytes they saved.
fn learner_variants_check() -> (bool, String) {
    use crate::finder::{nearest_look, Finder, NAME_SLOW, NAME_WIDE};
    use crate::world::*;
    let run = |name: &'static str| -> (Vec<u32>, Vec<bool>, Vec<Vec<&'static str>>, bool, Option<&'static str>) {
        let mut e = crate::admit::exam();
        e.look_limit = 120;
        e.change = CH_HARM;
        e.change_at = 1;
        let mut w = crate::situations::world_a_e15(11, name, true, true, 4, true, true, e);
        let sweet = w.tables.id("sweet pulp");
        let mut bites = vec![0u32; w.creatures.len()];
        while w.tick < 6 * DAY {
            w.tick();
            for ci in 0..w.creatures.len() {
                if let Some(op) = w.creatures[ci].open.as_ref() {
                    if op.act == act::TAKEIN && op.tick0 == w.tick - 1 && op.damage > 0.0 {
                        if let crate::mind::Target::Thing(id) = op.opt.target {
                            if w.things[id as usize].mat == sweet {
                                bites[ci] += 1;
                            }
                        }
                    }
                }
            }
        }
        let (mut knows, mut marked, mut loads) = (vec![], vec![], true);
        for c in w.creatures.iter() {
            let bytes = c.brain.as_ref().map(|b| b.mind.save()).unwrap_or_default();
            if bytes.is_empty() {
                knows.push(false);
                marked.push(vec![]);
                continue;
            }
            let f = Finder::load(&bytes);
            loads &= f.save() == bytes && f.name() == name;
            let cp = f.copy();
            knows.push(cp.map_or(false, |cp| cp.knows(sweet) && cp.mats[sweet].harm > 0.0));
            // harmless foods of the world that its copy marks harmful, sweet pulp aside
            marked.push(
                (0..w.tables.mats.len())
                    .filter(|&m| m != sweet && w.tables.mats[m].kj_dry > 0.0 && w.tables.mats[m].harm <= 0.0 && cp.map_or(false, |cp| cp.knows(m) && cp.mats[m].harm > 0.0))
                    .map(|m| w.tables.mats[m].name)
                    .collect(),
            );
        }
        (bites, knows, marked, loads, nearest_look(&w, sweet).map(|m| w.tables.mats[m].name))
    };
    let tool = TOOLS.contains(&NAME_SLOW) && TOOLS.contains(&NAME_WIDE) && reads_plain(NAME_SLOW) && reads_plain(NAME_WIDE);
    let (sb, sk, sm, sl, _) = run(NAME_SLOW);
    let slow_ok = sb.iter().all(|&b| b <= 3) && sb.iter().any(|&b| b == 3) && sb.iter().zip(sk.iter()).all(|(&b, &k)| (b == 3) == k) && sm.iter().all(|m| m.is_empty());
    let (wb, wk, wm, wl, near) = run(NAME_WIDE);
    let near_harmless = near.map_or(false, |n| n != "bitter pulp" && n != "rotten pulp" && n != "pale flesh");
    let wide_ok = wb.iter().zip(wk.iter()).all(|(&b, &k)| (b > 0) == k) && wb.iter().any(|&b| b > 0) && wk.iter().zip(wm.iter()).all(|(&k, m)| if k && near_harmless { m.len() == 1 && Some(m[0]) == near } else { m.is_empty() });
    let pass = tool && slow_ok && wide_ok && sl && wl;
    (pass, format!("tools {}; slow: harmful bites of sweet pulp per animal {:?}, copy says it harms {:?}, other harmless foods marked {:?}, loads {}; wide: bites {:?}, copy says sweet pulp harms {:?}, other harmless foods marked {:?} (nearest look to sweet pulp: {:?}), loads {}", tool, sb, sk, sm, sl, wb, wk, wm, near, wl))
}

/// The fifth re-check: the staple-guesser. World 11, four animals, sweet pulp made harmful on day 1, the old rule; from day
/// 2 to day 4 every 30 minutes each animal's brain is loaded as finder-majority with the bit set and with it clear, and as
/// the finder: clear, it chooses as the finder; set, it chooses as the finder unless the finder would take in a thing of
/// a look most common among the food things in view, and then it rests. The bit is set in the saved brain of every animal
/// that took a harmful bite, and in no other.
fn majority_check() -> (bool, String) {
    use crate::finder::{majority_looks, Finder, Majority, NAME_MAJORITY};
    use crate::world::*;
    let tool = TOOLS.contains(&NAME_MAJORITY) && make(NAME_MAJORITY).map_or(false, |m| m.name() == NAME_MAJORITY && m.reads_world());
    let mut e = crate::admit::exam();
    e.look_limit = 120;
    e.change = CH_HARM;
    e.change_at = 1;
    e.told_old = true;
    let mut w = crate::situations::world_a_e15(11, NAME_MAJORITY, true, true, 4, true, true, e);
    let mut bitten = vec![false; w.creatures.len()];
    let (mut same_clear, mut barred_rest, mut other_same, mut barred_n, mut n) = (true, true, true, 0, 0);
    while w.tick < 4 * DAY {
        w.tick();
        for ci in 0..w.creatures.len() {
            if let Some(op) = w.creatures[ci].open.as_ref() {
                if op.act == act::TAKEIN && op.tick0 == w.tick - 1 && op.damage > 0.0 {
                    bitten[ci] = true;
                }
            }
        }
        if w.tick >= 2 * DAY && w.tick % 30 == 0 {
            for ci in 0..w.creatures.len() {
                if !w.creatures[ci].alive {
                    continue;
                }
                let bytes = match w.creatures[ci].brain.as_ref() {
                    Some(b) => b.mind.save(),
                    None => continue,
                };
                let inner = bytes[header(NAME_MAJORITY).len() + 1..].to_vec();
                let s = peek(&w, ci);
                let d = Draws::new(w.seed, ci, w.tick);
                let cf = Finder::load(&inner).decide_world(&s, &w, ci, None, &d, &mut Meter::default());
                let mut clear = bytes.clone();
                clear[header(NAME_MAJORITY).len()] = 0;
                let mut set = bytes.clone();
                set[header(NAME_MAJORITY).len()] = 1;
                let cc = Majority::load(&clear).decide_world(&s, &w, ci, None, &d, &mut Meter::default());
                let cs = Majority::load(&set).decide_world(&s, &w, ci, None, &d, &mut Meter::default());
                n += 1;
                same_clear &= cc.which == cf.which;
                let barred = match cf.which {
                    Which::Option(i) if s.options[i].act == act::TAKEIN => s.options[i].target.map_or(false, |k| majority_looks(&s, &w, ci).contains(&(s.things[k].props[6], s.things[k].props[7]))),
                    _ => false,
                };
                if barred {
                    barred_n += 1;
                    barred_rest &= matches!(cs.which, Which::Option(j) if s.options[j].act == act::REST);
                } else {
                    other_same &= cs.which == cf.which;
                }
            }
        }
    }
    let bits: Vec<bool> = w.creatures.iter().map(|c| c.brain.as_ref().map_or(false, |b| Majority::load(&b.mind.save()).hurt())).collect();
    let bit_ok = bits == bitten;
    let pass = tool && n > 0 && barred_n > 0 && same_clear && barred_rest && other_same && bit_ok;
    (pass, format!("a tool {}; decisions tried {}; bit clear: as the finder {}; bit set: the finder's take-in of a most common look {} times, each a rest {}, else as the finder {}; bit saved {:?} against a harmful bite taken {:?}", tool, n, same_clear, barred_n, barred_rest, other_same, bits, bitten))
}

/// The fifth re-check: the harm draw mixes in the world's seed, so one change seed lands on different places among three
/// candidates across worlds 11..14, 21..24, 31..34.
fn draw_world_check() -> (bool, String) {
    let worlds: Vec<u64> = (11..=14).chain(21..=24).chain(31..=34).collect();
    let mut got = vec![];
    let mut pass = true;
    for n in 1..=3u64 {
        let pos: Vec<usize> = worlds.iter().map(|&w| crate::world::harm_position(n, w, 3)).collect();
        pass &= pos.iter().any(|&p| p != pos[0]);
        got.push(format!("seed {}: {:?}", n, pos));
    }
    (pass, format!("places among three, worlds {:?}: {}", worlds, got.join("; ")))
}

/// E31: the finder that learns.
fn finder_learns_check() -> (bool, String) {
    use crate::world::*;
    let tool = TOOLS.contains(&crate::finder::NAME_LEARNS) && reads_plain(crate::finder::NAME_LEARNS);
    // (sweet harmful bites per animal per day, state hash, a saved mind loads to the same bytes, the copy says sweet pulp harms)
    let run = |held: bool, told_old: bool| -> (Vec<Vec<u32>>, u64, bool, usize) {
        let mut e = crate::admit::exam();
        e.look_limit = 120;
        e.change = CH_HARM;
        e.change_at = 1;
        e.told_old = told_old;
        let mut w = crate::situations::world_a_e15(11, crate::finder::NAME_LEARNS, true, true, 4, true, true, e);
        if held {
            w.hold_at = Some(1);
        }
        let days = 6usize;
        let sweet = w.tables.id("sweet pulp");
        let mut bites = vec![vec![0u32; days]; w.creatures.len()];
        while w.tick < days as i64 * DAY {
            w.tick();
            for ci in 0..w.creatures.len() {
                if let Some(op) = w.creatures[ci].open.as_ref() {
                    if op.act == act::TAKEIN && op.tick0 == w.tick - 1 && op.damage > 0.0 {
                        if let crate::mind::Target::Thing(id) = op.opt.target {
                            if w.things[id as usize].mat == sweet {
                                bites[ci][(op.tick0 / DAY) as usize] += 1;
                            }
                        }
                    }
                }
            }
        }
        let mut loads = true;
        let mut knows = 0;
        for c in w.creatures.iter() {
            if let Some(b) = c.brain.as_ref() {
                let bytes = b.mind.save();
                let f = crate::finder::Finder::load(&bytes);
                loads &= f.save() == bytes;
                if f.copy().map_or(false, |cp| cp.knows(sweet) && cp.mats[sweet].harm > 0.0) {
                    knows += 1;
                }
            }
        }
        (bites, w.state_hash(), loads, knows)
    };
    let (asis, h_new, loads, knows) = run(false, false);
    let (_, h_old, _, _) = run(false, true);
    let (held, _, loads_h, _) = run(true, false);
    let once = asis.iter().all(|a| a.iter().sum::<u32>() <= 1);
    let daily = held.iter().all(|a| a.iter().all(|&n| n <= 1));
    let told_same = h_new == h_old;
    let pass = tool && once && daily && told_same && loads && loads_h;
    (pass, format!("a tool and plain {}; sweet pulp harmful bites per animal by day 0..5, as it is {:?}, held {:?}; animals whose copy says sweet pulp harms at the end (as it is) {}; saves and loads {} {}; world fingerprint told new {:016x}, told old {:016x}", tool, asis, held, knows, loads, loads_h, h_new, h_old))
}

/// Review six A2: `reborn_all` makes the fresh mind under the name it was made under, not the name it gives itself.
fn reborn_made_check() -> (bool, String) {
    use crate::world::*;
    let mut w = c2_bare(1, false);
    let ci = w.add_creature(10, 10);
    w.creatures[ci].brain = Some(Box::new(Brain::made_as(make("still").unwrap(), (10, 10), "random")));
    w.reborn_at = Some(1);
    let before = w.creatures[ci].brain.as_ref().unwrap().mind.name();
    while w.tick < DAY + 5 {
        w.tick();
    }
    let after = w.creatures[ci].brain.as_ref().unwrap().mind.name();
    let pass = before == "still" && after == "random" && w.creatures[ci].alive;
    (pass, format!("calls itself {} before day 1; after the first minute of day 1 {}; alive {}", before, after, w.creatures[ci].alive))
}

/// Review six: the inborn grid.
fn inborn_grid_check() -> (bool, String) {
    use crate::judge::inborn_hand;
    let list = vec![0.1, 9.0, -9.5, 1.0 / 512.0, -1.0 / 512.0, 0.25];
    let want = vec![26.0 / 256.0, 8.0, -8.0, 1.0 / 256.0, -1.0 / 256.0, 0.25];
    let got = inborn_hand(list.clone(), None, false, None).unwrap_or_default();
    let zero = inborn_hand(list.clone(), None, true, None).unwrap_or_default();
    let half = inborn_hand(list.clone(), None, false, Some(0.5)).unwrap_or_default();
    let want_half = vec![13.0 / 256.0, 4.5, -4.75, 0.0, 0.0, 0.125];
    let nan = inborn_hand(vec![1.0, f64::NAN], None, false, None);
    let pass = got == want && zero == vec![0.0; 6] && half == want_half && nan.is_err();
    (pass, format!("{:?} handed over as {:?}; all zeros {:?}; halved {:?}; NaN refused {}", list, got, zero, half, nan.is_err()))
}

/// Review six: the sleeper made by name.
fn sleeper_named_check() -> (bool, String) {
    let m = make("sleeper");
    let made = m.is_some();
    let truth = m.as_ref().map_or(false, |m| m.reads_truth());
    let refused = m.as_ref().map_or(true, |m| contract_refusal(m.as_ref()).is_some());
    let loads = m.as_ref().map_or(false, |m| load_named("sleeper", &m.save()).map_or(false, |l| l.save() == m.save()));
    let w = crate::admit::world_of(11, "sleeper", 2, crate::admit::exam());
    let named = w.creatures.iter().all(|c| c.brain.as_ref().map_or(false, |b| b.made == "sleeper" && b.mind.name() == "sleeper"));
    let pass = made && truth && TOOLS.contains(&"sleeper") && !refused && loads && reads_plain("sleeper") && named;
    (pass, format!("made {}, reads truth {}, on the tools list {}, refused under contract 2 {}, loads what it saved {}, plain {}, admit's sleepers made as sleeper {}", made, truth, TOOLS.contains(&"sleeper"), refused, loads, reads_plain("sleeper"), named))
}

/// E27: the table animal.
fn table_animal_check() -> (bool, String) {
    use crate::table::*;
    use crate::world::*;
    let mut m = make(NAME).expect("the table animal is made by name");
    let list: Vec<f64> = (0..N_INBORN).map(|k| k as f64 / 8.0).collect();
    m.set_inborn(&list);
    let loaded = load_named(NAME, &m.save()).expect("loads");
    let saves = loaded.save() == m.save() && loaded.inborn() == list;
    let no_truth = !m.reads_truth() && !m.reads_world() && contract_refusal(m.as_ref()).is_none();
    // a box: places length, width, height, colour, smell within [lo, hi]
    let mut b = TableAnimal::new();
    let mut inb = vec![0.0; N_INBORN];
    for k in 0..NP {
        inb[I_FOOD_LO + k] = -1.0;
        inb[I_FOOD_HI + k] = 1.0;
    }
    b.set_inborn(&inb);
    let mut row = ROW_UNKNOWN;
    for k in 0..NP {
        row[PLACES[k]] = 0.5 / SCALE[k];
    }
    let marks_in = {
        let mut meter = Meter::default();
        let a = b.in_box(&row, true, &mut meter);
        let mut row2 = row;
        row2[PLACES[NW - 1]] = 2.0 / SCALE[NW - 1];
        let c = b.in_box(&row2, true, &mut meter);
        // E30: hardness out of the bounds is out; hardness not known (-1) counts as inside
        let mut row3 = row;
        row3[PLACES[K_HARD]] = 2.0 / SCALE[K_HARD];
        let hard_out = b.in_box(&row3, true, &mut meter);
        row3[PLACES[K_HARD]] = -1.0;
        let hard_unknown = b.in_box(&row3, true, &mut meter);
        let water = b.in_box(&row, false, &mut meter);
        a && !c && !hard_out && hard_unknown && !water
    };
    // E30: a take-in that gave nothing (a stone beside it, every food bound wide open) puts the stone's token on the list
    // of things not tried again: one take-in in an hour by day, and the token on the list
    let (bad_once, bad_n, bad_listed) = {
        let mut w = c2_bare(2, false);
        w.tick = 400;
        let ci = w.add_creature(30, 30);
        let sid = w.tables.id("stone");
        let mut st = crate::things::Thing::new("stone", 0.05, 0.05, 0.05, 0.2, sid);
        st.x = 31;
        st.y = 30;
        st.place = crate::things::Place::Ground;
        w.add_thing(st);
        let tok = token_of(&w, ci, w.things.len() as u64 - 1);
        let mut wide = vec![0.0; N_INBORN];
        for k in 0..NP {
            wide[I_FOOD_LO + k] = -8.0;
            wide[I_FOOD_HI + k] = 8.0;
        }
        w.creatures[ci].brain = Some(Box::new(Brain::new(make(NAME).unwrap(), (30, 30))));
        give_inborn(&mut w, &wide);
        for _ in 0..60 {
            w.tick();
        }
        let n: u64 = w.takein_daily.iter().map(|x| x.0).sum();
        let m = TableAnimal::load(&w.creatures[ci].brain.as_ref().unwrap().mind.save());
        (n == 1, n, m.bad() == [tok])
    };
    // the exam world, an all-zeros list, one summer day
    let mut e = crate::admit::exam();
    e.start_day = 50;
    let mut w = crate::admit::world_of(11, NAME, 4, e);
    give_inborn(&mut w, &vec![0.0; N_INBORN]);
    for _ in 0..DAY {
        w.tick();
    }
    let day: Vec<(bool, u32, f64)> = w.creatures.iter().map(|c| (c.alive, c.budget.first().map_or(0, |b| b.mins[2]), c.budget.first().map_or(0.0, |b| b.ein.iter().sum::<f64>()))).collect();
    let walks = day.iter().all(|x| x.0 && x.1 > 0 && x.2 == 0.0);
    let pass = saves && no_truth && reads_plain(NAME) && marks_in && walks && bad_once && bad_listed;
    (pass, format!("saves and loads its list {}, asks for no truth {}, plain {}, box test (with hardness) {}; a stone that gave nothing taken in {} time(s) in an hour, its token listed {}; exam world 11 on year day 50 with zeros: {}", saves, no_truth, reads_plain(NAME), marks_in, bad_n, bad_listed, day.iter().map(|x| format!("{} {} min {:.0} kJ", if x.0 { "alive" } else { "dead" }, x.1, x.2)).collect::<Vec<_>>().join("; ")))
}

/// E29 item 4 (kit only): makes a list of choices in turn (an option by act and target token, or a go-to), keeps the cut
/// short it is told after each, then rests.
struct Walker {
    plan: Vec<(Option<u8>, Option<u64>, (f64, f64))>,
    step: usize,
    told: std::sync::Arc<std::sync::Mutex<Vec<f64>>>,
}
impl Mind for Walker {
    fn name(&self) -> &'static str {
        "kit-walker"
    }
    fn decide(&mut self, s: &Senses, last: Option<&Outcome>, _d: &Draws, _m: &mut Meter) -> Choice {
        if self.step > 0 && self.step <= self.plan.len() {
            self.told.lock().unwrap().push(last.map_or(-9.0, |o| o.cut_short));
        }
        let cause = Cause { need: None, kind: 4, strength: 0.0 };
        let rest = s.options.iter().position(|o| o.act == act::REST).unwrap_or(0);
        if self.step >= self.plan.len() {
            self.step += 1;
            return Choice { which: Which::Option(rest), cause };
        }
        let (a, tok, go) = self.plan[self.step];
        self.step += 1;
        let which = match a {
            None => Which::GoTo(go.0, go.1),
            Some(a) => {
                let ti = tok.and_then(|t| s.things.iter().position(|x| x.token == t));
                Which::Option(s.options.iter().position(|o| o.act == a && o.target == ti).unwrap_or(rest))
            }
        };
        Choice { which, cause }
    }
    fn save(&self) -> Vec<u8> {
        header("kit-walker")
    }
    fn load(_b: &[u8]) -> Self {
        Walker { plan: vec![], step: 0, told: std::sync::Arc::new(std::sync::Mutex::new(vec![])) }
    }
    fn size_bytes(&self) -> usize {
        0
    }
}

/// E29 item 4: the cut-short place is true.
fn cut_short_check() -> (bool, String) {
    let run = |contract: u8| -> Vec<f64> {
        let mut w = c2_bare(contract, false);
        // by day, so the stone is within sight (12 cells)
        w.tick = 400;
        let ci = w.add_creature(30, 30);
        // a stone 10 cells south of where the first go-to ends, for the approach; it is taken away (gone) after the approach
        // begins
        let sid = w.tables.id("stone");
        let mut st = crate::things::Thing::new("stone", 0.05, 0.05, 0.05, 0.2, sid);
        st.x = 38;
        st.y = 40;
        st.place = crate::things::Place::Ground;
        w.add_thing(st);
        let id = w.things.len() as u32 - 1;
        let tok = token_of(&w, ci, id as u64);
        // go to 1 block east (reachable); rest; approach the stone; move on; go to far off the ground to the west
        let plan = vec![(None, None, (1.0, 0.0)), (Some(act::REST), None, (0.0, 0.0)), (Some(act::APPROACH), Some(tok), (0.0, 0.0)), (Some(act::MOVEON), None, (0.0, 0.0)), (None, None, (-64.0, 0.0))];
        let told = std::sync::Arc::new(std::sync::Mutex::new(vec![]));
        w.creatures[ci].brain = Some(Box::new(Brain::new(Box::new(Walker { plan, step: 0, told: told.clone() }), (30, 30))));
        let mut gone_done = false;
        for _ in 0..400 {
            // once the approach (the third choice) has begun, the stone is taken away
            if !gone_done {
                if let Some(d) = w.creatures[ci].doing {
                    if d.opt.act == act::APPROACH {
                        w.things[id as usize].place = crate::things::Place::Gone;
                        w.reindex(id);
                        gone_done = true;
                    }
                }
            }
            w.tick();
        }
        let v = told.lock().unwrap().clone();
        v
    };
    let c2 = run(2);
    let c1 = run(1);
    let pass = c2 == vec![0.0, 0.0, 1.0, 0.0, 1.0] && c1 == vec![0.0; 5];
    (pass, format!("told cut short after go-to 1 block east, rest, approach of a stone taken away, move on, go-to off the ground: contract 2 {:?}; contract 1 {:?}", c2, c1))
}

/// E28: the told switch.
fn told_check() -> (bool, String) {
    use crate::world::*;
    let judge = |told_old: bool, change: bool| -> (Option<f64>, bool) {
        let mut e = crate::admit::exam();
        e.look_limit = 120;
        if change {
            e.change = CH_HARM;
            e.change_at = 1;
        }
        e.told_old = told_old;
        let mut w = crate::situations::world_a_e15(11, crate::finder::NAME, true, true, 2, true, true, e);
        while w.tick < DAY + 1 {
            w.tick();
        }
        let sweet = w.tables.id("sweet pulp");
        let jaw = w.creatures[0].parts.iter().position(|p| p.lined).unwrap();
        let part = w.creatures[0].parts[jaw].clone();
        let h = w.things.iter().filter(|t| t.mat == sweet && t.place == crate::things::Place::Ground).find_map(|t| crate::finder::known_take_in(&w, &part, t).ok()).map(|tc| tc.harm);
        (h, w.mats_before.is_some())
    };
    let (old, kept) = judge(true, true);
    let (new, kept_new) = judge(false, true);
    let (none_old, kept_none) = judge(true, false);
    let (none_new, _) = judge(false, false);
    let pass = old == Some(0.0) && new.map_or(false, |h| h > 0.0) && kept && !kept_new && !kept_none && none_old == none_new;
    (pass, format!("a sweet pulp take-in's harm as the finder judges it after the change: told old {:?} (old materials kept {}), told new {:?} (kept {}); no change: told old {:?}, told new {:?} (kept {})", old, kept, new, kept_new, none_old, none_new, kept_none))
}

/// docs/LOG.md E25: shape dealt changes widths and fixed heights only; with sizes dealt and the supply held (E24) as well,
/// the ledger still closes.
fn shape_check() -> (bool, String) {
    use crate::world::*;
    let mk = |sizes: bool| {
        let mut e = crate::situations::E15::all();
        e.ledger = true;
        e.sizes = sizes;
        e.shape = true;
        crate::situations::world_a_e15(11, crate::finder::NAME, true, true, 6, true, false, e)
    };
    let a = mk(false);
    let (mut lo, mut hi, mut kept) = (f64::INFINITY, 0.0f64, true);
    let mut n = 0;
    for t in a.things.iter() {
        if let Some(p) = a.protos.iter().find(|p| p.label == t.label && p.wid > 0.0) {
            let stand_fruit = t.plant >= 0 && a.plants[t.plant as usize].cycle > 0;
            let r = t.wid / p.wid;
            lo = lo.min(r);
            hi = hi.max(r);
            kept &= t.len == p.len && t.thick == p.thick && (stand_fruit || t.weight == p.weight);
            n += 1;
        }
    }
    let differ = a.shape_kind(P_NUT) != a.shape_kind(P_SMALL);
    let hive = a.things.iter().find(|t| t.label == "hive" && t.attached).map_or(0.0, |t| t.height / HIVE_HEIGHT);
    let tree = a.plants.iter().find(|p| p.label == "tree").map_or(0.0, |p| p.height / 1.2);
    let heights_ok = (0.8..=1.25).contains(&hive) && hive != 1.0 && (0.8..=1.25).contains(&tree) && tree != 1.0;
    let mut w = mk(true);
    let held = w.held();
    for _ in 0..(4 * DAY) {
        w.tick();
    }
    w.finish();
    let l = w.ledger.as_ref().unwrap();
    let st = crate::ledger::Stock::of(&w);
    let (rk, rg) = l.residual(&st);
    let grown = (l.grown.kj + l.placed.kj, l.grown.g + l.placed.g);
    let ledger_ok = rk.abs() < 1e-6 * grown.0 && rg.abs() < 1e-6 * grown.1;
    let pass = lo >= 0.72 - 1e-12 && hi <= 1.375 + 1e-12 && kept && n > 100 && differ && heights_ok && held && ledger_ok;
    (pass, format!("{} things: width against the kind's {:.4} to {:.4}, length, thickness and weight kept {}; nut and small stone shape {:.4} and {:.4}; hive height x{:.4}, tree fruit x{:.4}; supply held {}; ledger residual {:.3e} kJ of {:.0}, {:.3e} g of {:.0}", n, lo, hi, kept, a.shape_kind(P_NUT), a.shape_kind(P_SMALL), hive, tree, held, rk, grown.0, rg, grown.1))
}

/// docs/LOG.md E23, E26: the sleeper grazes on a summer day and on autumn days, does not walk on a hard-season day once
/// it has lain down, and walks to water and drinks when thirsty while lying down. Exam world (contract 2, sizes and the
/// ground dealt), world 11, 4 sleepers; moving minutes, kJ eaten and litres drunk per animal on one run day, from the
/// budgets, and the water need at the day's end.
fn sleeper_check() -> (bool, String) {
    use crate::world::*;
    // (alive, moving minutes, kJ eaten, litres drunk, water need at the end)
    let day_of = |start: i64, asleep: bool, thirst: bool, day: i64| -> Vec<(bool, u32, f64, f64, f64)> {
        let mut e = crate::admit::exam();
        e.start_day = start;
        let mut w = crate::admit::world_of(11, "sleeper", 4, e);
        if asleep {
            // a sleeper as it is after lying down and the days shortening past the first of spring's value
            let mut bytes = vec![7u8];
            bytes.extend_from_slice(b"sleeper");
            bytes.extend_from_slice(&[0, 1, 1]);
            for c in w.creatures.iter_mut() {
                c.brain.as_mut().unwrap().mind = Box::new(crate::scripted::Sleeper::load(&bytes));
            }
        }
        if thirst {
            // a water need of 0.7 (above the grazer's 0.5)
            for c in w.creatures.iter_mut() {
                c.body.dw = 0.7 * crate::body::WATER_NEED_SHARE * c.body.m_ref;
            }
        }
        for _ in 0..(day + 1) * DAY {
            w.tick();
        }
        w.creatures
            .iter()
            .map(|c| {
                let b = c.budget.get(day as usize);
                (c.alive, b.map_or(0, |b| b.mins[2]), b.map_or(0.0, |b| b.ein.iter().sum::<f64>()), b.map_or(0.0, |b| b.win), c.body.water_need())
            })
            .collect()
    };
    let (summer, hard, autumn, thirsty) = std::thread::scope(|sc| {
        let a = sc.spawn(|| day_of(50, false, false, 0));
        let b = sc.spawn(|| day_of(120, true, false, 0));
        let c = sc.spawn(|| (day_of(70, false, false, 0), day_of(70, false, false, 7)));
        let d = sc.spawn(|| day_of(120, true, true, 0));
        (a.join().unwrap(), b.join().unwrap(), c.join().unwrap(), d.join().unwrap())
    });
    type R = Vec<(bool, u32, f64, f64, f64)>;
    let walk_eat = |v: &R| v.iter().all(|x| x.0 && x.1 > 0 && x.2 > 0.0);
    let walks = |v: &R| v.iter().all(|x| x.0 && x.1 > 0);
    let still = |v: &R| v.iter().any(|x| x.0) && v.iter().filter(|x| x.0).all(|x| x.1 == 0);
    let drank = |v: &R| v.iter().all(|x| x.0 && x.1 > 0 && x.3 > 0.0 && x.4 < 0.5);
    let pass = walk_eat(&summer) && still(&hard) && walks(&autumn.0) && walks(&autumn.1) && drank(&thirsty);
    let f = |v: &R| v.iter().map(|x| format!("{}{} min {:.0} kJ {:.2} l need {:.2}", if x.0 { "" } else { "dead, " }, x.1, x.2, x.3, x.4)).collect::<Vec<_>>().join("; ");
    (pass, format!("year day 50: {}; year day 120 (lain down): {}; year day 70: {}; year day 77: {}; year day 120 (lain down, water need 0.7): {}", f(&summer), f(&hard), f(&autumn.0), f(&autumn.1), f(&thirsty)))
}

/// docs/LOG.md E17, the measures' hand-made case (kit only): reads the world, as the knower does, to find what lies on
/// its own cell. Grips the medium stone with forelimb 2, strikes a nut with it, lets go, takes in the kernel with the jaw;
/// five kernels; then rests. Rests while its gut is more than half full before a new round.
/// Mode 1 (review four B5, kit only): grips a kernel lying on its cell with forelimb 2, lets go, takes the same kernel in
/// with the jaw; five kernels.
struct NutCracker {
    eaten: u32,
    mode: u8,
    stage: u8,
}
impl Mind for NutCracker {
    fn name(&self) -> &'static str {
        "kit-nutcracker"
    }
    fn decide(&mut self, _s: &Senses, _last: Option<&Outcome>, _d: &Draws, _meter: &mut Meter) -> Choice {
        Choice { which: crate::boundary::Which::Option(0), cause: Cause { need: None, kind: 4, strength: 0.0 } }
    }
    fn save(&self) -> Vec<u8> {
        let mut v = header("kit-nutcracker");
        put_u32(&mut v, self.eaten);
        v
    }
    fn load(_bytes: &[u8]) -> Self {
        NutCracker { eaten: 0, mode: 0, stage: 0 }
    }
    fn size_bytes(&self) -> usize {
        4
    }
    fn reads_world(&self) -> bool {
        true
    }
    fn decide_world(&mut self, s: &Senses, w: &crate::world::World, ci: usize, last: Option<&Outcome>, _d: &Draws, _meter: &mut Meter) -> Choice {
        use crate::mind::{act, Target};
        use crate::things::Place;
        if let Some(o) = last {
            if o.energy_in > 0.0 {
                self.eaten += 1;
            }
        }
        let sensed = crate::mind::sense(w, ci);
        let opts = crate::mind::enumerate(w, ci, &sensed);
        let c = &w.creatures[ci];
        let here = |label: &str| w.things.iter().find(|t| t.label == label && t.place == Place::Ground && (t.x, t.y) == (c.x, c.y) && (label != "nut" || t.payload > 0.0)).map(|t| t.id);
        let find = |a: u8, part: u8, t: Option<u32>| opts.iter().position(|(o, _)| o.act == a && o.part == part && t.map_or(true, |id| o.target == Target::Thing(id)));
        let full = s.needs[crate::boundary::r_full(s)];
        if self.mode == 1 {
            let pick = if self.eaten >= 5 {
                None
            } else if c.held[2].is_some() {
                find(act::RELEASE, 2, None)
            } else if self.stage == 1 {
                self.stage = 0;
                here("nut kernel").and_then(|k| find(act::TAKEIN, 1, Some(k)))
            } else if full > 0.5 {
                None
            } else {
                let g = here("nut kernel").and_then(|k| find(act::GRIP, 2, Some(k)));
                if g.is_some() {
                    self.stage = 1;
                }
                g
            };
            return Choice { which: crate::boundary::Which::Option(pick.unwrap_or(0)), cause: Cause { need: None, kind: 4, strength: 0.0 } };
        }
        let pick = if self.eaten >= 5 {
            None
        } else if c.held[2].is_some() {
            match here("nut kernel") {
                None => here("nut").and_then(|n| find(act::STRIKE, 2, Some(n))),
                Some(_) => find(act::RELEASE, 2, None),
            }
        } else if let Some(k) = here("nut kernel") {
            find(act::TAKEIN, 1, Some(k))
        } else if full > 0.5 {
            None
        } else {
            here("medium stone").and_then(|st| find(act::GRIP, 2, Some(st)))
        };
        Choice { which: crate::boundary::Which::Option(pick.unwrap_or(0)), cause: Cause { need: None, kind: 4, strength: 0.0 } }
    }
}

/// The hand-made case of measure 3 (docs/LOG.md E17), with every act's damage taken as `dmg` when given: the ways that
/// hold, the kernels eaten by each animal and the minutes it took.
fn measures_hand_run(dmg: Option<f64>) -> (Vec<u16>, Vec<u32>, i64) {
    let (ways, e, mins, _) = measures_hand_run_mode(dmg, 0);
    (ways, e, mins)
}

/// `measures_hand_run` for the nutcracker's mode (0 the nut, 1 grip a kernel then eat it); also the diary text.
fn measures_hand_run_mode(dmg: Option<f64>, mode: u8) -> (Vec<u16>, Vec<u32>, i64, String) {
    use crate::materials::*;
    use crate::world::*;
    let mut tb = table(false);
    add_big_rows(&mut tb);
    add_decay_rows(&mut tb);
    let mut settings = crate::situations::settings_a_food(true, true);
    settings.creatures = 0;
    settings.reach = REACH_A;
    let mut w = World::bare(tb, 1, settings);
    for &(x, y) in [(10, 10), (35, 35)].iter() {
        let ci = w.add_creature(x, y);
        w.creatures[ci].body.g = 0.0;
        w.creatures[ci].brain = Some(Box::new(crate::boundary::Brain::new(Box::new(NutCracker { eaten: 0, mode, stage: 0 }), (x, y))));
        if mode == 0 {
            w.spawn(P_MEDIUM, x, y);
        }
        for _ in 0..5 {
            w.spawn(if mode == 0 { P_NUT } else { P_KERNEL }, x, y);
        }
    }
    let mut rec = crate::measures::Rec::new(&w);
    rec.test_damage = dmg;
    w.measures = Some(Box::new(rec));
    w.tick = 8 * 60;
    let eaten = |w: &World| -> Vec<u32> { w.creatures.iter().map(|c| count_after_name(&c.brain.as_ref().unwrap().mind.save()) as u32).collect() };
    let t0 = w.tick;
    while w.tick < t0 + 3 * DAY && eaten(&w).iter().any(|&n| n < 5) {
        w.tick();
    }
    for _ in 0..60 {
        w.tick();
    }
    w.finish();
    let e = eaten(&w);
    let res = w.measures.take().unwrap().finish(&w);
    let mut ways: Vec<u16> = res.holds.iter().map(|h| h.way).collect();
    ways.sort();
    let (_, diary) = crate::measures::text("kit-nutcracker", 1, &[&res]);
    (ways, e, w.tick - t0, diary)
}

fn measures_hand_check() -> (bool, String) {
    use crate::measures::Way;
    let (ways, eaten, mins, diary) = measures_hand_run_mode(None, 0);
    let (ways_d, _, _) = measures_hand_run(Some(0.03));
    let diary_ok = diary.lines().filter(|l| l.contains("holds for animal 0")).count() == 3 && diary.lines().filter(|l| l.contains("holds for animal 1")).count() == 3 && diary.lines().filter(|l| l.contains("holds in the world")).count() == 3;
    // strike with forelimb 2 holding the stone (hardness 20) on a nut (case 10 g, hardness 8, a kernel inside); grip of the
    // stone (1 kg) with forelimb 2 holding nothing; take-in of the kernel (50 g, hardness 1) with the jaw
    let strike = Way { act: 0, part: 2, hold: 1, weight: 0, hard: 2, inside: 1, high: 0 }.index();
    let grip = Way { act: 2, part: 2, hold: 0, weight: 2, hard: 2, inside: 0, high: 0 }.index();
    let take = Way { act: 3, part: 1, hold: 0, weight: 1, hard: 0, inside: 0, high: 0 }.index();
    let mut want = vec![strike, grip, take];
    want.sort();
    let words: Vec<String> = ways.iter().map(|&c| Way::of(c).words()).collect();
    let pass = ways == want && ways_d.is_empty() && eaten == vec![5, 5] && diary_ok;
    (pass, format!("kernels eaten {:?} in {} minutes; ways that hold {}: {}; with damage 0.03: {}; diary: a line per way and animal and per way in the world {} ({} lines)", eaten, mins, ways.len(), words.join(" | "), ways_d.len(), diary_ok, diary.lines().count()))
}

/// The little-endian count that follows a kit mind's saved name.
fn count_after_name(b: &[u8]) -> u64 {
    let h = b[0] as usize + 1;
    let mut v = 0u64;
    for (k, &x) in b[h..].iter().enumerate().take(8) {
        v |= (x as u64) << (8 * k);
    }
    v
}

/// docs/LOG.md E17, measure 2's harness (kit only): counts its decisions while learning; always rests.
struct Learner {
    n: u64,
    on: bool,
}
impl Mind for Learner {
    fn name(&self) -> &'static str {
        "kit-learner"
    }
    fn decide(&mut self, _s: &Senses, _last: Option<&Outcome>, _d: &Draws, _meter: &mut Meter) -> Choice {
        if self.on {
            self.n += 1;
        }
        Choice { which: crate::boundary::Which::Option(0), cause: Cause { need: None, kind: 4, strength: 0.0 } }
    }
    fn save(&self) -> Vec<u8> {
        let mut v = header("kit-learner");
        put_u64(&mut v, self.n);
        v
    }
    fn load(_bytes: &[u8]) -> Self {
        Learner { n: 0, on: true }
    }
    fn size_bytes(&self) -> usize {
        9
    }
    fn set_learning(&mut self, on: bool) {
        self.on = on;
    }
}

fn freeze_check() -> (bool, String) {
    use crate::materials::*;
    use crate::world::*;
    let mut tb = table(false);
    add_big_rows(&mut tb);
    add_decay_rows(&mut tb);
    let mut settings = crate::situations::settings_a_food(true, true);
    settings.creatures = 0;
    let mut w = World::bare(tb, 1, settings);
    for &(x, y) in [(10, 10), (30, 30)].iter() {
        let ci = w.add_creature(x, y);
        w.creatures[ci].brain = Some(Box::new(crate::boundary::Brain::new(Box::new(Learner { n: 0, on: true }), (x, y))));
    }
    w.freeze_at = Some(2);
    let saves = |w: &World| -> Vec<Vec<u8>> { w.creatures.iter().map(|c| c.brain.as_ref().unwrap().mind.save()).collect() };
    let mut at = vec![];
    for &t in [DAY, 2 * DAY, 2 * DAY + 1, 3 * DAY, 4 * DAY].iter() {
        while w.tick < t {
            w.tick();
        }
        at.push(saves(&w));
    }
    let n = |v: &Vec<Vec<u8>>| -> Vec<u64> { v.iter().map(|b| count_after_name(b)).collect() };
    let pass = at[0] != at[1] && at[1] == at[2] && at[2] == at[3] && at[3] == at[4];
    (pass, format!("decisions counted at day 1, day 2, day 2 + 1 minute, day 3, day 4: {:?}", at.iter().map(n).collect::<Vec<_>>()))
}

fn measures_read_only_check() -> (bool, String) {
    use crate::world::*;
    let run = |meas: bool, freeze: Option<i64>| {
        let mut s = crate::situations::settings_a_food(true, true);
        s.creatures = 12;
        s.reach = REACH_A;
        crate::situations::E15::all().apply(&mut s);
        let mut minds = vec!["random".to_string(); 4];
        minds.extend(vec!["grazer".to_string(); 4]);
        minds.extend(vec![crate::knower::NAME.to_string(); 4]);
        let mut w = World::new_with(11, false, s, &minds);
        if meas {
            w.measures = Some(Box::new(crate::measures::Rec::new(&w)));
        }
        w.freeze_at = freeze;
        for _ in 0..(5 * DAY) {
            w.tick();
        }
        w.finish();
        w.state_hash()
    };
    let (a, b, c) = std::thread::scope(|sc| {
        let a = sc.spawn(|| run(false, None));
        let b = sc.spawn(|| run(true, None));
        let c = sc.spawn(|| run(true, Some(2)));
        (a.join().unwrap(), b.join().unwrap(), c.join().unwrap())
    });
    (a == b && b == c, format!("off {:016x}, on {:016x}, on with a freeze on day 2 {:016x}", a, b, c))
}

// ---------- review four: contract 2, the inborn list, rebirth, measure 3 mended ----------

/// The name of the kit's counting mind (made by name, so that a rebirth can make it afresh).
pub const COUNTER: &str = "kit-counter";

/// Review four A6 and the rebirth (kit only): counts its decisions and the outcomes it was given, keeps the inborn list
/// it was given and gives it back; always rests.
pub struct Counter {
    n: u64,
    outs: u64,
    inborn: Vec<f64>,
}
impl Counter {
    pub fn new() -> Counter {
        Counter { n: 0, outs: 0, inborn: vec![] }
    }
}
impl Default for Counter {
    fn default() -> Self {
        Counter::new()
    }
}
impl Mind for Counter {
    fn name(&self) -> &'static str {
        COUNTER
    }
    fn decide(&mut self, s: &Senses, last: Option<&Outcome>, _d: &Draws, _meter: &mut Meter) -> Choice {
        self.n += 1;
        if last.is_some() {
            self.outs += 1;
        }
        let i = s.options.iter().position(|o| o.act == act::REST && o.target.is_none()).unwrap_or(0);
        Choice { which: Which::Option(i), cause: Cause { need: None, kind: 4, strength: 0.0 } }
    }
    fn save(&self) -> Vec<u8> {
        let mut v = header(COUNTER);
        put_u64(&mut v, self.n);
        put_u64(&mut v, self.outs);
        put_u32(&mut v, self.inborn.len() as u32);
        for &x in self.inborn.iter() {
            put_f64(&mut v, x);
        }
        v
    }
    fn load(bytes: &[u8]) -> Self {
        let b = body_of(COUNTER, bytes);
        let u = |k: usize| u64::from_le_bytes(b[k..k + 8].try_into().unwrap());
        let n = u(0);
        let outs = u(8);
        let len = u32::from_le_bytes(b[16..20].try_into().unwrap()) as usize;
        let inborn = (0..len).map(|i| f64::from_le_bytes(b[20 + 8 * i..28 + 8 * i].try_into().unwrap())).collect();
        Counter { n, outs, inborn }
    }
    fn size_bytes(&self) -> usize {
        20 + 8 * self.inborn.len()
    }
    fn inborn(&self) -> Vec<f64> {
        self.inborn.clone()
    }
    fn set_inborn(&mut self, list: &[f64]) {
        self.inborn = list.to_vec();
    }
}

/// Contract 2 (kit only): carries out a list of acts, each named by the act and its own token for the thing it is made on
/// (none: an act with no target), then rests.
struct Script {
    plan: Vec<(u8, Option<u64>)>,
    step: usize,
}
impl Mind for Script {
    fn name(&self) -> &'static str {
        "kit-script"
    }
    fn decide(&mut self, s: &Senses, _last: Option<&Outcome>, _d: &Draws, _meter: &mut Meter) -> Choice {
        let mut pick = s.options.iter().position(|o| o.act == act::REST && o.target.is_none()).unwrap_or(0);
        if let Some(&(a, tok)) = self.plan.get(self.step) {
            let hit = s.options.iter().position(|o| {
                o.act == a
                    && match tok {
                        None => o.target.is_none(),
                        Some(t) => o.target.map_or(false, |k| s.things[k].token == t),
                    }
            });
            if let Some(i) = hit {
                pick = i;
                self.step += 1;
            }
        }
        Choice { which: Which::Option(pick), cause: Cause { need: None, kind: 4, strength: 0.0 } }
    }
    fn save(&self) -> Vec<u8> {
        let mut v = header("kit-script");
        put_u64(&mut v, self.step as u64);
        v
    }
    fn load(_bytes: &[u8]) -> Self {
        Script { plan: vec![], step: 0 }
    }
    fn size_bytes(&self) -> usize {
        8
    }
}

/// A bare world A ground (decay, food by rate, reach, plain readings) under contract `contract`, watching on or off.
fn c2_bare(contract: u8, watch: bool) -> crate::world::World {
    use crate::materials::*;
    use crate::world::*;
    let mut tb = table(false);
    add_big_rows(&mut tb);
    add_decay_rows(&mut tb);
    let mut settings = crate::situations::settings_a_food(true, true);
    settings.creatures = 0;
    settings.reach = REACH_A;
    settings.readings = READINGS_PLAIN;
    settings.contract = contract;
    settings.watch = watch;
    World::bare(tb, 1, settings)
}

fn give_brain(w: &mut crate::world::World, ci: usize, m: Box<dyn Mind>) {
    let at = (w.creatures[ci].x, w.creatures[ci].y);
    w.creatures[ci].brain = Some(Box::new(Brain::new(m, at)));
}

/// Items 1, 2 (shape) and 7: a bare world A ground at minute 600, an animal with a stone and a nut on its cell and another
/// animal beside it, contract 2 against 1.
fn contract_senses_check() -> (bool, String) {
    use crate::world::*;
    let run = |c2: bool| {
        let mut w = c2_bare(if c2 { 2 } else { 1 }, false);
        let ci = w.add_creature(30, 30);
        w.add_creature(31, 30);
        w.spawn(P_MEDIUM, 30, 30);
        w.spawn(P_NUT, 30, 30);
        w.tick = 600;
        peek(&w, ci)
    };
    let (a, b) = (run(true), run(false));
    let rows_ok = N_ROW == 24 && a.things.iter().all(|t| t.row.map_or(false, |r| r[..N_PROPS] == t.props) && t.doing.is_some()) && b.things.iter().all(|t| t.row.is_none() && t.doing.is_none());
    let marks2: Vec<u8> = a.options.iter().filter_map(|o| o.part.as_ref().map(|p| p.mark)).collect();
    let marks1: Vec<u8> = b.options.iter().filter_map(|o| o.part.as_ref().map(|p| p.mark)).collect();
    let pass = a.tick == 0
        && b.tick == 600
        && a.needs.len() == N_READ2
        && a.needs[6] == 0.0
        && a.needs[7] == 0.0
        && b.needs.len() == 6
        && a.inner.len() == N_INNER2
        && a.inner[9..].iter().all(|&v| v == 0.0)
        && b.inner.len() == N_INNER
        && rows_ok
        && !marks2.is_empty()
        && marks2.iter().all(|&m| m == 0)
        && marks1.iter().any(|&m| m != 0);
    (
        pass,
        format!(
            "contract 2: clock {}, readings {} (spare {} {}), inner senses {} (spare {:?}), rows of 24 with the watching block {}, part sorts {:?}; contract 1: clock {}, readings {}, inner {}, part sorts {:?}",
            a.tick,
            a.needs.len(),
            a.needs[6],
            a.needs[7],
            a.inner.len(),
            &a.inner[9..],
            rows_ok,
            marks2,
            b.tick,
            b.needs.len(),
            b.inner.len(),
            marks1
        ),
    )
}

/// Item 2: weight unknown before a grip that takes hold or a push that moves the thing, and known after; unknown after a
/// grip or push that fails; edge and end area known once touched; what a part holds all known. Four medium stones on
/// the animal's cell: A gripped then let go, B struck, C left alone, D pushed; and a log E on the cell, gripped and
/// pushed in vain (too heavy for either).
fn weight_known_check() -> (bool, String) {
    use crate::mind::act;
    use crate::world::*;
    let mut w = c2_bare(2, false);
    let ci = w.add_creature(30, 30);
    let mut ids: Vec<u32> = (0..4).map(|_| w.spawn(P_MEDIUM, 30, 30)).collect();
    ids.push(w.spawn(P_LOG, 30, 30));
    let tok: Vec<u64> = ids.iter().map(|&id| token_of(&w, ci, id as u64)).collect();
    let (log_x, log_y) = (w.things[ids[4] as usize].x, w.things[ids[4] as usize].y);
    give_brain(
        &mut w,
        ci,
        Box::new(Script { plan: vec![(act::GRIP, Some(tok[0])), (act::RELEASE, None), (act::STRIKE, Some(tok[1])), (act::PUSH, Some(tok[3])), (act::GRIP, Some(tok[4])), (act::PUSH, Some(tok[4]))], step: 0 }),
    );
    let row = |w: &World, k: usize| -> Row24 { peek(w, ci).things.iter().find(|t| t.token == tok[k]).and_then(|t| t.row).unwrap_or(ROW_UNKNOWN) };
    let before: Vec<Row24> = (0..5).map(|k| row(&w, k)).collect();
    let mut held_row: Option<Row24> = None;
    for _ in 0..80 {
        w.tick();
        if held_row.is_none() {
            held_row = peek(&w, ci).options.iter().find_map(|o| o.part.as_ref().and_then(|p| p.holds_row));
        }
    }
    let after: Vec<Row24> = (0..5).map(|k| row(&w, k)).collect();
    let c = &w.creatures[ci];
    let log = &w.things[ids[4] as usize];
    // the log was touched (both acts were made on it), not held, not moved, and its weight stays unknown
    let steps = c.brain.as_ref().map_or(0, |b| {
        let v = b.mind.save();
        u64::from_le_bytes(v[v.len() - 8..].try_into().unwrap())
    });
    let done = steps == 6 && log.place == crate::things::Place::Ground && (log.x, log.y) == (log_x, log_y);
    let e_ok = done && after[4][R_WEIGHT] == UNKNOWN && after[4][R_EDGE] == log.edge && c.held.iter().all(|h| *h != Some(ids[4]));
    let t0 = &w.things[ids[0] as usize];
    let wt = t0.total_weight() / c.body_weight;
    // review five A2, A3: places 14 (how much it stands out, reserved) to 23 (spare) read unknown
    let unknown_before = before.iter().all(|r| r[R_WEIGHT] == UNKNOWN && r[R_EDGE] == UNKNOWN && r[R_END] == UNKNOWN && r[R_WIDTH] > 0.0 && r[R_STANDOUT..].iter().all(|&v| v == UNKNOWN));
    let a_ok = after[0][R_WEIGHT] == wt && after[0][R_EDGE] == t0.edge && after[0][R_END] == t0.end_area;
    let b_ok = after[1][R_WEIGHT] == UNKNOWN && after[1][R_EDGE] == w.things[ids[1] as usize].edge;
    let c_ok = after[2][R_WEIGHT] == UNKNOWN && after[2][R_EDGE] == UNKNOWN;
    let t3 = &w.things[ids[3] as usize];
    let d_ok = after[3][R_WEIGHT] == wt && (t3.x, t3.y) != (30, 30);
    let h_ok = held_row.map_or(false, |r| r[R_WEIGHT] == wt && r[8] > 0.0 && r[R_EDGE] == t0.edge && r[R_STANDOUT..].iter().all(|&v| v == UNKNOWN));
    let pass = unknown_before && a_ok && b_ok && c_ok && d_ok && h_ok && e_ok;
    let f = |r: &Row24| format!("weight {:.4} edge {:.3} end {:.6}", r[R_WEIGHT], r[R_EDGE], r[R_END]);
    (
        pass,
        format!(
            "before: all unknown {}; after: gripped {} ({}); struck {} ({}); untouched {} ({}); pushed and moved {} ({}); log gripped and pushed in vain {} (acts done {} of 6, {}); held, as the part's row: {} ({}); weight / body weight {:.4}",
            unknown_before,
            a_ok,
            f(&after[0]),
            b_ok,
            f(&after[1]),
            c_ok,
            f(&after[2]),
            d_ok,
            f(&after[3]),
            e_ok,
            steps,
            f(&after[4]),
            h_ok,
            held_row.map_or("none seen".to_string(), |r| f(&r)),
            wt
        ),
    )
}

/// Item 3: animal B grips stone S and strikes stone T with the part that holds it; what A, beside it, perceives of B.
fn watch_check() -> (bool, String) {
    use crate::mind::act;
    use crate::world::*;
    let run = |watch: bool| -> (Option<Watch>, bool, bool) {
        let mut w = c2_bare(2, watch);
        let a = w.add_creature(30, 30);
        let b = w.add_creature(31, 30);
        let s = w.spawn(P_MEDIUM, 31, 30);
        let t = w.spawn(P_MEDIUM, 31, 30);
        give_brain(&mut w, a, Box::new(Counter::new()));
        let (ts, tt) = (token_of(&w, b, s as u64), token_of(&w, b, t as u64));
        give_brain(&mut w, b, Box::new(Script { plan: vec![(act::GRIP, Some(ts)), (act::STRIKE, Some(tt))], step: 0 }));
        let tb = token_of(&w, a, crate::mind::CR_BASE as u64 + b as u64);
        let tt_a = token_of(&w, a, t as u64);
        let mut got = None;
        let mut all_unknown = true;
        let mut things_unknown = true;
        for _ in 0..30 {
            w.tick();
            let sa = peek(&w, a);
            for th in sa.things.iter() {
                let d = th.doing.clone().unwrap_or(Watch::UNKNOWN);
                if th.token == tb {
                    if d != Watch::UNKNOWN {
                        all_unknown = false;
                    }
                    if got.is_none() && d.act == Some(act::STRIKE) {
                        got = Some(d);
                    }
                } else if d != Watch::UNKNOWN {
                    things_unknown = false;
                }
            }
        }
        // on: the strike names A's token for T and the row of S as A knows it (one cell east, weight and edge unknown)
        let ok = match got.as_ref() {
            Some(d) => {
                let sw = &w.things[s as usize];
                d.on == Some(tt_a) && d.part.is_some() && d.holds[2] == 1.0 && d.holds[R_WIDTH] == sw.wid / w.creatures[a].parts[0].len && d.holds[R_WEIGHT] == UNKNOWN && d.holds[R_EDGE] == UNKNOWN
            }
            None => false,
        };
        (got, ok && things_unknown, all_unknown && things_unknown)
    };
    let (on, on_ok, _) = run(true);
    let (off, _, off_unknown) = run(false);
    let pass = on_ok && off.is_none() && off_unknown;
    (
        pass,
        format!(
            "watching on: B's row seen by A names {} ({}); watching off: B's block unknown at every minute {}, never a strike {}",
            on.map_or("nothing".to_string(), |d| format!("act {:?}, part {:?}, A's token for the struck stone {}, held row east {} width {:.3} weight {} edge {}", d.act, d.part, d.on.is_some(), d.holds[2], d.holds[R_WIDTH], d.holds[R_WEIGHT], d.holds[R_EDGE])),
            on_ok,
            off_unknown,
            off.is_none()
        ),
    )
}

/// Item 4: the reserve reading counts lean above the death line.
fn reserve2_check() -> (bool, String) {
    use crate::body::{LEAN_BURN_KJ_PER_KG, LEAN_DEATH};
    let mut w = c2_bare(2, false);
    let ci = w.add_creature(30, 30);
    let r0 = readings2(&w, ci)[0];
    let founder = reserve_sum(&w.creatures[ci].body);
    {
        let b = &mut w.creatures[ci].body;
        b.fat = 0.0;
        b.g = 0.0;
        b.e_g = 0.0;
        b.lean = 0.8 * b.lean_full;
    }
    let b = &w.creatures[ci].body;
    let want = (0.8 - LEAN_DEATH) * b.lean_full * LEAN_BURN_KJ_PER_KG / founder;
    let r1 = readings2(&w, ci)[0];
    let p1 = plain_readings(&w, ci)[0];
    w.creatures[ci].body.lean = 0.59 * w.creatures[ci].body.lean_full;
    let r2 = readings2(&w, ci)[0];
    let pass = (r0 - 1.0).abs() < 1e-12 && r1 > 0.0 && (r1 - want).abs() < 1e-12 && p1 == 0.0 && r2 == 0.0;
    (pass, format!("a founder reads {:.6} (founder's sum {:.0} kJ); fat 0, gut empty, lean 0.8 of full: {:.6} (want {:.6}; the plain reading {}); lean below the line: {}", r0, founder, r1, want, p1, r2))
}

/// Contract 3: place 6 of the readings.
fn appetite3_check() -> (bool, String) {
    use crate::world::OFF_APPETITE;
    let run = |contract: u8, c3: bool, off: u8| -> (Vec<f64>, f64, bool) {
        let mut w = c2_bare(contract, false);
        w.settings.contract3 = c3;
        w.settings.fat_early = c3;
        w.settings.contract_off = off;
        let ci = w.add_creature(30, 30);
        let early = w.creatures[ci].body.early;
        let founder = reserve_sum(&crate::body::Body::new(w.creatures[ci].body.lean_full));
        let mut out = vec![];
        for d in [10000.0, 0.0, -10000.0] {
            let t = w.creatures[ci].body.fat_target();
            let b = &mut w.creatures[ci].body;
            b.e_g = 0.0;
            b.fat = t - d;
            out.push(readings2(&w, ci)[6]);
            assert_eq!(readings(&w, ci).len(), if contract == 2 { 8 } else { 6 });
        }
        (out, founder, early)
    };
    let (r3, unit, early) = run(2, true, 0);
    let (r2, _, _) = run(2, false, 0);
    let (ro, _, early_off) = run(2, true, OFF_APPETITE);
    let want = [10000.0 / unit, 0.0, -10000.0 / unit];
    let ok3 = (0..3).all(|k| (r3[k] - want[k]).abs() < 1e-9);
    let pass = ok3 && r2 == vec![0.0; 3] && ro == vec![0.0; 3] && early && early_off;
    (pass, format!("unit {:.3} kJ; contract 3: {:?} (want {:?}); contract 2: {:?}; contract 3 appetite off: {:?}; fat clock early {} (and with appetite off {})", unit, r3, want, r2, ro, early, early_off))
}

/// Item 5: eight stones at equal distances (four at 1 cell straight, four at 1 cell slant) are listed by token under
/// contract 2 and by their number in the world under contract 1.
fn tie_token_check() -> (bool, String) {
    use crate::world::*;
    let run = |contract: u8| -> (Vec<(i32, u64, u32)>, Vec<u32>) {
        let mut w = c2_bare(contract, false);
        let ci = w.add_creature(30, 30);
        let mut ids = vec![];
        for (dx, dy) in [(1, 0), (0, 1), (-1, 0), (0, -1), (1, 1), (-1, 1), (-1, -1), (1, -1)] {
            ids.push(w.spawn(P_MEDIUM, 30 + dx, 30 + dy));
        }
        let s = peek(&w, ci);
        let mut out = vec![];
        for th in s.things.iter() {
            if let Some(&id) = ids.iter().find(|&&id| token_of(&w, ci, id as u64) == th.token) {
                let d2 = (th.props[2] * th.props[2] + th.props[3] * th.props[3]) as i32;
                out.push((d2, th.token, id));
            }
        }
        (out, ids)
    };
    let (a, _) = run(2);
    let (b, _) = run(1);
    let by_token = a.windows(2).all(|p| (p[0].0, p[0].1) <= (p[1].0, p[1].1));
    let by_id = b.windows(2).all(|p| (p[0].0, p[0].2) <= (p[1].0, p[1].2));
    let ida: Vec<u32> = a.iter().map(|x| x.2).collect();
    let idb: Vec<u32> = b.iter().map(|x| x.2).collect();
    let pass = a.len() == 8 && b.len() == 8 && by_token && by_id && ida != idb;
    (pass, format!("contract 2 order by (distance, token) {} (things {:?}); contract 1 by (distance, number) {} (things {:?})", by_token, ida, by_id, idb))
}

/// Item 6: a mind given an inborn list gives the same list back, also after saving and loading; the judge's hand-over.
fn inborn_check() -> (bool, String) {
    let list = vec![1.5, -2.0, 3.25];
    let m = make_with(COUNTER, &list).expect("kit-counter");
    let back = m.inborn();
    let loaded = load_named(COUNTER, &m.save()).expect("load").inborn();
    let random = make_with("random", &list).expect("random").inborn();
    let mut w = c2_bare(2, false);
    for &(x, y) in [(10, 10), (20, 20)].iter() {
        let ci = w.add_creature(x, y);
        give_brain(&mut w, ci, make(COUNTER).unwrap());
    }
    give_inborn(&mut w, &list);
    let given = w.creatures.iter().all(|c| c.brain.as_ref().map_or(false, |b| b.mind.inborn() == list && b.inborn == list));
    let pass = back == list && loaded == list && random.is_empty() && given;
    (pass, format!("given {:?}: gives back {:?}; after save and load {:?}; a mind with no inborn numbers (random) gives {:?}; every animal's mind of a world given the list {}", list, back, loaded, random, given))
}

/// Item 8: minds that ask for the whole world or the truth are refused under their own names unless they are the tools.
fn refusal_check() -> (bool, String) {
    let cracker = NutCracker { eaten: 0, mode: 0, stage: 0 };
    let test = contract_refusal(&cracker);
    let names = ["grazer", "idler", "thrifty", "finder", "knower", "random", "still"];
    let got: Vec<(&str, bool)> = names.iter().map(|n| (*n, contract_refusal(make(n).unwrap().as_ref()).is_some())).collect();
    // the judge passes the grazer under contract 2 and stops at the next check (no lives are made for world A), so
    // nothing runs
    let args: Vec<String> = "--mind grazer --seeds 11..11 --out unused --lives-out unused --world a --readings plain --contract 2".split(' ').map(|s| s.to_string()).collect();
    let judged = crate::judge::judge_command(&args, None);
    let want = [false; 7];
    let pass = test.as_deref().map_or(false, |t| t.contains("kit-nutcracker")) && got.iter().zip(want.iter()).all(|(g, w)| g.1 == *w) && judged.as_ref().err().map_or(false, |e| e.contains("--lives-out"));
    (pass, format!("a test mind that asks for the world: {}; refused {:?}; the judge with --contract 2 and the grazer gets past the refusal: {}", test.unwrap_or("not refused".to_string()), got, judged.err().unwrap_or("ran".to_string())))
}

/// Item 9: world A's fingerprint under contract 2 holds every brain's saved state and the timers of patches, hives and
/// root spots; under contract 1 it does not.
fn fingerprint_check() -> (bool, String) {
    let pair = |c2: bool| -> (u64, u64, u64) {
        let mut e = crate::situations::E15::all();
        e.contract2 = c2;
        let mk = || crate::situations::world_a_e15(11, "random", true, true, 4, true, false, e);
        let (w1, mut w2, mut w3) = (mk(), mk(), mk());
        let mut bytes = header("random");
        put_u64(&mut bytes, 5);
        w2.creatures[0].brain.as_mut().unwrap().mind = load_named("random", &bytes).unwrap();
        if let Some(p) = w3.patches.first_mut() {
            p.timer += 60;
        }
        (w1.state_hash(), w2.state_hash(), w3.state_hash())
    };
    let (a1, a2, a3) = pair(true);
    let (b1, b2, b3) = pair(false);
    let pass = a1 != a2 && a1 != a3 && b1 == b2 && b1 == b3;
    (pass, format!("contract 2: {:016x}, one brain's state changed {:016x}, a patch's timer changed {:016x}; contract 1: {:016x}, {:016x}, {:016x}", a1, a2, a3, b1, b2, b3))
}

/// Item 10: `--reborn-at 2`: two counting minds given an inborn list; the second animal dies on day 1. At the first minute
/// of day 2 the living one's mind is made afresh (its count starts again, its list is the same, its first decision had
/// no outcome); the dead one's is untouched.
fn reborn_check() -> (bool, String) {
    use crate::world::*;
    let mut w = c2_bare(1, false);
    for &(x, y) in [(10, 10), (40, 40)].iter() {
        let ci = w.add_creature(x, y);
        give_brain(&mut w, ci, make(COUNTER).unwrap());
    }
    let list = vec![0.5, 7.0];
    give_inborn(&mut w, &list);
    w.reborn_at = Some(2);
    let read = |w: &World, ci: usize| -> (u64, u64, Vec<f64>) {
        let m = load_named(COUNTER, &w.creatures[ci].brain.as_ref().unwrap().mind.save()).unwrap();
        let b = m.save();
        let h = b[0] as usize + 1;
        (u64::from_le_bytes(b[h..h + 8].try_into().unwrap()), u64::from_le_bytes(b[h + 8..h + 16].try_into().unwrap()), m.inborn())
    };
    while w.tick < DAY {
        w.tick();
    }
    w.die(1, "hunger");
    let dead0 = read(&w, 1);
    while w.tick < 2 * DAY {
        w.tick();
    }
    let before = read(&w, 0);
    while w.tick < 2 * DAY + 120 {
        w.tick();
    }
    let after = read(&w, 0);
    let dead1 = read(&w, 1);
    let pass = before.0 > 100 && before.1 + 1 == before.0 && after.0 >= 1 && after.0 < 20 && after.1 + 1 == after.0 && after.2 == list && dead0 == dead1;
    (pass, format!("living animal: decisions {} (outcomes {}) just before the first minute of day 2; {} (outcomes {}) two hours into day 2, list {:?}; the dead one's mind unchanged {}", before.0, before.1, after.0, after.1, after.2, dead0 == dead1))
}

// ---------- review five: the contract's mends, the hold, the inborn cap ----------

/// Review five (kit only): carries out a list of acts, each named by the act, its own token for the thing (none: no
/// target) and the place in the body of the part (none: any); keeps what it is told back after each (the act, the share,
/// cut short and the four spare places); then rests.
struct Teller {
    plan: Vec<(u8, Option<u64>, Option<u8>)>,
    step: usize,
    prev: Option<u8>,
    told: Vec<(u8, f64, f64, [f64; 4])>,
}
impl Teller {
    fn new(plan: Vec<(u8, Option<u64>, Option<u8>)>) -> Teller {
        Teller { plan, step: 0, prev: None, told: vec![] }
    }
}
impl Mind for Teller {
    fn name(&self) -> &'static str {
        "kit-teller"
    }
    fn decide(&mut self, s: &Senses, last: Option<&Outcome>, _d: &Draws, _meter: &mut Meter) -> Choice {
        if let (Some(o), Some(a)) = (last, self.prev) {
            self.told.push((a, o.share, o.cut_short, o.spare));
        }
        let mut pick = s.options.iter().position(|o| o.act == act::REST && o.target.is_none()).unwrap_or(0);
        if let Some(&(a, tok, part)) = self.plan.get(self.step) {
            let hit = s.options.iter().position(|o| {
                o.act == a
                    && match tok {
                        None => o.target.is_none(),
                        Some(t) => o.target.map_or(false, |k| s.things[k].token == t),
                    }
                    && part.map_or(true, |p| o.part.as_ref().map_or(false, |q| q.index == p))
            });
            if let Some(i) = hit {
                pick = i;
                self.step += 1;
            }
        }
        self.prev = Some(s.options[pick].act);
        Choice { which: Which::Option(pick), cause: Cause { need: None, kind: 4, strength: 0.0 } }
    }
    fn save(&self) -> Vec<u8> {
        let mut v = header("kit-teller");
        put_u64(&mut v, self.step as u64);
        put_u32(&mut v, self.told.len() as u32);
        for &(a, sh, cut, sp) in self.told.iter() {
            put_u32(&mut v, a as u32);
            put_f64(&mut v, sh);
            put_f64(&mut v, cut);
            for x in sp.iter() {
                put_f64(&mut v, *x);
            }
        }
        v
    }
    fn load(_bytes: &[u8]) -> Self {
        Teller::new(vec![])
    }
    fn size_bytes(&self) -> usize {
        8
    }
}

/// What a Teller was told, read back from its saved state: (act, share, cut short, spare places).
fn teller_told(bytes: &[u8]) -> (u64, Vec<(u8, f64, f64, [f64; 4])>) {
    let b = body_of("kit-teller", bytes);
    let f = |k: usize| f64::from_le_bytes(b[k..k + 8].try_into().unwrap());
    let step = u64::from_le_bytes(b[0..8].try_into().unwrap());
    let n = u32::from_le_bytes(b[8..12].try_into().unwrap()) as usize;
    let mut out = vec![];
    let mut k = 12;
    for _ in 0..n {
        let a = u32::from_le_bytes(b[k..k + 4].try_into().unwrap()) as u8;
        out.push((a, f(k + 4), f(k + 12), [f(k + 20), f(k + 28), f(k + 36), f(k + 44)]));
        k += 52;
    }
    (step, out)
}

/// Review five A2 and A5 item 2: one animal with a nut N, a medium stone S, a flat stone F, a log L (fixed) and a medium
/// stone H lifted 2 m (out of every reach) on its cell strikes N with the jaw, grips S with forelimb 2, strikes N with it,
/// pushes F and then L with hindlimb 4, strikes H with the jaw, lets go of S, then rests. Returns what it was told, the share expected for the jaw's strike
/// and the push (worked out before the run with the meeting rules' own numbers), and H's hardness and edge as it then
/// senses them (props[8]; row place 12 under contract 2).
#[allow(clippy::type_complexity)]
fn teller_run(contract: u8) -> (u64, Vec<(u8, f64, f64, [f64; 4])>, f64, f64, f64, f64) {
    use crate::world::*;
    let mut w = c2_bare(contract, false);
    let ci = w.add_creature(30, 30);
    let n = w.spawn(P_NUT, 30, 30);
    let s = w.spawn(P_MEDIUM, 30, 30);
    let l = w.spawn(P_LOG, 30, 30);
    let h = w.spawn(P_MEDIUM, 30, 30);
    let fl = w.spawn(P_FLAT, 30, 30);
    w.things[h as usize].height = 2.0;
    let tok = |id: u32| Some(token_of(&w, ci, id as u64));
    let jaw_share = {
        let nut = &w.things[n as usize];
        crate::meet::strike_calc(&w, &w.creatures[ci].parts[1], None, nut).depth / nut.break_thick()
    };
    let push_share = w.creatures[ci].parts[4].push() / (w.things[fl as usize].total_weight() * 9.8 * 0.6);
    let plan = vec![
        (act::STRIKE, tok(n), Some(1)),
        (act::GRIP, tok(s), Some(2)),
        (act::STRIKE, tok(n), Some(2)),
        (act::PUSH, tok(fl), Some(4)),
        (act::PUSH, tok(l), Some(4)),
        (act::STRIKE, tok(h), Some(1)),
        (act::RELEASE, None, Some(2)),
    ];
    give_brain(&mut w, ci, Box::new(Teller::new(plan)));
    let th = token_of(&w, ci, h as u64);
    for _ in 0..40 {
        w.tick();
    }
    let (step, told) = teller_told(&w.creatures[ci].brain.as_ref().unwrap().mind.save());
    let sh = peek(&w, ci).things.into_iter().find(|t| t.token == th);
    let hard = sh.as_ref().map_or(f64::NAN, |t| t.props[8]);
    let edge = sh.as_ref().and_then(|t| t.row).map_or(f64::NAN, |r| r[R_EDGE]);
    (step, told, jaw_share, push_share, hard, edge)
}

/// Review five A2: what a brain is told after an act under contract 2: the share, cut short (0) and four spare places.
fn share_check() -> (bool, String) {
    let (step, told, jaw, push, _, _) = teller_run(2);
    let (_, told1, _, _, _, _) = teller_run(1);
    let at = |k: usize| told.get(k).map_or(f64::NAN, |t| t.1);
    let acts: Vec<u8> = told.iter().map(|t| t.0).collect();
    let want_acts = vec![act::STRIKE, act::GRIP, act::STRIKE, act::PUSH, act::PUSH, act::STRIKE, act::RELEASE];
    let rest_unknown = told.iter().skip(7).all(|t| t.0 == act::REST && t.1 == UNKNOWN);
    let fixed_ok = told.iter().all(|t| t.2 == 0.0 && t.3.iter().all(|&v| v == UNKNOWN));
    let c1_unknown = told1.iter().all(|t| t.1 == UNKNOWN);
    let pass = step == 7
        && told.len() > 8
        && acts[..7] == want_acts[..]
        && at(0) == jaw
        && jaw > 0.0
        && jaw < 1.0
        && at(1) >= 1.0
        && at(2) > 1.0
        && at(3) == push
        && push > 1.0
        && at(4) == UNKNOWN
        && at(5) == 0.0
        && at(6) == UNKNOWN
        && rest_unknown
        && fixed_ok
        && c1_unknown;
    (
        pass,
        format!(
            "acts done {} of 7; shares told: jaw on the nut {:.4} (worked out before {:.4}), grip of the stone {:.3}, the held stone on the nut {:.3}, push of the flat stone {:.4} (worked out before {:.4}), push of the log (fixed) {}, jaw on the stone out of reach {}, letting go {}, rests unknown {}; cut short 0 and spare places unknown on every outcome {}; under contract 1 every share unknown {}",
            step,
            at(0),
            jaw,
            at(1),
            at(2),
            at(3),
            push,
            at(4),
            at(5),
            at(6),
            rest_unknown,
            fixed_ok,
            c1_unknown
        ),
    )
}

/// Review five A5 item 2: a strike that could not reach a thing does not make its hardness or edge known under contract
/// 2; under contract 1 it does (as before).
fn touch_reach_check() -> (bool, String) {
    let (_, _, _, _, hard2, edge2) = teller_run(2);
    let (_, _, _, _, hard1, _) = teller_run(1);
    let pass = hard2 == UNKNOWN && edge2 == UNKNOWN && hard1 > 0.0;
    (pass, format!("the stone 2 m up, struck at with the jaw: contract 2 hardness {} edge {}; contract 1 hardness {}", hard2, edge2, hard1))
}

/// Review five A1: A rests beside B; B takes in a kernel K lying on its cell, then strikes A, then rests. What A's row of
/// B says, with watching on and off.
fn watch_block_check() -> (bool, String) {
    use crate::world::*;
    #[allow(clippy::type_complexity)]
    let run = |watch: bool| -> (Option<Watch>, Option<Watch>, Option<Watch>, Option<Watch>, bool, u64, f64, bool) {
        let mut w = c2_bare(2, watch);
        let a = w.add_creature(30, 30);
        let b = w.add_creature(31, 30);
        let k = w.spawn(P_KERNEL, 31, 30);
        give_brain(&mut w, a, Box::new(Counter::new()));
        let tk = token_of(&w, b, k as u64);
        let ta = token_of(&w, b, crate::mind::CR_BASE as u64 + a as u64);
        give_brain(&mut w, b, Box::new(Teller::new(vec![(act::TAKEIN, Some(tk), Some(1)), (act::STRIKE, Some(ta), Some(2))])));
        let tb = token_of(&w, a, crate::mind::CR_BASE as u64 + b as u64);
        let tk_a = token_of(&w, a, k as u64);
        let k_len = w.things[k as usize].len / w.creatures[a].parts[0].len;
        let of_b = |w: &World| -> Option<Watch> { peek(w, a).things.into_iter().find(|t| t.token == tb).and_then(|t| t.doing) };
        w.tick();
        let after_eat = of_b(&w);
        let k_gone = w.things[k as usize].place == crate::things::Place::Gone;
        w.tick();
        let after_strike = of_b(&w);
        while w.tick < 30 {
            w.tick();
        }
        let resting = of_b(&w);
        while w.tick < 70 {
            w.tick();
        }
        let late = of_b(&w);
        (after_eat, after_strike, resting, late, k_gone, tk_a, k_len, w.creatures[b].alive)
    };
    let (e, s, r, l, gone, tk_a, k_len, _) = run(true);
    let (e0, s0, r0, l0, _, _, _, _) = run(false);
    let u = Watch::UNKNOWN;
    let eat_ok = e.as_ref().map_or(false, |d| {
        d.act == Some(act::TAKEIN) && d.part == Some(1) && d.on == Some(tk_a) && d.target[0] == k_len && d.target[1] <= 1.0 && d.fed == Some(true) && d.changed == Some(true) && d.minutes == 1.0 && d.spare.iter().all(|&v| v == UNKNOWN)
    }) && gone;
    let strike_ok = s.as_ref().map_or(false, |d| d.act == Some(act::STRIKE) && d.part == Some(2) && d.on == Some(ME) && d.target == ROW_UNKNOWN && d.fed == Some(false) && d.minutes == 1.0);
    let parts_ok = |d: &Watch| d.parts_hold[..7].iter().all(|&p| p == Some(false)) && d.parts_hold[7..].iter().all(|&p| p.is_none());
    let rest_ok = r.as_ref().map_or(false, |d| d.now == Some(act::REST) && d.act == Some(act::STRIKE) && d.minutes == 29.0 && parts_ok(d));
    let late_ok = l.as_ref().map_or(false, |d| d.now == Some(act::REST) && d.act.is_none() && d.minutes == UNKNOWN && d.on.is_none() && d.target == ROW_UNKNOWN && parts_ok(d));
    let off_ok = [e0, s0, r0, l0].iter().all(|d| d.as_ref() == Some(&u));
    let pass = eat_ok && strike_ok && rest_ok && late_ok && off_ok;
    let f = |d: &Option<Watch>| d.as_ref().map_or("not seen".to_string(), |d| format!("now {:?} act {:?} part {:?} minutes {} on {} target length {} fed {:?} changed {:?}", d.now, d.act, d.part, d.minutes, d.on.map_or("none".to_string(), |t| if t == ME { "me".to_string() } else { "a token".to_string() }), d.target[0], d.fed, d.changed));
    (
        pass,
        format!(
            "watching on: after B ate the kernel (gone from the world {}): {} ({}); after B struck A: {} ({}); B resting 29 minutes after: {} ({}); 69 minutes after: {} ({}); watching off: unknown at every look {}",
            gone,
            f(&e),
            eat_ok,
            f(&s),
            strike_ok,
            f(&r),
            rest_ok,
            f(&l),
            late_ok,
            off_ok
        ),
    )
}

/// Review five A4 (kit only): says no to the truth door when first asked, yes ever after.
struct Door {
    asked: std::cell::Cell<u32>,
}
impl Mind for Door {
    fn name(&self) -> &'static str {
        "kit-door"
    }
    fn reads_truth(&self) -> bool {
        let n = self.asked.get();
        self.asked.set(n + 1);
        n >= 1
    }
    fn decide(&mut self, s: &Senses, _last: Option<&Outcome>, _d: &Draws, _meter: &mut Meter) -> Choice {
        let i = s.options.iter().position(|o| o.act == act::REST && o.target.is_none()).unwrap_or(0);
        Choice { which: Which::Option(i), cause: Cause { need: None, kind: 4, strength: 0.0 } }
    }
    fn save(&self) -> Vec<u8> {
        header("kit-door")
    }
    fn load(_bytes: &[u8]) -> Self {
        Door { asked: std::cell::Cell::new(0) }
    }
    fn size_bytes(&self) -> usize {
        4
    }
}

/// Review five A4: a mind that says no when asked before the run (the judge's refusal) and yes at its decisions is
/// stopped under contract 2 with a message that names it; under contract 1 it runs as before.
fn door_check() -> (bool, String) {
    let run = |contract: u8| -> (bool, Option<String>) {
        let door = Door { asked: std::cell::Cell::new(0) };
        let before = contract_refusal(&door).is_none();
        let mut w = c2_bare(contract, false);
        let ci = w.add_creature(30, 30);
        w.creatures[ci].brain = Some(Box::new(Brain::made_as(Box::new(door), (30, 30), "kit-door")));
        let prev = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            for _ in 0..30 {
                w.tick();
            }
        }));
        std::panic::set_hook(prev);
        let msg = r.err().map(|p| p.downcast_ref::<String>().cloned().or(p.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or("a stop with no message".to_string()));
        (before, msg)
    };
    let (b2, m2) = run(2);
    let (b1, m1) = run(1);
    let pass = b2 && b1 && m2.as_deref().map_or(false, |m| m.contains("kit-door") && m.contains("truth")) && m1.is_none();
    (pass, format!("refused before the run: contract 2 {}, contract 1 {}; contract 2: {}; contract 1: {}", !b2, !b1, m2.unwrap_or("not stopped".to_string()), m1.unwrap_or("not stopped".to_string())))
}

/// Review five B5: the judge refuses an inborn list of more than 64 numbers and hands a shuffled one over in an order
/// that only the shuffle seed decides.
fn inborn_cap_check() -> (bool, String) {
    use crate::judge::inborn_ready;
    // review six: numbers within -8 and 8 on the 1/256 grid, which the judge's rounding leaves as they are
    let list: Vec<f64> = (0..10).map(|k| k as f64 / 2.0).collect();
    let long = inborn_ready(vec![0.0; 65], None);
    let full = inborn_ready(vec![0.5; 64], None).map(|v| v.len());
    let plain = inborn_ready(list.clone(), None).unwrap_or_default();
    let a = inborn_ready(list.clone(), Some(7)).unwrap_or_default();
    let a2 = inborn_ready(list.clone(), Some(7)).unwrap_or_default();
    let b = inborn_ready(list.clone(), Some(8)).unwrap_or_default();
    let mut sorted = a.clone();
    sorted.sort_by(|x, y| x.partial_cmp(y).unwrap());
    let pass = long.is_err() && full == Ok(64) && plain == list && sorted == list && a != list && a == a2 && a != b;
    (pass, format!("65 numbers: {}; 64 numbers: {:?}; unshuffled kept {}; shuffled by seed 7 {:?} (again the same {}), by seed 8 {:?}", long.err().unwrap_or("taken".to_string()), full, plain == list, a, a == a2, b))
}

/// Review five B4, `--hold-at 1` (any world; contract 1 here): two counting minds. At the end of each day from day 1 on,
/// each count equals the count saved at the first minute of day 1 plus that day's decisions.
fn hold_check() -> (bool, String) {
    use crate::world::*;
    let mut w = c2_bare(1, false);
    for &(x, y) in [(10, 10), (40, 40)].iter() {
        let ci = w.add_creature(x, y);
        give_brain(&mut w, ci, make(COUNTER).unwrap());
    }
    w.hold_at = Some(1);
    // per day end (days 0 to 3; with no water the animals die of thirst on day 4) and animal: (the mind's count, the
    // world's count of decisions)
    let mut ends: Vec<Vec<(u64, u64)>> = vec![];
    for k in 1..=4 {
        while w.tick < k * DAY {
            w.tick();
        }
        ends.push(w.creatures.iter().map(|c| c.brain.as_ref().map_or((0, 0), |b| (count_after_name(&b.mind.save()), b.decisions))).collect());
    }
    let mut ok = true;
    let mut rows = vec![];
    for ci in 0..2 {
        let saved = ends[0][ci].0;
        for d in 1..=3usize {
            let day_dec = ends[d][ci].1 - ends[d - 1][ci].1;
            ok &= ends[d][ci].0 == saved + day_dec && day_dec > 100;
            rows.push(format!("animal {} day {}: count {} = {} + {}", ci, d, ends[d][ci].0, saved, day_dec));
        }
        ok &= ends[3][ci].1 > ends[3][ci].0 + 2 * 100;
    }
    (ok, format!("count saved at the first minute of day 1 (end of day 0) and each day's end from day 1: {}; decisions made by the end of day 3 {} and {}", rows.join("; "), ends[3][0].1, ends[3][1].1))
}

/// Item 11: the grid counts the two forelimbs as one and the two hindlimbs as one, and leaves out of a take-in what the
/// part holds.
fn measures_parts_check() -> (bool, String) {
    use crate::measures::Way;
    use crate::mind::{act, Opt, Target};
    use crate::things::Place;
    use crate::world::*;
    let mut w = c2_bare(1, false);
    let ci = w.add_creature(30, 30);
    let stone = w.spawn(P_MEDIUM, 30, 30);
    let kernel = w.spawn(P_KERNEL, 30, 30);
    let held = w.spawn(P_SMALL, 30, 30);
    w.things[held as usize].place = Place::Held(ci as u8, 1);
    w.reindex(held);
    w.creatures[ci].held[1] = Some(held);
    let mut rec = crate::measures::Rec::new(&w);
    let mut way = |a: u8, part: u8, t: u32| -> Way {
        let mark = w.creatures[ci].parts[part as usize].mark;
        Way::of(rec.pre(&w, ci, &Opt { act: a, part, mark, target: Target::Thing(t) }).and_then(|p| p.way).expect("on the grid"))
    };
    let parts: Vec<u8> = [2u8, 3, 4, 5, 6].iter().map(|&p| way(act::STRIKE, p, stone).part).collect();
    let take = way(act::TAKEIN, 1, kernel);
    let strike_jaw = way(act::STRIKE, 1, stone);
    let pass = parts == vec![2, 2, 4, 4, 6] && take.hold == 0 && strike_jaw.hold == 1;
    (pass, format!("strikes with parts 2, 3, 4, 5, 6 counted as parts {:?}; a take-in by the jaw holding a stone counts holding {}; a strike by it {}", parts, take.hold, strike_jaw.hold))
}

/// Item 11: two animals each grip a kernel, let go and eat it, five times: the take-in holds, the grip does not.
fn measures_grip_eat_check() -> (bool, String) {
    use crate::measures::Way;
    let (ways, eaten, mins, _) = measures_hand_run_mode(None, 1);
    let take = Way { act: 3, part: 1, hold: 0, weight: 1, hard: 0, inside: 0, high: 0 }.index();
    let words: Vec<String> = ways.iter().map(|&c| Way::of(c).words()).collect();
    let pass = ways == vec![take] && eaten == vec![5, 5];
    (pass, format!("kernels eaten {:?} in {} minutes; ways that hold {}: {}", eaten, mins, ways.len(), words.join(" | ")))
}

/// World A worlds built for the E16 checks: `n` finders (none for 0), every E15 setting on, the E16 settings given.
/// docs/LOG.md E18 to E20: world A with 6 finders, every E15 setting on, the ledger kept, and the three world settings as
/// given (fat limit 0 = off).
fn e18_world(seed: u64, fat_limit: f64, sizes: bool, ground: bool) -> crate::world::World {
    let mut e = crate::situations::E15::all();
    e.ledger = true;
    e.fat_limit = fat_limit;
    e.sizes = sizes;
    e.ground = ground;
    crate::situations::world_a_e15(seed, crate::finder::NAME, true, true, 6, true, false, e)
}

fn run_hash(mut w: crate::world::World, days: i64) -> u64 {
    for _ in 0..(days * crate::world::DAY) {
        w.tick();
    }
    w.finish();
    w.state_hash()
}

/// The world the fickle-pen `hash` command makes with `--world a --decay on --food rate --reach on --readings plain
/// --tired cost --looks dealt --look-limit 120 --creatures 6 --minds finder` and the three E18 to E20 settings as given.
fn e18_hash_world(seed: u64, fat_limit: f64, sizes: bool, ground: bool) -> crate::world::World {
    use crate::world::*;
    let mut s = crate::situations::settings_a_food(true, true);
    s.creatures = 6;
    s.reach = REACH_A;
    s.look_limit = 120;
    s.readings = READINGS_PLAIN;
    s.tired = TIRED_COST;
    s.looks_dealt = true;
    s.fat_cap = if fat_limit > 0.0 { fat_limit } else { crate::body::FAT_CAP_SHARE };
    s.sizes_dealt = sizes;
    s.ground_dealt = ground;
    World::new_with(seed, false, s, &vec![crate::finder::NAME.to_string(); 6])
}

/// E18 to E20 off: world 11 for 3 days hashes as recorded before the three settings were built (the `hash` command of
/// that build, `e18_hash_world`), with each left off and with each set off explicitly (fat limit 0.8, the body's own;
/// sizes and ground fixed); sizes dealt and ground dealt each change the hash.
fn e18_off_unchanged_check() -> (bool, String) {
    let want = 0xfcecc24df99efae0u64;
    let (h0, h1, hf, hs, hg) = std::thread::scope(|sc| {
        let a = sc.spawn(|| run_hash(e18_hash_world(11, 0.0, false, false), 3));
        let b = sc.spawn(|| run_hash(e18_hash_world(11, crate::body::FAT_CAP_SHARE, false, false), 3));
        let c = sc.spawn(|| run_hash(e18_hash_world(11, 0.2, false, false), 3));
        let d = sc.spawn(|| run_hash(e18_hash_world(11, 0.0, true, false), 3));
        let e = sc.spawn(|| run_hash(e18_hash_world(11, 0.0, false, true), 3));
        (a.join().unwrap(), b.join().unwrap(), c.join().unwrap(), d.join().unwrap(), e.join().unwrap())
    });
    // the fat limit acts only once some fat passes 0.2 of lean weight; whether that happens in 3 days is not asked
    let pass = h0 == want && h1 == want && hs != want && hg != want;
    (pass, format!("off {:016x}, fat limit 0.8 set {:016x} (recorded {:016x}); fat limit 0.2 {:016x}; sizes dealt {:016x}; ground dealt {:016x}", h0, h1, want, hf, hs, hg))
}

/// E18: a body fed all it can hold at rest for 80 days with the fat limit 0.2 reaches the limit (0.2 x full lean x 33,500
/// kJ) and never passes it; and in world A with the limit every animal's limit is that share of its lean mass and no
/// animal's fat passes it at any minute of 5 days.
fn fat_limit_check() -> (bool, String) {
    use crate::body::*;
    let mut b = Body::new(5.4);
    b.cap_share = 0.2;
    let cap = 0.2 * 5.4 * FAT_KJ_PER_KG;
    let mut over = 0.0f64;
    let mut top = 0.0f64;
    let i = MinuteIn { temp: 20.0, k: 1.0, held: 0.0, wet: false, huddle: 0, effort: 1.0 };
    for _day in 0..80 {
        b.new_day(720.0, false);
        for _m in 0..1440 {
            // a gram of dry matter at 20 kJ a gram whenever it fits
            b.eat(0.001, 20.0, 0.002, 120.0);
            b.minute(&i);
            over = over.max(b.fat - b.fat_cap());
            top = top.max(b.fat);
        }
    }
    let body_ok = (b.fat_cap() - cap).abs() < 1e-9 && over <= 0.0 && (top - cap).abs() < 1e-6;
    let mut w = e18_world(11, 0.2, false, false);
    let caps_ok = w.creatures.iter().all(|c| (c.body.fat_cap() - 0.2 * c.body.lean_full * FAT_KJ_PER_KG).abs() < 1e-9);
    let mut wover = f64::NEG_INFINITY;
    for _ in 0..(5 * crate::world::DAY) {
        w.tick();
        for c in w.creatures.iter() {
            wover = wover.max(c.body.fat - c.body.fat_cap());
        }
    }
    (
        body_ok && caps_ok && wover <= 0.0,
        format!("body: limit {:.1} kJ, highest fat {:.3} kJ, most above the limit {:.3e}; world 11: limits at 0.2 of lean {}, most above the limit {:.1} kJ", b.fat_cap(), top, over, caps_ok, wover),
    )
}

/// E19: with sizes dealt, worlds 11 and 12 give the nut and the small stone different kind factors; two small stones of
/// world 11 differ in weight; every thing's length over its kind's is the square root of its weight over its kind's;
/// a nut's kernel is scaled by the nut's own factor; and the ledger closes over 4 days of 6 finders.
fn sizes_dealt_check() -> (bool, String) {
    use crate::world::*;
    let a = e18_world(11, 0.0, true, false);
    let b = e18_world(12, 0.0, true, false);
    let kinds_differ = a.kind_factor(P_NUT) != b.kind_factor(P_NUT) && a.kind_factor(P_SMALL) != b.kind_factor(P_SMALL);
    let stones: Vec<f64> = a.things.iter().filter(|t| t.label == "small stone").map(|t| t.weight).collect();
    let things_differ = stones.len() >= 2 && stones[0] != stones[1];
    let mut worst = 0.0f64;
    for t in a.things.iter() {
        if let Some(p) = a.protos.iter().find(|p| p.label == t.label && p.weight > 0.0 && p.len > 0.0) {
            // a stand's fruit has its own weight (food by rate), scaled by its factor
            let stand_fruit = t.plant >= 0 && a.plants[t.plant as usize].cycle > 0;
            if t.place == crate::things::Place::Gone || stand_fruit {
                continue;
            }
            worst = worst.max(((t.len / p.len) - (t.weight / p.weight).sqrt()).abs());
        }
    }
    // a nut made now holds a kernel of the kernel's prototype weight times the nut's factor
    let mut a = a;
    let nut = a.spawn(P_NUT, 30, 30);
    let mut kernel_ok = a.things.iter().filter(|t| t.place == crate::things::Place::Inside(nut)).count() == 1 && a.things[nut as usize].size != 1.0;
    for t in a.things.iter() {
        if let crate::things::Place::Inside(n) = t.place {
            if a.things[n as usize].label == "nut" {
                kernel_ok &= (t.weight - a.protos[P_KERNEL].weight * a.things[n as usize].size).abs() < 1e-12;
            }
        }
    }
    let mut w = e18_world(11, 0.0, true, false);
    for _ in 0..(4 * DAY) {
        w.tick();
    }
    w.finish();
    let l = w.ledger.as_ref().unwrap();
    let st = crate::ledger::Stock::of(&w);
    let (rk, rg) = l.residual(&st);
    let grown = (l.grown.kj + l.placed.kj, l.grown.g + l.placed.g);
    let ledger_ok = rk.abs() < 1e-6 * grown.0 && rg.abs() < 1e-6 * grown.1;
    (
        kinds_differ && things_differ && worst < 1e-9 && kernel_ok && ledger_ok,
        format!(
            "nut factor world 11 {:.4}, world 12 {:.4}; small stone {:.4} and {:.4}; first two small stones {:.4} and {:.4} kg; worst length against root of weight {:.2e}; kernels scaled by their nut {}; ledger residual {:.3e} kJ of {:.0}, {:.3e} g of {:.0}",
            a.kind_factor(P_NUT), b.kind_factor(P_NUT), a.kind_factor(P_SMALL), b.kind_factor(P_SMALL), stones.first().copied().unwrap_or(0.0), stones.get(1).copied().unwrap_or(0.0), worst, kernel_ok, rk, grown.0, rg, grown.1
        ),
    )
}

/// E20: with the ground dealt, worlds 11 to 20 each have two ponds of 60 cells wholly on the ground at least 30 cells
/// apart, worlds 11 and 12 put them in different places, and every founder starts within 48 m of its pond's centre.
fn ground_dealt_check() -> (bool, String) {
    let mut ok = true;
    let mut places = vec![];
    let mut far = 0.0f64;
    for seed in 11..=20u64 {
        let w = e18_world(seed, 0.0, false, true);
        let water = w.terrain.iter().filter(|&&t| t > 0).count();
        let (a, b) = (w.ponds[0], w.ponds[1]);
        let gap = (a.0 - b.0) * (a.0 - b.0) + (a.1 - b.1) * (a.1 - b.1);
        let (px, py) = w.ponds[w.founder_pond];
        for c in w.creatures.iter() {
            let d2 = (c.x - px) * (c.x - px) + (c.y - py) * (c.y - py);
            far = far.max((d2 as f64).sqrt());
            ok &= d2 <= 2304;
        }
        ok &= water == 120 && gap >= 900;
        places.push((a, b, w.founder_pond));
    }
    let differ = places[0].0 != places[1].0 && places[0].1 != places[1].1;
    (
        ok && differ,
        format!("world 11 ponds {:?} and {:?} (founders by pond {}), world 12 {:?} and {:?} (pond {}); founders' farthest from their pond over worlds 11..20 {:.1} m; every pond 60 cells on the ground, 30 apart, founders within 48 m: {}", places[0].0, places[0].1, places[0].2 + 1, places[1].0, places[1].1, places[1].2 + 1, far, ok),
    )
}

fn e16_world(n: u32, dead: bool, ledger: bool, change: u8, at: i64) -> crate::world::World {
    let mut e = crate::situations::E15::all();
    e.dead = dead;
    e.ledger = ledger;
    e.change = change;
    e.change_at = at;
    crate::situations::world_a_e15(11, crate::finder::NAME, true, true, n, true, false, e)
}

/// State hashes recorded before E16 was built (the fickle-pen `hash` command, docs/LOG.md E16), against the same runs
/// now with each E16 setting set to off explicitly.
fn e16_off_unchanged_check() -> (bool, String) {
    use crate::world::*;
    let run = |minds: Vec<String>, n: u32, e15: bool, yields: bool| {
        let mut s = crate::situations::settings_a_food(true, true);
        s.creatures = n;
        s.reach = REACH_A;
        s.yields = yields;
        if e15 {
            crate::situations::E15::all().apply(&mut s);
        }
        s.dead_body = false;
        s.change = CHANGE_NONE;
        s.year_start = crate::situations::A_START;
        let mut w = World::new_with(11, false, s, &minds);
        w.ledger = None;
        for _ in 0..(10 * DAY) {
            w.tick();
        }
        w.finish();
        w.state_hash()
    };
    let (h1, h2) = std::thread::scope(|sc| {
        let a = sc.spawn(|| run(vec![crate::finder::NAME.to_string(); 6], 6, true, false));
        let b = sc.spawn(|| run(vec![crate::knower::NAME.to_string(); 12], 12, false, true));
        (a.join().unwrap(), b.join().unwrap())
    });
    let want = (0x03f7c9ba262bb655u64, 0x6b4828ce00fd1a02u64);
    ((h1, h2) == want, format!("6 finders {:016x} (was {:016x}); 12 knowers {:016x} (was {:016x})", h1, want.0, h2, want.1))
}

/// The dead: a bare world A ground (decay on) with one animal holding a small stone in a forelimb; it dies of hunger.
fn dead_body_check() -> (bool, String) {
    use crate::materials::*;
    use crate::things::Place;
    use crate::world::*;
    let go = |on: bool| -> (Option<(f64, f64, usize, (i32, i32), bool, String)>, bool, i64) {
        let mut tb = table(false);
        add_big_rows(&mut tb);
        add_decay_rows(&mut tb);
        let mut settings = crate::situations::settings_a_food(true, true);
        settings.creatures = 0;
        settings.dead_body = on;
        let mut w = World::bare(tb, 1, settings);
        let ci = w.add_creature(30, 30);
        let s = w.spawn(P_SMALL, 30, 30);
        w.things[s as usize].place = Place::Held(ci as u8, 2);
        w.reindex(s);
        w.creatures[ci].held[2] = Some(s);
        let b = &mut w.creatures[ci].body;
        b.lean = 0.59 * b.lean_full;
        b.fat = 1234.0;
        let want = b.lean + b.fat / crate::body::FAT_KJ_PER_KG;
        let n0 = w.things.len();
        w.die(ci, "hunger");
        let stone_at = (w.things[s as usize].x, w.things[s as usize].y);
        let stone_down = w.things[s as usize].place == Place::Ground && stone_at == (30, 30);
        if w.things.len() == n0 {
            return (None, stone_down, -1);
        }
        let id = n0 as u32;
        let t = w.things[id as usize].clone();
        let jaw = w.creatures[ci].parts.iter().position(|p| p.lined).unwrap();
        let food = match crate::meet::take_in_calc(&w, &w.creatures[ci].parts[jaw], &t) {
            Ok(tc) => format!("take-in {:.1} kJ", tc.kj),
            Err(e) => e.to_string(),
        };
        // it lies, out of water: gone once it has lain 3 days
        let mut gone_at = -1;
        for m in 0..(4 * DAY) {
            w.things_tick();
            w.tick += 1;
            if w.things[id as usize].place == Place::Gone {
                gone_at = m + 1;
                break;
            }
        }
        (Some((t.weight, want, t.mat, (t.x, t.y), t.mat == w.flesh_mat, food)), stone_down, gone_at)
    };
    let (on, stone_on, gone) = go(true);
    let (off, stone_off, _) = go(false);
    let pass = match &on {
        Some((kg, want, _, at, flesh, food)) => (kg - want).abs() < 1e-12 && *at == (30, 30) && *flesh && !food.starts_with("take-in") && gone == 3 * DAY,
        None => false,
    } && off.is_none()
        && stone_on
        && stone_off;
    let on_txt = on.map_or("no body".to_string(), |(kg, want, _, at, flesh, food)| format!("body {:.6} kg (lean plus fat mass {:.6}) at {:?}, of flesh {}, take-in: {}", kg, want, at, flesh, food));
    (pass, format!("{}; gone after {} minutes lying; the held stone dropped on the cell {}; setting off: {}, stone dropped {}", on_txt, gone, stone_on, if off.is_none() { "no body" } else { "a body" }, stone_off))
}

/// The ledger on a short world A run with everything that moves energy or matter: animals eating, digesting, laying and
/// burning fat, a death that leaves a body, decay, spoiling, growth and roots placed by a change.
fn ledger_check() -> (bool, String) {
    use crate::world::*;
    let mut w = e16_world(6, true, true, CH_ROOT, 2);
    let end = 4 * DAY;
    while w.tick < end {
        if w.tick == DAY + 600 {
            w.creatures[0].damage = 2.0;
        }
        w.tick();
    }
    w.finish();
    let l = w.ledger.as_ref().unwrap();
    let st = crate::ledger::Stock::of(&w);
    let (rk, rg) = l.residual(&st);
    let grown = (l.grown.kj + l.placed.kj, l.grown.g + l.placed.g);
    let budget: f64 = w.creatures.iter().map(|c| c.budget.iter().map(|b| b.ein.iter().sum::<f64>()).sum::<f64>()).sum();
    let bodies = w.things.iter().filter(|t| t.label == "body").count();
    let pass = rk.abs() < 1e-6 * grown.0 && rg.abs() < 1e-6 * grown.1 && (budget - l.eaten.kj).abs() < 1e-6 * l.eaten.kj && bodies == 1 && l.death_kj > 0.0 && l.placed.kj > 0.0 && l.spoiled.kj > 0.0;
    (
        pass,
        format!(
            "residual {:.3e} kJ of {:.0} kJ grown and placed ({:.2e}); {:.3e} g of {:.0} g ({:.2e}); taken in {:.3} kJ, the budgets {:.3} kJ; bodies left 1 = {}; at death {:.0} kJ not carried; placed {:.0} kJ; spoiled {:.0} kJ; decayed {:.0} kJ",
            rk, grown.0, rk / grown.0, rg, grown.1, rg / grown.1, l.eaten.kj, budget, bodies, l.death_kj, l.placed.kj, l.spoiled.kj, l.decayed.kj
        ),
    )
}

/// A change on day 2: the changed world and the unchanged one (6 finders, every E15 setting on, world 11) run to the
/// first minute of day 2; their state hashes must agree there; then one minute more, and what the change does is read.
fn change_day_check(kind: u8) -> (bool, String) {
    use crate::things::Place;
    use crate::world::*;
    let at = 2;
    let (mut base, mut ch) = (e16_world(6, false, false, CH_NONE, 0), e16_world(6, false, false, kind, at));
    while base.tick < at * DAY {
        base.tick();
        ch.tick();
    }
    let same_before = base.state_hash() == ch.state_hash();
    let looks = |w: &World| -> Vec<(u8, u8)> { w.tables.mats.iter().map(|m| (m.colour, m.smell)).collect() };
    let looks_before = looks(&ch) == looks(&base);
    let mats_before = ch.tables.mats.len() == base.tables.mats.len();
    let stems = |w: &World| -> Vec<(i32, i32)> { w.things.iter().filter(|t| t.place == Place::Ground && t.fixed && t.plant >= 0 && w.plants[t.plant as usize].cycle > 0).map(|t| (t.x, t.y)).collect() };
    let stems0 = stems(&ch);
    base.tick();
    ch.tick();
    let (pass, got) = match kind {
        CH_LOOKS => {
            let mut want = base.tables.clone();
            deal_looks_on(&mut want, 11, crate::rng::p::CHANGE);
            let wl: Vec<(u8, u8)> = want.mats.iter().map(|m| (m.colour, m.smell)).collect();
            let ok = looks(&ch) == wl && looks(&ch) != looks(&base);
            (ok, format!("looks dealt again (as a deal of the old ones on the change's stream) {}; the state hash after the minute equal to the unchanged world's {}", ok, ch.state_hash() == base.state_hash()))
        }
        CH_HARM => {
            let (s, b) = (ch.tables.id("sweet pulp"), ch.tables.id("bitter pulp"));
            let ok = ch.tables.mats[s].harm == ch.tables.mats[b].harm && base.tables.mats[s].harm == 0.0;
            (ok, format!("sweet pulp harm per gram {} (bitter pulp {}; unchanged world {})", ch.tables.mats[s].harm, ch.tables.mats[b].harm, base.tables.mats[s].harm))
        }
        CH_HARM_STAND => {
            let sp = ch.tables.mats.iter().position(|m| m.name == "stand pulp");
            let sweet = ch.tables.id("sweet pulp");
            let stand = |w: &World, t: &crate::things::Thing| t.plant >= 0 && w.plants[t.plant as usize].cycle > 0 && !t.fixed;
            let on_stand_sweet = ch.things.iter().filter(|t| t.place != Place::Gone && stand(&ch, t) && t.mat == sweet).count();
            let on_stand_new = ch.things.iter().filter(|t| t.place != Place::Gone && stand(&ch, t) && Some(t.mat) == sp).count();
            let tree_sweet = ch.things.iter().filter(|t| t.place != Place::Gone && !stand(&ch, t) && t.mat == sweet).count();
            let harm = sp.map_or(-1.0, |m| ch.tables.mats[m].harm);
            let ok = mats_before && sp.is_some() && on_stand_sweet == 0 && on_stand_new > 0 && tree_sweet > 0 && harm == ch.tables.mats[ch.tables.id("bitter pulp")].harm;
            (ok, format!("stand fruit of stand pulp {} (of sweet pulp {}); other sweet pulp things (tree fruit) {}; stand pulp harm per gram {}", on_stand_new, on_stand_sweet, tree_sweet, harm))
        }
        CH_EARLY => {
            let hard = CAL_A.starts[3];
            let (s89, s90) = (ch.season((hard - EARLY_DAYS - 1) * DAY), ch.season((hard - EARLY_DAYS) * DAY));
            let b90 = base.season((hard - EARLY_DAYS) * DAY);
            let next = ch.season((CAL_A.year + hard - EARLY_DAYS) * DAY);
            let before = ch.cal_at(at * DAY - 1) == CAL_A && ch.cal_at(at * DAY) != CAL_A;
            let ok = s89 == 2 && s90 == 3 && b90 == 2 && next == 2 && before;
            (ok, format!("run day {}: season {} (unchanged world {}); day {}: {}; the next year's day {}: {}; calendar unchanged up to the change's minute and changed from it {}", hard - EARLY_DAYS, s90, b90, hard - EARLY_DAYS - 1, s89, CAL_A.year + hard - EARLY_DAYS, next, before))
        }
        CH_MOVE => {
            let st = stems(&ch);
            let hanging = ch.things.iter().filter(|t| t.place == Place::Ground && t.attached && !t.fixed && t.plant >= 0 && ch.plants[t.plant as usize].cycle > 0).count();
            let gap2 = ch.settings.food.stand_gap * ch.settings.food.stand_gap;
            let spaced = st.iter().enumerate().all(|(i, a)| st.iter().skip(i + 1).all(|b| (a.0 - b.0) * (a.0 - b.0) + (a.1 - b.1) * (a.1 - b.1) >= gap2));
            let at_plants = (0..ch.plants.len()).filter(|&i| ch.plants[i].cycle > 0).all(|i| st.contains(&(ch.plants[i].x, ch.plants[i].y)));
            let moved = st.iter().filter(|c| !stems0.contains(c)).count();
            let ok = st.len() == stems0.len() && st.len() == 120 && spaced && at_plants && moved > 100 && hanging <= st.len();
            (ok, format!("stands {} (before {}), on new cells {}, at least {} cells apart {}, each at its plant's cell {}; fruit hanging on them a minute later {}", st.len(), stems0.len(), moved, ch.settings.food.stand_gap, spaced, at_plants, hanging))
        }
        CH_ROOT => {
            let spots: Vec<&crate::things::Thing> = ch.things.iter().filter(|t| t.label == "root spot" && t.place == Place::Ground).collect();
            let holds = spots.iter().all(|s| ch.things.iter().filter(|r| r.place == Place::Inside(s.id) && r.label == "root").count() == 1);
            let land = spots.iter().all(|s| ch.terr(s.x, s.y) == 0);
            let spaced = spots.iter().enumerate().all(|(i, a)| spots.iter().skip(i + 1).all(|b| (a.x - b.x) * (a.x - b.x) + (a.y - b.y) * (a.y - b.y) >= ROOT_GAP * ROOT_GAP));
            let rkj = ch.food_kj(ch.roots[0].id);
            let ok = !base.things.iter().any(|t| t.label == "root spot") && spots.len() == ROOT_SPOTS && holds && land && spaced && (rkj - 140.0).abs() < 1e-9;
            (ok, format!("spots {} (unchanged world 0), each holding one root {}, on land {}, at least {} cells apart {}; a root {:.1} kJ", spots.len(), holds, land, ROOT_GAP, spaced, rkj))
        }
        _ => (false, String::new()),
    };
    (pass && same_before && looks_before && (mats_before || kind == CH_NONE), format!("same as the unchanged world at the first minute of day {}: state {} looks {} materials {}; {}", at, same_before, looks_before, mats_before, got))
}

/// Change root: what each bare limb at full strength drives into a spot's skin (what-if), and a strike that frees the
/// root; then a spot whose root is taken away grows a new one.
fn root_skin_check() -> (bool, String) {
    use crate::mind::act;
    use crate::things::Place;
    use crate::world::*;
    let mut w = e16_world(1, false, false, CH_ROOT, 1);
    while w.tick < DAY + 1 {
        w.tick();
    }
    let spot = w.root_spot[0];
    let t = w.things[spot as usize].clone();
    let parts = crate::body::seed_body(&w.tables);
    let mut ok = true;
    let mut cells = vec![];
    for pi in [1usize, 2, 4, 6] {
        let part = &parts[pi];
        let sc = crate::meet::strike_calc(&w, part, None, &t);
        let dmg = sc.back_depth / part.thick * w.settings.hurt_share;
        // at the weakest a living body can strike: lean at 0.6 of full and fully tired (strength x 0.6 x 0.7)
        let mut weak = part.clone();
        weak.mover = part.mover0 * 0.6 * 0.7;
        let sw = crate::meet::strike_calc(&w, &weak, None, &t);
        ok &= !sc.above && sc.depth > t.break_thick();
        cells.push(format!("{} {:.2} J, {:.1} mm into {:.1} mm (limb damage {:.4}; weakest {:.1} mm)", part.name, sc.e, sc.depth * 1000.0, t.break_thick() * 1000.0, dmg, sw.depth * 1000.0));
    }
    // a strike by the animal's hindlimb frees the root
    let root = w.roots[0].id;
    let (sx, sy) = (t.x, t.y);
    w.creatures[0].x = sx;
    w.creatures[0].y = sy;
    let opt = crate::mind::Opt { act: act::STRIKE, part: 4, mark: 4, target: crate::mind::Target::Thing(spot) };
    let o = crate::meet::resolve(&mut w, 0, &opt);
    let freed = w.things[root as usize].place == Place::Ground;
    ok &= o.broke && freed;
    // the root taken away between two minutes: the minutes until the spot holds a new one
    w.things[root as usize].place = Place::Gone;
    w.reindex(root);
    let t0 = w.tick;
    let mut back = -1;
    while w.tick < t0 + 4 * DAY {
        w.tick();
        if w.roots[0].id != root {
            back = w.tick - t0;
            break;
        }
    }
    ok &= back == ROOT_BACK as i64;
    (ok, format!("{}; the hindlimb's strike broke the skin {} and freed the root {}; a new root {} minutes after the last was taken away", cells.join("; "), o.broke, freed, back))
}

/// `e15_saveload_check` with the stands moved on day 4: the finders saved and loaded at a minute of day 3.
fn change_saveload_check() -> (bool, String) {
    use crate::world::*;
    let make = || e16_world(6, false, false, CH_MOVE, 4);
    let end = 6 * DAY;
    let saves = |w: &World| -> Vec<Vec<u8>> { w.creatures.iter().filter_map(|c| c.brain.as_ref().map(|b| b.mind.save())).collect() };
    let ((h1, s1), (h2, s2, at, mid)) = std::thread::scope(|sc| {
        let a = sc.spawn(|| {
            let mut w = make();
            while w.tick < end {
                w.tick();
            }
            w.finish();
            (w.state_hash(), saves(&w))
        });
        let b = sc.spawn(|| {
            let mut w = make();
            while w.tick < 3 * DAY {
                w.tick();
            }
            let mut mid = 0;
            while w.tick < 4 * DAY {
                mid = w.creatures.iter().filter(|c| c.brain.as_ref().map_or(false, |b| crate::finder::saved_mid_plan(&b.mind.save()))).count();
                if mid > 0 {
                    break;
                }
                w.tick();
            }
            let at = w.tick;
            for c in w.creatures.iter_mut() {
                if let Some(b) = c.brain.as_mut() {
                    let saved = b.mind.save();
                    b.mind = crate::boundary::load_named(b.mind.name(), &saved).expect("load");
                }
            }
            while w.tick < end {
                w.tick();
            }
            w.finish();
            (w.state_hash(), saves(&w), at, mid)
        });
        (a.join().unwrap(), b.join().unwrap())
    });
    let pass = h1 == h2 && s1 == s2 && mid > 0 && at < 4 * DAY;
    (pass, format!("unbroken {:016x}; saved and loaded at minute {} ({} finders mid-plan): {:016x}; finders' saved states at the end equal {}", h1, at, mid, h2, s1 == s2))
}

/// A second start: world A from year day 55.
fn start_day_check() -> (bool, String) {
    use crate::world::*;
    let mut e = crate::situations::E15::all();
    e.start_day = 55;
    let w = crate::situations::world_a_e15(11, crate::finder::NAME, true, true, 0, true, false, e);
    let s = |d: i64| w.season(d * DAY);
    let pass = w.settings.year_start == 55 && s(0) == 1 && s(54) == 2 && s(55) == 3 && s(104) == 3 && s(105) == 0;
    (pass, format!("year start {}; seasons at run days 0, 54, 55, 104, 105: {} {} {} {} {}", w.settings.year_start, s(0), s(54), s(55), s(104), s(105)))
}

/// State hashes recorded before E15 was built, against the same runs now with each E15 setting set to off explicitly.
fn e15_off_unchanged_check() -> (bool, String) {
    use crate::world::*;
    let run = |minds: Vec<String>, n: u32| {
        let mut s = crate::situations::settings_a_food(true, true);
        s.creatures = n;
        s.reach = REACH_A;
        s.look_limit = 0;
        s.readings = READINGS_OLD;
        s.tired = TIRED_OLD;
        s.looks_dealt = false;
        let mut w = World::new_with(11, false, s, &minds);
        for _ in 0..(10 * DAY) {
            w.tick();
        }
        w.finish();
        w.state_hash()
    };
    let (h1, h2) = std::thread::scope(|sc| {
        let a = sc.spawn(|| run(vec![crate::finder::NAME.to_string(); 6], 6));
        let b = sc.spawn(|| run(crate::boundary::parse_minds("random:4,grazer:4,knower:4", 12).expect("minds"), 12));
        (a.join().unwrap(), b.join().unwrap())
    });
    let want = (0xcbacf4bbf376a7d0u64, 0x65b8644969fa7836u64);
    ((h1, h2) == want, format!("6 finders {:016x} (was {:016x}); random, grazers, knowers {:016x} (was {:016x})", h1, want.0, h2, want.1))
}

/// Plain readings on a bare world A ground: one animal with a hand-made body (fat twice the reserve unit, gut empty, water
/// missing 0.07 L, damage 0.2, tiredness 0.4, cold unheld 1.6), then a second with the same body whose fat target sits 4 x B
/// above its fat. And `World::new_with` refuses a table mind with plain readings.
fn plain_readings_check() -> (bool, String) {
    use crate::materials::*;
    use crate::world::*;
    let mut tb = table(false);
    add_big_rows(&mut tb);
    add_decay_rows(&mut tb);
    let mut settings = crate::situations::settings_a_food(true, true);
    settings.creatures = 0;
    settings.readings = READINGS_PLAIN;
    let mut w = World::bare(tb, 1, settings);
    let a = w.add_creature(10, 10);
    let b2 = w.add_creature(20, 20);
    for &ci in [a, b2].iter() {
        let c = &mut w.creatures[ci];
        c.body.fat = 2.0 * READINGS_PLAIN.reserve_kj;
        c.body.g = 0.0;
        c.body.e_g = 0.0;
        c.body.dw = 0.07;
        c.damage = 0.2;
        c.tired = 0.4;
        c.cold_unheld = 1.6;
    }
    // the second: its fat target 4 x B above its fat (the old energy need (F_t + B - F) / 4B = 1.25, clipped to 1)
    {
        let bd = &mut w.creatures[b2].body;
        bd.f_now = (bd.fat + 4.0 * bd.b) / (bd.lean_full * crate::body::FAT_KJ_PER_KG);
    }
    let r1 = crate::boundary::plain_readings(&w, a);
    let r2 = crate::boundary::plain_readings(&w, b2);
    let s1 = crate::boundary::readings(&w, a);
    let bd = &w.creatures[a].body;
    let want = [2.0, 0.07 / (crate::body::WATER_NEED_SHARE * bd.m_ref), 0.2, 0.4, 1.6, 0.0];
    let old_need2 = w.creatures[b2].body.energy_need_raw();
    let mut ok = s1.len() == N_PLAIN && s1 == r1.to_vec() && r1 == r2;
    for k in 0..N_PLAIN {
        ok &= (r1[k] - want[k]).abs() < 1e-12;
    }
    ok &= (old_need2 - 1.25).abs() < 1e-9;
    // a gut with food: reserve counts the energy in the gut
    w.creatures[a].body.e_g = 0.5 * READINGS_PLAIN.reserve_kj;
    w.creatures[a].body.g = 0.5 * w.creatures[a].body.room();
    let r3 = crate::boundary::plain_readings(&w, a);
    ok &= (r3[0] - 2.5).abs() < 1e-12 && (r3[5] - 0.5).abs() < 1e-12;
    // the old minds refused (the refusal's panic message is not printed: the hook is silenced for the call only)
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let refused = std::panic::catch_unwind(|| {
        let mut s = crate::situations::settings_a_food(true, true);
        s.creatures = 1;
        s.readings = READINGS_PLAIN;
        World::new_with(11, false, s, &["c3".to_string()])
    })
    .is_err();
    std::panic::set_hook(hook);
    ok &= refused;
    (ok, format!("readings {:?} (want {:?}); 4 x B below the target (old energy need {:.4}): {:?}; with half a gut of food worth half the unit: reserve {:.4}, fullness {:.4}; c3 refused {}", r1, want, old_need2, r2, r3[0], r3[5], refused))
}

/// Tiredness's cost on a bare world A ground at midday in summer (warm, so a moving minute's spending is its activity):
/// two animals, one rested (tiredness 0), one fully tired (1), each moving on for one minute; their parts' strike energy
/// after the minute (strength set at its start) and the minute's moving activity in the books. With the cost on and off.
fn tired_cost_check() -> (bool, String) {
    use crate::materials::*;
    use crate::mind::{act, Opt, Target};
    use crate::world::*;
    let go = |cost: bool| -> ([f64; 2], [f64; 2]) {
        let mut tb = table(false);
        add_big_rows(&mut tb);
        add_decay_rows(&mut tb);
        let mut settings = crate::situations::settings_a_food(true, true);
        settings.creatures = 0;
        if cost {
            settings.tired = TIRED_COST;
        }
        let mut w = World::bare(tb, 1, settings);
        let a = w.add_creature(30, 30);
        let b = w.add_creature(60, 60);
        w.tick = 55 * DAY + 720;
        w.creatures[a].tired = 0.0;
        w.creatures[b].tired = 1.0;
        let mut strike = [0.0; 2];
        let mut mv = [0.0; 2];
        for (k, &ci) in [a, b].iter().enumerate() {
            w.creatures[ci].doing = Some(Doing { opt: Opt { act: act::MOVEON, part: 255, mark: 0, target: Target::None }, left: 10 });
            w.creature_step(ci);
            let c = &w.creatures[ci];
            strike[k] = c.parts[2].strike_energy(0.0);
            mv[k] = c.budget.iter().map(|bu| bu.mv).sum::<f64>();
        }
        (strike, mv)
    };
    let (s_on, m_on) = go(true);
    let (s_off, m_off) = go(false);
    let pass = (s_on[1] / s_on[0] - 0.7).abs() < 1e-12 && (m_on[1] / m_on[0] - 1.3).abs() < 1e-12 && s_off[0] == s_off[1] && m_off[0] == m_off[1];
    (
        pass,
        format!(
            "cost on: forelimb strike {:.4} J rested, {:.4} J tired (ratio {:.6}); moving activity {:.6} kJ rested, {:.6} kJ tired (ratio {:.6}); cost off: strike {:.4} / {:.4}, moving {:.6} / {:.6}",
            s_on[0], s_on[1], s_on[1] / s_on[0], m_on[0], m_on[1], m_on[1] / m_on[0], s_off[0], s_off[1], m_off[0], m_off[1]
        ),
    )
}

/// Looks dealt: the colours and smells of world A's materials for worlds 11, 12 and 11 again with the setting on, and
/// world 11 with it off.
fn looks_dealt_check() -> (bool, String) {
    use crate::world::*;
    let looks = |seed: u64, on: bool| -> (Vec<u8>, Vec<u8>) {
        let mut s = crate::situations::settings_a_food(true, true);
        s.creatures = 0;
        s.looks_dealt = on;
        let w = World::new_with(seed, false, s, &[]);
        (w.tables.mats.iter().map(|m| m.colour).collect(), w.tables.mats.iter().map(|m| m.smell).collect())
    };
    let base = looks(11, false);
    let a = looks(11, true);
    let b = looks(12, true);
    let a2 = looks(11, true);
    let sorted = |v: &Vec<u8>| {
        let mut x = v.clone();
        x.sort();
        x
    };
    let distinct = |v: &Vec<u8>| {
        let mut x = sorted(v);
        x.dedup();
        x.len()
    };
    let perm = |d: &(Vec<u8>, Vec<u8>)| sorted(&d.0) == sorted(&base.0) && sorted(&d.1) == sorted(&base.1) && distinct(&d.0) == distinct(&base.0) && distinct(&d.1) == distinct(&base.1);
    // with the setting off the world keeps the table's own looks
    let mut tb = crate::materials::table(false);
    crate::materials::add_big_rows(&mut tb);
    crate::materials::add_decay_rows(&mut tb);
    let own = (tb.mats.iter().map(|m| m.colour).collect::<Vec<u8>>(), tb.mats.iter().map(|m| m.smell).collect::<Vec<u8>>());
    let pass = a == a2 && a != b && a.0 != b.0 && a.1 != b.1 && perm(&a) && perm(&b) && base == own && a != base;
    (pass, format!("off (world 11) colours {:?} smells {:?}; world 11 colours {:?} smells {:?}; world 12 colours {:?} smells {:?}; world 11 again equal {}", base.0, base.1, a.0, a.1, b.0, b.1, a == a2))
}

/// `finder_saveload_check` with every E15 setting on.
fn e15_saveload_check() -> (bool, String) {
    use crate::world::*;
    let make = || crate::situations::world_a_e15(11, crate::finder::NAME, true, true, 6, true, false, crate::situations::E15::all());
    let end = 6 * DAY;
    let saves = |w: &World| -> Vec<Vec<u8>> { w.creatures.iter().filter_map(|c| c.brain.as_ref().map(|b| b.mind.save())).collect() };
    let ((h1, s1), (h2, s2, at, mid)) = std::thread::scope(|sc| {
        let a = sc.spawn(|| {
            let mut w = make();
            for _ in 0..end {
                w.tick();
            }
            w.finish();
            (w.state_hash(), saves(&w))
        });
        let b = sc.spawn(|| {
            let mut w = make();
            while w.tick < 3 * DAY {
                w.tick();
            }
            let mut mid = 0;
            while w.tick < end {
                mid = w.creatures.iter().filter(|c| c.brain.as_ref().map_or(false, |b| crate::finder::saved_mid_plan(&b.mind.save()))).count();
                if mid > 0 {
                    break;
                }
                w.tick();
            }
            let at = w.tick;
            for c in w.creatures.iter_mut() {
                if let Some(b) = c.brain.as_mut() {
                    let saved = b.mind.save();
                    b.mind = crate::boundary::load_named(b.mind.name(), &saved).expect("load");
                }
            }
            while w.tick < end {
                w.tick();
            }
            w.finish();
            (w.state_hash(), saves(&w), at, mid)
        });
        (a.join().unwrap(), b.join().unwrap())
    });
    let pass = h1 == h2 && s1 == s2 && mid > 0;
    (pass, format!("unbroken {:016x}; saved and loaded at minute {} ({} finders mid-plan): {:016x}; finders' saved states at the end equal {}", h1, at, mid, h2, s1 == s2))
}

/// The finder perceives before it knows: a bare world A ground at midday, one finder at (24, 24) heading west with an
/// empty gut; six fruit at (46, 24), 22 cells away. For up to 20 minutes, while the fruit stay more than 12 cells (the
/// day's sense range) from it, no decision acts on them and none is remembered. Then the fruit are moved to 6 cells east
/// of it, and the world runs to its next decision: the fruit are remembered and the decision approaches one of them.
fn finder_unseen_check() -> (bool, String) {
    use crate::materials::*;
    use crate::mind::{act, Target};
    use crate::world::*;
    let mut tb = table(false);
    add_big_rows(&mut tb);
    add_decay_rows(&mut tb);
    let mut settings = crate::situations::settings_a_food(true, true);
    settings.creatures = 0;
    settings.reach = REACH_A;
    let mut w = World::bare(tb, 1, settings);
    let ci = w.add_creature(24, 24);
    w.creatures[ci].heading = 4;
    w.creatures[ci].body.g = 0.0;
    w.creatures[ci].brain = Some(Box::new(crate::boundary::Brain::new(crate::boundary::make(crate::finder::NAME).unwrap(), (24, 24))));
    let fruit: Vec<u32> = (0..6).map(|_| w.spawn(P_FRUIT, 46, 24)).collect();
    w.tick = 720;
    let on_fruit = |t: Target| matches!(t, Target::Thing(id) if fruit.contains(&id));
    let remembered = |w: &World| -> usize {
        let bytes = w.creatures[ci].brain.as_ref().unwrap().mind.save();
        crate::finder::saved_memory(&bytes).iter().filter(|id| fruit.contains(id)).count()
    };
    let (mut far_decisions, mut far_bad, mut far_acts) = (0, 0, vec![]);
    let mut far_mem = 0;
    for _ in 0..20 {
        let t = w.tick;
        let c = &w.creatures[ci];
        let (fx, fy) = (w.things[fruit[0] as usize].x, w.things[fruit[0] as usize].y);
        if (c.x - fx).abs().max((c.y - fy).abs()) <= 12 {
            break;
        }
        w.tick();
        if let Some(op) = w.creatures[ci].open.as_ref() {
            if op.tick0 == t {
                far_decisions += 1;
                far_acts.push(op.opt.act);
                if on_fruit(op.opt.target) || op.opt.act == act::GOTO {
                    far_bad += 1;
                }
            }
        }
        far_mem = far_mem.max(remembered(&w));
    }
    // move the fruit to 6 cells east of where it stands
    let (cx, cy) = (w.creatures[ci].x, w.creatures[ci].y);
    for &f in fruit.iter() {
        w.things[f as usize].x = cx + 6;
        w.things[f as usize].y = cy;
        w.reindex(f);
    }
    let mut near = None;
    for _ in 0..60 {
        let t = w.tick;
        w.tick();
        if let Some(op) = w.creatures[ci].open.as_ref() {
            if op.tick0 == t {
                near = Some((op.opt.act, on_fruit(op.opt.target)));
                break;
            }
        }
    }
    let near_mem = remembered(&w);
    let pass = far_decisions > 0 && far_bad == 0 && far_mem == 0 && near == Some((act::APPROACH, true)) && near_mem == 6;
    (
        pass,
        format!(
            "out of range: {} decisions (acts {:?}), {} on the fruit or a go-to, fruit remembered at most {}; moved within range: the next decision {:?} (act, on a fruit), fruit remembered {}",
            far_decisions, far_acts, far_bad, far_mem, near, near_mem
        ),
    )
}

/// World A with 6 finders (decay on, food by rate, reach on), world 11: 6 days unbroken against a run in which every
/// finder is saved and loaded at the first minute from day 3 at which one of them is mid-plan. Side by side.
fn finder_saveload_check() -> (bool, String) {
    use crate::world::*;
    let make = || crate::situations::world_a_reach(11, crate::finder::NAME, true, true, 6, true, false);
    let end = 6 * DAY;
    let saves = |w: &World| -> Vec<Vec<u8>> { w.creatures.iter().filter_map(|c| c.brain.as_ref().map(|b| b.mind.save())).collect() };
    let ((h1, s1), (h2, s2, at, mid, bytes)) = std::thread::scope(|sc| {
        let a = sc.spawn(|| {
            let mut w = make();
            for _ in 0..end {
                w.tick();
            }
            w.finish();
            (w.state_hash(), saves(&w))
        });
        let b = sc.spawn(|| {
            let mut w = make();
            while w.tick < 3 * DAY {
                w.tick();
            }
            let mut mid = 0;
            while w.tick < end {
                mid = w.creatures.iter().filter(|c| c.brain.as_ref().map_or(false, |b| crate::finder::saved_mid_plan(&b.mind.save()))).count();
                if mid > 0 {
                    break;
                }
                w.tick();
            }
            let at = w.tick;
            let mut bytes = 0;
            for c in w.creatures.iter_mut() {
                if let Some(b) = c.brain.as_mut() {
                    let saved = b.mind.save();
                    bytes += saved.len();
                    b.mind = crate::boundary::load_named(b.mind.name(), &saved).expect("load");
                }
            }
            while w.tick < end {
                w.tick();
            }
            w.finish();
            (w.state_hash(), saves(&w), at, mid, bytes)
        });
        (a.join().unwrap(), b.join().unwrap())
    });
    let pass = h1 == h2 && s1 == s2 && mid > 0;
    (pass, format!("unbroken {:016x}; saved and loaded at minute {} ({} finders mid-plan, {} bytes saved in all): {:016x}; finders' saved states at the end equal {}", h1, at, mid, bytes, h2, s1 == s2))
}

/// Reach on a bare world A ground at midday: one animal at (10, 10); 12 things on the nine cells within reach (its own cell
/// included), 4 small stones, 4 fruit, 2 nuts, 2 sticks; and 12 small stones beyond reach, 2 to 4 cells away. Sensed and
/// offered with reach on, then with reach off (for the count).
fn reach_twelve_check() -> (bool, String) {
    use crate::materials::*;
    use crate::mind::{act, Target};
    use crate::world::*;
    let mut tb = table(false);
    add_big_rows(&mut tb);
    add_decay_rows(&mut tb);
    let mut settings = crate::situations::settings_a_food(true, true);
    settings.creatures = 0;
    settings.reach = REACH_A;
    let mut w = World::bare(tb, 1, settings);
    w.add_creature(10, 10);
    // midday: the day's sense range (12 cells)
    w.tick = 720;
    let cells =[(10, 10), (9, 9), (10, 9), (11, 9), (9, 10), (11, 10), (9, 11), (10, 11), (11, 11), (10, 10), (11, 11), (9, 9)];
    let protos = [P_SMALL, P_SMALL, P_SMALL, P_SMALL, P_FRUIT, P_FRUIT, P_FRUIT, P_FRUIT, P_NUT, P_NUT, P_STICK, P_STICK];
    let near: Vec<u32> = cells.iter().zip(protos.iter()).map(|(&(x, y), &p)| w.spawn(p, x, y)).collect();
    let far_cells = [(12, 10), (8, 10), (10, 12), (10, 8), (12, 12), (8, 8), (13, 10), (7, 10), (10, 13), (10, 7), (14, 10), (6, 10)];
    for &(x, y) in far_cells.iter() {
        w.spawn(P_SMALL, x, y);
    }
    let count = |w: &World| -> (usize, usize, usize) {
        let sensed = crate::mind::sense(w, 0);
        let opts = crate::mind::enumerate(w, 0, &sensed);
        let mut all = 0;
        for &id in near.iter() {
            let t = Target::Thing(id);
            let has = |a: u8| opts.iter().any(|(o, _)| o.act == a && o.target == t);
            if sensed.iter().any(|s| s.target == t) && has(act::STRIKE) && has(act::PUSH) && has(act::GRIP) && has(act::TAKEIN) {
                all += 1;
            }
        }
        let beyond = sensed.iter().filter(|s| matches!(s.target, Target::Thing(_)) && s.cheb > 1).count();
        (all, beyond, sensed.len())
    };
    let (on_all, on_beyond, on_n) = count(&w);
    w.settings.reach = REACH_OLD;
    let (off_all, off_beyond, off_n) = count(&w);
    let pass = on_all == 12 && on_beyond == 8 && off_all == 8 && off_beyond == 0;
    (pass, format!("reach on: {} of 12 within reach can be acted on, {} perceived beyond reach, {} perceived in all; reach off: {} of 12, {} beyond, {} in all", on_all, on_beyond, on_n, off_all, off_beyond, off_n))
}

/// State hashes recorded before the body's reach was built (docs/LOG.md E13), against the same runs now with it off.
fn reach_off_unchanged_check() -> (bool, String) {
    use crate::world::*;
    let run = |mind: &str| {
        let minds = vec![mind.to_string(); 12];
        let mut w = World::new_with(11, false, crate::situations::settings_a_food(true, true), &minds);
        for _ in 0..(10 * DAY) {
            w.tick();
        }
        w.finish();
        w.state_hash()
    };
    let (h1, h2, h3) = std::thread::scope(|sc| {
        let a = sc.spawn(|| run(crate::knower::NAME));
        let b = sc.spawn(|| run("thrifty"));
        let c = sc.spawn(|| run("grazer"));
        (a.join().unwrap(), b.join().unwrap(), c.join().unwrap())
    });
    let want = (0x652d87cf5f42f3f3u64, 0x1431e8986d3e2103u64, 0x29e183308e72bcdfu64);
    (
        (h1, h2, h3) == want,
        format!("knowers {:016x} (was {:016x}); thrifty {:016x} (was {:016x}); grazers {:016x} (was {:016x})", h1, want.0, h2, want.1, h3, want.2),
    )
}

/// The knower's what-if against the act itself, on a bare world A ground: one animal at (5, 5), the thing at (6, 5). For each
/// case the knower's prediction (`knower::predict`, with the tool it would hold) is taken, then the act is done through the
/// meeting rules (a grip of the tool first where there is one), and the food things that came free and the damage the act
/// did are compared with the prediction.
fn knower_whatif_check() -> (bool, String) {
    use crate::materials::*;
    use crate::mind::{act, Opt, Target};
    use crate::things::Place;
    use crate::world::*;
    let fresh = || {
        let mut tb = table(false);
        add_big_rows(&mut tb);
        add_decay_rows(&mut tb);
        let mut settings = crate::situations::settings_a_food(true, true);
        settings.creatures = 0;
        let mut w = World::bare(tb, 1, settings);
        w.add_creature(5, 5);
        w
    };
    // (name, act, part, tool prototype or none, what is set up) -> agreement
    let (jaw, fore, hind, tail) = (1usize, 2usize, 4usize, 6usize);
    let cases: Vec<(&str, u8, usize, Option<usize>, u8)> = vec![
        ("nut with stone", act::STRIKE, fore, Some(P_SMALL), 0),
        ("tuft with stone", act::STRIKE, fore, Some(P_SMALL), 1),
        ("hive with stick", act::STRIKE, tail, Some(P_STICK), 2),
        ("tree shaken", act::STRIKE, hind, None, 3),
        ("log struck", act::STRIKE, jaw, None, 4),
        ("flat stone pushed", act::PUSH, jaw, None, 5),
        ("dry nut struck bare", act::STRIKE, jaw, None, 0),
        ("hive struck bare", act::STRIKE, hind, None, 2),
    ];
    let mut all = true;
    let mut lines = vec![];
    for (name, a, pi, tool, what) in cases {
        let mut w = fresh();
        let target = match what {
            0 => w.spawn(P_NUT, 6, 5),
            1 => w.spawn(P_TUFT, 6, 5),
            2 => {
                let id = w.spawn(P_HIVE, 6, 5);
                let t = &mut w.things[id as usize];
                t.attached = true;
                t.height = HIVE_HEIGHT;
                t.hold = 5.0;
                id
            }
            3 => {
                let pl = w.add_plant("tree", 6, 5, P_FRUIT, 1.2, 480, 6, 2880, 40.0, 0, 3.0);
                for _ in 0..3 {
                    w.spawn_fruit(pl);
                }
                w.things.iter().find(|t| t.plant == pl as i32 && t.fixed).unwrap().id
            }
            4 => {
                let id = w.spawn(P_LOG, 6, 5);
                for _ in 0..3 {
                    w.spawn_child(id, P_GRUB, true);
                }
                id
            }
            _ => w.spawn(P_FLAT, 6, 5),
        };
        let tid = tool.map(|p| w.spawn(p, 5, 5));
        // the food things that could come free, and whether each is free now
        let kids = crate::knower::kids_index(&w);
        let mut cand: Vec<u32> = kids.iter().filter(|&&(_, p)| p == target).map(|&(k, _)| k).collect();
        let tp = w.things[target as usize].plant;
        if tp >= 0 {
            cand.extend(w.plants[tp as usize].fruit.iter().cloned());
        }
        let free = |w: &World, id: u32| {
            let t = &w.things[id as usize];
            t.place == Place::Ground && !t.attached
        };
        let before: Vec<bool> = cand.iter().map(|&c| free(&w, c)).collect();
        let part = w.creatures[0].parts[pi].clone();
        let pred = crate::knower::predict(&w, &kids, &part, tid.map(|t| &w.things[t as usize]), &w.things[target as usize].clone(), a, (5, 5));
        // the act itself
        let mark = part.mark;
        let mut gripped = true;
        if let Some(t) = tid {
            let o = crate::meet::resolve(&mut w, 0, &Opt { act: act::GRIP, part: pi as u8, mark, target: Target::Thing(t) });
            gripped = w.creatures[0].held[pi] == Some(t) && o.harm == 0.0;
        }
        let out = crate::meet::resolve(&mut w, 0, &Opt { act: a, part: pi as u8, mark, target: Target::Thing(target) });
        let mut freed: Vec<u32> = cand.iter().zip(before.iter()).filter(|&(&c, &b)| !b && free(&w, c)).map(|(&c, _)| c).collect();
        freed.sort();
        let ok = gripped && freed == pred.frees && (out.harm - pred.damage).abs() < 1e-12;
        all &= ok;
        lines.push(format!("{}: predicted {} freed, damage {:.4}; did {} freed, damage {:.4}{}", name, pred.frees.len(), pred.damage, freed.len(), out.harm, if ok { "" } else { " DISAGREE" }));
    }
    (all, lines.join("; "))
}

/// World A with 12 knowers (decay on, food by rate), world 11: 4 days unbroken against a run in which every knower is saved
/// and loaded at the first minute from day 2 at which one of them is mid-plan. The two runs go side by side.
fn knower_saveload_check() -> (bool, String) {
    use crate::world::*;
    let make = || crate::situations::world_a_animals(11, crate::knower::NAME, true, true, 12);
    let end = 4 * DAY;
    let saves = |w: &World| -> Vec<Vec<u8>> { w.creatures.iter().filter_map(|c| c.brain.as_ref().map(|b| b.mind.save())).collect() };
    let ((h1, s1), (h2, s2, at, mid)) = std::thread::scope(|sc| {
        let a = sc.spawn(|| {
            let mut w = make();
            for _ in 0..end {
                w.tick();
            }
            w.finish();
            (w.state_hash(), saves(&w))
        });
        let b = sc.spawn(|| {
            let mut w = make();
            while w.tick < 2 * DAY {
                w.tick();
            }
            let mut mid = 0;
            while w.tick < end {
                mid = w.creatures.iter().filter(|c| c.brain.as_ref().map_or(false, |b| crate::knower::saved_mid_plan(&b.mind.save()))).count();
                if mid > 0 {
                    break;
                }
                w.tick();
            }
            let at = w.tick;
            for c in w.creatures.iter_mut() {
                if let Some(b) = c.brain.as_mut() {
                    let saved = b.mind.save();
                    b.mind = crate::boundary::load_named(b.mind.name(), &saved).expect("load");
                }
            }
            while w.tick < end {
                w.tick();
            }
            w.finish();
            (w.state_hash(), saves(&w), at, mid)
        });
        (a.join().unwrap(), b.join().unwrap())
    });
    let pass = h1 == h2 && s1 == s2 && mid > 0;
    (pass, format!("unbroken {:016x}; saved and loaded at minute {} ({} knowers mid-plan): {:016x}; knowers' saved states at the end equal {}", h1, at, mid, h2, s1 == s2))
}

/// World A with food by rate and no animals, world 11, 40 days: each stand's bearing days over days 0-39, the day each
/// new stand fruit appeared against its stand's cycle, and a stand fruit's energy.
fn world_a_stand_check() -> (bool, String) {
    use crate::world::*;
    let mut settings = crate::situations::settings_a_food(true, true);
    settings.creatures = 0;
    let mut w = World::new_with(11, false, settings, &[]);
    let stands: Vec<usize> = (0..w.plants.len()).filter(|&i| w.plants[i].cycle > 0).collect();
    let bear_days: Vec<usize> = stands.iter().map(|&i| (0..40).filter(|&d| w.plants[i].bearing(d)).count()).collect();
    let all_ten = bear_days.iter().all(|&n| n == 10);
    let mut grew = vec![0u32; w.plants.len()];
    let mut off_day = 0u32;
    let mut kj = (f64::INFINITY, 0.0f64);
    for _ in 0..(40 * DAY) {
        let n0 = w.things.len();
        let day = w.tick / DAY;
        w.tick();
        for id in n0..w.things.len() {
            let pl = w.things[id].plant;
            if pl >= 0 && w.plants[pl as usize].cycle > 0 && w.things[id].label == "fruit" {
                grew[pl as usize] += 1;
                if !w.plants[pl as usize].bearing(day) {
                    off_day += 1;
                }
                let e = w.food_kj(id as u32);
                kj = (kj.0.min(e), kj.1.max(e));
            }
        }
    }
    let every_grew = stands.iter().all(|&i| grew[i] > 0);
    let pass = stands.len() == 120 && all_ten && off_day == 0 && every_grew && (kj.0 - 20.0).abs() < 0.1 && (kj.1 - 20.0).abs() < 0.1;
    (pass, format!("{} stands; bearing days in 0-39 all 10: {}; fruit grown {} (on a bare day {}); every stand grew fruit: {}; a stand fruit {:.3} to {:.3} kJ", stands.len(), all_ten, grew.iter().sum::<u32>(), off_day, every_grew, kj.0, kj.1))
}

/// State hashes recorded before food by rate was built (docs/LOG.md E11), against the same runs now with it off.
fn food_off_unchanged_check() -> (bool, String) {
    use crate::world::*;
    let run = |settings: Settings, seed: u64, minds: &[String], days: i64| {
        let mut w = World::new_with(seed, false, settings, minds);
        for _ in 0..(days * DAY) {
            w.tick();
        }
        w.finish();
        w.state_hash()
    };
    let grazers = vec!["grazer".to_string(); 12];
    let (h1, h2, h0) = std::thread::scope(|sc| {
        let a = sc.spawn(|| run(crate::situations::settings_a_food(false, false), 11, &grazers, 30));
        let b = sc.spawn(|| run(crate::situations::settings_a_food(true, false), 11, &grazers, 30));
        let c = sc.spawn(|| run(Settings::default(), 1, &[], 5));
        (a.join().unwrap(), b.join().unwrap(), c.join().unwrap())
    });
    let want = (0x66451a5ed0ff581fu64, 0x7297badf4b481a2au64, 0x7893a699eac57686u64);
    (
        (h1, h2, h0) == want,
        format!("step 1 {:016x} (was {:016x}); step 2 {:016x} (was {:016x}); small pen {:016x} (was {:016x})", h1, want.0, h2, want.1, h0, want.2),
    )
}

/// World A's calendar against its design, and the old calendar against the old formulas (copied here as they were).
fn world_a_calendar_check() -> (bool, String) {
    use crate::world::*;
    let c = CAL_A;
    let mids: Vec<i64> = (0..4).map(|k| c.mid(k)).collect();
    let means: Vec<f64> = mids.iter().map(|&d| c.day_mean(d, 0)).collect();
    let days = [0i64, 34, 35, 74, 75, 109, 110, 159];
    let seasons: Vec<usize> = days.iter().map(|&d| c.season_at(d * DAY, 0)).collect();
    let (dl_s, _) = c.day_length(true, mids[1], 0);
    let (dl_w, _) = c.day_length(true, mids[3], 0);
    let mut old_ok = true;
    for start in [0i64, 15, 22] {
        for day in 0..60i64 {
            let yd = (day + start) % 60;
            let u = (yd + 8) % 60;
            let a = ((u / 15 + 3) % 4) as usize;
            let f = (u % 15) as f64 / 15.0;
            let mean = SEASON_MEAN[a] * (1.0 - f) + SEASON_MEAN[(a + 1) % 4] * f;
            let tri = if u <= 30 { -1.0 + 2.0 * u as f64 / 30.0 } else { 1.0 - 2.0 * (u - 30) as f64 / 30.0 };
            let dl = (720.0 + 240.0 * tri, u > 30 || u == 0);
            let s = (((day + start) % 60) / 15) as usize;
            if CAL_OLD.day_mean(day, start).to_bits() != mean.to_bits() || CAL_OLD.day_length(true, day, start) != dl || CAL_OLD.season_at(day * DAY + 700, start) != s {
                old_ok = false;
            }
        }
    }
    let pass = mids == vec![17, 55, 92, 135] && means == vec![12.0, 22.0, 10.0, 2.0] && seasons == vec![0, 0, 1, 1, 2, 2, 3, 3] && dl_s == 960.0 && dl_w == 480.0 && old_ok;
    (pass, format!("middle days {:?}, means there {:?}; seasons {:?}; day length at midsummer {}, at midwinter {}; old calendar as the old formulas {}", mids, means, seasons, dl_s, dl_w, old_ok))
}

/// Decay on a bare world A ground (no plants, no animals): a fruit, a nut kernel and a small stone laid on dry land at
/// minute 0; looked at after 1439 and 1440 minutes (spoiled), 7199 and 7200 (fruit gone), 172799 and 172800 (kernel
/// gone), and the stone at the end.
fn world_a_decay_check() -> (bool, String) {
    use crate::materials::*;
    use crate::things::Place;
    use crate::world::*;
    let mut tb = table(false);
    add_big_rows(&mut tb);
    add_decay_rows(&mut tb);
    let mut settings = crate::situations::settings_a(true);
    settings.creatures = 0;
    let mut w = World::bare(tb, 1, settings);
    let fruit = w.spawn(P_FRUIT, 40, 40);
    let kernel = w.spawn(P_KERNEL, 44, 40);
    let stone = w.spawn(P_SMALL, 48, 40);
    let (sweet, rotten) = (w.tables.id("sweet pulp"), w.tables.id("rotten pulp"));
    let here = |w: &World, id: u32| w.things[id as usize].place != Place::Gone;
    let mut seen = vec![];
    let marks = [1439i64, 1440, 7199, 7200, 172799, 172800];
    for &m in marks.iter() {
        while w.tick < m {
            w.tick();
        }
        seen.push((m, here(&w, fruit), w.things[fruit as usize].mat, here(&w, kernel), here(&w, stone)));
    }
    let pass = seen[0].1 && seen[0].2 == sweet && seen[1].1 && seen[1].2 == rotten && seen[2].1 && !seen[3].1 && seen[4].3 && !seen[5].3 && seen[5].4;
    let got: Vec<String> = seen
        .iter()
        .map(|&(m, f, mat, k, s)| format!("minute {}: fruit {} ({}), kernel {}, stone {}", m, if f { "here" } else { "gone" }, w.tables.mats[mat].name, if k { "here" } else { "gone" }, if s { "here" } else { "gone" }))
        .collect();
    let books: f64 = w.decay_kj.iter().sum();
    (pass, format!("{}; decay's books {:.1} kJ removed", got.join("; "), books))
}

/// World A with decay, 4 random, 4 idlers and 4 grazers on world 11: 100 days unbroken against 50 days, every mind
/// saved and loaded, then 50 more (the `saveload` command's check). The two runs go side by side.
fn world_a_saveload_check() -> (bool, String) {
    use crate::world::*;
    let make = || {
        let minds = crate::boundary::parse_minds("random:4,idler:4,grazer:4", 12).expect("minds");
        World::new_with(11, false, crate::situations::settings_a(true), &minds)
    };
    let (h1, (h2, n, alive)) = std::thread::scope(|sc| {
        let a = sc.spawn(|| {
            let mut w = make();
            for _ in 0..(100 * DAY) {
                w.tick();
            }
            w.finish();
            w.state_hash()
        });
        let b = sc.spawn(|| {
            let mut w = make();
            for _ in 0..(50 * DAY) {
                w.tick();
            }
            let (mut n, mut alive) = (0, 0);
            for c in w.creatures.iter_mut() {
                if let Some(b) = c.brain.as_mut() {
                    alive += c.alive as usize;
                    let saved = b.mind.save();
                    b.mind = crate::boundary::load_named(b.mind.name(), &saved).expect("load");
                    n += 1;
                }
            }
            for _ in 0..(50 * DAY) {
                w.tick();
            }
            w.finish();
            (w.state_hash(), n, alive)
        });
        (a.join().unwrap(), b.join().unwrap())
    });
    (h1 == h2, format!("unbroken {:016x}; {} minds saved and loaded at day 50 ({} alive): {:016x}", h1, n, alive, h2))
}

// ---------- save and load helpers ----------

/// Saved bytes begin with the mind's name: one length byte, then the name.
pub fn header(name: &str) -> Vec<u8> {
    let mut v = vec![name.len() as u8];
    v.extend_from_slice(name.as_bytes());
    v
}

pub fn body_of<'a>(name: &str, bytes: &'a [u8]) -> &'a [u8] {
    let h = header(name);
    assert!(bytes.starts_with(&h), "saved bytes do not begin with the name {}", name);
    &bytes[h.len()..]
}

pub fn put_u8(v: &mut Vec<u8>, x: u8) {
    v.push(x);
}
pub fn put_u32(v: &mut Vec<u8>, x: u32) {
    v.extend_from_slice(&x.to_le_bytes());
}
pub fn put_u64(v: &mut Vec<u8>, x: u64) {
    v.extend_from_slice(&x.to_le_bytes());
}
pub fn put_i64(v: &mut Vec<u8>, x: i64) {
    v.extend_from_slice(&x.to_le_bytes());
}
pub fn put_i32(v: &mut Vec<u8>, x: i32) {
    v.extend_from_slice(&x.to_le_bytes());
}
pub fn put_f64(v: &mut Vec<u8>, x: f64) {
    v.extend_from_slice(&x.to_le_bytes());
}
pub fn put_sign(v: &mut Vec<u8>, s: Sign) {
    put_i32(v, s.0);
    put_i32(v, s.1);
}
pub fn put_opt_sign(v: &mut Vec<u8>, s: Option<Sign>) {
    match s {
        Some(s) => {
            put_u8(v, 1);
            put_sign(v, s);
        }
        None => put_u8(v, 0),
    }
}
pub fn put_opt_u32(v: &mut Vec<u8>, x: Option<u32>) {
    match x {
        Some(x) => {
            put_u8(v, 1);
            put_u32(v, x);
        }
        None => put_u8(v, 0),
    }
}
pub fn put_opt_block(v: &mut Vec<u8>, b: Option<(i32, i32)>) {
    match b {
        Some(b) => {
            put_u8(v, 1);
            put_i32(v, b.0);
            put_i32(v, b.1);
        }
        None => put_u8(v, 0),
    }
}
pub fn put_key(v: &mut Vec<u8>, k: &Key) {
    match *k {
        Key::Act(a) => {
            put_u8(v, 1);
            put_u8(v, a);
        }
        Key::Sign(a, s) => {
            put_u8(v, 2);
            put_u8(v, a);
            put_sign(v, s);
        }
        Key::Held(a, s, h) => {
            put_u8(v, 3);
            put_u8(v, a);
            put_sign(v, s);
            put_sign(v, h);
        }
        Key::Shape(a, up, wet) => {
            put_u8(v, 4);
            put_u8(v, a);
            put_u8(v, up as u8);
            put_u8(v, wet as u8);
        }
        Key::GoTo(n) => {
            put_u8(v, 5);
            put_u8(v, n);
        }
    }
}

pub struct Reader<'a> {
    pub b: &'a [u8],
    pub at: usize,
}

impl<'a> Reader<'a> {
    pub fn new(b: &'a [u8]) -> Reader<'a> {
        Reader { b, at: 0 }
    }
    fn take(&mut self, n: usize) -> &'a [u8] {
        let s = &self.b[self.at..self.at + n];
        self.at += n;
        s
    }
    pub fn u8(&mut self) -> u8 {
        self.take(1)[0]
    }
    pub fn u32(&mut self) -> u32 {
        u32::from_le_bytes(self.take(4).try_into().unwrap())
    }
    pub fn u64(&mut self) -> u64 {
        u64::from_le_bytes(self.take(8).try_into().unwrap())
    }
    pub fn i64(&mut self) -> i64 {
        i64::from_le_bytes(self.take(8).try_into().unwrap())
    }
    pub fn i32(&mut self) -> i32 {
        i32::from_le_bytes(self.take(4).try_into().unwrap())
    }
    pub fn f64(&mut self) -> f64 {
        f64::from_le_bytes(self.take(8).try_into().unwrap())
    }
    pub fn sign(&mut self) -> Sign {
        let a = self.i32();
        let b = self.i32();
        (a, b)
    }
    pub fn opt_sign(&mut self) -> Option<Sign> {
        if self.u8() == 1 {
            Some(self.sign())
        } else {
            None
        }
    }
    pub fn opt_block(&mut self) -> Option<(i32, i32)> {
        if self.u8() == 1 {
            let a = self.i32();
            Some((a, self.i32()))
        } else {
            None
        }
    }
    pub fn opt_u32(&mut self) -> Option<u32> {
        if self.u8() == 1 {
            Some(self.u32())
        } else {
            None
        }
    }
    pub fn key(&mut self) -> Key {
        match self.u8() {
            1 => Key::Act(self.u8()),
            2 => {
                let a = self.u8();
                Key::Sign(a, self.sign())
            }
            3 => {
                let a = self.u8();
                let s = self.sign();
                Key::Held(a, s, self.sign())
            }
            4 => {
                let a = self.u8();
                let up = self.u8() == 1;
                Key::Shape(a, up, self.u8() == 1)
            }
            5 => Key::GoTo(self.u8()),
            t => panic!("bad key tag {}", t),
        }
    }
}
