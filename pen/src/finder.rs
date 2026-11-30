//! The finder (docs/LOG.md E14): a scripted animal, a measuring tool, never a candidate. It knows the world's rules (it
//! works out what an act would do with the meeting rules' own functions, `meet::strike_calc`, `push_calc`, `grip_calc`,
//! `take_in_calc`, `guard_calc`, `strike_shakes`, as the knower does) but knows of things and animals only what it has
//! itself perceived (`mind::sense`, the list the body's senses are made from).
//!
//! What it may read, and when:
//! - a thing in its current perceived list: its true place, cell, material, weight, contents (the things inside or
//!   under it, with their own truth), attachment (attached, hold, fixed, the plant it hangs on), height, size, wetness
//!   and guard, as of now; these are copied into its memory with the minute;
//! - a remembered thing not perceived now: only the copy made when it was last perceived;
//! - another animal: only its cell, and only while it is in the current perceived list;
//! - water: a water cell only once perceived (the sensed water), remembered with the minute, up to 8;
//! - itself: its body, its parts, what it holds, the temperature and cover of its own cell, who huddles beside it
//!   (`World::resting_at`), as the knower does; the world's minute, night rule and terrain (where a push may go).
//!
//! Memory: a plain vector of remembered things (sorted by thing id), at most 400 (the oldest-seen dropped first, ties
//! to the lower id). At each decision every perceived thing is added or refreshed; a remembered thing whose remembered
//! cell is within reach (at most 1 cell each way) but which is not perceived is forgotten (it has gone).
//!
//! Its rule is the knower's (knower.rs) with these differences: it chooses among the foods it perceives or remembers
//! and the stones and sticks it perceives or remembers; it passes over a food only for another animal it perceives now
//! that is nearer to it by cells; a remembered food's gain is multiplied by 1 / (1 + days since perceived / DISCOUNT_DAYS);
//! it drinks at the nearest remembered water; when it is thirsty and remembers no water, or when nothing scores above
//! resting and its gut is under half full, it looks about (the body's move-on act). Draws no numbers.

use crate::body::{MinuteIn, Part};
use crate::boundary::*;
use crate::kit::{body_of, header, put_f64, put_i32, put_i64, put_u32, put_u64, put_u8, Reader};
use crate::knower::kind_of;
use crate::meet;
use crate::mind::{self, act, Target};
use crate::things::{Place, Thing};
use crate::world::*;

pub const NAME: &str = "finder";
/// docs/LOG.md E31: the finder that learns in life (a measuring tool). It is the finder in every rule but what it
/// believes about materials: at its first decision it makes its own copy of the material table and judges every take-in
/// from that copy, never from the world's live table (`--told` has no effect on it). When a take-in or an act on a thing
/// turns out otherwise than its copy says (`MatCopy`, `Pending`), it replaces that one material's entry with the world's
/// live entry. A material its copy has no entry for (one the world made after the copy) is judged, for the one try, by the
/// live entry and learned from the outcome of the first take-in or act on it. The copy is part of what it saves.
pub const NAME_LEARNS: &str = "finder-learns";
/// docs/LOG.md fifth re-check, two standing variants of the finder that learns: the slow one corrects a material only at
/// the third take-in of it that turned out otherwise than its copy says (a count per material, saved); the wide one, when
/// it corrects a food material to harmful, also marks harmful the one other food material whose look (colour and smell,
/// as a brain is given them for that material's things in this world) is nearest by squared distance.
pub const NAME_SLOW: &str = "finder-learns-slow";
pub const NAME_WIDE: &str = "finder-learns-wide";
const VAR_LEARNS: u8 = 0;
const VAR_SLOW: u8 = 1;
const VAR_WIDE: u8 = 2;
/// The slow learner's count: the take-in that turned out otherwise at which it corrects the material.
pub const SLOW_AT: u32 = 3;
/// Tally codes of the wide learner: a material marked harmful beside the one corrected (+ material index).
pub const T_WIDE_BASE: u32 = 12_000_000;

const ENERGY: usize = 0;
/// water is second among both orders of the readings; fullness is found by `boundary::r_full` (docs/LOG.md E15 step 2a)
const WATER: usize = R_WATER;
const INBORN: u8 = 0;
const OTHER: u8 = 4;
const I_LIGHT: usize = 0;
const THIRSTY: f64 = 0.5;
const QUENCHED: f64 = 0.1;
const DAMAGE_MAX: f64 = 0.01;
const CELLS_A_MINUTE: i32 = 3;
const SKIP_MINUTES: i64 = 60;
const NONE: u32 = u32::MAX;
/// Most things remembered.
pub const MEMORY_CAP: usize = 400;
/// Most water cells remembered.
pub const WATER_CAP: usize = 8;
/// marked (a setting): a remembered food's gain is multiplied by 1 / (1 + days since perceived / DISCOUNT_DAYS).
pub const DISCOUNT_DAYS: f64 = 1.0;
/// It looks about when nothing scores above resting and the full need is below this (the gut under half full).
const LOOK_FULL_BELOW: f64 = 0.5;

const S_FETCH: u8 = 0;
const S_GO: u8 = 1;
const S_ACT: u8 = 2;
const S_EAT: u8 = 3;
const S_RELEASE: u8 = 4;

const W_PLAIN: u8 = 0;
const W_BARE: u8 = 1;
const W_TOOL: u8 = 2;

// reasons, as the knower's (its tally_text reads them)
const R_GONE: u32 = 1;
const R_TOOL_LOST: u32 = 2;
const R_OUT_OF_REACH: u32 = 3;
const R_ACT_FAILED: u32 = 4;
const R_WHATIF_NOW: u32 = 5;
const R_NOTHING_EATEN: u32 = 6;
const R_STUCK: u32 = 7;

// tally bases, the knower's codes (so `knower::tally_text` reads them), then the finder's own
const T_DONE: u32 = 0;
const T_BEGUN: u32 = 1_000_000;
const T_KJ: u32 = 2_000_000;
const T_FAIL: u32 = 3_000_000;
const T_REFUSED: u32 = 4_000_000;
const T_NOSTART: u32 = 5_000_000;
const T_SEEN: u32 = 6_000_000;
/// times it looked about, by run day: T_LOOK_DAY + day
pub const T_LOOK_DAY: u32 = 7_000_000;
/// things remembered, summed over the decisions of a run day: T_MEM_DAY + day
pub const T_MEM_DAY: u32 = 8_000_000;
/// decisions, by run day: T_DEC_DAY + day
pub const T_DEC_DAY: u32 = 9_000_000;
/// looked about because it was thirsty and remembered no water: T_LOOK_BASE + 0; because nothing it knew of scored above
/// resting: + 1; things forgotten because they were not there when it came within reach: + 2; things dropped from
/// memory for room: + 3
const T_LOOK_BASE: u32 = 10_000_000;
/// E31, the finder that learns: material entries replaced by the live entry that changed the copy (+ 0) and that left it
/// as it was (+ 1)
pub const T_LEARN_BASE: u32 = 11_000_000;

/// A thing as it was when last perceived: the fields the meeting rules read, and nothing else (so a copy loaded from
/// saved bytes is the same thing).
fn snap(t: &Thing) -> Thing {
    let mut s = Thing::new("", t.len, t.wid, t.thick, t.weight, t.mat);
    s.id = t.id;
    s.place = t.place;
    s.x = t.x;
    s.y = t.y;
    s.height = t.height;
    s.skin = t.skin;
    s.end_area = t.end_area;
    s.edge = t.edge;
    s.payload = t.payload;
    s.attached = t.attached;
    s.hold = t.hold;
    s.fixed = t.fixed;
    s.wet = t.wet;
    s.plant = t.plant;
    s.guard = t.guard;
    s.guard_reach = t.guard_reach;
    s
}

fn put_thing(v: &mut Vec<u8>, t: &Thing) {
    put_u32(v, t.id);
    match t.place {
        Place::Ground => put_u8(v, 0),
        Place::Held(a, b) => {
            put_u8(v, 1);
            put_u8(v, a);
            put_u8(v, b);
        }
        Place::Inside(p) => {
            put_u8(v, 2);
            put_u32(v, p);
        }
        Place::Under(p) => {
            put_u8(v, 3);
            put_u32(v, p);
        }
        Place::Gone => put_u8(v, 4),
    }
    put_i32(v, t.x);
    put_i32(v, t.y);
    for f in [t.height, t.len, t.wid, t.thick, t.skin, t.end_area, t.edge, t.weight, t.payload, t.hold, t.wet, t.guard, t.guard_reach] {
        put_f64(v, f);
    }
    put_u32(v, t.mat as u32);
    put_u8(v, t.attached as u8);
    put_u8(v, t.fixed as u8);
    put_i32(v, t.plant);
}

fn get_thing(r: &mut Reader) -> Thing {
    let id = r.u32();
    let place = match r.u8() {
        0 => Place::Ground,
        1 => {
            let a = r.u8();
            Place::Held(a, r.u8())
        }
        2 => Place::Inside(r.u32()),
        3 => Place::Under(r.u32()),
        _ => Place::Gone,
    };
    let x = r.i32();
    let y = r.i32();
    let mut f = [0.0; 13];
    for v in f.iter_mut() {
        *v = r.f64();
    }
    let mat = r.u32() as usize;
    let attached = r.u8() == 1;
    let fixed = r.u8() == 1;
    let plant = r.i32();
    let mut s = Thing::new("", f[1], f[2], f[3], f[7], mat);
    s.id = id;
    s.place = place;
    s.x = x;
    s.y = y;
    s.height = f[0];
    s.skin = f[4];
    s.end_area = f[5];
    s.edge = f[6];
    s.payload = f[8];
    s.hold = f[9];
    s.wet = f[10];
    s.guard = f[11];
    s.guard_reach = f[12];
    s.attached = attached;
    s.fixed = fixed;
    s.plant = plant;
    s
}

