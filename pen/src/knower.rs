//! The knower (docs/LOG.md E12; docs/WORLD-AND-MEASURES.md section 4): the fourth scripted animal. A measuring tool,
//! never a candidate and never a mark to copy. It reads the whole world (every thing's place, material, contents,
//! weight, whether attached, height; every plant; its own body exactly) and works out what opens a thing by evaluating
//! the world's own meeting rules as a what-if (`meet::strike_calc`, `push_calc`, `grip_calc`, `take_in_calc`,
//! `guard_calc`, `strike_shakes`: the functions the acts themselves use), with its own parts and what it holds or could
//! pick up. It keeps no table of answers.
//!
//! Its rule, in order, each time it must choose:
//! 1. mid-plan and the plan still possible: its next step; the target gone or the step failed: drop the plan;
//! 2. a water need above 0.5: go to the nearest water and drink until the need is below 0.1;
//! 3. night (the world's night rule): rest;
//! 4. choose a food: for every food thing in the pen that fits the gut now and does no harm when eaten, the cheapest way
//!    to get it into the gut doing no more than 0.01 damage to itself in all (a plain take-in; or a strike or push with a
//!    bare part that the what-if says frees it, then take-ins; or fetching the nearest stone or stick with which the
//!    what-if says the strike frees it: grip, carry, strike, take-ins); a way's cost is its minutes (walking at 3 cells a
//!    minute plus one minute an act) and the kJ those minutes cost at the body's rates; its gain the kJ of the food it
//!    would take in (every piece freed, up to the gut's room); score = (gain - cost) / minutes; the highest score if it
//!    is above what resting costs a minute; ties to the nearer, then the lower thing index;
//! 5. nothing scores above resting, or nothing fits the gut: rest.
//! It never eats harmful food, never strikes an animal, and keeps a tool only while a plan needs it (a tool still held
//! when no plan needs it is let go before anything else). It draws no numbers.
//!
//! Builder's additions where the description is silent (docs/LOG.md E12 report): when a step cannot be taken because
//! the thing it is about (the tool, the target or the food) is not among the things the body senses with the act on
//! offer, or a walk to it gets nowhere, that thing is passed over for 60 minutes, so the animal does not choose it again
//! in the same minute; a walk that gets nowhere fails the step. The tool fetched is the nearest by cells from the
//! animal (then thing index) with which the what-if says the strike frees the food; stones and sticks are the loose
//! things of stone or wood holding nothing.
//!
//! docs/LOG.md E13: with the world's `yields` on, rule 4 passes over any food-bearing thing (the food itself, or the
//! plant, nut, tuft, log, stone or hive holding it) that another living animal is nearer to by cells (a tie is not
//! nearer). The 60-minute pass-over is kept with the world's reach on: a target can still fall outside what the body
//! perceives (more than 24 things within reach) or have no act on offer, and without it the same plan would be chosen
//! again at once.

use crate::body::{MinuteIn, Part};
use crate::boundary::*;
use crate::kit::{body_of, header, put_f64, put_i32, put_i64, put_u32, put_u64, put_u8, Reader};
use crate::meet;
use crate::mind::{self, act, Target};
use crate::things::{Place, Thing};
use crate::world::*;

pub const NAME: &str = "knower";

const ENERGY: usize = 0;
const WATER: usize = 1;
const INBORN: u8 = 0;
const OTHER: u8 = 4;
const I_LIGHT: usize = 0;
/// The water rule (E9): start above 0.5, drink until below 0.1.
const THIRSTY: f64 = 0.5;
const QUENCHED: f64 = 0.1;
/// Most damage a way may do to the animal itself, in all.
const DAMAGE_MAX: f64 = 0.01;
/// Walking speed the cost counts: cells a minute.
const CELLS_A_MINUTE: i32 = 3;
/// Builder's addition: minutes a thing whose plan could not start is passed over.
const SKIP_MINUTES: i64 = 60;
const NONE: u32 = u32::MAX;

