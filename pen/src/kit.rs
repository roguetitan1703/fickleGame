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
//!   `kit.looks(senses, meter)`                    the three blocks to look at: block, go-to to its centre, cells, newness
//!   `Look::opt()`                                 a look as a KOpt (act go-to, `look` set, no key)
//!   `kit.mark_look(b)`                            the mind chose block b to go and look: +1
//!   `place.yield_now()` / `kit.ybar(n, meter)`    what a place yields / mean over held places of need n (0.2, 0.2, 0...)
//!   `kit.place_of(opt)`                           the stored place a kit go-to aims at
//!   `kit.rise_still[n]`, `kit.rise_walk[n]`, `kit.pace`   change per minute resting / moving; minutes per cell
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
    // ---- what the place yields (section 17.2); read it with `yield_now` ----
    /// the yield: the running mean of finished visits, or 3 x offer while only noticed
    pub yld: f64,
    /// a visit is open: arrived within 2 cells, not yet more than 4 cells away
    pub inside: bool,
    /// the sum of gains in the place's need over the open visit
    pub vsum: f64,
    /// at least one visit has finished (so the yield is the visits' mean)
    pub visited: bool,
    /// something was taken in here (so the place is no longer "only noticed")
    pub had: bool,
}

impl PlaceMem {
    /// What the place yields now (section 17.2): the mean of finished visits; before any visit has finished, 3 x
    /// offer for a place only noticed. PROVISIONAL (17.2 gives no value; reported to the lead): a place had but with
    /// no finished visit yet reads the sum of gains so far in its open visit (a place made by having opens a visit
    /// that counts the helping that made it).
    pub fn yield_now(&self) -> f64 {
        if self.visited {
            self.yld
        } else if self.had && self.inside {
            self.vsum
        } else {
            self.yld
        }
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
/// Blocks to look at offered: the nearest this many.
pub const LOOKS: usize = 3;
/// A visit to a place begins on arriving within this many cells of it ...
pub const VISIT_ARRIVE: f64 = 2.0;
/// ... and ends at the first decision more than this many cells away.
pub const VISIT_LEAVE: f64 = 4.0;
/// yield += this x (visit - yield).
pub const YIELD_RATE: f64 = 0.3;
/// [tune] a place only noticed yields this x the offer of the thing seen.
pub const YIELD_NOTICE: f64 = 3.0;
/// ybar[n] with no place held for need n: 0.2 for energy and water, 0 for the rest.
pub const YBAR_NONE: [f64; NN] = [0.2, 0.2, 0.0, 0.0, 0.0, 0.0, 0.0];
/// The rate of rise_still, rise_walk and pace.
pub const RATE_RATE: f64 = 0.05;
/// pace at birth, minutes per cell.
pub const PACE_BORN: f64 = 1.0;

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
    /// operations of the round-two upkeep in the last `begin` (not saved; not added to the meter by `begin`, so the
    /// minds of round one cost what they did; a mind that uses the round-two kit adds it to its own meter)
    pub upkeep: u64,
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
        Kit { pace: PACE_BORN, ..Kit::default() }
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
                match self.blocks.get_mut(&b) {
                    Some(k) => k.c += 1,
                    None => self.take_block(b, 1, up),
                }
            } else {
                a.dist = d;
            }
        }
    }

    /// Blocks to look at (17.2): the side-neighbours of every held block that are not themselves held, and the four
    /// side-neighbours of the block stood in (held or not; literal reading); of these the three nearest, by cells
    /// from the animal to the block's centre. PROVISIONAL (reported): equal distances are settled by block y, then x.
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
        let mut out: Vec<Look> = cand
            .iter()
            .map(|&b| {
                meter.add(2);
                let (cx, cy) = block_centre(b);
                Look { block: b, which: Which::GoTo(cx - hx, cy - hy), cells: cells_apart(cx, cy, hx, hy), newness: self.look_newness(b) }
            })
            .collect();
        out.sort_by(|a, b| a.cells.partial_cmp(&b.cells).unwrap().then((a.block.1, a.block.0).cmp(&(b.block.1, b.block.0))));
        out.truncate(LOOKS);
        out
    }

    // ---------- what a place yields (17.2) ----------

    /// ybar[n]: the mean yield (`PlaceMem::yield_now`) over held places for need n; with none, 0.2 for energy and
    /// water and 0 for the rest.
    pub fn ybar(&self, n: usize, meter: &mut Meter) -> f64 {
        let ps = &self.places[n];
        if ps.is_empty() {
            return YBAR_NONE[n];
        }
        meter.add(ps.len() as u64);
        ps.iter().map(|p| p.yield_now()).sum::<f64>() / ps.len() as f64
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
    /// the larger strength. `yld` is the noticed yield, 3 x the thing's offer (17.2): a new place takes it; a place
    /// still only noticed (never had, no visit finished) keeps the larger, as its strength does (PROVISIONAL, reported).
    pub fn store_place(&mut self, n: usize, x: f64, y: f64, s: f64, yld: f64, meter: &mut Meter) {
        match self.merge_target(n, x, y, meter) {
            Some(i) => {
                let p = &mut self.places[n][i];
                p.s = p.s.max(s);
                if !p.visited && !p.had {
                    p.yld = p.yld.max(yld);
                }
            }
            None => self.add_place(n, PlaceMem { x, y, s, near: true, yld, inside: false, vsum: 0.0, visited: false, had: false }),
        }
    }

    /// By having: the spot is stored for need n, or merged into a stored place within 3 cells, and its strength moves
    /// HAVE_STEP of the way to 1 (a new place from 0, so at 0.5). `g` is the helping's gain in need n: a new place
    /// opens a visit that counts it (PROVISIONAL, reported).
    pub fn have_place(&mut self, n: usize, x: f64, y: f64, g: f64, meter: &mut Meter) {
        meter.add(1);
        match self.merge_target(n, x, y, meter) {
            Some(i) => {
                let p = &mut self.places[n][i];
                p.s += HAVE_STEP * (1.0 - p.s);
                p.had = true;
            }
            None => self.add_place(n, PlaceMem { x, y, s: HAVE_STEP, near: true, yld: g, inside: true, vsum: g, visited: false, had: true }),
        }
    }

    /// Learn from the outcome of the act last chosen, notice, forget, and list the options.
    pub fn begin(&mut self, s: &Senses, last: Option<&Outcome>, meter: &mut Meter) -> Vec<KOpt> {
        let (hx, hy) = (s.inner[I_X], s.inner[I_Y]);
        // the round-two upkeep is counted apart (see `upkeep`)
        let mut up = Meter::default();
        let g = last.map(gain);
        if let (Some(o), Some(l)) = (last, self.last.clone()) {
            // 17.2, what a place yields: every place with a visit open when the act was chosen adds the act's gain in
            // its need (the kit's `gain`)
            let gn = g.unwrap();
            for n in 0..NN {
                for p in self.places[n].iter_mut() {
                    up.add(1);
                    if p.inside {
                        p.vsum += gn[n];
                    }
                }
            }
            // 17.2, rates: rise_still over rests, rise_walk over moves, each only when nothing was taken in; pace over
            // the animal's own moves (a move that left it in the same cell gives no sample)
            if o.minutes > 0 {
                let mins = o.minutes as f64;
                let nothing_in = o.energy_in <= 0.0 && o.water_in <= 0.0;
                if nothing_in && (l.act == act::REST || is_move(l.act)) {
                    let r = if l.act == act::REST { &mut self.rise_still } else { &mut self.rise_walk };
                    for n in 0..NN.min(o.need_change.len()) {
                        up.add(2);
                        r[n] += RATE_RATE * (o.need_change[n] / mins - r[n]);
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
                        self.have_place(n, hx, hy, gn[n], meter);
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
                        self.store_place(n, tx, ty, NOTICE_S, YIELD_NOTICE * of[n], meter);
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
            let ps = &mut self.places[n];
            for p in ps.iter_mut() {
                meter.add(1);
                let d = cells_apart(p.x, p.y, hx, hy);
                let within = d <= FORGET_CELLS;
                if within && !p.near && !offered {
                    p.s *= 0.5;
                }
                p.near = within;
                // 17.2: a visit ends at the first decision more than 4 cells away (the first visit sets the yield,
                // later ones average at 0.3) and begins on arriving within 2 cells
                up.add(1);
                if p.inside && d > VISIT_LEAVE {
                    up.add(1);
                    if p.visited {
                        p.yld += YIELD_RATE * (p.vsum - p.yld);
                    } else {
                        p.yld = p.vsum;
                    }
                    p.visited = true;
                    p.inside = false;
                    p.vsum = 0.0;
                } else if !p.inside && d <= VISIT_ARRIVE {
                    p.inside = true;
                    p.vsum = 0.0;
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
                put_u8(v, p.near as u8 | (p.inside as u8) << 1 | (p.visited as u8) << 2 | (p.had as u8) << 3);
                put_f64(v, p.yld);
                put_f64(v, p.vsum);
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
                let (yld, vsum) = (r.f64(), r.f64());
                ps.push(PlaceMem { x, y, s, near: f & 1 != 0, inside: f & 2 != 0, visited: f & 4 != 0, had: f & 8 != 0, yld, vsum });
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
    let mut inner = [0.0; N_INNER];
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
        seen.push(Seen { token, props: p });
        if p[P_DIST] > 1.0 {
            options.push(OptionSense { act: act::APPROACH, part: None, target: Some(i) });
        } else {
            options.push(OptionSense { act: act::TAKEIN, part: None, target: Some(i) });
        }
    }
    Senses { tick, needs: vec![0.3, 0.3, 0.0, 0.1, 0.0, 0.0, 0.0], inner, things: seen, options }
}

fn outcome(minutes: i64, change: [f64; NN], energy_in: f64, damage: f64) -> Outcome {
    Outcome { minutes, need_change: change.to_vec(), energy_in, water_in: 0.0, damage, target_changed: false, now_holding: None }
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
        let nl = |k: &Kit, t: i64, at: (f64, f64), m: &mut Meter| -> f64 {
            let s = senses_for(t, at, &[]);
            k.looks(&s, m).iter().find(|l| l.block == (1, 0)).map_or(-1.0, |l| l.newness)
        };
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
    // 8. what a place yields: set by the first visit, averaged at 0.3 by the second
    let food = [(30u64, (7, 7), 1.0, 0.0, false)];
    let ate = outcome(1, [-0.036, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], 180.0, 0.0);
    {
        let away = (5.0 / 8.0, 0.0);
        let mut k = Kit::new();
        step(&mut k, 0, (0.0, 0.0), &food, None, act::TAKEIN, &mut m);
        step(&mut k, 1, (0.0, 0.0), &food, Some(&ate), act::TAKEIN, &mut m);
        let open1 = k.places[ENERGY][0].yield_now();
        step(&mut k, 2, (0.0, 0.0), &food, Some(&ate), act::MOVEON, &mut m);
        step(&mut k, 3, away, &[], Some(&moved), act::MOVEON, &mut m);
        let first = (k.places[ENERGY][0].yld, k.places[ENERGY][0].visited);
        step(&mut k, 4, (0.0, 0.0), &food, Some(&moved), act::TAKEIN, &mut m);
        step(&mut k, 5, (0.0, 0.0), &food, Some(&ate), act::MOVEON, &mut m);
        step(&mut k, 6, away, &[], Some(&moved), act::REST, &mut m);
        let second = k.places[ENERGY][0].yld;
        let pass = (first.0 - 0.072).abs() < 1e-12 && first.1 && (second - 0.0612).abs() < 1e-12;
        line("yield: two helpings of 0.036 then leaving past 4 cells sets it to 0.072; a second visit of one helping averages it to 0.0612", pass, format!("first visit {:.6} (finished {}); second {:.6}; (read during the first visit, after one helping: {:.6})", first.0, first.1, second, open1));
    }
    // 9. a place only noticed yields 3 x the offer of the thing seen; ybar
    {
        let mut k = Kit::new();
        let s = senses_for(0, (0.0, 0.0), &[(20, (5, 5), 6.0, 0.0, true)]);
        k.begin(&s, None, &mut m);
        let y = k.places[WATER].first().map_or(-1.0, |p| p.yield_now());
        let (bw, be, bc) = (k.ybar(WATER, &mut m), k.ybar(ENERGY, &mut m), k.ybar(COLD, &mut m));
        let pass = (y - 0.6).abs() < 1e-12 && (bw - 0.6).abs() < 1e-12 && be == 0.2 && bc == 0.0;
        line("yield of a place only noticed (a wet untried thing, water offer 0.2) is 0.6; ybar water 0.6; with no place, ybar energy 0.2 and cold 0", pass, format!("yield {:.4}; ybar water {:.4}, energy {:.4}, cold {:.4}", y, bw, be, bc));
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
        line("save and load carry the round-two state (blocks, yields, rates, pace, own place)", pass, format!("{} and {} bytes saved, each the same after loading and saving again: {}", v.len(), v3.len(), v == v2 && v3 == v4));
    }
    out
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