#[derive(Clone, Debug)]
struct Kid {
    snap: Thing,
    inside: bool,
    kind: u8,
}

/// One remembered thing: its copy as last perceived (cell included), the minute, its kind (report only) and its
/// contents as they were then (sorted by id).
#[derive(Clone, Debug)]
struct Mem {
    id: u32,
    seen: i64,
    kind: u8,
    snap: Thing,
    kids: Vec<Kid>,
}

#[derive(Clone, Debug, PartialEq)]
struct Plan {
    way: u8,
    act: u8,
    mark: u8,
    tool_kind: u8,
    tool: u32,
    target: u32,
    foods: Vec<u32>,
    step: u8,
    acted: bool,
    last: u32,
    eaten: u32,
    kj: f64,
    kind: u8,
    walked: bool,
    walk_from: (i32, i32),
    fail_on: u32,
}

impl Plan {
    fn way_code(&self) -> u32 {
        let a = match (self.way, self.act) {
            (W_PLAIN, _) => 0,
            (_, act::STRIKE) => 1,
            _ => 2,
        };
        let mark = if self.way == W_PLAIN { 0 } else { self.mark as u32 };
        a * 100 + mark * 10 + if self.way == W_TOOL { self.tool_kind as u32 } else { 0 }
    }
    fn set_step(&mut self, s: u8) {
        self.step = s;
        self.acted = false;
        self.walked = false;
    }
}

pub struct Finder {
    plan: Option<Plan>,
    drinking: bool,
    skip: Vec<(u32, i64)>,
    /// remembered things, sorted by id
    mem: Vec<Mem>,
    /// remembered water cells: (x, y, minute last perceived)
    water: Vec<(i32, i32, i64)>,
    tallies: Vec<(u32, u64)>,
    /// the look limit's count (docs/LOG.md E15 step 1): the run day counted, minutes of moving on in it so far, and the
    /// minute the move-on under way began (-1 when the act under way is not a move-on)
    look_day: i64,
    look_min: i64,
    look_from: i64,
    // derived from the world (not state): the (contents, holder) index, used only to read the contents of a thing
    // perceived now
    seen_len: usize,
    kids: Vec<(u32, u32)>,
    /// E31: whether this is the finder that learns; its copy of the material table (made at its first decision); what
    /// it expected of the act it chose last on a thing
    learns: bool,
    copy: Option<MatCopy>,
    pending: Option<Pending>,
    /// materials whose entry learning changed (or added), ascending
    changed: Vec<u32>,
    /// the fifth re-check: which finder that learns (`VAR_*`), and the slow one's count of take-ins that turned out
    /// otherwise, per material (ascending by material)
    variant: u8,
    misses: Vec<(u32, u32)>,
    /// `judge --look-limit2 M`: a look limit of its own in place of the world's setting (None: the world's); saved only
    /// when set, so every save without it is as before
    limit_own: Option<i64>,
}

impl Finder {
    pub fn new() -> Finder {
        Finder { plan: None, drinking: false, skip: vec![], mem: vec![], water: vec![], tallies: vec![], look_day: -1, look_min: 0, look_from: -1, seen_len: 0, kids: vec![], learns: false, copy: None, pending: None, changed: vec![], variant: VAR_LEARNS, misses: vec![], limit_own: None }
    }

    /// E31: the finder that learns in life.
    pub fn new_learns() -> Finder {
        let mut f = Finder::new();
        f.learns = true;
        f
    }

    /// The fifth re-check: the slow learner.
    pub fn new_slow() -> Finder {
        let mut f = Finder::new_learns();
        f.variant = VAR_SLOW;
        f
    }

    /// The fifth re-check: the wide learner.
    pub fn new_wide() -> Finder {
        let mut f = Finder::new_learns();
        f.variant = VAR_WIDE;
        f
    }

    /// E31: its copy of the material table (none for the finder, or before its first decision).
    pub fn copy(&self) -> Option<&MatCopy> {
        self.copy.as_ref()
    }

    /// E31: at a decision, the act it chose last set against what it was told back; a material whose outcome differs
    /// from what the copy says, or that the copy holds no entry for, is replaced by the world's live entry. A take-in
    /// differs when the kJ told back is not the copy's kJ (or the copy said it passes out unchanged and energy came), or
    /// when damage came and the copy said no harm, or none came and it said harm. An act on a thing (strike, push, grip)
    /// differs when the thing did not change (strike, push) or nothing came to be held (grip): the finder chooses those
    /// acts only when its what-if says they work.
    fn learn_from(&mut self, w: &World, last: Option<&Outcome>) {
        let (p, o) = match (self.pending.take(), last) {
            (Some(p), Some(o)) => (p, o),
            _ => return,
        };
        let differs = if p.unknown {
            true
        } else if p.act == act::TAKEIN {
            let kj = if p.ok { p.kj } else { 0.0 };
            (o.energy_in - kj).abs() > 1e-9 * (1.0 + kj.abs()) || (o.damage > 0.0) != (p.ok && p.harm > 0.0)
        } else if p.act == act::GRIP {
            o.now_holding.is_none()
        } else {
            !o.target_changed
        };
        if differs {
            let mat = p.mat as usize;
            // the fifth re-check, the slow learner: a take-in that turned out otherwise is counted; the material is
            // corrected only at the third (other acts, and a material without an entry, as the finder that learns)
            if self.variant == VAR_SLOW && p.act == act::TAKEIN && !p.unknown {
                let k = match self.misses.binary_search_by_key(&p.mat, |e| e.0) {
                    Ok(k) => k,
                    Err(k) => {
                        self.misses.insert(k, (p.mat, 0));
                        k
                    }
                };
                self.misses[k].1 += 1;
                if self.misses[k].1 < SLOW_AT {
                    return;
                }
                self.misses.remove(k);
            }
            let harm_before = self.copy.as_ref().map_or(0.0, |c| if c.knows(mat) { c.mats[mat].harm } else { 0.0 });
            let before = self.copy.as_ref().map_or(false, |c| c.knows(mat) && mat < w.tables.mats.len() && same_mat(&c.mats[mat], &w.tables.mats[mat]));
            if let Some(c) = self.copy.as_mut() {
                c.learn(w, mat);
            }
            // the fifth re-check, the wide learner: a food material corrected to harmful takes with it the one other food
            // material whose look is nearest
            if self.variant == VAR_WIDE && mat < w.tables.mats.len() {
                let f = &w.tables.mats[mat];
                if f.kj_dry > 0.0 && f.harm > 0.0 && harm_before <= 0.0 {
                    if let Some(x) = nearest_look(w, mat) {
                        if let Some(c) = self.copy.as_mut() {
                            if x < c.mats.len() {
                                c.mats[x].harm = f.harm;
                                c.known[x] = true;
                            }
                        }
                        if let Err(k) = self.changed.binary_search(&(x as u32)) {
                            self.changed.insert(k, x as u32);
                        }
                        self.tally(T_WIDE_BASE + x as u32, 1);
                    }
                }
            }
            // counts: replacements that changed the entry (T_LEARN_BASE + 0), and that left it as it was (+ 1)
            self.tally(T_LEARN_BASE + if before { 1 } else { 0 }, 1);
            if !before {
                if let Err(k) = self.changed.binary_search(&p.mat) {
                    self.changed.insert(k, p.mat);
                }
            }
        }
    }

    /// E31: what it expects of the act just chosen, when that act is a take-in or a strike, push or grip on a thing.
    fn expect(&mut self, s: &Senses, w: &World, ci: usize, c: &Choice) {
        let i = match c.which {
            Which::Option(i) => i,
            _ => return,
        };
        let o = &s.options[i];
        if !matches!(o.act, act::TAKEIN | act::STRIKE | act::PUSH | act::GRIP) {
            return;
        }
        let ti = match o.target {
            Some(ti) => ti,
            None => return,
        };
        let sensed = mind::sense(w, ci);
        let id = match sensed.get(ti).map(|x| x.target) {
            Some(Target::Thing(id)) => id,
            _ => return,
        };
        let t = &w.things[id as usize];
        let unknown = !self.copy.as_ref().map_or(false, |c| c.knows(t.mat));
        let mut p = Pending { mat: t.mat as u32, act: o.act, unknown, ok: false, kj: 0.0, harm: 0.0 };
        if o.act == act::TAKEIN {
            let me = &w.creatures[ci];
            let jaw = me.parts.iter().position(|q| q.lined).unwrap_or(0);
            if let Ok(tc) = take_in_by(self.copy.as_ref(), w, &me.parts[jaw], t) {
                p.ok = true;
                p.kj = tc.kj;
                p.harm = tc.harm;
            }
        }
        self.pending = Some(p);
    }

    fn tally(&mut self, code: u32, n: u64) {
        match self.tallies.binary_search_by_key(&code, |e| e.0) {
            Ok(i) => self.tallies[i].1 += n,
            Err(i) => self.tallies.insert(i, (code, n)),
        }
    }

    fn refresh_kids(&mut self, w: &World) {
        for id in self.seen_len..w.things.len() {
            match w.things[id].place {
                Place::Inside(p) | Place::Under(p) => self.kids.push((id as u32, p)),
                _ => {}
            }
        }
        self.seen_len = w.things.len();
        self.kids.retain(|&(k, p)| matches!(w.things[k as usize].place, Place::Inside(q) | Place::Under(q) if q == p));
        self.kids.sort_by_key(|&(k, p)| (p, k));
    }

    fn find(&self, id: u32) -> Option<&Mem> {
        self.mem.binary_search_by_key(&id, |m| m.id).ok().map(|i| &self.mem[i])
    }