// the steps of a plan
const S_FETCH: u8 = 0;
const S_GO: u8 = 1;
const S_ACT: u8 = 2;
const S_EAT: u8 = 3;
const S_RELEASE: u8 = 4;

// ways
const W_PLAIN: u8 = 0;
const W_BARE: u8 = 1;
const W_TOOL: u8 = 2;

// why a plan was dropped (tally codes 3,000,000 + reason x 1000 + kind)
const R_GONE: u32 = 1;
const R_TOOL_LOST: u32 = 2;
const R_OUT_OF_REACH: u32 = 3;
const R_ACT_FAILED: u32 = 4;
const R_WHATIF_NOW: u32 = 5;
const R_NOTHING_EATEN: u32 = 6;
const R_STUCK: u32 = 7;
const REASONS: [&str; 8] = [
    "",
    "target or food gone",
    "tool lost or not held",
    "target not among the things sensed with the act on offer",
    "the act did not do what the what-if said",
    "the what-if, from where it stood, said the act would not free the food",
    "nothing could be taken in after the act",
    "a walk got nowhere",
];
// tally bases
const T_DONE: u32 = 0;
const T_BEGUN: u32 = 1_000_000;
const T_KJ: u32 = 2_000_000;
const T_FAIL: u32 = 3_000_000;
/// A take-in the plan chose that put nothing in the gut (the food stayed): tally code T_REFUSED + kind.
const T_REFUSED: u32 = 4_000_000;
/// Plans begun whose first step could not be taken: tally code T_NOSTART + reason x 1000 + kind.
const T_NOSTART: u32 = 5_000_000;
/// With the world's reach on: decisions by how many things and animals were perceived (water not counted), tally code
/// T_SEEN + that number.
const T_SEEN: u32 = 6_000_000;

/// Kinds of food, for reports only (by the thing's label, report text).
pub const KINDS: [&str; 10] = ["stand fruit", "tree fruit", "kernel", "tuber", "grub", "comb", "hopper", "leaf", "other", "root"];
/// The kind of the root (docs/LOG.md E16 change `root`): written in reports only where a root was eaten or tried.
pub const K_ROOT: usize = 9;
pub const MARK_NAMES: [&str; 6] = ["?", "trunk", "jaw", "forelimb", "hindlimb", "tail"];

