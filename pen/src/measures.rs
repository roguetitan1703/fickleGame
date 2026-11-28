//! The measures of docs/WORLD-AND-MEASURES.md section 5 that read a life (docs/LOG.md E17): 3 (ways of using the body),
//! 4 (how the day is spent) and 6 (the diary). Kept by the world only when asked for (`World::measures`). It reads; it
//! changes nothing the world's result depends on: no draw, no change to any thing, creature or mind.
//!
//! Measure 3. A way is a cell of a fixed grid (the lead's): act (strike, push, grip, take in); the part that does it, by
//! its place in the body's list of parts, parts with identical amounts counted as one (the lowest place: the two
//! forelimbs are 2, the two hindlimbs 4); what that part holds (nothing / a thing of hardness 5 or more / a softer thing;
//! left out of a take-in, which lets go first); and the thing acted on by its true amounts: its own weight (contents not
//! counted; under 20 g / 20 to 500 g / over 500 g), its hardness now (under 2 / 2 to 5 / over 5), whether something is
//! inside or under it, whether it is higher than the animal's bare jaw reach. Another animal is a thing of its body
//! weight, of flesh, empty, at ground height. Water is outside the grid: a take-in of water is counted as a drink.
//!
//! An act paid (review four B5, the stricter rule) if the damage it did to the animal is under 0.02 and either it is a
//! take-in that put at least 10 kJ or 0.02 L into the gut, or it changed the thing it acted on and within 10 minutes of
//! its end the same animal took in at least 10 kJ or 0.02 L from a thing it tracks: the thing acted on, what was inside
//! or under it, the two pieces it broke into, and for a strike on a plant the fruit that fell. A grip pays only when the
//! gripped thing is then used, while still held by the part that gripped it, on another thing in an act that pays (not
//! a take-in, which lets go of what the part holds first). The energy an act brought is the kJ of its own take-in, or of
//! the take-ins that paid it, or for a grip that of the acts that paid it. A way holds for an animal when it has paid at
//! least 5 times and the energy brought by its paid acts is at least 1% of all the energy that animal took in in the
//! run; it holds in a world when it holds for at least 2 animals.

use crate::mind::{act, Opt, Target};
use crate::things::Place;
use crate::world::*;

/// The acts of the grid, in its order.
pub const ACTS: [u8; 4] = [act::STRIKE, act::PUSH, act::GRIP, act::TAKEIN];
const VERBS: [&str; 4] = ["strikes", "pushes", "grips", "takes in"];
/// Part indices the grid has room for (the seed body has 7 parts, 0 to 6).
pub const NP: usize = 8;
pub const NCELLS: usize = 4 * NP * 3 * 3 * 3 * 2 * 2;
/// marked: the lead's. The rules of a paid act and of a way that holds (docs/LOG.md E17).
pub const PAY_DAMAGE: f64 = 0.02;
pub const PAY_KJ: f64 = 10.0;
pub const PAY_L: f64 = 0.02;
pub const PAY_WINDOW: i64 = 10;
pub const HOLD_PAID: u64 = 5;
pub const HOLD_ANIMALS: usize = 2;
/// marked: the lead's (review four B5). A way holds for an animal only when its paid acts brought at least this share of
/// all the energy the animal took in in the run; the diary says a way that held in the world no longer pays after this
/// many days without a paid act.
pub const HOLD_SHARE: f64 = 0.01;
pub const STALE_DAYS: i64 = 30;
/// marked: the lead's. Measure 4: another animal is near within this many cells (the larger of the two offsets); a day
/// of long rest is one with more than this many minutes resting.
pub const NEAR_CELLS: i32 = 3;
pub const REST_LONG: u32 = 1300;
pub const SEASONS: [&str; 4] = ["spring", "summer", "autumn", "hard season"];

/// One cell of the grid.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Way {
    /// index into ACTS
    pub act: u8,
    pub part: u8,
    /// 0 nothing, 1 hardness 5 or more, 2 softer
    pub hold: u8,
    /// 0 under 20 g, 1 20 to 500 g, 2 over 500 g
    pub weight: u8,
    /// 0 under 2, 1 2 to 5, 2 over 5
    pub hard: u8,
    pub inside: u8,
    pub high: u8,
}