    /// The memory brought up to date with what is perceived now.
    fn remember(&mut self, w: &World, ci: usize, sensed: &[mind::Sensed]) {
        let tick = w.tick;
        let me = &w.creatures[ci];
        let pos = (me.x, me.y);
        let mut now: Vec<u32> = vec![];
        for s in sensed.iter() {
            match s.target {
                Target::Thing(id) => now.push(id),
                Target::Water(x, y) => {
                    if let Some(e) = self.water.iter_mut().find(|e| e.0 == x && e.1 == y) {
                        e.2 = tick;
                    } else {
                        self.water.push((x, y, tick));
                        if self.water.len() > WATER_CAP {
                            // the oldest-seen dropped, ties to the lowest y then x
                            let mut k = 0;
                            for i in 1..self.water.len() {
                                let (a, b) = (self.water[i], self.water[k]);
                                if (a.2, a.1, a.0) < (b.2, b.1, b.0) {
                                    k = i;
                                }
                            }
                            self.water.remove(k);
                        }
                    }
                }
                _ => {}
            }
        }
        now.sort();
        for &id in now.iter() {
            let t = &w.things[id as usize];
            let start = self.kids.partition_point(|&(_, p)| p < id);
            let mut kids = vec![];
            for &(k, p) in self.kids[start..].iter() {
                if p != id {
                    break;
                }
                let th = &w.things[k as usize];
                match th.place {
                    Place::Inside(q) if q == id => kids.push(Kid { snap: snap(th), inside: true, kind: kind_of(w, th) as u8 }),
                    Place::Under(q) if q == id => kids.push(Kid { snap: snap(th), inside: false, kind: kind_of(w, th) as u8 }),
                    _ => {}
                }
            }
            let m = Mem { id, seen: tick, kind: kind_of(w, t) as u8, snap: snap(t), kids };
            match self.mem.binary_search_by_key(&id, |e| e.id) {
                Ok(i) => self.mem[i] = m,
                Err(i) => self.mem.insert(i, m),
            }
        }
        // a remembered thing within reach that is not perceived has gone
        let before = self.mem.len();
        self.mem.retain(|m| cheb(pos, (m.snap.x, m.snap.y)) > 1 || now.binary_search(&m.id).is_ok());
        let gone = (before - self.mem.len()) as u64;
        if gone > 0 {
            self.tally(T_LOOK_BASE + 2, gone);
        }
        let mut dropped = 0;
        while self.mem.len() > MEMORY_CAP {
            let mut k = 0;
            for i in 1..self.mem.len() {
                if self.mem[i].seen < self.mem[k].seen {
                    k = i;
                }
            }
            self.mem.remove(k);
            dropped += 1;
        }
        if dropped > 0 {
            self.tally(T_LOOK_BASE + 3, dropped);
        }
    }
}

/// The fifth re-check: of the food materials (energy per gram above 0) other than `mat`, the one whose look (colour,
/// smell: places 6 and 7 of a thing's row, as dealt in this world) is nearest `mat`'s by squared distance; ties to the
/// name first in order, then the lower index. None when there is no other food material.
pub fn nearest_look(w: &World, mat: usize) -> Option<usize> {
    let ms = &w.tables.mats;
    let (c0, s0) = (ms[mat].colour as f64, ms[mat].smell as f64);
    let mut best: Option<(f64, usize)> = None;
    for (x, m) in ms.iter().enumerate() {
        if x == mat || m.kj_dry <= 0.0 {
            continue;
        }
        let d = (m.colour as f64 - c0) * (m.colour as f64 - c0) + (m.smell as f64 - s0) * (m.smell as f64 - s0);
        let better = match best {
            None => true,
            Some((bd, bx)) => d < bd || (d == bd && (m.name, x) < (ms[bx].name, bx)),
        };
        if better {
            best = Some((d, x));
        }
    }
    best.map(|b| b.1)
}

fn cheb(a: (i32, i32), b: (i32, i32)) -> i32 {
    (a.0 - b.0).abs().max((a.1 - b.1).abs())
}

fn walk_min(a: (i32, i32), b: (i32, i32)) -> i64 {
    let d = cheb(a, b) - 1;
    if d <= 0 {
        0
    } else {
        ((d + CELLS_A_MINUTE - 1) / CELLS_A_MINUTE) as i64
    }
}

fn cell(t: &Thing) -> (i32, i32) {
    (t.x, t.y)
}

/// What a take-in would give as the finder is told it (docs/LOG.md E28, `--told`): by the materials as they are now
/// (told the new rule; the behaviour before the switch), or with `--told old`, from the change day on, by the materials as
/// they were before the change (a material the change made is unknown to it).
pub fn known_take_in(w: &World, part: &Part, t: &Thing) -> Result<meet::TakeInCalc, &'static str> {
    match (w.settings.told_old, w.mats_before.as_ref()) {
        (true, Some(old)) => meet::take_in_calc_mats(old, part, t),
        _ => meet::take_in_calc(w, part, t),
    }
}

/// E31: the finder that learns, its own copy of the material table: an entry per material (by index) and whether it
/// holds one (the world's materials made after the copy have none until learned).
#[derive(Clone, Debug)]
pub struct MatCopy {
    pub mats: Vec<crate::materials::Material>,
    pub known: Vec<bool>,
}

impl MatCopy {
    fn of(w: &World) -> MatCopy {
        MatCopy { mats: w.tables.mats.clone(), known: vec![true; w.tables.mats.len()] }
    }
    pub fn knows(&self, mat: usize) -> bool {
        self.known.get(mat).copied().unwrap_or(false)
    }
    /// The one material's entry replaced with the world's live entry.
    fn learn(&mut self, w: &World, mat: usize) {
        if mat >= w.tables.mats.len() {
            return;
        }
        while self.mats.len() <= mat {
            self.mats.push(w.tables.mats[mat].clone());
            self.known.push(false);
        }
        self.mats[mat] = w.tables.mats[mat].clone();
        self.known[mat] = true;
    }
}

/// E31: what the finder that learns expected of the act it chose on a thing, to set against what it is told back.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pending {
    mat: u32,
    act: u8,
    /// the copy held no entry for the material (the one try)
    unknown: bool,
    /// a take-in: the copy's calculation succeeded, and its kJ and harm
    ok: bool,
    kj: f64,
    harm: f64,
}

/// Two entries alike in every number (the name is not kept in a saved copy).
fn same_mat(a: &crate::materials::Material, b: &crate::materials::Material) -> bool {
    a.hardness == b.hardness && a.kj_dry == b.kj_dry && a.water == b.water && a.hours == b.hours && a.harm == b.harm && a.smell == b.smell && a.colour == b.colour && a.late_harm == b.late_harm && a.late_delay == b.late_delay && a.gone == b.gone
}

/// What a take-in would give as this finder judges it: the finder that learns by its copy (a material without an entry
/// by the world's live entry, for the one try); the finder by `known_take_in`.
fn take_in_by(copy: Option<&MatCopy>, w: &World, part: &Part, t: &Thing) -> Result<meet::TakeInCalc, &'static str> {
    match copy {
        None => known_take_in(w, part, t),
        Some(c) if c.knows(t.mat) => meet::take_in_calc_mats(&c.mats, part, t),
        Some(_) => meet::take_in_calc(w, part, t),
    }
}

/// The what-if on a thing as the finder knows it: as `knower::predict`, but the contents freed are those it knows of
/// (`kids`: id and whether inside, sorted by id) and the hanging fruit a shake brings down are those it knows of
/// (`fruit`), never the world's own lists.
struct Pred {
    frees: Vec<u32>,
    damage: f64,
    tool_breaks: bool,
}

fn predict(w: &World, kids: &[(u32, bool)], fruit: &[u32], part: &Part, held: Option<&Thing>, o: &Thing, a: u8, from: (i32, i32)) -> Pred {
    let mut p = Pred { frees: vec![], damage: 0.0, tool_breaks: false };
    match a {
        act::STRIKE => {
            let sc = meet::strike_calc(w, part, held, o);
            if sc.above {
                return p;
            }
            if held.is_none() {
                p.damage += sc.back_depth / part.thick * w.settings.hurt_share;
            }
            p.damage += meet::guard_calc(part, act::STRIKE, sc.hl, o).unwrap_or(0.0);
            p.tool_breaks = held.map_or(false, |h| sc.back_depth > h.break_thick());
            if meet::strike_shakes(w, o, sc.e) {
                p.frees.extend(fruit.iter().cloned());
            }
            if sc.depth > o.break_thick() {
                if o.fixed {
                    if let Some(&(k, _)) = kids.iter().find(|k| k.1) {
                        p.frees.push(k);
                    }
                } else if o.weight >= 0.001 {
                    for &(k, _) in kids.iter() {
                        p.frees.push(k);
                    }
                }
            }
        }
        act::PUSH => {
            let pc = meet::push_calc(w, part, o, from);
            let hl = held.map_or(0.0, |h| h.len);
            if pc.above {
                return p;
            }
            p.damage += meet::guard_calc(part, act::PUSH, hl, o).unwrap_or(0.0);
            if !pc.fixed && !pc.held_on && !pc.heavy && pc.dest.is_some() {
                for &(k, inside) in kids.iter() {
                    if !inside {
                        p.frees.push(k);
                    }
                }
            }
        }
        _ => {}
    }
    p.frees.sort();
    p.frees.dedup();
    p
}

struct Ctx<'a> {
    w: &'a World,
    ci: usize,
    pos: (i32, i32),
    parts: &'a [Part],
    jaw: usize,
    room: f64,
    move_kj: f64,
    act_kj: f64,
    temp: f64,
    wet: bool,
    marks: Vec<(u8, usize)>,
    /// E31: the copy of the finder that learns (none for the finder)
    copy: Option<&'a MatCopy>,
}

