//! The measures of docs/WORLD-AND-MEASURES.md section 5 that read a life (docs/LOG.md E17): 3 (ways of using the body),
//! 4 (how the day is spent) and 6 (the diary). Kept by the world only when asked for (`World::measures`). It reads; it
//! changes nothing the world's result depends on: no draw, no change to any thing, creature or mind.
//!
//! Measure 3. A way is a cell of a fixed grid (the lead's): act (strike, push, grip, take in); the index of the part that
//! does it in the body's list of parts; what that part holds (nothing / a thing of hardness 5 or more / a softer thing);
//! and the thing acted on by its true amounts: its own weight (contents not counted; under 20 g / 20 to 500 g / over
//! 500 g), its hardness now (under 2 / 2 to 5 / over 5), whether something is inside or under it, whether it is higher
//! than the animal's bare jaw reach. Another animal is a thing of its body weight, of flesh, empty, at ground height.
//! Water is outside the grid: a take-in of water is counted as a drink.
//!
//! An act paid if the damage it did to the animal is under 0.02 and either it is a take-in that put at least 10 kJ or
//! 0.02 L into the gut, or within 10 minutes of its end the same animal took in at least 10 kJ or 0.02 L from a thing
//! it tracks: the thing acted on, what was inside or under it, the two pieces it broke into, and for a strike on a plant
//! the fruit that fell. A grip also paid when a later act of the same animal, made while it still held the gripped
//! thing, paid. A way holds in a world once it has paid at least 5 times in at least 2 animals.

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
        "the grid (fixed, the lead's): act strike / push / grip / take in; part: its index in the body's list of parts (0 trunk, 1 jaw, 2 and 3 forelimbs, 4 and 5 hindlimbs, 6 tail); holding: nothing / a thing of hardness 5 or more / a softer thing; the thing acted on, by its true amounts: weight (its own, contents not counted) under 20 g / 20 to 500 g / over 500 g; hardness (as it is, wet or dry, at the act) under 2 / 2 to 5 / over 5; something inside or under it: no / yes; higher than the animal's bare jaw reach: no / yes ({} cells). Another animal is a thing of its body weight, of flesh, nothing inside, at ground height. Water is outside the grid (a take-in of water is a drink).\n  paid: damage from the act under {} and either a take-in of at least {} kJ or {} L, or within {} minutes of its end the same animal took in at least that from a thing it tracks (the thing acted on, what was inside or under it, the pieces it broke into, for a strike on a plant the fruit that fell); a grip also pays when a later act made while still holding the thing pays. A way holds once paid at least {} times in at least {} animals.\n",
        NCELLS, PAY_DAMAGE, PAY_KJ, PAY_L, PAY_WINDOW, HOLD_PAID, HOLD_ANIMALS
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
    /// a later take-in from a tracked thing (any act; and only acts that changed their thing)
    later: bool,
    later_strict: bool,
    /// a later paid act made while still holding (grips only; and only acts made with the holding part)
    by_hold: bool,
    by_hold_strict: bool,
    /// tracked things, sorted
    linked: Vec<u32>,
    /// grips (event id, made with the part that holds it) whose things were held when this act began
    grips: Vec<(u64, bool)>,
    grip_thing: Option<u32>,
    released: bool,
    refs: u32,
}

/// What is read before the meeting.
pub struct Pre {
    way: Option<u16>,
    water: bool,
    tid: Option<u32>,
    contents: Vec<u32>,
    fruit: Vec<u32>,
    len0: usize,
    grips: Vec<(u64, bool)>,
}