impl Way {
    pub fn index(&self) -> u16 {
        (((((((self.act as usize * NP + self.part as usize) * 3 + self.hold as usize) * 3 + self.weight as usize) * 3 + self.hard as usize) * 2 + self.inside as usize) * 2) + self.high as usize) as u16
    }
    pub fn of(i: u16) -> Way {
        let mut i = i as usize;
        let high = (i % 2) as u8;
        i /= 2;
        let inside = (i % 2) as u8;
        i /= 2;
        let hard = (i % 3) as u8;
        i /= 3;
        let weight = (i % 3) as u8;
        i /= 3;
        let hold = (i % 3) as u8;
        i /= 3;
        let part = (i % NP) as u8;
        i /= NP;
        Way { act: i as u8, part, hold, weight, hard, inside, high }
    }
    /// The way in plain words, built from the grid.
    pub fn words(&self) -> String {
        let hold = ["holding nothing", "holding a hard thing", "holding a softer thing"][self.hold as usize];
        let weight = ["small", "middling", "heavy"][self.weight as usize];
        let hard = ["soft", "firm", "hard"][self.hard as usize];
        let inside = ["with nothing inside or under it", "with something inside or under it"][self.inside as usize];
        let high = ["in reach", "above jaw reach"][self.high as usize];
        format!("{} with part {} {}, on a {} {} thing {}, {}", VERBS[self.act as usize], self.part, hold, weight, hard, inside, high)
    }
}

/// The text of the grid, for the output's header.
pub fn grid_text() -> String {
    format!(
        "the grid (fixed, the lead's): act strike / push / grip / take in; part: its index in the body's list of parts (0 trunk, 1 jaw, 2 and 3 forelimbs, 4 and 5 hindlimbs, 6 tail), parts with identical amounts counted as one (forelimbs as 2, hindlimbs as 4); holding: nothing / a thing of hardness 5 or more / a softer thing (left out of a take-in); the thing acted on, by its true amounts: weight (its own, contents not counted) under 20 g / 20 to 500 g / over 500 g; hardness (as it is, wet or dry, at the act) under 2 / 2 to 5 / over 5; something inside or under it: no / yes; higher than the animal's bare jaw reach: no / yes ({} cells). Another animal is a thing of its body weight, of flesh, nothing inside, at ground height. Water is outside the grid (a take-in of water is a drink).\n  paid: damage from the act under {} and either a take-in of at least {} kJ or {} L, or the act changed its thing and within {} minutes of its end the same animal took in at least that from a thing it tracks (the thing acted on, what was inside or under it, the pieces it broke into, for a strike on a plant the fruit that fell); a grip pays only when the gripped thing, still held by the part that gripped it, is then used on another thing in an act that pays (a take-in does not use it). A way holds for an animal when paid at least {} times and its paid acts brought at least {}% of all the energy that animal took in in the run; it holds in a world when it holds for at least {} animals.\n",
        NCELLS, PAY_DAMAGE, PAY_KJ, PAY_L, PAY_WINDOW, HOLD_PAID, HOLD_SHARE * 100.0, HOLD_ANIMALS
    )
}

fn weight_band(kg: f64) -> u8 {
    if kg < 0.020 {
        0
    } else if kg <= 0.5 {
        1
    } else {
        2
    }
}

fn hard_band(h: f64) -> u8 {
    if h < 2.0 {
        0
    } else if h <= 5.0 {
        1
    } else {
        2
    }
}

/// One act of the grid's four, from its meeting to its being settled.
struct Ev {
    id: u64,
    t0: i64,
    end: i64,
    closed: bool,
    way: Option<u16>,
    water: bool,
    dmg: f64,
    changed: bool,
    /// a take-in that fed by itself
    fed: bool,
    /// a grip (paid only through `by_hold_strict`)
    is_grip: bool,
    /// a later take-in from a tracked thing, the act having changed its thing (not grips)
    later_strict: bool,
    /// grips only: a later paid act that used the gripped thing on another thing
    by_hold_strict: bool,
    /// kJ the act brought: its own take-in's, the take-ins that paid it, for a grip the acts that paid it
    kj: f64,
    /// tracked things, sorted
    linked: Vec<u32>,
    /// grips (event id, whether this act uses the gripped thing: made with the part that holds it, not a take-in, not on
    /// the gripped thing itself) whose things were held when this act began
    grips: Vec<(u64, bool)>,
    grip_thing: Option<u32>,
    released: bool,
    refs: u32,
}

/// What is read before the meeting.
pub struct Pre {
    pub way: Option<u16>,
    water: bool,
    tid: Option<u32>,
    contents: Vec<u32>,
    fruit: Vec<u32>,
    len0: usize,
    grips: Vec<(u64, bool)>,
}

/// One paid act (run minute it began, animal, way, kJ it brought).
#[derive(Clone, Copy)]
struct Paid {
    t0: i64,
    ci: usize,
    way: u16,
    kj: f64,
}

pub struct Rec {
    kids: Vec<(u32, u32)>,
    seen_len: usize,
    kids_tick: i64,
    open: Vec<Option<Ev>>,
    pending: Vec<Vec<Ev>>,
    next_id: u64,
    tries: Vec<u64>,
    paid: Vec<Paid>,
    drinks_paid: Vec<u64>,
    drinks_tried: u64,
    off_grid: u64,
    near: Vec<Vec<u32>>,
    day_season: Vec<u8>,
    /// kJ each animal took in over the run
    took: Vec<f64>,
    /// The kit's hand-made case only: every act's damage is taken as this.
    pub test_damage: Option<f64>,
}