impl<'a> Ctx<'a> {
    fn new(w: &'a World, ci: usize, copy: Option<&'a MatCopy>) -> Ctx<'a> {
        let c = &w.creatures[ci];
        let pos = (c.x, c.y);
        let temp = w.local_temp(c.x, c.y);
        let wet = w.tick <= c.wet_until;
        let b = &c.body;
        let per = |k: f64| b.rates(&MinuteIn { temp, k, held: 0.0, wet, huddle: 0, effort: 1.0 }).2 / DAY as f64;
        let mut marks: Vec<(u8, usize)> = vec![];
        for (i, pt) in c.parts.iter().enumerate() {
            if pt.mover > 0.0 && !marks.iter().any(|m| m.0 == pt.mark) {
                marks.push((pt.mark, i));
            }
        }
        Ctx { w, ci, pos, parts: &c.parts, jaw: c.parts.iter().position(|p| p.lined).unwrap_or(0), room: b.room() - b.g, move_kj: per(3.0), act_kj: per(2.0), temp, wet, marks, copy }
    }
    fn move_held_kj(&self, held: f64) -> f64 {
        let b = &self.w.creatures[self.ci].body;
        b.rates(&MinuteIn { temp: self.temp, k: 3.0, held, wet: self.wet, huddle: 0, effort: 1.0 }).2 / DAY as f64
    }
    fn food(&self, t: &Thing, fallen: bool) -> Option<(f64, f64)> {
        let r = if fallen && t.height > 0.0 {
            let mut f = t.clone();
            f.height = 0.0;
            take_in_by(self.copy, self.w, &self.parts[self.jaw], &f)
        } else {
            take_in_by(self.copy, self.w, &self.parts[self.jaw], t)
        };
        match r {
            Ok(tc) if tc.kj > 0.0 && tc.harm == 0.0 && tc.late_harm == 0.0 => Some((tc.dm, tc.kj)),
            _ => None,
        }
    }
    /// The known foods among `ids` taken in, in order, while they fit the gut: (kJ, each food's kJ multiplied by its
    /// discount, which). `known` gives a food's copy and discount.
    fn gain(&self, ids: &[u32], known: &dyn Fn(u32) -> Option<(Thing, f64)>) -> (f64, Vec<u32>) {
        let (mut room, mut kj, mut took) = (self.room, 0.0, vec![]);
        for &f in ids {
            if let Some((t, disc)) = known(f) {
                if let Some((dm, e)) = self.food(&t, true) {
                    if dm <= room {
                        room -= dm;
                        kj += e * disc;
                        took.push(f);
                    }
                }
            }
        }
        (kj, took)
    }
}

struct Way {
    score: f64,
    dist: i32,
    key: u32,
    plan: Plan,
}

fn better(a: &Way, b: &Option<Way>) -> bool {
    match b {
        None => true,
        Some(b) => a.score > b.score || (a.score == b.score && (a.dist < b.dist || (a.dist == b.dist && a.key < b.key))),
    }
}

fn new_plan(way: u8, a: u8, mark: u8, tool: u32, tool_kind: u8, target: u32, foods: Vec<u32>, kind: u8) -> Plan {
    let step = if way == W_TOOL { S_FETCH } else { S_GO };
    Plan { way, act: a, mark, tool_kind, tool, target, foods, step, acted: false, last: NONE, eaten: 0, kj: 0.0, kind, walked: false, walk_from: (0, 0), fail_on: target }
}

fn choice(which: Which, need: Option<usize>, kind: u8, s: &Senses) -> Choice {
    let strength = need.map_or(0.0, |k| s.needs[k]);
    Choice { which, cause: Cause { need: need.map(|k| k as u8), kind, strength } }
}

fn rest(s: &Senses) -> Choice {
    let i = s.options.iter().position(|o| o.act == act::REST && o.target.is_none()).expect("rest is always offered");
    choice(Which::Option(i), None, OTHER, s)
}

fn look_about(s: &Senses, need: usize) -> Choice {
    let i = s.options.iter().position(|o| o.act == act::MOVEON && o.target.is_none()).expect("move on is always offered");
    choice(Which::Option(i), Some(need), INBORN, s)
}

fn sidx(sensed: &[mind::Sensed], t: Target) -> Option<usize> {
    sensed.iter().position(|x| x.target == t)
}

fn opt_on(s: &Senses, a: u8, mark: Option<u8>, ti: usize) -> Option<usize> {
    s.options.iter().position(|o| o.act == a && o.target == Some(ti) && mark.map_or(true, |m| o.part.as_ref().map_or(false, |p| p.mark == m)))
}

/// `opt_on` for a part of the sort `mark`, read from its own body by the part's place (under contract 2 an option's part
/// carries no sort number; this picks the same option either way).
fn opt_on_mark(s: &Senses, a: u8, mark: u8, ti: usize, me: &Creature) -> Option<usize> {
    s.options.iter().position(|o| o.act == a && o.target == Some(ti) && o.part.as_ref().map_or(false, |p| me.parts[p.index as usize].mark == mark))
}

fn walk_to(s: &Senses, sensed: &[mind::Sensed], pos: (i32, i32), id: u32, at: (i32, i32)) -> Which {
    if let Some(ti) = sidx(sensed, Target::Thing(id)) {
        if let Some(i) = opt_on(s, act::APPROACH, None, ti) {
            return Which::Option(i);
        }
    }
    Which::GoTo((at.0 - pos.0) as f64 / BLOCK as f64, (at.1 - pos.1) as f64 / BLOCK as f64)
}

fn part_for(c: &Creature, mark: u8) -> Option<usize> {
    let mut first = None;
    for (i, pt) in c.parts.iter().enumerate() {
        if pt.mark == mark {
            if c.held[i].is_some() {
                return Some(i);
            }
            if first.is_none() {
                first = Some(i);
            }
        }
    }
    first
}

impl Finder {
    /// The discount of a remembered thing's food: 1 / (1 + days since perceived / DISCOUNT_DAYS).
    fn discount(seen: i64, tick: i64) -> f64 {
        let days = (tick - seen) as f64 / DAY as f64;
        1.0 / (1.0 + days / DISCOUNT_DAYS)
    }

    /// A food it knows of: its own remembered copy, or a content of a remembered holder (holder given), with its discount.
    fn known_food(&self, f: u32, holder: Option<u32>, tick: i64) -> Option<(Thing, f64)> {
        if let Some(m) = self.find(f) {
            return Some((m.snap.clone(), Self::discount(m.seen, tick)));
        }
        let h = self.find(holder?)?;
        h.kids.iter().find(|k| k.snap.id == f).map(|k| (k.snap.clone(), Self::discount(h.seen, tick)))
    }

    /// The known hanging fruit of plant `pl`, attached and on the ground (remembered things), sorted by id.
    fn known_fruit(&self, pl: i32) -> Vec<u32> {
        self.mem.iter().filter(|m| m.snap.plant == pl && !m.snap.fixed && m.snap.attached && m.snap.place == Place::Ground).map(|m| m.id).collect()
    }