/// The kind of a food thing (report text only).
pub fn kind_of(w: &World, t: &Thing) -> usize {
    match t.label {
        "fruit" => {
            if t.plant >= 0 && w.plants[t.plant as usize].label == "tree" {
                1
            } else {
                0
            }
        }
        "nut kernel" => 2,
        "tuber" => 3,
        "grub" => 4,
        "comb" => 5,
        "hopper" => 6,
        "leaf" => 7,
        "root" => K_ROOT,
        _ => 8,
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Plan {
    way: u8,
    /// STRIKE or PUSH (ways with an act)
    act: u8,
    /// mark of the part that acts (and grips the tool)
    mark: u8,
    /// tool material: 1 stone, 2 wood (way with a tool)
    tool_kind: u8,
    tool: u32,
    /// the thing acted on, or the food itself for a plain take-in
    target: u32,
    /// the food it means to take in, in this order
    foods: Vec<u32>,
    step: u8,
    /// the last decision chose this step's act: its effect is looked for now
    acted: bool,
    /// the food of the last take-in chosen
    last: u32,
    eaten: u32,
    kj: f64,
    kind: u8,
    /// a walk was chosen at this step, from this cell
    walked: bool,
    walk_from: (i32, i32),
    /// the thing the step now being taken is about (the tool, the target or the food); passed over when the step fails
    /// for want of reach (set afresh at each step, so not saved)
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

pub struct Knower {
    plan: Option<Plan>,
    drinking: bool,
    /// things passed over until a tick (builder's addition)
    skip: Vec<(u32, i64)>,
    /// counts for reports, sorted by code
    tallies: Vec<(u32, u64)>,
    // derived from the world and rebuilt after loading (not state): how many things have been looked at, and the
    // (contents, holder) pairs found among them that may still be inside or under their holder
    seen_len: usize,
    kids: Vec<(u32, u32)>,
}

impl Knower {
    pub fn new() -> Knower {
        Knower { plan: None, drinking: false, skip: vec![], tallies: vec![], seen_len: 0, kids: vec![] }
    }

    fn tally(&mut self, code: u32, n: u64) {
        match self.tallies.binary_search_by_key(&code, |e| e.0) {
            Ok(i) => self.tallies[i].1 += n,
            Err(i) => self.tallies.insert(i, (code, n)),
        }
    }

    /// Things only ever go inside or under another when they are made (`World::spawn_child`), so the new things since the
    /// last look are enough; pairs whose contents have left are dropped. Sorted by holder, then contents.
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
}

fn cheb(a: (i32, i32), b: (i32, i32)) -> i32 {
    (a.0 - b.0).abs().max((a.1 - b.1).abs())
}

/// Minutes walking from `a` until within 1 cell of `b`, at 3 cells a minute.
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

/// What an act would do, by the world's rules: the food things it would set free and the damage to the animal.
pub struct Pred {
    pub frees: Vec<u32>,
    pub damage: f64,
    pub tool_breaks: bool,
}

/// The contents of `holder` still inside or under it, from a list sorted by holder: (id, inside).
fn kids_of(w: &World, kids: &[(u32, u32)], holder: u32) -> Vec<(u32, bool)> {
    let start = kids.partition_point(|&(_, p)| p < holder);
    let mut v = vec![];
    for &(k, p) in kids[start..].iter() {
        if p != holder {
            break;
        }
        match w.things[k as usize].place {
            Place::Inside(q) if q == holder => v.push((k, true)),
            Place::Under(q) if q == holder => v.push((k, false)),
            _ => {}
        }
    }
    v
}

/// The what-if: act `a` (STRIKE or PUSH) by `part`, holding `held` (or bare), from cell `from`, on thing `o`. Worked out
/// with the meeting rules' own functions; `break_thing`'s rule for what comes free is followed (a fixed thing lets out
/// its first content, a loose one splits and lets out all).
pub fn predict(w: &World, kids: &[(u32, u32)], part: &Part, held: Option<&Thing>, o: &Thing, a: u8, from: (i32, i32)) -> Pred {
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
                for &f in w.plants[o.plant as usize].fruit.iter() {
                    let th = &w.things[f as usize];
                    if th.attached && th.place == Place::Ground {
                        p.frees.push(f);
                    }
                }
            }
            if sc.depth > o.break_thick() {
                let ks = kids_of(w, kids, o.id);
                if o.fixed {
                    if let Some(&(k, _)) = ks.iter().find(|k| k.1) {
                        p.frees.push(k);
                    }
                } else if o.weight >= 0.001 {
                    for (k, _) in ks {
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
                for (k, inside) in kids_of(w, kids, o.id) {
                    if !inside {
                        p.frees.push(k);
                    }
                }
            }
        }
        _ => {}
    }
    p.frees.sort();
    p
}

/// What the knower knows of itself and the moment, for costing ways.
struct Ctx<'a> {
    w: &'a World,
    ci: usize,
    pos: (i32, i32),
    parts: &'a [Part],
    /// the mouth (the first lined part)
    jaw: usize,
    /// dry kg the gut can still take
    room: f64,
    /// kJ a minute: moving with nothing held, handling
    move_kj: f64,
    act_kj: f64,
    temp: f64,
    wet: bool,
    /// (mark, first part of that mark) for every part that moves
    marks: Vec<(u8, usize)>,
}

impl<'a> Ctx<'a> {
    fn new(w: &'a World, ci: usize) -> Ctx<'a> {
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
        Ctx { w, ci, pos, parts: &c.parts, jaw: c.parts.iter().position(|p| p.lined).unwrap_or(0), room: b.room() - b.g, move_kj: per(3.0), act_kj: per(2.0), temp, wet, marks }
    }
    fn move_held_kj(&self, held: f64) -> f64 {
        let b = &self.w.creatures[self.ci].body;
        b.rates(&MinuteIn { temp: self.temp, k: 3.0, held, wet: self.wet, huddle: 0, effort: 1.0 }).2 / DAY as f64
    }
    /// A harmless food's dry kg and kJ if taken in by the mouth as it lies (or, `fallen`, once at ground height).
    fn food(&self, t: &Thing, fallen: bool) -> Option<(f64, f64)> {
        let r = if fallen && t.height > 0.0 {
            let mut f = t.clone();
            f.height = 0.0;
            meet::take_in_calc(self.w, &self.parts[self.jaw], &f)
        } else {
            meet::take_in_calc(self.w, &self.parts[self.jaw], t)
        };
        match r {
            Ok(tc) if tc.kj > 0.0 && tc.harm == 0.0 && tc.late_harm == 0.0 => Some((tc.dm, tc.kj)),
            _ => None,
        }
    }
    /// The foods among `ids` taken in, in order, while they fit the gut: (kJ, which).
    fn gain(&self, ids: &[u32]) -> (f64, Vec<u32>) {
        let (mut room, mut kj, mut took) = (self.room, 0.0, vec![]);
        for &f in ids {
            if let Some((dm, e)) = self.food(&self.w.things[f as usize], true) {
                if dm <= room {
                    room -= dm;
                    kj += e;
                    took.push(f);
                }
            }
        }
        (kj, took)
    }
}

/// A way found while choosing.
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

/// A walk toward a thing: approach it when it is sensed (and so followed if it moves), else go to its cell.
fn walk_to(s: &Senses, sensed: &[mind::Sensed], pos: (i32, i32), id: u32, at: (i32, i32)) -> Which {
    if let Some(ti) = sidx(sensed, Target::Thing(id)) {
        if let Some(i) = opt_on(s, act::APPROACH, None, ti) {
            return Which::Option(i);
        }
    }
    Which::GoTo((at.0 - pos.0) as f64 / BLOCK as f64, (at.1 - pos.1) as f64 / BLOCK as f64)
}

/// The part index an option of this mark acts with: for strike and push the one holding something, else the first
/// (as `mind::enumerate` gives it).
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

impl Knower {
    /// Rule 4: the best way to the best food, or none above resting.
    fn choose(&self, w: &World, ci: usize, meter: &mut Meter) -> Option<Plan> {
        let cx = Ctx::new(w, ci);
        if cx.room <= 0.0 {
            return None;
        }
        let me = &w.creatures[ci];
        let rest_kj = w.resting_at(ci, me.x, me.y, cx.wet).1;
        let skipped = |id: u32| self.skip.iter().any(|&(k, until)| k == id && until > w.tick);
        // docs/LOG.md E13, with the world's `yields` on: a food-bearing thing another living animal is nearer to (by
        // cells; a tie is not nearer) is passed over
        let yields = w.settings.yields;
        let others: Vec<(i32, i32)> = if yields { w.creatures.iter().enumerate().filter(|&(j, o)| j != ci && o.alive).map(|(_, o)| (o.x, o.y)).collect() } else { vec![] };
        let mut best: Option<Way> = None;
        // groups that no bare way opens within the damage limit: (holder, foods, kind)
        let mut need_tool: Vec<(u32, Vec<u32>, u8)> = vec![];
        let stone = w.tables.id("stone");
        let wood = w.tables.id("wood");
        let mut tools: Vec<(i32, u32)> = vec![];
        for bl in w.blocks.iter() {
            for &id in bl.iter() {
                meter.add(1);
                let t = &w.things[id as usize];
                if skipped(id) {
                    continue;
                }
                if (t.mat == stone || t.mat == wood) && !t.fixed && !t.attached && t.payload == 0.0 {
                    tools.push((cheb(cx.pos, cell(t)), id));
                }
                let dist = cheb(cx.pos, cell(t));
                if yields && others.iter().any(|&p| cheb(p, cell(t)) < dist) {
                    continue;
                }
                // a plain take-in
                if let Some((dm, kj)) = cx.food(t, false) {
                    if dm <= cx.room {
                        let wm = walk_min(cx.pos, cell(t));
                        let minutes = wm + 1;
                        let cost = wm as f64 * cx.move_kj + cx.act_kj;
                        let way = Way { score: (kj - cost) / minutes as f64, dist, key: id, plan: new_plan(W_PLAIN, act::TAKEIN, 0, NONE, 0, id, vec![id], kind_of(w, t) as u8) };
                        if better(&way, &best) {
                            best = Some(way);
                        }
                    }
                }
                // a holder of food: a plant's hanging fruit, or contents inside or under it
                let mut foods: Vec<u32> = vec![];
                if t.fixed && t.plant >= 0 && w.plants[t.plant as usize].shake > 0.0 {
                    for &f in w.plants[t.plant as usize].fruit.iter() {
                        let th = &w.things[f as usize];
                        if th.attached && th.place == Place::Ground && cx.food(th, true).is_some() {
                            foods.push(f);
                        }
                    }
                }
                for (k, _) in kids_of(w, &self.kids, id) {
                    if cx.food(&w.things[k as usize], true).is_some() {
                        foods.push(k);
                    }
                }
                if foods.is_empty() {
                    continue;
                }
                foods.sort();
                let kind = kind_of(w, &w.things[foods[0] as usize]) as u8;
                let wm = walk_min(cx.pos, cell(t));
                // where it would stand to act: the cell beside the thing on its side
                let from = if cx.pos == cell(t) { cx.pos } else { (t.x + (cx.pos.0 - t.x).signum(), t.y + (cx.pos.1 - t.y).signum()) };
                let mut opened = false;
                for &(mark, pi) in cx.marks.iter() {
                    for a in [act::STRIKE, act::PUSH] {
                        meter.add(1);
                        let p = predict(w, &self.kids, &cx.parts[pi], None, t, a, from);
                        if p.damage > DAMAGE_MAX {
                            continue;
                        }
                        let freed: Vec<u32> = p.frees.iter().cloned().filter(|f| foods.contains(f)).collect();
                        let (kj, took) = cx.gain(&freed);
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
        }
        // ways with a tool: the nearest stone or stick (by cells from the animal, then thing index) with which the strike
        // frees the food, for each part; looked at only where a bare way does not open the holder
        tools.sort();
        for (id, foods, kind) in need_tool {
            let t = &w.things[id as usize];
            let dist = cheb(cx.pos, cell(t));
            let wm0 = walk_min(cx.pos, cell(t));
            // the most this holder could score: every food freed, the walk straight to it and three acts
            let (all_kj, all) = cx.gain(&foods);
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
            for &(mark, pi) in cx.marks.iter() {
                let part = &cx.parts[pi];
                for &(_, tid) in tools.iter() {
                    meter.add(1);
                    let tool = &w.things[tid as usize];
                    if meet::grip_calc(part, false, tool).is_some() {
                        continue;
                    }
                    let p = predict(w, &self.kids, part, Some(tool), t, act::STRIKE, cell(t));
                    if p.damage > DAMAGE_MAX {
                        continue;
                    }
                    let freed: Vec<u32> = p.frees.iter().cloned().filter(|f| foods.contains(f)).collect();
                    let (kj, took) = cx.gain(&freed);
                    if took.is_empty() {
                        continue;
                    }
                    let w1 = walk_min(cx.pos, cell(tool));
                    let w2 = walk_min(cell(tool), cell(t));
                    // grip, strike, take-ins, and letting go unless the mouth holds it (a take-in lets go) or it breaks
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

    /// Rule 1: the plan's next step; Err(0) when it is done, Err(reason) when it is dropped.
    fn step(&mut self, p: &mut Plan, s: &Senses, w: &World, ci: usize, sensed: &[mind::Sensed], last: Option<&Outcome>) -> Result<Which, u32> {
        let me = &w.creatures[ci];
        let pos = (me.x, me.y);
        let jaw = me.parts.iter().position(|q| q.lined).unwrap_or(0);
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
                    let tool = &w.things[p.tool as usize];
                    if tool.place != Place::Ground || tool.attached {
                        return Err(R_TOOL_LOST);
                    }
                    p.fail_on = p.tool;
                    if cheb(pos, cell(tool)) <= 1 {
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
                    return Ok(walk_to(s, sensed, pos, p.tool, cell(tool)));
                }
                S_GO => {
                    p.fail_on = p.target;
                    if p.way == W_TOOL && !holds(p.tool) {
                        return Err(R_TOOL_LOST);
                    }
                    let t = &w.things[p.target as usize];
                    if t.place != Place::Ground {
                        return Err(R_GONE);
                    }
                    if cheb(pos, cell(t)) <= 1 {
                        p.set_step(if p.way == W_PLAIN { S_EAT } else { S_ACT });
                        continue;
                    }
                    if p.walked && p.walk_from == pos {
                        return Err(R_STUCK);
                    }
                    p.walked = true;
                    p.walk_from = pos;
                    return Ok(walk_to(s, sensed, pos, p.target, cell(t)));
                }
                S_ACT => {
                    p.fail_on = p.target;
                    let free = |f: u32| {
                        let th = &w.things[f as usize];
                        th.place == Place::Ground && meet::take_in_calc(w, &me.parts[jaw], th).is_ok()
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
                    let t = &w.things[p.target as usize];
                    if t.place != Place::Ground {
                        return Err(R_GONE);
                    }
                    if cheb(pos, cell(t)) > 1 {
                        p.set_step(S_GO);
                        continue;
                    }
                    let pi = part_for(me, p.mark).ok_or(R_OUT_OF_REACH)?;
                    let held = me.held[pi].map(|h| &w.things[h as usize]);
                    let pr = predict(w, &self.kids, &me.parts[pi], held, t, p.act, pos);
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
                        if w.things[f as usize].place == Place::Gone {
                            p.eaten += 1;
                            p.kj += last.map_or(0.0, |o| o.energy_in);
                        } else {
                            let k = kind_of(w, &w.things[f as usize]) as u32;
                            self.tally(T_REFUSED + k, 1);
                        }
                        p.foods.retain(|&x| x != f);
                    }
                    let room = me.body.room() - me.body.g;
                    let mut walk_back = false;
                    let mut pick = None;
                    for &f in p.foods.iter() {
                        let th = &w.things[f as usize];
                        if th.place != Place::Ground {
                            continue;
                        }
                        let tc = match meet::take_in_calc(w, &me.parts[jaw], th) {
                            Ok(tc) => tc,
                            Err(_) => continue,
                        };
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
                        // the food is still there and could not be taken in, or is gone
                        return Err(if w.things[p.target as usize].place == Place::Gone { R_GONE } else { R_OUT_OF_REACH });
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
}

impl Mind for Knower {
    fn name(&self) -> &'static str {
        NAME
    }
    fn reads_world(&self) -> bool {
        true
    }
    fn decide(&mut self, s: &Senses, _last: Option<&Outcome>, _d: &Draws, _meter: &mut Meter) -> Choice {
        panic!("the knower is a measuring tool and decides only with the whole world (time {})", s.tick)
    }
    fn decide_world(&mut self, s: &Senses, w: &World, ci: usize, last: Option<&Outcome>, _d: &Draws, meter: &mut Meter) -> Choice {
        self.refresh_kids(w);
        let tick = w.tick;
        self.skip.retain(|&(_, until)| until > tick);
        let sensed = mind::sense(w, ci);
        if w.settings.reach.on {
            let n = sensed.iter().filter(|x| !matches!(x.target, Target::Water(..))).count();
            self.tally(T_SEEN + n as u32, 1);
        }
        let me = &w.creatures[ci];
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
        // 2. water
        if self.drinking && s.needs[WATER] < QUENCHED {
            self.drinking = false;
        }
        if !self.drinking && s.needs[WATER] > THIRSTY {
            self.drinking = true;
        }
        if self.drinking {
            // the nearest water cell of the pen (squared distance, ties to the lowest y then x, as sensing ranks water)
            let mut best: Option<(i32, i32, i32)> = None;
            for wb in w.water_blocks.iter() {
                for &(x, y) in wb.iter() {
                    let d2 = (x - me.x) * (x - me.x) + (y - me.y) * (y - me.y);
                    if best.map_or(true, |b| (d2, y, x) < (b.0, b.2, b.1)) {
                        best = Some((d2, x, y));
                    }
                }
            }
            if let Some((_, x, y)) = best {
                if cheb((me.x, me.y), (x, y)) <= 1 {
                    if let Some(ti) = sidx(&sensed, Target::Water(x, y)) {
                        if let Some(i) = opt_on(s, act::TAKEIN, None, ti) {
                            return choice(Which::Option(i), Some(WATER), INBORN, s);
                        }
                    }
                }
                return choice(Which::GoTo((x - me.x) as f64 / BLOCK as f64, (y - me.y) as f64 / BLOCK as f64), Some(WATER), INBORN, s);
            }
        }
        // 3. night
        if s.inner[I_LIGHT] == 0.0 {
            return rest(s);
        }
        // 4. choose a food (a plan whose first step cannot be taken is passed over and the next best taken)
        for _ in 0..8 {
            let mut p = match self.choose(w, ci, meter) {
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
        // 5. rest
        rest(s)
    }
    fn tallies(&self) -> Vec<(u32, u64)> {
        self.tallies.clone()
    }
    fn save(&self) -> Vec<u8> {
        let mut v = header(NAME);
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
        put_u32(&mut v, self.tallies.len() as u32);
        for &(k, n) in self.tallies.iter() {
            put_u32(&mut v, k);
            put_u64(&mut v, n);
        }
        v
    }
    fn load(bytes: &[u8]) -> Self {
        let mut r = Reader::new(body_of(NAME, bytes));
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
        let tallies = (0..n).map(|_| (r.u32(), r.u64())).collect();
        Knower { plan, drinking, skip, tallies, seen_len: 0, kids: vec![] }
    }
    fn size_bytes(&self) -> usize {
        self.save().len()
    }
}

/// The (contents, holder) index the knower keeps, built whole (for the checks).
pub fn kids_index(w: &World) -> Vec<(u32, u32)> {
    let mut k = Knower::new();
    k.refresh_kids(w);
    k.kids
}

/// Whether saved knower bytes hold a plan under way (for the save-and-load check).
pub fn saved_mid_plan(bytes: &[u8]) -> bool {
    let b = body_of(NAME, bytes);
    b.len() > 1 && b[1] == 1
}

fn way_text(code: u32) -> String {
    let a = code / 100;
    let mark = ((code / 10) % 10) as usize;
    let tool = code % 10;
    if a == 0 {
        return "take in as it lies".to_string();
    }
    format!(
        "{} with the {}{}",
        if a == 1 { "strike" } else { "push" },
        MARK_NAMES.get(mark).copied().unwrap_or("?"),
        match tool {
            1 => " holding a stone",
            2 => " holding a stick",
            _ => " bare",
        }
    )
}

/// The knowers' tallies (summed over animals and worlds) as report lines.
pub fn tally_text(t: &[(u32, u64)]) -> String {
    let get = |code: u32| t.iter().find(|e| e.0 == code).map_or(0, |e| e.1);
    let mut s = String::from("ways the knowers used, by food (plans that took in at least one piece / plans begun; kJ taken in by those plans):\n");
    for (k, name) in KINDS.iter().enumerate() {
        let mut lines = vec![];
        for &(code, n) in t.iter() {
            if code >= T_BEGUN && code < T_KJ && (code - T_BEGUN) / 1000 == k as u32 {
                let wc = (code - T_BEGUN) % 1000;
                let done = get(T_DONE + k as u32 * 1000 + wc);
                let kj = get(T_KJ + k as u32 * 1000 + wc);
                lines.push(format!("    {}: {} / {} begun; {} kJ", way_text(wc), done, n, kj));
            }
        }
        let refused = get(T_REFUSED + k as u32);
        if lines.is_empty() && refused == 0 {
            // the root exists only in a world changed to have it: its line is left out where it was never begun
            if k != K_ROOT {
                s.push_str(&format!("  {}: never begun\n", name));
            }
            continue;
        }
        s.push_str(&format!("  {}:\n", name));
        for l in lines {
            s.push_str(&l);
            s.push('\n');
        }
        if refused > 0 {
            s.push_str(&format!("    take-ins chosen that left the food where it was: {}\n", refused));
        }
    }
    s.push_str("plans dropped, by reason and food (after they began):\n");
    let mut any = false;
    for r in 1..REASONS.len() as u32 {
        let parts: Vec<String> = (0..KINDS.len() as u32).filter_map(|k| {
            let n = get(T_FAIL + r * 1000 + k);
            if n > 0 { Some(format!("{} {}", KINDS[k as usize], n)) } else { None }
        }).collect();
        if !parts.is_empty() {
            any = true;
            s.push_str(&format!("  {}: {}\n", REASONS[r as usize], parts.join(", ")));
        }
    }
    if !any {
        s.push_str("  none\n");
    }
    s.push_str("plans chosen whose first step could not be taken (the thing then passed over for 60 minutes), by reason and food:\n");
    let mut any = false;
    for r in 1..REASONS.len() as u32 {
        let parts: Vec<String> = (0..KINDS.len() as u32).filter_map(|k| {
            let n = get(T_NOSTART + r * 1000 + k);
            if n > 0 { Some(format!("{} {}", KINDS[k as usize], n)) } else { None }
        }).collect();
        if !parts.is_empty() {
            any = true;
            s.push_str(&format!("  {}: {}\n", REASONS[r as usize], parts.join(", ")));
        }
    }
    if !any {
        s.push_str("  none\n");
    }
    // with the world's reach on: things and animals perceived per decision
    let seen: Vec<(u32, u64)> = t.iter().filter(|e| e.0 >= T_SEEN && e.0 < T_SEEN + 1000).map(|e| (e.0 - T_SEEN, e.1)).collect();
    if !seen.is_empty() {
        let total: u64 = seen.iter().map(|e| e.1).sum();
        let sum: u64 = seen.iter().map(|e| e.0 as u64 * e.1).sum();
        let mut cum = 0u64;
        let mut p95 = 0;
        for &(n, c) in seen.iter() {
            cum += c;
            if cum * 100 >= total * 95 {
                p95 = n;
                break;
            }
        }
        let hist: Vec<String> = seen.iter().map(|e| format!("{}: {}", e.0, e.1)).collect();
        s.push_str(&format!(
            "things and animals perceived per decision (water not counted), over {} decisions: mean {:.2}, 95th percentile {}, most {}\n  decisions by number perceived: {}\n",
            total,
            sum as f64 / total as f64,
            p95,
            seen[seen.len() - 1].0,
            hist.join(", ")
        ));
    }
    s
}

/// Sum tallies into `into` (both sorted by code).
pub fn add_tallies(into: &mut Vec<(u32, u64)>, t: &[(u32, u64)]) {
    for &(k, n) in t.iter() {
        match into.binary_search_by_key(&k, |e| e.0) {
            Ok(i) => into[i].1 += n,
            Err(i) => into.insert(i, (k, n)),
        }
    }
}