/// The lowest place in the body of a part with the same amounts as part `pi` (review four B5: the two forelimbs count as
/// one, the two hindlimbs as one).
fn same_part(c: &Creature, pi: usize) -> usize {
    let p = &c.parts[pi];
    (0..pi)
        .find(|&j| {
            let q = &c.parts[j];
            q.len == p.len && q.wid == p.wid && q.thick == p.thick && q.edge == p.edge && q.freedom == p.freedom && q.mover0 == p.mover0 && q.lined == p.lined && q.mat == p.mat
        })
        .unwrap_or(pi)
}

impl Rec {
    pub fn new(w: &World) -> Rec {
        let n = w.creatures.len();
        Rec {
            kids: vec![],
            seen_len: 0,
            kids_tick: -1,
            open: (0..n).map(|_| None).collect(),
            pending: (0..n).map(|_| vec![]).collect(),
            next_id: 0,
            tries: vec![0; NCELLS],
            paid: vec![],
            drinks_paid: vec![0; n],
            drinks_tried: 0,
            off_grid: 0,
            near: vec![vec![]; n],
            day_season: vec![],
            took: vec![0.0; n],
            test_damage: None,
        }
    }

    /// Pairs (holder, contents) of things inside or under another; things only go inside or under another when they are
    /// made, so the new things since the last look are enough. Once a minute.
    fn refresh_kids(&mut self, w: &World) {
        if self.kids_tick == w.tick {
            return;
        }
        self.kids_tick = w.tick;
        for id in self.seen_len..w.things.len() {
            match w.things[id].place {
                Place::Inside(p) | Place::Under(p) => self.kids.push((p, id as u32)),
                _ => {}
            }
        }
        self.seen_len = w.things.len();
        self.kids.retain(|&(p, k)| matches!(w.things[k as usize].place, Place::Inside(q) | Place::Under(q) if q == p));
        self.kids.sort();
    }

    /// What is inside or under thing `id` now.
    fn contents(&self, w: &World, id: u32) -> Vec<u32> {
        let a = self.kids.partition_point(|&(p, _)| p < id);
        let mut v = vec![];
        for &(p, k) in self.kids[a..].iter() {
            if p != id {
                break;
            }
            if matches!(w.things[k as usize].place, Place::Inside(q) | Place::Under(q) if q == id) {
                v.push(k);
            }
        }
        v
    }

    /// Before the meeting of creature `ci`'s act `o`: the way and what to track. None for an act outside the four.
    pub fn pre(&mut self, w: &World, ci: usize, o: &Opt) -> Option<Pre> {
        let ai = ACTS.iter().position(|&a| a == o.act)?;
        self.refresh_kids(w);
        let c = &w.creatures[ci];
        let pi = o.part as usize;
        // a take-in lets go of what the part holds first: what it held is left out of the cell
        let hold = match c.held.get(pi).copied().flatten() {
            _ if o.act == act::TAKEIN => 0,
            None => 0,
            Some(h) => {
                if w.hard(&w.things[h as usize]) >= 5.0 {
                    1
                } else {
                    2
                }
            }
        };
        let gp = if pi < c.parts.len() { same_part(c, pi) } else { pi };
        let jaw = c.parts.iter().find(|p| p.lined).map_or(0.0, |p| p.reach(0.0));
        let mut pre = Pre { way: None, water: false, tid: None, contents: vec![], fruit: vec![], len0: w.things.len(), grips: vec![] };
        let pi = gp;
        let mk = |weight: u8, hard: u8, inside: u8, high: u8| Way { act: ai as u8, part: pi as u8, hold, weight, hard, inside, high }.index();
        match o.target {
            Target::Thing(id) => {
                let t = &w.things[id as usize];
                pre.tid = Some(id);
                pre.contents = self.contents(w, id);
                let inside = t.payload > 0.0 || !pre.contents.is_empty();
                if pi < NP {
                    pre.way = Some(mk(weight_band(t.weight), hard_band(w.hard(t)), inside as u8, (t.height > jaw) as u8));
                }
                if o.act == act::STRIKE && t.plant >= 0 {
                    pre.fruit = w.plants[t.plant as usize].fruit.iter().cloned().filter(|&f| w.things[f as usize].attached && w.things[f as usize].place == Place::Ground).collect();
                }
            }
            Target::Creature(j) => {
                if pi < NP {
                    pre.way = Some(mk(weight_band(w.creatures[j].body_weight), hard_band(w.tables.mats[w.flesh_mat].hardness), 0, 0));
                }
            }
            Target::Water(..) => pre.water = true,
            Target::None | Target::Block(..) => {}
        }
        // grips whose things it still holds
        for e in self.pending[ci].iter_mut() {
            if let (Some(g), false) = (e.grip_thing, e.released) {
                if let Place::Held(h, p) = w.things[g as usize].place {
                    if h as usize == ci {
                        e.refs += 1;
                        // used: made with the part that holds it, on another thing, and not a take-in (which lets go)
                        pre.grips.push((e.id, p == o.part && o.act != act::TAKEIN && o.target != Target::Thing(g)));
                    }
                }
            }
        }
        Some(pre)
    }