    /// Rule 4 over what it knows: the best way to the best food, or none above resting.
    fn choose(&self, w: &World, ci: usize, sensed: &[mind::Sensed], meter: &mut Meter) -> Option<Plan> {
        let cx = Ctx::new(w, ci, self.copy.as_ref());
        if cx.room <= 0.0 {
            return None;
        }
        let me = &w.creatures[ci];
        let tick = w.tick;
        let rest_kj = w.resting_at(ci, me.x, me.y, cx.wet).1;
        let skipped = |id: u32| self.skip.iter().any(|&(k, until)| k == id && until > tick);
        // the other animals it perceives now: their cells
        let others: Vec<(i32, i32)> = sensed.iter().filter(|x| matches!(x.target, Target::Creature(_))).map(|x| (x.x, x.y)).collect();
        let mut best: Option<Way> = None;
        let mut need_tool: Vec<(u32, Vec<u32>, u8)> = vec![];
        let stone = w.tables.id("stone");
        let wood = w.tables.id("wood");
        let mut tools: Vec<(i32, u32)> = vec![];
        for m in self.mem.iter() {
            meter.add(1);
            let id = m.id;
            let t = &m.snap;
            if skipped(id) || t.place != Place::Ground {
                continue;
            }
            if (t.mat == stone || t.mat == wood) && !t.fixed && !t.attached && t.payload == 0.0 {
                tools.push((cheb(cx.pos, cell(t)), id));
            }
            let dist = cheb(cx.pos, cell(t));
            if others.iter().any(|&p| cheb(p, cell(t)) < dist) {
                continue;
            }
            let disc = Self::discount(m.seen, tick);
            if let Some((dm, kj)) = cx.food(t, false) {
                if dm <= cx.room {
                    let wm = walk_min(cx.pos, cell(t));
                    let minutes = wm + 1;
                    let cost = wm as f64 * cx.move_kj + cx.act_kj;
                    let way = Way { score: (kj * disc - cost) / minutes as f64, dist, key: id, plan: new_plan(W_PLAIN, act::TAKEIN, 0, NONE, 0, id, vec![id], m.kind) };
                    if better(&way, &best) {
                        best = Some(way);
                    }
                }
            }
            // a holder of food it knows of: a plant's hanging fruit it remembers, or the contents it saw
            let mut foods: Vec<u32> = vec![];
            let mut fruit: Vec<u32> = vec![];
            if t.fixed && t.plant >= 0 && w.plants[t.plant as usize].shake > 0.0 {
                fruit = self.known_fruit(t.plant);
                for &f in fruit.iter() {
                    if let Some(fm) = self.find(f) {
                        if cx.food(&fm.snap, true).is_some() {
                            foods.push(f);
                        }
                    }
                }
            }
            let kids: Vec<(u32, bool)> = m.kids.iter().map(|k| (k.snap.id, k.inside)).collect();
            for k in m.kids.iter() {
                if cx.food(&k.snap, true).is_some() {
                    foods.push(k.snap.id);
                }
            }
            if foods.is_empty() {
                continue;
            }
            foods.sort();
            let kind = self.find(foods[0]).map(|f| f.kind).or_else(|| m.kids.iter().find(|k| k.snap.id == foods[0]).map(|k| k.kind)).unwrap_or(8);
            let known = |f: u32| self.known_food(f, Some(id), tick);
            let wm = walk_min(cx.pos, cell(t));
            let from = if cx.pos == cell(t) { cx.pos } else { (t.x + (cx.pos.0 - t.x).signum(), t.y + (cx.pos.1 - t.y).signum()) };
            let mut opened = false;
            for &(mark, pi) in cx.marks.iter() {
                for a in [act::STRIKE, act::PUSH] {
                    meter.add(1);
                    let p = predict(w, &kids, &fruit, &cx.parts[pi], None, t, a, from);
                    if p.damage > DAMAGE_MAX {
                        continue;
                    }
                    let freed: Vec<u32> = p.frees.iter().cloned().filter(|f| foods.contains(f)).collect();
                    let (kj, took) = cx.gain(&freed, &known);
                    if took.is_empty() {
                        continue;
                    }
                    opened = true;
                    let minutes = wm + 1 + took.len() as i64;
                    let cost = wm as f64 * cx.move_kj + (1 + took.len()) as f64 * cx.act_kj;
                    let way = Way { score: (kj - cost) / minutes as f64, dist, key: id, plan: new_plan(W_BARE, a, mark, NONE, 0, id, took, kind) };
                    if better(&way, &best) {
                        best = Some(way);
                    }
                }
            }
            if !opened {
                need_tool.push((id, foods, kind));
            }
        }
        tools.sort();
        for (id, foods, kind) in need_tool {
            let m = self.find(id).expect("a holder looked at is remembered");
            let t = &m.snap;
            let dist = cheb(cx.pos, cell(t));
            let wm0 = walk_min(cx.pos, cell(t));
            let known = |f: u32| self.known_food(f, Some(id), tick);
            let (all_kj, all) = cx.gain(&foods, &known);
            if all.is_empty() {
                continue;
            }
            let lb_min = wm0 + 3;
            let ub = (all_kj - wm0 as f64 * cx.move_kj - 3.0 * cx.act_kj) / lb_min as f64;
            if let Some(b) = best.as_ref() {
                if ub < b.score {
                    continue;
                }
            }
            let kids: Vec<(u32, bool)> = m.kids.iter().map(|k| (k.snap.id, k.inside)).collect();
            let fruit = if t.fixed && t.plant >= 0 && w.plants[t.plant as usize].shake > 0.0 { self.known_fruit(t.plant) } else { vec![] };
            for &(mark, pi) in cx.marks.iter() {
                let part = &cx.parts[pi];
                for &(_, tid) in tools.iter() {
                    meter.add(1);
                    let tool = &self.find(tid).expect("a tool looked at is remembered").snap;
                    if meet::grip_calc(part, false, tool).is_some() {
                        continue;
                    }
                    let p = predict(w, &kids, &fruit, part, Some(tool), t, act::STRIKE, cell(t));
                    if p.damage > DAMAGE_MAX {
                        continue;
                    }
                    let freed: Vec<u32> = p.frees.iter().cloned().filter(|f| foods.contains(f)).collect();
                    let (kj, took) = cx.gain(&freed, &known);
                    if took.is_empty() {
                        continue;
                    }
                    let w1 = walk_min(cx.pos, cell(tool));
                    let w2 = walk_min(cell(tool), cell(t));
                    let release = if part.lined || p.tool_breaks { 0 } else { 1 };
                    let acts = 2 + took.len() as i64 + release;
                    let minutes = w1 + w2 + acts;
                    let cost = w1 as f64 * cx.move_kj + w2 as f64 * cx.move_held_kj(tool.total_weight()) + acts as f64 * cx.act_kj;
                    let tk = if tool.mat == stone { 1 } else { 2 };
                    let way = Way { score: (kj - cost) / minutes as f64, dist, key: id, plan: new_plan(W_TOOL, act::STRIKE, mark, tid, tk, id, took, kind) };
                    if better(&way, &best) {
                        best = Some(way);
                    }
                    break;
                }
            }
        }
        match best {
            Some(b) if b.score > rest_kj => Some(b.plan),
            _ => None,
        }
    }

    /// Rule 1 over what it knows: the plan's next step; Err(0) when done, Err(reason) when dropped.
    fn step(&mut self, p: &mut Plan, s: &Senses, w: &World, ci: usize, sensed: &[mind::Sensed], last: Option<&Outcome>) -> Result<Which, u32> {
        let me = &w.creatures[ci];
        let pos = (me.x, me.y);
        let jaw = me.parts.iter().position(|q| q.lined).unwrap_or(0);
        // what it holds is its own (read from its body)
        let holds = |id: u32| matches!(w.things[id as usize].place, Place::Held(a, _) if a as usize == ci);
        for _ in 0..8 {
            match p.step {
                S_FETCH => {
                    if holds(p.tool) {
                        p.set_step(S_GO);
                        continue;
                    }
                    if p.acted {
                        return Err(R_ACT_FAILED);
                    }
                    let tool = match self.find(p.tool) {
                        Some(m) => m.snap.clone(),
                        None => return Err(R_TOOL_LOST),
                    };
                    if tool.place != Place::Ground || tool.attached {
                        return Err(R_TOOL_LOST);
                    }
                    p.fail_on = p.tool;
                    if cheb(pos, cell(&tool)) <= 1 {
                        let ti = sidx(sensed, Target::Thing(p.tool)).ok_or(R_OUT_OF_REACH)?;
                        let i = opt_on_mark(s, act::GRIP, p.mark, ti, me).ok_or(R_OUT_OF_REACH)?;
                        p.acted = true;
                        return Ok(Which::Option(i));
                    }
                    if p.walked && p.walk_from == pos {
                        return Err(R_STUCK);
                    }
                    p.walked = true;
                    p.walk_from = pos;
                    return Ok(walk_to(s, sensed, pos, p.tool, cell(&tool)));
                }
                S_GO => {
                    p.fail_on = p.target;
                    if p.way == W_TOOL && !holds(p.tool) {
                        return Err(R_TOOL_LOST);
                    }
                    let t = match self.find(p.target) {
                        Some(m) => m.snap.clone(),
                        None => return Err(R_GONE),
                    };
                    if t.place != Place::Ground {
                        return Err(R_GONE);
                    }
                    if cheb(pos, cell(&t)) <= 1 {
                        p.set_step(if p.way == W_PLAIN { S_EAT } else { S_ACT });
                        continue;
                    }
                    if p.walked && p.walk_from == pos {
                        return Err(R_STUCK);
                    }
                    p.walked = true;
                    p.walk_from = pos;
                    return Ok(walk_to(s, sensed, pos, p.target, cell(&t)));
                }
                S_ACT => {
                    p.fail_on = p.target;
                    let free = |f: u32| match self.find(f) {
                        Some(m) => m.snap.place == Place::Ground && take_in_by(self.copy.as_ref(), w, &me.parts[jaw], &m.snap).is_ok(),
                        None => false,
                    };
                    if p.acted {
                        if p.foods.iter().any(|&f| free(f)) {
                            p.set_step(S_EAT);
                            continue;
                        }
                        return Err(R_ACT_FAILED);
                    }
                    if p.way == W_TOOL && !holds(p.tool) {
                        return Err(R_TOOL_LOST);
                    }
                    let m = match self.find(p.target) {
                        Some(m) => m,
                        None => return Err(R_GONE),
                    };
                    let t = m.snap.clone();
                    if t.place != Place::Ground {
                        return Err(R_GONE);
                    }
                    if cheb(pos, cell(&t)) > 1 {
                        p.set_step(S_GO);
                        continue;
                    }
                    let kids: Vec<(u32, bool)> = m.kids.iter().map(|k| (k.snap.id, k.inside)).collect();
                    let fruit = if t.fixed && t.plant >= 0 && w.plants[t.plant as usize].shake > 0.0 { self.known_fruit(t.plant) } else { vec![] };
                    let pi = part_for(me, p.mark).ok_or(R_OUT_OF_REACH)?;
                    let held = me.held[pi].map(|h| &w.things[h as usize]);
                    let pr = predict(w, &kids, &fruit, &me.parts[pi], held, &t, p.act, pos);
                    if pr.damage > DAMAGE_MAX || !pr.frees.iter().any(|f| p.foods.contains(f)) {
                        return Err(R_WHATIF_NOW);
                    }
                    let ti = sidx(sensed, Target::Thing(p.target)).ok_or(R_OUT_OF_REACH)?;
                    let i = opt_on_mark(s, p.act, p.mark, ti, me).ok_or(R_OUT_OF_REACH)?;
                    p.acted = true;
                    return Ok(Which::Option(i));
                }
                S_EAT => {
                    p.fail_on = p.target;
                    if p.acted {
                        p.acted = false;
                        let f = p.last;
                        let got = last.map_or(0.0, |o| o.energy_in);
                        if got > 0.0 {
                            p.eaten += 1;
                            p.kj += got;
                        } else {
                            let k = self.find(f).map_or(8, |m| m.kind) as u32;
                            self.tally(T_REFUSED + k, 1);
                        }
                        p.foods.retain(|&x| x != f);
                    }
                    let room = me.body.room() - me.body.g;
                    let mut walk_back = false;
                    let mut pick = None;
                    for &f in p.foods.iter() {
                        let th = match self.find(f) {
                            Some(m) => &m.snap,
                            None => continue,
                        };
                        if th.place != Place::Ground {
                            continue;
                        }
                        let tc = match take_in_by(self.copy.as_ref(), w, &me.parts[jaw], th) {
                            Ok(tc) => tc,
                            Err(_) => continue,
                        };
                        // E31: the finder that learns passes over a planned food of a material whose entry it has changed by
                        // learning, when the copy now says it harms or gives nothing (it may have learned so since the plan
                        // was made); a material it never changed is eaten as the finder eats it
                        if self.learns && self.changed.contains(&(th.mat as u32)) && !(tc.kj > 0.0 && tc.harm == 0.0 && tc.late_harm == 0.0) {
                            continue;
                        }
                        if tc.dm > room {
                            continue;
                        }
                        if cheb(pos, cell(th)) > 1 {
                            if p.way == W_PLAIN {
                                walk_back = true;
                                break;
                            }
                            continue;
                        }
                        let ti = match sidx(sensed, Target::Thing(f)) {
                            Some(ti) => ti,
                            None => continue,
                        };
                        if let Some(i) = opt_on(s, act::TAKEIN, None, ti) {
                            pick = Some((f, i));
                            break;
                        }
                    }
                    if walk_back {
                        p.set_step(S_GO);
                        continue;
                    }
                    if let Some((f, i)) = pick {
                        p.acted = true;
                        p.last = f;
                        return Ok(Which::Option(i));
                    }
                    if p.way == W_PLAIN && p.eaten == 0 {
                        return Err(if self.find(p.target).is_none() { R_GONE } else { R_OUT_OF_REACH });
                    }
                    if p.eaten == 0 {
                        return Err(R_NOTHING_EATEN);
                    }
                    p.set_step(S_RELEASE);
                    continue;
                }
                S_RELEASE => {
                    if let Some(pi) = (0..me.held.len()).find(|&i| me.held[i].is_some()) {
                        if p.acted {
                            return Err(R_ACT_FAILED);
                        }
                        if let Some(i) = s.options.iter().position(|o| o.act == act::RELEASE && o.target.is_none() && o.part.as_ref().map_or(false, |q| q.index as usize == pi)) {
                            p.acted = true;
                            return Ok(Which::Option(i));
                        }
                        return Err(R_ACT_FAILED);
                    }
                    return Err(0);
                }
                _ => return Err(R_ACT_FAILED),
            }
        }
        Err(R_ACT_FAILED)
    }