/// One paid act (run minute it began, animal, way, paid by the rule, paid by the strict reading).
#[derive(Clone, Copy)]
struct Paid {
    t0: i64,
    ci: usize,
    way: u16,
    paid: bool,
    strict: bool,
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
    /// The kit's hand-made case only: every act's damage is taken as this.
    pub test_damage: Option<f64>,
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
        let hold = match c.held.get(pi).copied().flatten() {
            None => 0,
            Some(h) => {
                if w.hard(&w.things[h as usize]) >= 5.0 {
                    1
                } else {
                    2
                }
            }
        };
        let jaw = c.parts.iter().find(|p| p.lined).map_or(0.0, |p| p.reach(0.0));
        let mut pre = Pre { way: None, water: false, tid: None, contents: vec![], fruit: vec![], len0: w.things.len(), grips: vec![] };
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
                        pre.grips.push((e.id, p == o.part));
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
        let fed = o.act == act::TAKEIN && (out.energy_in >= PAY_KJ || out.water_in >= PAY_L);
        if fed {
            if let Target::Thing(tid) = o.target {
                for e in self.pending[ci].iter_mut() {
                    if e.closed && e.end + PAY_WINDOW >= w.tick && e.linked.binary_search(&tid).is_ok() {
                        e.later = true;
                        if e.changed {
                            e.later_strict = true;
                        }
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
            later: false,
            later_strict: false,
            by_hold: false,
            by_hold_strict: false,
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
        let paid = ok && (e.fed || e.later || e.by_hold);
        let strict = ok && (e.fed || e.later_strict || e.by_hold_strict);
        for &(g, same_part) in e.grips.iter() {
            if let Ok(k) = self.pending[ci].binary_search_by_key(&g, |x| x.id) {
                let ge = &mut self.pending[ci][k];
                ge.refs -= 1;
                if paid {
                    ge.by_hold = true;
                }
                if strict && same_part {
                    ge.by_hold_strict = true;
                }
            }
        }
        if !(paid || strict) {
            return;
        }
        if e.water {
            if paid {
                self.drinks_paid[ci] += 1;
            }
        } else if let Some(way) = e.way {
            self.paid.push(Paid { t0: e.t0, ci, way, paid, strict });
        }
    }

    /// The run has ended (after `World::finish`): settle everything and read the results.
    pub fn finish(mut self, w: &World) -> Res {
        for ci in 0..w.creatures.len() {
            self.settle(w, ci, w.tick, true);
        }
        self.paid.sort_by_key(|p| (p.t0, p.ci, p.way));
        let holds = holding(&self.paid, false);
        let strict_holds = holding(&self.paid, true).len();
        let mut by_way: Vec<(u16, u64, Vec<usize>)> = vec![];
        let mut sorted: Vec<Paid> = self.paid.iter().cloned().filter(|p| p.paid).collect();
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
        Res { holds, strict_holds, by_way, tried, tries, paid_n: self.paid.iter().filter(|p| p.paid).count() as u64, drinks_paid, drinks_animals, drinks_tried: self.drinks_tried, off_grid: self.off_grid, day }
    }
}

/// The ways that hold, in the order they first held (paid acts sorted by minute).
fn holding(paid: &[Paid], strict: bool) -> Vec<Held> {
    let mut count = vec![0u64; NCELLS];
    let mut who: Vec<Vec<usize>> = vec![vec![]; NCELLS];
    let mut out: Vec<Held> = vec![];
    for p in paid.iter() {
        if !(if strict { p.strict } else { p.paid }) {
            continue;
        }
        let c = p.way as usize;
        count[c] += 1;
        if !who[c].contains(&p.ci) {
            who[c].push(p.ci);
        }
        if count[c] >= HOLD_PAID && who[c].len() >= HOLD_ANIMALS && !out.iter().any(|h| h.way == p.way) {
            let mut w = who[c].clone();
            w.sort();
            out.push(Held { way: p.way, day: p.t0 / DAY + 1, who: w, paid_then: count[c], paid: 0, animals: 0 });
        }
    }
    for h in out.iter_mut() {
        h.paid = count[h.way as usize];
        h.animals = who[h.way as usize].len();
    }
    out
}

pub struct Held {
    pub way: u16,
    /// run day (the first day is 1) of the paid act that made it hold
    pub day: i64,
    /// the animals that had paid it by then, and how many times it had paid
    pub who: Vec<usize>,
    pub paid_then: u64,
    /// paid count and animals over the whole run
    pub paid: u64,
    pub animals: usize,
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
    pub strict_holds: usize,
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
    s.push_str("  a stricter reading is also counted (not the rule): a later take-in pays an act only when the act changed its thing, and a grip pays through a later act only when that act is made with the part that holds it\n");
    let mut diary = String::new();
    for (i, x) in r.iter().enumerate() {
        let seed = lo + i as u64;
        s.push_str(&format!(
            "  world {}: ways that hold {}; ways tried {} ({} acts on the grid); paid acts {}; ways that hold by the stricter reading {}; drinks {} tried, {} paid, by {} animals; acts of the four off the grid {}\n",
            seed,
            x.holds.len(),
            x.tried,
            x.tries,
            x.paid_n,
            x.strict_holds,
            x.drinks_tried,
            x.drinks_paid,
            x.drinks_animals,
            x.off_grid
        ));
        for h in x.holds.iter() {
            s.push_str(&format!("    first held day {}; paid {} times by {} animals: {}\n", h.day, h.paid, h.animals, Way::of(h.way).words()));
            let who: Vec<String> = h.who.iter().map(|a| a.to_string()).collect();
            diary.push_str(&format!("world {}, day {}, animals {}: {} (paid {} times by then)\n", seed, h.day, who.join(", "), Way::of(h.way).words(), h.paid_then));
        }
    }
    let holds: Vec<f64> = r.iter().map(|x| x.holds.len() as f64).collect();
    let tried: Vec<f64> = r.iter().map(|x| x.tried as f64).collect();
    let strict: Vec<f64> = r.iter().map(|x| x.strict_holds as f64).collect();
    s.push_str(&format!("  over the worlds: ways that hold {}; ways tried {}; ways that hold by the stricter reading {}\n", range_text(&holds, 2), range_text(&tried, 2), range_text(&strict, 2)));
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
            "  world {}: ways that hold {} (tried {}); a day {:.0} resting / {:.0} moving / {:.0} handling / {:.0} near another (minutes, mean over animal-days)\n",
            lo + i as u64,
            x.holds.len(),
            x.tried,
            rest / dd,
            mv / dd,
            hd / dd,
            near / dd
        ));
    }
    s.push_str(&format!("  overall: ways that hold {}; ways tried {}\n", range_text(&holds, 2), range_text(&tried, 2)));
    (s, diary)
}