    /// After the meeting.
    pub fn post(&mut self, w: &World, ci: usize, o: &Opt, pre: Pre, out: &crate::meet::Outcome) {
        let id = self.next_id;
        self.next_id += 1;
        if let Some(c) = pre.way {
            self.tries[c as usize] += 1;
        } else if pre.water {
            self.drinks_tried += 1;
        } else {
            self.off_grid += 1;
        }
        let mut linked = vec![];
        let mut grip_thing = None;
        if let Some(tid) = pre.tid {
            linked.push(tid);
            linked.extend_from_slice(&pre.contents);
            for &f in pre.fruit.iter() {
                if !w.things[f as usize].attached {
                    linked.push(f);
                }
            }
            // a thing that gave way became two pieces, the first two things made by the meeting
            if out.broke && !w.things[tid as usize].fixed && w.things.len() >= pre.len0 + 2 {
                linked.push(pre.len0 as u32);
                linked.push(pre.len0 as u32 + 1);
            }
            linked.sort();
            linked.dedup();
            if o.act == act::GRIP {
                if let Place::Held(h, _) = w.things[tid as usize].place {
                    if h as usize == ci {
                        grip_thing = Some(tid);
                    }
                }
            }
        }
        self.took[ci] += out.energy_in;
        let fed = o.act == act::TAKEIN && (out.energy_in >= PAY_KJ || out.water_in >= PAY_L);
        if fed {
            if let Target::Thing(tid) = o.target {
                for e in self.pending[ci].iter_mut() {
                    if !e.is_grip && e.closed && e.changed && e.end + PAY_WINDOW >= w.tick && e.linked.binary_search(&tid).is_ok() {
                        e.later_strict = true;
                        e.kj += out.energy_in;
                    }
                }
            }
        }
        self.open[ci] = Some(Ev {
            id,
            t0: w.tick,
            end: w.tick,
            closed: false,
            way: pre.way,
            water: pre.water,
            dmg: 0.0,
            changed: false,
            fed,
            is_grip: o.act == act::GRIP,
            later_strict: false,
            by_hold_strict: false,
            kj: if fed { out.energy_in } else { 0.0 },
            linked,
            grips: pre.grips,
            grip_thing,
            released: false,
            refs: 0,
        });
    }

    /// The act that began at `t0` ended at `end`, with its damage to the animal and whether its thing changed.
    pub fn closed(&mut self, ci: usize, t0: i64, end: i64, dmg: f64, changed: bool) {
        match self.open[ci].take() {
            Some(mut e) if e.t0 == t0 => {
                e.end = end;
                e.dmg = self.test_damage.unwrap_or(dmg);
                e.changed = changed;
                e.closed = true;
                self.pending[ci].push(e);
            }
            other => self.open[ci] = other,
        }
    }

    /// After each minute of the world.
    pub fn after_tick(&mut self, w: &World) {
        let m = w.tick - 1;
        if m % DAY == 0 {
            self.day_season.push(w.season(m) as u8);
        }
        let day = (m / DAY) as usize;
        let n = w.creatures.len();
        for i in 0..n {
            let a = &w.creatures[i];
            if !a.alive {
                continue;
            }
            let near = (0..n).any(|j| j != i && w.creatures[j].alive && (w.creatures[j].x - a.x).abs().max((w.creatures[j].y - a.y).abs()) <= NEAR_CELLS);
            if near {
                let v = &mut self.near[i];
                while v.len() <= day {
                    v.push(0);
                }
                v[day] += 1;
            }
        }
        for ci in 0..n {
            self.settle(w, ci, w.tick, false);
        }
    }

    /// Settle the acts of animal `ci` that can no longer be paid by anything later (all of them at the run's end).
    fn settle(&mut self, w: &World, ci: usize, now: i64, end: bool) {
        let alive = w.creatures[ci].alive;
        for e in self.pending[ci].iter_mut() {
            if let (Some(g), false) = (e.grip_thing, e.released) {
                let held = alive && matches!(w.things[g as usize].place, Place::Held(h, _) if h as usize == ci);
                if !held || end {
                    e.released = true;
                }
            }
        }
        loop {
            let mut i = 0;
            let mut any = false;
            while i < self.pending[ci].len() {
                let e = &self.pending[ci][i];
                let ready = e.closed && (end || now > e.end + PAY_WINDOW) && (e.grip_thing.is_none() || (e.released && e.refs == 0));
                if ready {
                    let e = self.pending[ci].remove(i);
                    self.settled(ci, e);
                    any = true;
                } else {
                    i += 1;
                }
            }
            if !end || !any || self.pending[ci].is_empty() {
                break;
            }
        }
    }