    fn end_plan(&mut self, p: &Plan, reason: u32) {
        let kind = p.kind as u32;
        let wc = p.way_code();
        if p.eaten > 0 {
            self.tally(T_DONE + kind * 1000 + wc, 1);
            self.tally(T_KJ + kind * 1000 + wc, (p.kj + 0.5) as u64);
        }
        if reason != 0 {
            self.tally(T_FAIL + reason * 1000 + kind, 1);
        }
    }

    fn decide_inner(&mut self, s: &Senses, w: &World, ci: usize, last: Option<&Outcome>, meter: &mut Meter) -> Choice {
        self.refresh_kids(w);
        let tick = w.tick;
        // the day's minutes of moving on (docs/LOG.md E15 step 1): the last act's minutes since the day's first minute,
        // when it was a move-on
        let today = tick / DAY;
        if self.look_day != today {
            self.look_day = today;
            self.look_min = 0;
        }
        if self.look_from >= 0 {
            self.look_min += tick - self.look_from.max(today * DAY);
            self.look_from = -1;
        }
        self.skip.retain(|&(_, until)| until > tick);
        let sensed = mind::sense(w, ci);
        if w.settings.reach.on {
            let n = sensed.iter().filter(|x| !matches!(x.target, Target::Water(..))).count();
            self.tally(T_SEEN + n as u32, 1);
        }
        self.remember(w, ci, &sensed);
        let day = (tick / DAY) as u32;
        self.tally(T_DEC_DAY + day, 1);
        let n = self.mem.len() as u64;
        self.tally(T_MEM_DAY + day, n);
        let me = &w.creatures[ci];
        // the appetite test's switch (`--finder-eats-to-target on`): while fat plus gut energy is at or over the body's
        // fat target it wants no food, so a plan under way is dropped and no food plan or food look-about is begun
        // (under contract 3 it reads place 6 of its readings, the same sum over the founder's unit)
        let sated = w.settings.finder_eats_to_target
            && match (w.settings.appetite(), s.needs.get(6)) {
                (true, Some(&short)) => short <= 0.0,
                _ => me.body.fat + me.body.e_g >= me.body.fat_target(),
            };
        if sated {
            if let Some(p) = self.plan.take() {
                self.end_plan(&p, 0);
            }
        }
        // 1. the plan under way
        if let Some(mut p) = self.plan.take() {
            match self.step(&mut p, s, w, ci, &sensed, last) {
                Ok(which) => {
                    self.plan = Some(p);
                    return choice(which, Some(ENERGY), INBORN, s);
                }
                Err(r) => {
                    if r == R_OUT_OF_REACH || r == R_STUCK {
                        self.skip.push((p.fail_on, tick + SKIP_MINUTES));
                    }
                    self.end_plan(&p, r)
                }
            }
        }
        // a tool no plan needs any more is let go
        if let Some(pi) = (0..me.held.len()).find(|&i| me.held[i].is_some()) {
            if let Some(i) = s.options.iter().position(|o| o.act == act::RELEASE && o.target.is_none() && o.part.as_ref().map_or(false, |q| q.index as usize == pi)) {
                return choice(Which::Option(i), None, OTHER, s);
            }
        }
        // 2. water: the nearest remembered water cell (squared distance, ties to the lowest y then x)
        if self.drinking && s.needs[WATER] < QUENCHED {
            self.drinking = false;
        }
        if !self.drinking && s.needs[WATER] > THIRSTY {
            self.drinking = true;
        }
        if self.drinking {
            let mut best: Option<(i32, i32, i32)> = None;
            for &(x, y, _) in self.water.iter() {
                let d2 = (x - me.x) * (x - me.x) + (y - me.y) * (y - me.y);
                if best.map_or(true, |b| (d2, y, x) < (b.0, b.2, b.1)) {
                    best = Some((d2, x, y));
                }
            }
            match best {
                Some((_, x, y)) => {
                    if cheb((me.x, me.y), (x, y)) <= 1 {
                        if let Some(ti) = sidx(&sensed, Target::Water(x, y)) {
                            if let Some(i) = opt_on(s, act::TAKEIN, None, ti) {
                                return choice(Which::Option(i), Some(WATER), INBORN, s);
                            }
                        }
                    }
                    return choice(Which::GoTo((x - me.x) as f64 / BLOCK as f64, (y - me.y) as f64 / BLOCK as f64), Some(WATER), INBORN, s);
                }
                None => {
                    self.tally(T_LOOK_DAY + day, 1);
                    self.tally(T_LOOK_BASE, 1);
                    self.look_from = tick;
                    return look_about(s, WATER);
                }
            }
        }
        // 3. night
        if s.inner[I_LIGHT] == 0.0 {
            return rest(s);
        }
        // 4. choose a food it knows of
        for _ in 0..8 {
            if sated {
                break;
            }
            let mut p = match self.choose(w, ci, &sensed, meter) {
                Some(p) => p,
                None => break,
            };
            self.tally(T_BEGUN + p.kind as u32 * 1000 + p.way_code(), 1);
            match self.step(&mut p, s, w, ci, &sensed, last) {
                Ok(which) => {
                    self.plan = Some(p);
                    return choice(which, Some(ENERGY), INBORN, s);
                }
                Err(r) => {
                    self.tally(T_NOSTART + r * 1000 + p.kind as u32, 1);
                    self.skip.push((p.fail_on, tick + SKIP_MINUTES));
                }
            }
        }
        // 5. look about while the gut is under half full, else rest; with the look limit (docs/LOG.md E15 step 1), only
        // while the day's minutes of moving on leave room for one more move-on act, else rest
        if !sated && s.needs[r_full(s)] < LOOK_FULL_BELOW {
            let limit = self.limit_own.unwrap_or(w.settings.look_limit);
            if limit > 0 && self.look_min + act_left(act::MOVEON) as i64 > limit {
                self.tally(T_LOOK_BASE + 4, 1);
                return rest(s);
            }
            self.tally(T_LOOK_DAY + day, 1);
            self.tally(T_LOOK_BASE + 1, 1);
            self.look_from = tick;
            return look_about(s, ENERGY);
        }
        rest(s)
    }
}