    fn settled(&mut self, ci: usize, e: Ev) {
        let ok = e.dmg < PAY_DAMAGE;
        // a grip pays only when the gripped thing is used on another thing in an act that pays (not when it is eaten)
        let paid = ok && if e.is_grip { e.by_hold_strict } else { e.fed || e.later_strict };
        for &(g, uses) in e.grips.iter() {
            if let Ok(k) = self.pending[ci].binary_search_by_key(&g, |x| x.id) {
                let ge = &mut self.pending[ci][k];
                ge.refs -= 1;
                if paid && uses {
                    ge.by_hold_strict = true;
                    ge.kj += e.kj;
                }
            }
        }
        if !paid {
            return;
        }
        if e.water {
            self.drinks_paid[ci] += 1;
        } else if let Some(way) = e.way {
            self.paid.push(Paid { t0: e.t0, ci, way, kj: e.kj });
        }
    }

    /// The run has ended (after `World::finish`): settle everything and read the results.
    pub fn finish(mut self, w: &World) -> Res {
        for ci in 0..w.creatures.len() {
            self.settle(w, ci, w.tick, true);
        }
        self.paid.sort_by_key(|p| (p.t0, p.ci, p.way));
        let (holds, notes) = holding(&self.paid, &self.took, w.tick);
        // review five B9: the same count with the part left out of the grid cell (every part counted as part 0)
        let mut np: Vec<Paid> = self
            .paid
            .iter()
            .map(|p| {
                let mut wy = Way::of(p.way);
                wy.part = 0;
                Paid { way: wy.index(), ..*p }
            })
            .collect();
        np.sort_by_key(|p| (p.t0, p.ci, p.way));
        let holds_np = holding(&np, &self.took, w.tick).0.len();
        let mut by_way: Vec<(u16, u64, Vec<usize>)> = vec![];
        let mut sorted: Vec<Paid> = self.paid.clone();
        sorted.sort_by_key(|p| (p.way, p.ci));
        for p in sorted.iter() {
            match by_way.last_mut() {
                Some(b) if b.0 == p.way => {
                    b.1 += 1;
                    if !b.2.contains(&p.ci) {
                        b.2.push(p.ci);
                    }
                }
                _ => by_way.push((p.way, 1, vec![p.ci])),
            }
        }
        let tried = self.tries.iter().filter(|&&n| n > 0).count();
        let tries = self.tries.iter().sum();
        // measure 4: full days lived only (1,440 minutes in the budget)
        let mut day = vec![];
        for (ci, c) in w.creatures.iter().enumerate() {
            let mut a = AnimalDay::default();
            for (d, b) in c.budget.iter().enumerate() {
                let tot = b.mins[0] + b.mins[1] + b.mins[2];
                if tot != DAY as u32 {
                    continue;
                }
                let s = self.day_season.get(d).copied().unwrap_or(0) as usize;
                let near = self.near[ci].get(d).copied().unwrap_or(0);
                a.sum[s][0] += b.mins[0] as f64;
                a.sum[s][1] += b.mins[2] as f64;
                a.sum[s][2] += b.mins[1] as f64;
                a.sum[s][3] += near as f64;
                a.days[s] += 1;
                if b.mins[0] > REST_LONG {
                    a.long[s] += 1;
                }
            }
            day.push(a);
        }
        let drinks_paid = self.drinks_paid.iter().sum();
        let drinks_animals = self.drinks_paid.iter().filter(|&&n| n > 0).count();
        Res { holds, holds_np, notes, by_way, tried, tries, paid_n: self.paid.len() as u64, drinks_paid, drinks_animals, drinks_tried: self.drinks_tried, off_grid: self.off_grid, day }
    }
}

/// The ways that hold in the world, in the order they came to hold, and the diary's notes in the order of their minutes
/// (paid acts sorted by minute; `took` the kJ each animal took in over the run; `end` the run's last minute).
fn holding(paid: &[Paid], took: &[f64], end: i64) -> (Vec<Held>, Vec<Note>) {
    // per (way, animal): paid count and kJ, and the minute it came to hold for that animal (by the run's totals)
    let mut count: Vec<(u16, usize, u64, f64)> = vec![];
    let mut first: Vec<(u16, usize, i64, u64)> = vec![];
    for p in paid.iter() {
        let k = match count.iter().position(|c| c.0 == p.way && c.1 == p.ci) {
            Some(k) => k,
            None => {
                count.push((p.way, p.ci, 0, 0.0));
                count.len() - 1
            }
        };
        count[k].2 += 1;
        count[k].3 += p.kj;
        let need = HOLD_SHARE * took.get(p.ci).copied().unwrap_or(0.0);
        if count[k].2 >= HOLD_PAID && count[k].3 >= need && !first.iter().any(|f| f.0 == p.way && f.1 == p.ci) {
            first.push((p.way, p.ci, p.t0, count[k].2));
        }
    }
    let mut notes: Vec<Note> = vec![];
    for f in first.iter() {
        notes.push(Note { t: f.2, kind: NOTE_ANIMAL, way: f.0, who: vec![f.1], paid: f.3, last: 0 });
    }
    // a way holds in the world once it holds for HOLD_ANIMALS animals
    let mut ways: Vec<u16> = first.iter().map(|f| f.0).collect();
    ways.sort();
    ways.dedup();
    let mut out: Vec<Held> = vec![];
    for &wy in ways.iter() {
        let mut fs: Vec<(i64, usize)> = first.iter().filter(|f| f.0 == wy).map(|f| (f.2, f.1)).collect();
        fs.sort();
        if fs.len() < HOLD_ANIMALS {
            continue;
        }
        let t = fs[HOLD_ANIMALS - 1].0;
        let mut who: Vec<usize> = fs.iter().map(|f| f.1).collect();
        who.sort();
        let mut then: Vec<usize> = fs[..HOLD_ANIMALS].iter().map(|f| f.1).collect();
        then.sort();
        let all: Vec<&(u16, usize, u64, f64)> = count.iter().filter(|c| c.0 == wy).collect();
        let paid_n = all.iter().map(|c| c.2).sum();
        notes.push(Note { t, kind: NOTE_WORLD, way: wy, who: then, paid: paid.iter().filter(|p| p.way == wy && p.t0 <= t).count() as u64, last: 0 });
        // no longer pays: STALE_DAYS without a paid act of the way, after it came to hold in the world
        let mut last = t;
        let times: Vec<i64> = paid.iter().filter(|p| p.way == wy && p.t0 > t).map(|p| p.t0).collect();
        for &pt in times.iter().chain(std::iter::once(&(end + 1))) {
            let lim = if pt > end { end } else { pt };
            if lim - last >= STALE_DAYS * DAY {
                notes.push(Note { t: last + STALE_DAYS * DAY, kind: NOTE_STALE, way: wy, who: vec![], paid: 0, last });
            }
            last = pt;
        }
        out.push(Held { way: wy, day: t / DAY + 1, t, who, paid: paid_n, animals: all.len() });
    }
    out.sort_by_key(|h| (h.t, h.way));
    notes.sort_by_key(|x| (x.t, x.kind, x.way, x.who.first().copied().unwrap_or(0)));
    (out, notes)
}

pub struct Held {
    pub way: u16,
    /// run day (the first day is 1) and minute of the paid act that made it hold in the world
    pub day: i64,
    pub t: i64,
    /// the animals it holds for at the run's end
    pub who: Vec<usize>,
    /// paid count over the whole run, and the animals that were paid by it
    pub paid: u64,
    pub animals: usize,
}

pub const NOTE_ANIMAL: u8 = 0;
pub const NOTE_WORLD: u8 = 1;
pub const NOTE_STALE: u8 = 2;

/// A line of the diary: at minute `t`, a way came to hold for an animal (`who` it), in the world (`who` the animals it then
/// held for), or no longer pays (`last` the minute of its last paid act). `paid`: paid acts of the way by then (of that
/// animal for NOTE_ANIMAL; of all for NOTE_WORLD).
pub struct Note {
    pub t: i64,
    pub kind: u8,
    pub way: u16,
    pub who: Vec<usize>,
    pub paid: u64,
    pub last: i64,
}

#[derive(Default, Clone)]
pub struct AnimalDay {
    /// per season: minutes resting, moving, handling, with another animal near, summed over full days lived
    pub sum: [[f64; 4]; 4],
    pub days: [u32; 4],
    /// days with more than REST_LONG minutes resting
    pub long: [u32; 4],
}

pub struct Res {
    pub holds: Vec<Held>,
    /// review five B9: how many ways hold in the world with the part left out of the grid cell
    pub holds_np: usize,
    /// the diary's notes, in the order of their minutes
    pub notes: Vec<Note>,
    /// every way paid at least once: (way, paid count, animals)
    pub by_way: Vec<(u16, u64, Vec<usize>)>,
    pub tried: usize,
    pub tries: u64,
    pub paid_n: u64,
    pub drinks_paid: u64,
    pub drinks_animals: usize,
    pub drinks_tried: u64,
    pub off_grid: u64,
    pub day: Vec<AnimalDay>,
}