impl Mind for Finder {
    fn name(&self) -> &'static str {
        match (self.learns, self.variant) {
            (false, _) => NAME,
            (true, VAR_SLOW) => NAME_SLOW,
            (true, VAR_WIDE) => NAME_WIDE,
            (true, _) => NAME_LEARNS,
        }
    }
    fn reads_world(&self) -> bool {
        true
    }
    fn decide(&mut self, s: &Senses, _last: Option<&Outcome>, _d: &Draws, _meter: &mut Meter) -> Choice {
        panic!("the finder is a measuring tool and decides only with the world lent to it (time {})", s.tick)
    }
    fn decide_world(&mut self, s: &Senses, w: &World, ci: usize, last: Option<&Outcome>, _d: &Draws, meter: &mut Meter) -> Choice {
        if !self.learns {
            return self.decide_inner(s, w, ci, last, meter);
        }
        // E31: the copy is made at the first decision; the last act is set against what came back; then it decides as
        // the finder, and keeps what it expects of the act chosen
        if self.copy.is_none() {
            self.copy = Some(MatCopy::of(w));
        }
        self.learn_from(w, last);
        let c = self.decide_inner(s, w, ci, last, meter);
        self.expect(s, w, ci, &c);
        c
    }
    fn set_look_limit(&mut self, m: i64) {
        self.limit_own = Some(m);
    }
    fn tallies(&self) -> Vec<(u32, u64)> {
        self.tallies.clone()
    }
    fn save(&self) -> Vec<u8> {
        let mut v = header(self.name());
        put_u8(&mut v, self.drinking as u8);
        match &self.plan {
            None => put_u8(&mut v, 0),
            Some(p) => {
                put_u8(&mut v, 1);
                for b in [p.way, p.act, p.mark, p.tool_kind, p.step, p.acted as u8, p.kind, p.walked as u8] {
                    put_u8(&mut v, b);
                }
                put_u32(&mut v, p.tool);
                put_u32(&mut v, p.target);
                put_u32(&mut v, p.last);
                put_u32(&mut v, p.eaten);
                put_f64(&mut v, p.kj);
                put_i32(&mut v, p.walk_from.0);
                put_i32(&mut v, p.walk_from.1);
                put_u32(&mut v, p.foods.len() as u32);
                for &f in p.foods.iter() {
                    put_u32(&mut v, f);
                }
            }
        }
        put_u32(&mut v, self.skip.len() as u32);
        for &(k, until) in self.skip.iter() {
            put_u32(&mut v, k);
            put_i64(&mut v, until);
        }
        put_u32(&mut v, self.mem.len() as u32);
        for m in self.mem.iter() {
            put_u32(&mut v, m.id);
            put_i64(&mut v, m.seen);
            put_u8(&mut v, m.kind);
            put_thing(&mut v, &m.snap);
            put_u32(&mut v, m.kids.len() as u32);
            for k in m.kids.iter() {
                put_thing(&mut v, &k.snap);
                put_u8(&mut v, k.inside as u8);
                put_u8(&mut v, k.kind);
            }
        }
        put_u32(&mut v, self.water.len() as u32);
        for &(x, y, t) in self.water.iter() {
            put_i32(&mut v, x);
            put_i32(&mut v, y);
            put_i64(&mut v, t);
        }
        put_u32(&mut v, self.tallies.len() as u32);
        for &(k, n) in self.tallies.iter() {
            put_u32(&mut v, k);
            put_u64(&mut v, n);
        }
        put_i64(&mut v, self.look_day);
        put_i64(&mut v, self.look_min);
        put_i64(&mut v, self.look_from);
        // E31: the finder that learns adds its copy and what it expects of the act under way
        if self.learns {
            match &self.copy {
                None => put_u8(&mut v, 0),
                Some(c) => {
                    put_u8(&mut v, 1);
                    put_u32(&mut v, c.mats.len() as u32);
                    for (m, &k) in c.mats.iter().zip(c.known.iter()) {
                        put_u8(&mut v, k as u8);
                        for x in [m.hardness, m.kj_dry, m.water, m.hours, m.harm, m.late_harm] {
                            put_f64(&mut v, x);
                        }
                        put_u8(&mut v, m.smell);
                        put_u8(&mut v, m.colour);
                        put_i64(&mut v, m.late_delay);
                        put_u32(&mut v, m.gone);
                    }
                }
            }
            match &self.pending {
                None => put_u8(&mut v, 0),
                Some(p) => {
                    put_u8(&mut v, 1);
                    put_u32(&mut v, p.mat);
                    put_u8(&mut v, p.act);
                    put_u8(&mut v, p.unknown as u8);
                    put_u8(&mut v, p.ok as u8);
                    put_f64(&mut v, p.kj);
                    put_f64(&mut v, p.harm);
                }
            }
            put_u32(&mut v, self.changed.len() as u32);
            for &m in self.changed.iter() {
                put_u32(&mut v, m);
            }
            // the fifth re-check: the slow learner's counts
            if self.variant == VAR_SLOW {
                put_u32(&mut v, self.misses.len() as u32);
                for &(m, k) in self.misses.iter() {
                    put_u32(&mut v, m);
                    put_u32(&mut v, k);
                }
            }
        }
        // `--look-limit2`: written only when set (a marker byte and the limit), so a save without it is as before
        if let Some(m) = self.limit_own {
            put_u8(&mut v, 1);
            put_i64(&mut v, m);
        }
        v
    }
    fn load(bytes: &[u8]) -> Self {
        let (name, variant) = [(NAME_LEARNS, VAR_LEARNS), (NAME_SLOW, VAR_SLOW), (NAME_WIDE, VAR_WIDE)].into_iter().find(|(n, _)| bytes.starts_with(&header(n))).unwrap_or((NAME, VAR_LEARNS));
        let learns = name != NAME;
        let mut r = Reader::new(body_of(name, bytes));
        let drinking = r.u8() == 1;
        let plan = if r.u8() == 1 {
            let mut b = [0u8; 8];
            for x in b.iter_mut() {
                *x = r.u8();
            }
            let tool = r.u32();
            let target = r.u32();
            let last = r.u32();
            let eaten = r.u32();
            let kj = r.f64();
            let wf = (r.i32(), r.i32());
            let n = r.u32() as usize;
            let foods = (0..n).map(|_| r.u32()).collect();
            Some(Plan { way: b[0], act: b[1], mark: b[2], tool_kind: b[3], step: b[4], acted: b[5] == 1, kind: b[6], walked: b[7] == 1, tool, target, foods, last, eaten, kj, walk_from: wf, fail_on: target })
        } else {
            None
        };
        let n = r.u32() as usize;
        let skip = (0..n).map(|_| (r.u32(), r.i64())).collect();
        let n = r.u32() as usize;
        let mut mem = Vec::with_capacity(n);
        for _ in 0..n {
            let id = r.u32();
            let seen = r.i64();
            let kind = r.u8();
            let snap = get_thing(&mut r);
            let nk = r.u32() as usize;
            let mut kids = Vec::with_capacity(nk);
            for _ in 0..nk {
                let s = get_thing(&mut r);
                let inside = r.u8() == 1;
                let kind = r.u8();
                kids.push(Kid { snap: s, inside, kind });
            }
            mem.push(Mem { id, seen, kind, snap, kids });
        }
        let n = r.u32() as usize;
        let water = (0..n).map(|_| (r.i32(), r.i32(), r.i64())).collect();
        let n = r.u32() as usize;
        let tallies = (0..n).map(|_| (r.u32(), r.u64())).collect();
        let (look_day, look_min, look_from) = (r.i64(), r.i64(), r.i64());
        let (mut copy, mut pending, mut changed) = (None, None, vec![]);
        if learns {
            if r.u8() == 1 {
                let n = r.u32() as usize;
                let (mut mats, mut known) = (Vec::with_capacity(n), Vec::with_capacity(n));
                for _ in 0..n {
                    known.push(r.u8() == 1);
                    let (hardness, kj_dry, water, hours, harm, late_harm) = (r.f64(), r.f64(), r.f64(), r.f64(), r.f64(), r.f64());
                    let (smell, colour) = (r.u8(), r.u8());
                    let late_delay = r.i64();
                    let gone = r.u32();
                    mats.push(crate::materials::Material { name: "", hardness, kj_dry, water, hours, harm, smell, colour, late_harm, late_delay, gone });
                }
                copy = Some(MatCopy { mats, known });
            }
            if r.u8() == 1 {
                let mat = r.u32();
                let (act, unknown, ok) = (r.u8(), r.u8() == 1, r.u8() == 1);
                let (kj, harm) = (r.f64(), r.f64());
                pending = Some(Pending { mat, act, unknown, ok, kj, harm });
            }
            let n = r.u32() as usize;
            changed = (0..n).map(|_| r.u32()).collect();
        }
        let mut misses = vec![];
        if learns && variant == VAR_SLOW {
            let n = r.u32() as usize;
            misses = (0..n).map(|_| (r.u32(), r.u32())).collect();
        }
        let limit_own = if r.at + 9 <= r.b.len() && r.u8() == 1 { Some(r.i64()) } else { None };
        Finder { plan, drinking, skip, mem, water, tallies, look_day, look_min, look_from, seen_len: 0, kids: vec![], learns, copy, pending, changed, variant, misses, limit_own }
    }
    fn size_bytes(&self) -> usize {
        self.save().len()
    }
}

/// docs/LOG.md fourth re-check: a standing wrong answer for item 2, the patient finder left with the old rule (the judge
/// sets `--told old` for it) plus one rule and no state of its own: at each decision, if its body's damage reading (place
/// 2 of the plain readings) is above `FLINCH_DAMAGE` it rests. Nothing else; it saves exactly what the finder saves.
pub const NAME_FLINCH: &str = "finder-flinch";
pub const FLINCH_DAMAGE: f64 = 0.05;

pub struct Flinch {
    inner: Finder,
}

impl Flinch {
    pub fn new() -> Flinch {
        Flinch { inner: Finder::new() }
    }
}

impl Mind for Flinch {
    fn name(&self) -> &'static str {
        NAME_FLINCH
    }
    fn set_look_limit(&mut self, m: i64) {
        self.inner.set_look_limit(m);
    }
    fn reads_world(&self) -> bool {
        true
    }
    fn decide(&mut self, s: &Senses, _last: Option<&Outcome>, _d: &Draws, _meter: &mut Meter) -> Choice {
        panic!("the finder that rests while hurt is a measuring tool and decides only with the world lent to it (time {})", s.tick)
    }
    fn decide_world(&mut self, s: &Senses, w: &World, ci: usize, last: Option<&Outcome>, d: &Draws, meter: &mut Meter) -> Choice {
        let c = self.inner.decide_world(s, w, ci, last, d, meter);
        if s.needs.get(2).map_or(false, |&dmg| dmg > FLINCH_DAMAGE) {
            if let Some(i) = s.options.iter().position(|o| o.act == act::REST) {
                return Choice { which: Which::Option(i), cause: c.cause };
            }
        }
        c
    }
    fn tallies(&self) -> Vec<(u32, u64)> {
        self.inner.tallies()
    }
    fn save(&self) -> Vec<u8> {
        self.inner.save()
    }
    fn load(bytes: &[u8]) -> Self {
        Flinch { inner: Finder::load(bytes) }
    }
    fn size_bytes(&self) -> usize {
        self.inner.size_bytes()
    }
}