/// The kit's check of the rule that a way holds (review four B5), on made-up paid acts over a 100-day run: way A paid 5
/// times by each of animals 0 and 1 on days 1 and 2 (100 kJ each, of 1,000 kJ each animal took in) and never again;
/// way B paid 6 times by each with 1 kJ each (0.6%); way C paid 5 times by animal 0 alone; way D 4 times by each.
pub fn rules_check() -> (bool, String) {
    let (a, b, c, d) = (1u16, 2u16, 3u16, 4u16);
    let mut paid = vec![];
    for ci in 0..2 {
        for k in 0..5 {
            paid.push(Paid { t0: (k as i64) * 500 + ci as i64, ci, way: a, kj: 100.0 });
        }
        for k in 0..6 {
            paid.push(Paid { t0: 10 * DAY + k as i64 * 60 + ci as i64, ci, way: b, kj: 1.0 });
        }
        for k in 0..4 {
            paid.push(Paid { t0: 20 * DAY + k as i64 * 60 + ci as i64, ci, way: d, kj: 100.0 });
        }
    }
    for k in 0..5 {
        paid.push(Paid { t0: 30 * DAY + k as i64 * 60, ci: 0, way: c, kj: 100.0 });
    }
    paid.sort_by_key(|p| (p.t0, p.ci, p.way));
    let (holds, notes) = holding(&paid, &[1000.0, 1000.0], 100 * DAY - 1);
    let ways: Vec<u16> = holds.iter().map(|h| h.way).collect();
    let animal: Vec<(u16, Vec<usize>)> = notes.iter().filter(|n| n.kind == NOTE_ANIMAL).map(|n| (n.way, n.who.clone())).collect();
    let world: Vec<u16> = notes.iter().filter(|n| n.kind == NOTE_WORLD).map(|n| n.way).collect();
    let stale: Vec<(u16, i64)> = notes.iter().filter(|n| n.kind == NOTE_STALE).map(|n| (n.way, n.t / DAY + 1)).collect();
    // A's last paid act is at minute 2001 (day 2): it no longer pays from minute 2001 + 30 days (day 32)
    let pass = ways == vec![a] && animal == vec![(a, vec![0]), (a, vec![1]), (c, vec![0])] && world == vec![a] && stale == vec![(a, 32)];
    (pass, format!("ways that hold in the world {:?}; holds for an animal {:?}; in the world {:?}; no longer pays (way, day) {:?}", ways, animal, world, stale))
}

fn range_text(v: &[f64], dp: usize) -> String {
    if v.is_empty() {
        return "none".to_string();
    }
    let m = v.iter().sum::<f64>() / v.len() as f64;
    let lo = v.iter().cloned().fold(f64::INFINITY, f64::min);
    let hi = v.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    format!("mean {:.*}, lowest {:.*}, highest {:.*}", dp, m, dp, lo, dp, hi)
}

/// The measures' section of the judge's text (worlds lo..), and the diary.
pub fn text(mind: &str, lo: u64, r: &[&Res]) -> (String, String) {
    let mut s = String::from("\nMEASURES (docs/WORLD-AND-MEASURES.md section 5; they read the run and change nothing)\n");
    s.push_str("\nmeasure 3, ways of using the body\n  ");
    s.push_str(&grid_text());
    let mut diary = String::new();
    for (i, x) in r.iter().enumerate() {
        let seed = lo + i as u64;
        s.push_str(&format!(
            "  world {}: ways that hold {} (with the part left out of the cell: {}); ways tried {} ({} acts on the grid); paid acts {}; drinks {} tried, {} paid, by {} animals; acts of the four off the grid {}\n",
            seed, x.holds.len(), x.holds_np, x.tried, x.tries, x.paid_n, x.drinks_tried, x.drinks_paid, x.drinks_animals, x.off_grid
        ));
        for h in x.holds.iter() {
            let who: Vec<String> = h.who.iter().map(|a| a.to_string()).collect();
            s.push_str(&format!("    held in the world from day {}; paid {} times by {} animals; holds for animals {}: {}\n", h.day, h.paid, h.animals, who.join(", "), Way::of(h.way).words()));
        }
        for nt in x.notes.iter() {
            let (d, m) = (nt.t / DAY + 1, nt.t % DAY);
            let words = Way::of(nt.way).words();
            let who: Vec<String> = nt.who.iter().map(|a| a.to_string()).collect();
            let line = match nt.kind {
                NOTE_ANIMAL => format!("holds for animal {} (paid {} times by it by then): {}", who.join(", "), nt.paid, words),
                NOTE_WORLD => format!("holds in the world (for animals {}; paid {} times by then): {}", who.join(", "), nt.paid, words),
                _ => format!("no longer pays (no paid act for {} days since day {}): {}", STALE_DAYS, nt.last / DAY + 1, words),
            };
            diary.push_str(&format!("world {}, day {} {:02}:{:02}: {}\n", seed, d, m / 60, m % 60, line));
        }
    }
    let holds: Vec<f64> = r.iter().map(|x| x.holds.len() as f64).collect();
    let holds_np: Vec<f64> = r.iter().map(|x| x.holds_np as f64).collect();
    let tried: Vec<f64> = r.iter().map(|x| x.tried as f64).collect();
    s.push_str(&format!("  over the worlds: ways that hold {}; with the part left out of the cell {}; ways tried {}\n", range_text(&holds, 2), range_text(&holds_np, 2), range_text(&tried, 2)));
    // the most-paid ways over the worlds
    let mut tot: Vec<(u16, u64, usize)> = vec![];
    for x in r.iter() {
        for (w, n, who) in x.by_way.iter() {
            match tot.iter_mut().find(|t| t.0 == *w) {
                Some(t) => {
                    t.1 += n;
                    t.2 += 1;
                }
                None => tot.push((*w, *n, 1)),
            }
            let _ = who;
        }
    }
    tot.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    s.push_str("  the five most-paid ways, summed over the worlds (paid acts; worlds where it paid):\n");
    for t in tot.iter().take(5) {
        s.push_str(&format!("    {} paid, {} worlds: {}\n", t.1, t.2, Way::of(t.0).words()));
    }
    // measure 4
    s.push_str(&format!(
        "\nmeasure 4, the day: per animal and season, over full days lived (1,440 minutes), minutes a day resting / moving / handling / with another animal within {} cells, and the share of days with more than {} minutes resting\n",
        NEAR_CELLS, REST_LONG
    ));
    let mut all: Vec<&AnimalDay> = vec![];
    for (i, x) in r.iter().enumerate() {
        s.push_str(&format!("  world {}:\n", lo + i as u64));
        for (a, d) in x.day.iter().enumerate() {
            let mut cells = vec![];
            for k in 0..4 {
                if d.days[k] == 0 {
                    cells.push(format!("{} -", SEASONS[k]));
                } else {
                    let n = d.days[k] as f64;
                    cells.push(format!("{} {:.0}/{:.0}/{:.0}/{:.0} long {:.2} ({} days)", SEASONS[k], d.sum[k][0] / n, d.sum[k][1] / n, d.sum[k][2] / n, d.sum[k][3] / n, d.long[k] as f64 / n, d.days[k]));
                }
            }
            s.push_str(&format!("    animal {}: {}\n", a, cells.join("; ")));
            all.push(d);
        }
    }
    s.push_str(&format!("  over all {} animals of the worlds (each animal one value; animals with no full day in the season left out):\n", all.len()));
    let q = ["resting", "moving", "handling", "near another", "share of long-rest days"];
    for k in 0..4 {
        let mut parts = vec![];
        let mut n = 0;
        for qi in 0..5 {
            let v: Vec<f64> = all
                .iter()
                .filter(|d| d.days[k] > 0)
                .map(|d| if qi < 4 { d.sum[k][qi] / d.days[k] as f64 } else { d.long[k] as f64 / d.days[k] as f64 })
                .collect();
            n = v.len();
            parts.push(format!("{} {}", q[qi], range_text(&v, if qi < 4 { 0 } else { 2 })));
        }
        s.push_str(&format!("    {} ({} animals): {}\n", SEASONS[k], n, parts.join("; ")));
    }
    // summary
    s.push_str(&format!("\nmeasures summary, mind {}:\n", mind));
    for (i, x) in r.iter().enumerate() {
        let (mut rest, mut mv, mut hd, mut near, mut days) = (0.0, 0.0, 0.0, 0.0, 0.0);
        for d in x.day.iter() {
            for k in 0..4 {
                rest += d.sum[k][0];
                mv += d.sum[k][1];
                hd += d.sum[k][2];
                near += d.sum[k][3];
                days += d.days[k] as f64;
            }
        }
        let dd = if days > 0.0 { days } else { 1.0 };
        s.push_str(&format!(
            "  world {}: ways that hold {} (part left out: {}; tried {}); a day {:.0} resting / {:.0} moving / {:.0} handling / {:.0} near another (minutes, mean over animal-days)\n",
            lo + i as u64,
            x.holds.len(),
            x.holds_np,
            x.tried,
            rest / dd,
            mv / dd,
            hd / dd,
            near / dd
        ));
    }
    s.push_str(&format!("  overall: ways that hold {}; with the part left out of the cell {}; ways tried {}\n", range_text(&holds, 2), range_text(&holds_np, 2), range_text(&tried, 2)));
    (s, diary)
}