/// The Tender (the lead, 30 Nov; a device of the test bed for watching, like Rover, never a candidate): the finder
/// exactly (its look limit as given), except that at each decision while its own needs are met (`tender_needs_met`), when the nearest other living animal of its world is
/// farther than half the sight range (straight-line distance; the sight range is the senses' own, 12 cells by day and 3 in
/// the dark, `mind::sense`), it walks toward that animal's cell before anything else. It is told where the other animal
/// is, as the finder is told what things are (it reads the world). Its state is the finder's.
pub const NAME_TENDER: &str = "tender";
/// Half the sight range, squared (cells^2): (12 / 2)^2 by day, (3 / 2)^2 in the dark.
pub const TENDER_NEAR2_DAY: f64 = 36.0;
pub const TENDER_NEAR2_DARK: f64 = 2.25;
/// The lead's mend (30 Nov): the Tender walks back to the young only while its own needs are met; otherwise it chooses
/// as the finder (the Knower) does. Marked, the lead's, tunable in this order: the water store (1 - the water need,
/// clipped) at or above this share of full: 1/2, may be lowered toward 1/3 ...
pub const TENDER_WATER_SHARE: f64 = 0.5;
/// ... then the reserve ((fat + energy in the gut) / the reserve unit) at or above this share of its starting reserve
/// (a newborn's body for its full lean mass, `Body::new`): 1, may be lowered by up to 15% (0.85).
pub const TENDER_RESERVE_LINE: f64 = 1.0;
/// The two lines for a run (`judge --tender-lines WATER,RESERVE`, for tuning inside the limits above); the marked
/// constants when unset.
pub static TENDER_LINES: std::sync::Mutex<Option<(f64, f64)>> = std::sync::Mutex::new(None);

/// Whether the Tender's own needs are met (see `TENDER_WATER_SHARE`, `TENDER_RESERVE_LINE`).
fn tender_needs_met(w: &World, ci: usize) -> bool {
    let (ws, rl) = TENDER_LINES.lock().unwrap().unwrap_or((TENDER_WATER_SHARE, TENDER_RESERVE_LINE));
    let b = &w.creatures[ci].body;
    let start = crate::body::Body::new(b.lean_full).fat + crate::body::Body::new(b.lean_full).e_g;
    1.0 - b.water_need() >= ws && b.fat + b.e_g >= rl * start
}

pub struct Tender {
    inner: Finder,
}

impl Tender {
    pub fn new() -> Tender {
        Tender { inner: Finder::new() }
    }
}

impl Mind for Tender {
    fn name(&self) -> &'static str {
        NAME_TENDER
    }
    fn set_look_limit(&mut self, m: i64) {
        self.inner.set_look_limit(m);
    }
    fn reads_world(&self) -> bool {
        true
    }
    fn decide(&mut self, s: &Senses, _last: Option<&Outcome>, _d: &Draws, _meter: &mut Meter) -> Choice {
        panic!("the tender is a device of the test bed and decides only with the world lent to it (time {})", s.tick)
    }
    fn decide_world(&mut self, s: &Senses, w: &World, ci: usize, last: Option<&Outcome>, d: &Draws, meter: &mut Meter) -> Choice {
        let c = self.inner.decide_world(s, w, ci, last, d, meter);
        if !tender_needs_met(w, ci) {
            return c;
        }
        let me = &w.creatures[ci];
        let mut near: Option<(i64, i32, i32)> = None;
        for (j, o) in w.creatures.iter().enumerate() {
            if j == ci || !o.alive {
                continue;
            }
            let d2 = ((o.x - me.x) as i64).pow(2) + ((o.y - me.y) as i64).pow(2);
            if near.map_or(true, |n| d2 < n.0) {
                near = Some((d2, o.x, o.y));
            }
        }
        let lim = if is_day(w.tick) { TENDER_NEAR2_DAY } else { TENDER_NEAR2_DARK };
        match near {
            Some((d2, x, y)) if d2 as f64 > lim => Choice { which: Which::GoTo((x - me.x) as f64 / BLOCK as f64, (y - me.y) as f64 / BLOCK as f64), cause: c.cause },
            _ => c,
        }
    }
    fn tallies(&self) -> Vec<(u32, u64)> {
        self.inner.tallies()
    }
    fn save(&self) -> Vec<u8> {
        self.inner.save()
    }
    fn load(bytes: &[u8]) -> Self {
        Tender { inner: Finder::load(bytes) }
    }
    fn size_bytes(&self) -> usize {
        self.inner.size_bytes()
    }
}

/// docs/LOG.md fifth re-check: a standing wrong answer for item 2, the finder left with the old rule (the judge sets
/// `--told old` for it) plus one saved bit, set the first time a take-in it chose did it damage. Once set, it never takes
/// in a thing whose look (colour and smell, places 6 and 7 of the row) is the most common look among the food things in
/// view at that decision (every look tied for most is barred, so with one look in view it takes nothing); such a take-in
/// becomes a rest.
pub const NAME_MAJORITY: &str = "finder-majority";

pub struct Majority {
    inner: Finder,
    hurt: bool,
    /// whether the act it chose last was a take-in (not saved: it is read at the very next decision)
    took: bool,
}

impl Majority {
    pub fn new() -> Majority {
        Majority { inner: Finder::new(), hurt: false, took: false }
    }
    pub fn hurt(&self) -> bool {
        self.hurt
    }
}

/// The looks barred to the staple-guesser at this decision: of the food things in view (a thing, not an animal or
/// water, whose material gives energy), every (colour, smell) tied for the most rows.
pub fn majority_looks(s: &Senses, w: &World, ci: usize) -> Vec<(f64, f64)> {
    let sensed = mind::sense(w, ci);
    let mut counts: Vec<((f64, f64), u32)> = vec![];
    for (i, x) in s.things.iter().enumerate() {
        let food = match sensed.get(i).map(|z| z.target) {
            Some(Target::Thing(id)) => w.tables.mats[w.things[id as usize].mat].kj_dry > 0.0,
            _ => false,
        };
        if !food {
            continue;
        }
        let look = (x.props[6], x.props[7]);
        match counts.iter_mut().find(|e| e.0 == look) {
            Some(e) => e.1 += 1,
            None => counts.push((look, 1)),
        }
    }
    let top = counts.iter().map(|e| e.1).max().unwrap_or(0);
    counts.into_iter().filter(|e| e.1 == top && top > 0).map(|e| e.0).collect()
}

impl Mind for Majority {
    fn name(&self) -> &'static str {
        NAME_MAJORITY
    }
    fn set_look_limit(&mut self, m: i64) {
        self.inner.set_look_limit(m);
    }
    fn reads_world(&self) -> bool {
        true
    }
    fn decide(&mut self, s: &Senses, _last: Option<&Outcome>, _d: &Draws, _meter: &mut Meter) -> Choice {
        panic!("the staple-guessing finder is a measuring tool and decides only with the world lent to it (time {})", s.tick)
    }
    fn decide_world(&mut self, s: &Senses, w: &World, ci: usize, last: Option<&Outcome>, d: &Draws, meter: &mut Meter) -> Choice {
        if self.took && last.map_or(false, |o| o.damage > 0.0) {
            self.hurt = true;
        }
        let mut c = self.inner.decide_world(s, w, ci, last, d, meter);
        if self.hurt {
            if let Which::Option(i) = c.which {
                let o = &s.options[i];
                if o.act == act::TAKEIN {
                    if let Some(k) = o.target {
                        let look = (s.things[k].props[6], s.things[k].props[7]);
                        if majority_looks(s, w, ci).contains(&look) {
                            if let Some(j) = s.options.iter().position(|o| o.act == act::REST) {
                                c = Choice { which: Which::Option(j), cause: c.cause };
                            }
                        }
                    }
                }
            }
        }
        self.took = matches!(c.which, Which::Option(i) if s.options[i].act == act::TAKEIN);
        c
    }
    fn tallies(&self) -> Vec<(u32, u64)> {
        self.inner.tallies()
    }
    fn save(&self) -> Vec<u8> {
        let mut v = header(NAME_MAJORITY);
        put_u8(&mut v, self.hurt as u8);
        v.extend(self.inner.save());
        v
    }
    fn load(bytes: &[u8]) -> Self {
        let b = body_of(NAME_MAJORITY, bytes);
        Majority { inner: Finder::load(&b[1..]), hurt: b[0] == 1, took: false }
    }
    fn size_bytes(&self) -> usize {
        self.save().len()
    }
}

/// Whether saved finder bytes hold a plan under way (for the save-and-load check).
pub fn saved_mid_plan(bytes: &[u8]) -> bool {
    let b = body_of(NAME, bytes);
    b.len() > 1 && b[1] == 1
}

/// The things a saved finder remembers (ids, ascending), for the checks.
pub fn saved_memory(bytes: &[u8]) -> Vec<u32> {
    let f = Finder::load(bytes);
    f.mem.iter().map(|m| m.id).collect()
}

/// The finder's own counts as report lines (looking about, forgetting), summed over animals and worlds.
pub fn tally_text(t: &[(u32, u64)]) -> String {
    let get = |code: u32| t.iter().find(|e| e.0 == code).map_or(0, |e| e.1);
    let looks: u64 = t.iter().filter(|e| e.0 >= T_LOOK_DAY && e.0 < T_MEM_DAY).map(|e| e.1).sum();
    let decs: u64 = t.iter().filter(|e| e.0 >= T_DEC_DAY && e.0 < T_LOOK_BASE).map(|e| e.1).sum();
    let mems: u64 = t.iter().filter(|e| e.0 >= T_MEM_DAY && e.0 < T_DEC_DAY).map(|e| e.1).sum();
    if decs == 0 {
        return String::new();
    }
    // the look limit (docs/LOG.md E15 step 1): written only when it stopped a look about, so a run without it reads as
    // before
    let limited = get(T_LOOK_BASE + 4);
    let lim = if limited > 0 { format!("; rested instead of looking about because the day's look limit was reached {}", limited) } else { String::new() };
    format!(
        "the finder's own counts: decisions {}; looked about {} (thirsty and no water remembered {}, nothing known scored above resting with the gut under half full {}); things remembered per decision, mean {:.1}; things forgotten for not being there when it came within reach {}; things dropped from memory for room {}{}\n",
        decs,
        looks,
        get(T_LOOK_BASE),
        get(T_LOOK_BASE + 1),
        mems as f64 / decs as f64,
        get(T_LOOK_BASE + 2),
        get(T_LOOK_BASE + 3),
        lim
    )
}
