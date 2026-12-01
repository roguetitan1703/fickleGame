//! docs/research/33, brief 1: the decision print (`judge --decisions-out FILE [--decisions-days A..B]`). It only reads: it
//! makes no draw and changes nothing in any thing, creature or mind. The world keeps it only when asked for
//! (`World::decisions_rec`). The brain is asked `Mind::explain` right after each decision (a read).
//!
//! One file, tab separated, the first column says which row:
//! - `dec`: one for each decision: seed, animal, day (1 is the first run day), minute of the day, the eight body readings
//!   (`-` where the body gives fewer), the gut's fullness (dry matter over room, from the body), the number of options, the
//!   option chosen (-1 for a walk to a place, `go to`), its act (0 approach, 1 retreat, 2 move on, 3 rest, 4 strike, 5
//!   push, 6 grip, 7 take in, 8 release, 9 go to), its target (`t` and the thing's number, `c` and the animal's number, `w`
//!   water, `g` and the cell of a walk to a place, `-` none), the brain's reason code (need, kind, strength).
//! - `opt`: one for each option of that decision: seed, animal, day, minute, index, act, target, distance in cells
//!   (Chebyshev; blank with no target), within reach (1 when at most 1 cell away), from the world's truth the thing's
//!   material (`-` when the target is not a thing, `water` for water), whether a take-in on it now would bring energy
//!   (it is food by the world's `Truth`: no wider than the mouth, not above its reach, no contents, a material that gives
//!   energy, and the dry matter fits the gut) and how many kJ it would bring; then the brain's `explain`: source, total,
//!   trials, terms (`name=value;...`), all blank when the brain says nothing of that option.
//! - `res`: one for each decision, what came back: seed, animal, day, minute, minutes spent, kJ in, litres in, harm, cut
//!   short (1/0), an empty take-in (1/0: a take-in that brought no energy and no water), the class of the decision (0 not
//!   counted, else 1 to 6, or 7 for "offered, not chosen" of a mind with no `explain`), the best food in view (thing
//!   number and kJ).
//! - `tab`: at the end, one for each animal and five days (days 1 to 5, 6 to 10, ...): decisions, decisions counted, and the
//!   counts c1 c2 c3 c23 c4 c5 c6, and the acts that won in class 3 (and c23) as `act`+target letter:count.
//!
//! Food in view and not eaten. A decision counts when some thing the animal perceives would bring energy to a take-in now
//! (the world's `Truth`: `kj` above 0 and it fits the gut) and the choice was not a take-in that brought energy (known when
//! the act closes). The best such thing is the one with most kJ, the nearest (Chebyshev, then squared distance) on a tie,
//! then the lowest number. The class:
//! 1 not offered: no option of an act that works on it or walks to it (approach, strike, push, grip, take in; not retreat,
//!   not release) has it as its target;
//! 2 offered, valued at nothing: the brain explains and its option (the take-in on it when within reach, else the approach)
//!   has no explanation, source 0, or the lowest total of all the explained options;
//! 3 valued but outranked: the brain explains and the option is valued above that; the act that won is counted;
//! 4 chosen and cut short: the choice is an approach or take-in aimed at it, or a walk to a place within 1 cell of it, and
//!   the act was cut short;
//! 5 chosen, reached and empty: the choice is the take-in on it and no energy came;
//! 6 on the way: the choice is an approach to it, or a walk to a place within 1 cell of it, and was not cut short.
//! A mind with no `explain` has 2 and 3 in one class, 7 (shown as c23): offered, not chosen. A strike, push or grip aimed
//! at it, or any choice aimed at another thing, falls in 2, 3 or 7 as not chosen, with the act that won recorded.

use crate::boundary::{Choice, OptionWhy, Senses, Truth, Which};
use crate::mind::{act, Opt, Sensed, Target};
use crate::world::*;
use std::collections::BTreeMap;

#[derive(Clone, Copy, PartialEq)]
enum Rel {
    /// the choice is not aimed at the best food
    Not,
    /// a take-in on it
    TakeIn,
    /// an approach to it
    Approach,
    /// a walk to a place within 1 cell of it
    GoTo,
}

struct Dec {
    day: i64,
    head: String,
    opts: String,
    /// best food in view: (thing, kJ)
    best: Option<(u32, f64)>,
    offered: bool,
    explains: bool,
    /// the explanation of the best food's option says nothing or the lowest
    valued_nothing: bool,
    rel: Rel,
    chose_takein: bool,
    win: String,
    key: String,
    /// MEASURING only (H10): the target thing's id and material, and for a take-in on a thing the world's reason, at the
    /// decision; the food freed (set by `note_freed`) and where the target is at the end (set by `set_end`)
    h10: Option<(String, &'static str, &'static str)>,
    freed: Option<(usize, f64, String)>,
    end: Option<String>,
    /// MEASURING only (H11): (b) at the decision, set in `decided`; (a) the rule as the act ends, set by `set_end_rule`
    h11b: Option<String>,
    h11a: Option<String>,
    /// MEASURING only (H12): set in `decided`
    h12: Option<String>,
    /// MEASURING only (H13): set in `decided`
    h13: Option<String>,
}

#[derive(Default, Clone)]
struct Cnt {
    all: u32,
    counted: u32,
    c: [u32; 8],
    win: BTreeMap<String, u32>,
}

pub struct Rec {
    seed: u64,
    days: (i64, i64),
    pending: Vec<Option<Dec>>,
    text: String,
    tab: Vec<BTreeMap<i64, Cnt>>,
    /// MEASURING only (H4): the last day a `dsrc` row was written for each animal
    dsrc_day: Vec<i64>,
    /// MEASURING only (S13): per animal, after it chose a strike on a thing of a plant: the minute and the plant's fruit
    /// (and the struck thing); at its next decision those detached since that minute go into `dropped`
    watch: Vec<Option<(i64, Vec<u32>)>>,
    dropped: std::collections::BTreeSet<u32>,
    /// MEASURING only (H11): per animal, the thing its last decision chose to approach (none for any other choice)
    prev_app: Vec<Option<u32>>,
}

/// MEASURING only (S13): with FICKLE_S13=1 the decision print adds the `bry` row (with the strike-drop mark and the bite's
/// true harm), the `dsrc` rows, a `pos` row per decision, and at a rest with the gut under 0.25 a `s13r` row: the nearest
/// thing a take-in would get energy from with no harm and no opening act, and the nearest that needs one first
pub fn s13_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("FICKLE_S13").map_or(false, |v| v == "1"))
}

/// MEASURING only (H4): with FICKLE_H4=1 the decision print adds `tki` rows (per take-in option on a thing: the thing,
/// its guard, contents, the guard's what-if damage for this take-in, the Truth's harm) and a `dsrc` row at each animal's
/// first decision of a day (the world's booking of its damage by source so far); brain_a's explain adds the weight of
/// its damage part; the animals record writes each animal's booking at the end to stderr.
pub fn h4_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("FICKLE_H4").map_or(false, |v| v == "1"))
}

/// MEASURING only (H10): with FICKLE_H10=1 the decision print adds, after each `res` row, an `h10` row for the same
/// decision: the target thing's world id and material (at the decision), kJ and litres taken in, the food the act freed
/// (count, kJ, ids: of the food the thing held just before a strike, push or grip, what is on the map and not attached
/// just after, as Builder A's opening print counts it), the target's distance and place when the act ends and whether it
/// is then within 1 cell, and for a take-in on a thing that brought no energy and no water the world's reason at the
/// decision (as the `bry` row).
pub fn h10_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("FICKLE_H10").map_or(false, |v| v == "1"))
}

/// MEASURING only (H10): the food thing `id` holds, as Builder A's opening print (brain-a-open 9d1c3c9, `World::held_food`)
/// counts it: its contents (inside or under it) of a material that gives energy, in id order, and for the fixed stem of
/// a plant a strike can shake, that plant's fruit still hanging (attached, on the map) of such a material. Reads only.
pub fn held_food(w: &World, id: u32) -> Vec<u32> {
    let mut v = vec![];
    for t in w.things.iter() {
        if let crate::things::Place::Inside(p) | crate::things::Place::Under(p) = t.place {
            if p == id && w.tables.mats[t.mat].kj_dry > 0.0 {
                v.push(t.id);
            }
        }
    }
    v.sort();
    let t = &w.things[id as usize];
    if t.plant >= 0 && t.fixed && w.plants[t.plant as usize].shake > 0.0 {
        for &f in w.plants[t.plant as usize].fruit.iter() {
            let th = &w.things[f as usize];
            if th.attached && th.place == crate::things::Place::Ground && w.tables.mats[th.mat].kj_dry > 0.0 {
                v.push(f);
            }
        }
    }
    v
}

/// MEASURING only (H10): of `before` (from `held_food` just before the act), those on the map and not attached now:
/// (count, kJ, "id:material,..." or "-").
pub fn freed_of(w: &World, before: &[u32]) -> (usize, f64, String) {
    let freed: Vec<u32> = before.iter().cloned().filter(|&k| {
        let t = &w.things[k as usize];
        t.place == crate::things::Place::Ground && !t.attached
    }).collect();
    let kj: f64 = freed.iter().map(|&k| w.food_kj(k)).sum();
    let s: Vec<String> = freed.iter().map(|&k| format!("{}:{}", k, w.tables.mats[w.things[k as usize].mat].name)).collect();
    (freed.len(), kj, if s.is_empty() { "-".to_string() } else { s.join(",") })
}

/// MEASURING only (H10): where the act's target is as the act ends: Chebyshev cells from the animal, 1/0 within 1 cell,
/// and the thing's place (ground, held, inside, under, gone); for water the cell; '-' for no target. Reads only.
pub fn end_text(w: &World, ci: usize, t: Target) -> String {
    let c = &w.creatures[ci];
    match t {
        Target::Thing(id) => {
            let th = &w.things[id as usize];
            let pl = match th.place {
                crate::things::Place::Ground => "ground",
                crate::things::Place::Held(..) => "held",
                crate::things::Place::Inside(_) => "inside",
                crate::things::Place::Under(_) => "under",
                crate::things::Place::Gone => "gone",
            };
            let d = (th.x - c.x).abs().max((th.y - c.y).abs());
            format!("{}\t{}\t{}", d, (d <= 1) as u8, pl)
        }
        Target::Water(x, y) => {
            let d = (x - c.x).abs().max((y - c.y).abs());
            format!("{}\t{}\twater", d, (d <= 1) as u8)
        }
        Target::Creature(j) => {
            let o = &w.creatures[j];
            let d = (o.x - c.x).abs().max((o.y - c.y).abs());
            format!("{}\t{}\tanimal", d, (d <= 1) as u8)
        }
        _ => "-\t-\t-".to_string(),
    }
}

/// The world's take-in rules for animal `ci` on thing `id`, the first that holds, in the order of Builder B's bite rows
/// (push-on-a2 57bcc0c). Reads only.
fn takein_reason(w: &World, ci: usize, id: u32) -> &'static str {
    let c = &w.creatures[ci];
    let t = &w.things[id as usize];
    let m = &w.tables.mats[t.mat];
    let cheb = (t.x - c.x).abs().max((t.y - c.y).abs());
    match c.parts.iter().find(|p| p.lined) {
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
    }
}

/// MEASURING only (H11): with FICKLE_H11=1 the decision print adds, after each `h10` row, an `h11` row: (a) for a chosen
/// approach to a thing, the world's take-in rule for this animal on that thing as the approach ends (`end_rule`) and the
/// thing's height against the mouth's reach; (b) at the decision after a chosen approach to a thing, whether a take-in on
/// that thing is offered, its total and parts as the brain's `explain` gives them, the chosen option's, and when it is not
/// offered why, as the option list shows it.
pub fn h11_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("FICKLE_H11").map_or(false, |v| v == "1"))
}

/// MEASURING only (H12): with FICKLE_H12=1 the decision print adds, after each `h11` row, an `h12` row, all read from the
/// brain's own `explain` (no new reading in any brain): whether the choice was a random pick (`pick_rnd` 1; brain-a
/// gives it, with the chance `t_chance` and the chosen figure `ch_tot`, on its first offered option), the chosen option's
/// figure, the figure of the take-in on the thing the previous decision chose to approach when offered, how the two
/// compare (exactly), and the chosen figure's rank among every entry `explain` gives (offered options and, with
/// FICKLE_GOTO=1, the walks: every option brain-a valued), with the number of entries, how many equal it, and the highest.
pub fn h12_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("FICKLE_H12").map_or(false, |v| v == "1"))
}

/// MEASURING only (H13): with FICKLE_H13=1 brain-a's `explain` adds, on its first offered option, the body's reserve and
/// water readings as it values with them and, when the chosen act is a walk it made (not an offered option), the walk's
/// kind and what it holds for it (`h13_` terms); the decision print adds after each `h12` row an `h13` row with those and
/// the chosen walk's parts per minute as its explain entry gives them ('-' where explain says nothing).
pub fn h13_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("FICKLE_H13").map_or(false, |v| v == "1"))
}

/// MEASURING only (H11): the parts of a value as `explain` names them, in this order, after the total
const H11_PARTS: [&str; 12] = ["res", "wat", "dmg", "tired", "cold", "changed", "novel", "future", "disagree", "optimism", "look", "make"];

fn h11_block(e: Option<&OptionWhy>) -> String {
    match e {
        None => "-".to_string(),
        Some(e) => {
            let mut s = format!("{:.6}", e.total);
            for n in H11_PARTS.iter() {
                let v = e.terms.iter().find(|(k, _)| k == n).map_or(0.0, |(_, v)| *v);
                s.push_str(&format!(";{:.6}", v));
            }
            s
        }
    }
}

/// MEASURING only (H11): the world's take-in rule for animal `ci` on thing `t` now: first where the thing is when it is
/// not on the ground (gone, held, inside, under), else `takein_reason`; then the thing's height and the mouth's reach (m).
/// '-' for a target that is not a thing. Reads only.
pub fn end_rule(w: &World, ci: usize, t: Target) -> String {
    match t {
        Target::Thing(id) => {
            let th = &w.things[id as usize];
            let rule = match th.place {
                crate::things::Place::Ground => takein_reason(w, ci, id),
                crate::things::Place::Held(..) => "held",
                crate::things::Place::Inside(_) => "inside",
                crate::things::Place::Under(_) => "under",
                crate::things::Place::Gone => "gone",
            };
            let reach = w.creatures[ci].parts.iter().find(|p| p.lined).map_or("-".to_string(), |p| format!("{:.4}", p.reach(0.0)));
            format!("{}\t{:.4}\t{}", rule, th.height, reach)
        }
        _ => "-\t-\t-".to_string(),
    }
}

/// MEASURING only (S1-S4): with FICKLE_LOOK=1 brain-a's explain gives every offered option its target's look (`tlook`)
pub fn look_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("FICKLE_LOOK").map_or(false, |v| v == "1"))
}

/// MEASURING only (S11): with FICKLE_LOOK=1 and FICKLE_LH=1 brain-a's explain gives every approach on a thing the parts of
/// its look-ahead take-in's value and the record that guess reads
pub fn lh_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("FICKLE_LH").map_or(false, |v| v == "1"))
}

fn target_text(t: Target) -> String {
    match t {
        Target::Thing(id) => format!("t{}", id),
        Target::Creature(j) => format!("c{}", j),
        Target::Water(..) => "w".to_string(),
        Target::None | Target::Block(..) => "-".to_string(),
    }
}

fn cheb_to(w: &World, ci: usize, sensed: &[Sensed], t: Target) -> Option<i32> {
    match t {
        Target::None | Target::Block(..) => None,
        _ => {
            if let Some(s) = sensed.iter().find(|s| s.target == t) {
                return Some(s.cheb);
            }
            let c = &w.creatures[ci];
            match t {
                Target::Water(x, y) => Some((x - c.x).abs().max((y - c.y).abs())),
                _ => None,
            }
        }
    }
}

impl Rec {
    pub fn new(w: &World, days: (i64, i64)) -> Rec {
        let n = w.creatures.len();
        Rec { seed: w.seed, days, pending: (0..n).map(|_| None).collect(), text: String::new(), tab: (0..n).map(|_| BTreeMap::new()).collect(), dsrc_day: vec![0; n], watch: (0..n).map(|_| None).collect(), dropped: std::collections::BTreeSet::new(), prev_app: vec![None; n] }
    }

    /// Creature `ci` has chosen (`boundary::decide`, after the act is begun): read it all, change nothing.
    pub fn decided(&mut self, w: &World, ci: usize, s: &Senses, opts: &[Opt], choice: &Choice) {
        // MEASURING only (S13): the fruit a strike of this animal dropped, on every day (pieces eaten later count)
        if s13_on() {
            if let Some((t0, list)) = self.watch.get_mut(ci).and_then(|x| x.take()) {
                for f in list {
                    let th = &w.things[f as usize];
                    if !th.attached && th.moved >= t0 {
                        self.dropped.insert(f);
                    }
                }
            }
            if let Which::Option(i) = choice.which {
                if let (act::STRIKE, Target::Thing(id)) = (opts[i].act, opts[i].target) {
                    let t = &w.things[id as usize];
                    let mut list: Vec<u32> = vec![];
                    if t.attached {
                        list.push(id);
                    }
                    if t.plant >= 0 && (t.plant as usize) < w.plants.len() {
                        list.extend(w.plants[t.plant as usize].fruit.iter().copied());
                    }
                    if !list.is_empty() && ci < self.watch.len() {
                        self.watch[ci] = Some((w.tick, list));
                    }
                }
            }
        }
        // MEASURING only (H11): the thing the previous decision chose to approach, and this decision's, on every day
        let prev_app = if h11_on() || h12_on() {
            let now = match choice.which {
                Which::Option(i) => match (opts[i].act, opts[i].target) {
                    (act::APPROACH, Target::Thing(id)) => Some(id),
                    _ => None,
                },
                Which::GoTo(..) => None,
            };
            match self.prev_app.get_mut(ci) {
                Some(p) => std::mem::replace(p, now),
                None => None,
            }
        } else {
            None
        };
        let day = w.tick / DAY + 1;
        if day < self.days.0 || day > self.days.1 {
            return;
        }
        let c = &w.creatures[ci];
        let explain: Vec<OptionWhy> = c.brain.as_ref().map_or(vec![], |b| b.mind.explain());
        let sensed = crate::mind::sense(w, ci);
        let truth: Truth = crate::boundary::truth_of(w, ci, &sensed);
        let food_of = |t: Target| -> Option<crate::boundary::Food> {
            let i = sensed.iter().position(|s| s.target == t)?;
            truth.food.get(i).copied().flatten()
        };
        let brings = |t: Target| -> Option<f64> {
            food_of(t).filter(|f| f.kj > 0.0 && f.fits).map(|f| f.kj)
        };
        // the choice
        let (chosen, cact, ctarget, goto_cell) = match choice.which {
            Which::Option(i) => (i as i64, opts[i].act, opts[i].target, None),
            Which::GoTo(..) => (-1, act::GOTO, Target::None, c.goto_cell),
        };
        let ttext = match goto_cell {
            Some((x, y)) => format!("g{},{}", x, y),
            None => target_text(ctarget),
        };
        let mut head = format!("dec\t{}\t{}\t{}\t{}", self.seed, ci, day, w.tick % DAY);
        for k in 0..8 {
            match s.needs.get(k) {
                Some(v) => head.push_str(&format!("\t{:.4}", v)),
                None => head.push_str("\t-"),
            }
        }
        head.push_str(&format!("\t{:.4}\t{}\t{}\t{}\t{}", c.body.g / c.body.room(), opts.len(), chosen, cact, ttext));
        head.push_str(&format!("\t{}\t{}\t{:.4}\n", choice.cause.need.map_or("-".to_string(), |n| n.to_string()), choice.cause.kind, choice.cause.strength));
        // the options
        let mut lines = String::new();
        let at = format!("{}\t{}\t{}\t{}", self.seed, ci, day, w.tick % DAY);
        for (i, o) in opts.iter().enumerate() {
            let dist = cheb_to(w, ci, &sensed, o.target);
            let (mat, br, kj) = match o.target {
                Target::Thing(id) => {
                    let m = w.tables.mats[w.things[id as usize].mat].name;
                    match brings(o.target) {
                        Some(k) => (m, 1, k),
                        None => (m, 0, 0.0),
                    }
                }
                Target::Water(..) => ("water", 0, 0.0),
                _ => ("-", 0, 0.0),
            };
            lines.push_str(&format!(
                "opt\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                at,
                i,
                o.act,
                target_text(o.target),
                dist.map_or(String::new(), |d| d.to_string()),
                dist.map_or(String::new(), |d| if d <= 1 { "1".to_string() } else { "0".to_string() }),
                mat,
                br,
                format!("{:.3}", kj)
            ));
            match explain.iter().find(|e| e.option == i) {
                Some(e) => {
                    let terms: Vec<String> = e.terms.iter().map(|(n, v)| format!("{}={:.4}", n, v)).collect();
                    lines.push_str(&format!("\t{}\t{:.4}\t{}\t{}\n", e.source, e.total, e.trials, terms.join(";")));
                }
                None => lines.push_str("\t\t\t\t\n"),
            }
        }
        // MEASURING only (H3): a brain's entries past the offered options (brain_a's walks, with FICKLE_GOTO=1), as `gto`
        // rows: seed, animal, day, minute, index, total, trials, terms. None without that setting.
        // (with FICKLE_S13=1 only at a rest with the gut under 0.25, to keep the print small)
        let gto_here = !s13_on() || (cact == act::REST && c.body.g / c.body.room() < 0.25);
        for e in explain.iter().filter(|e| gto_here && e.option >= opts.len()) {
            let terms: Vec<String> = e.terms.iter().map(|(n, v)| format!("{}={:.4}", n, v)).collect();
            lines.push_str(&format!("gto\t{}\t{}\t{:.4}\t{}\t{}\n", at, e.option, e.total, e.trials, terms.join(";")));
        }
        if h4_on() {
            // tki: seed animal day minute index thing guard payload guard_whatif truth_harm material_harm_per_gram
            for (i, o) in opts.iter().enumerate() {
                if let (act::TAKEIN, Target::Thing(id)) = (o.act, o.target) {
                    let t = &w.things[id as usize];
                    let gw = if (o.part as usize) < c.parts.len() { crate::meet::guard_calc(&c.parts[o.part as usize], act::TAKEIN, 0.0, t).unwrap_or(0.0) } else { 0.0 };
                    let fh = food_of(o.target).map_or(-1.0, |f| f.harm);
                    lines.push_str(&format!("tki\t{}\t{}\t{}\t{:.4}\t{:.4}\t{:.6}\t{:.6}\t{:.6}\n", at, i, id, t.guard, t.payload, gw, fh, w.tables.mats[t.mat].harm));
                }
            }
        }
        if h4_on() || s13_on() {
            if self.dsrc_day[ci] != day {
                self.dsrc_day[ci] = day;
                let mut ks: Vec<(&&str, &f64)> = c.dmg_src.iter().collect();
                ks.sort_by(|a, b| a.0.cmp(b.0));
                let s: Vec<String> = ks.iter().map(|(k, v)| format!("{}={:.6}", k, v)).collect();
                lines.push_str(&format!("dsrc\t{}\t{:.6}\t{}\n", at, c.damage, s.join(";")));
            }
        }
        // MEASURING only (S10, FICKLE_LOOK=1): for a chosen take-in on a thing, the world's take-in rules at the decision,
        // the first that holds, in the order of Builder B's bite rows (push-on-a2 57bcc0c): bry seed animal day minute reason
        if look_on() || s13_on() {
            if let (act::TAKEIN, Target::Thing(id)) = (cact, ctarget) {
                let t = &w.things[id as usize];
                let m = &w.tables.mats[t.mat];
                // S13 (FICKLE_S13=1): after the reason, whether a strike dropped this thing (1/0) and the harm the world
                // books if it is taken in (harm per gram x grams, plus the later harm per kg of dry matter x dry matter)
                let s13x = if s13_on() {
                    let dm = t.weight * (1.0 - m.water);
                    format!("\t{}\t{:.6}", self.dropped.contains(&id) as u8, m.harm * t.weight * 1000.0 + m.late_harm * dm)
                } else {
                    String::new()
                };
                let reason = takein_reason(w, ci, id);
                lines.push_str(&format!("bry\t{}\t{}{}\n", at, reason, s13x));
            }
        }
        // MEASURING only (S13): pos seed animal day minute x y; and at a rest with the gut under 0.25, from the world's own
        // books: s13r seed animal day minute, then for the nearest thing a take-in would get energy from with no harm and
        // no opening act (within the mouth's reach and width, nothing inside, it fits the gut): thing material cells
        // in_sight trials (the mind's count for a take-in on that look within reach, -1 if it gives none); then for the
        // nearest that pays with no harm once opened: thing material(eaten) cells in_sight kind (hanging: attached above
        // reach; above: loose above reach; wide: wider than the mouth; inside: a thing's contents) guarded; '-' if none
        if s13_on() {
            lines.push_str(&format!("pos\t{}\t{}\t{}\n", at, c.x, c.y));
            if cact == act::REST && c.body.g / c.body.room() < 0.25 {
                if let Some(jaw) = c.parts.iter().find(|p| p.lined) {
                    let (reach, mw) = (jaw.reach(0.0), jaw.wid);
                    let room = c.body.room() - c.body.g;
                    let mats = &w.tables.mats;
                    let mut best_a: Option<(i32, i64, u32)> = None;
                    let mut best_b: Option<(i32, i64, u32, usize, &'static str)> = None;
                    for (i, t) in w.things.iter().enumerate() {
                        if t.place != crate::things::Place::Ground {
                            continue;
                        }
                        let (dx, dy) = (t.x - c.x, t.y - c.y);
                        let key = (dx.abs().max(dy.abs()), (dx as i64) * (dx as i64) + (dy as i64) * (dy as i64), i as u32);
                        let m = &mats[t.mat];
                        let dm = t.weight * (1.0 - m.water);
                        let pays = m.kj_dry > 0.0 && m.harm == 0.0 && m.late_harm == 0.0 && dm <= room;
                        if pays && t.payload <= 0.0 && t.height <= reach && t.wid <= mw {
                            if best_a.map_or(true, |b| key < b) {
                                best_a = Some(key);
                            }
                            continue;
                        }
                        let kind_mat: Option<(&'static str, usize)> = if t.payload > 0.0 {
                            match t.birth {
                                Some((proto, _)) if proto < w.protos.len() => {
                                    let pm = &mats[w.protos[proto].mat];
                                    if pm.kj_dry > 0.0 && pm.harm == 0.0 && pm.late_harm == 0.0 {
                                        Some(("inside", w.protos[proto].mat))
                                    } else {
                                        None
                                    }
                                }
                                _ => None,
                            }
                        } else if pays && t.height > reach {
                            Some((if t.attached { "hanging" } else { "above" }, t.mat))
                        } else if pays && t.wid > mw {
                            Some(("wide", t.mat))
                        } else {
                            None
                        };
                        if let Some((k, mi)) = kind_mat {
                            if best_b.map_or(true, |b| key < (b.0, b.1, b.2)) {
                                best_b = Some((key.0, key.1, key.2, mi, k));
                            }
                        }
                    }
                    let mut l = format!("s13r\t{}", at);
                    match best_a {
                        Some((d, _, id)) => {
                            let t = &w.things[id as usize];
                            let row = crate::boundary::thing_row(w, ci, id, 0, 0, false);
                            let tr = c.brain.as_ref().and_then(|b| b.mind.takein_trials(&row)).unwrap_or(-1.0);
                            let seen = sensed.iter().any(|s| s.target == Target::Thing(id));
                            l.push_str(&format!("\tt{}\t{}\t{}\t{}\t{}", id, mats[t.mat].name, d, seen as u8, tr));
                        }
                        None => l.push_str("\t-\t-\t-\t-\t-"),
                    }
                    match best_b {
                        Some((d, _, id, mi, k)) => {
                            let seen = sensed.iter().any(|s| s.target == Target::Thing(id));
                            l.push_str(&format!("\tt{}\t{}\t{}\t{}\t{}\t{}", id, mats[mi].name, d, seen as u8, k, (w.things[id as usize].guard > 0.0) as u8));
                        }
                        None => l.push_str("\t-\t-\t-\t-\t-\t-"),
                    }
                    l.push('\n');
                    lines.push_str(&l);
                }
            }
        }
        // every food in view
        let mut foods: Vec<(u32, f64, i32, i32)> = Vec::new();
        for s2 in sensed.iter() {
            if let Target::Thing(id) = s2.target {
                if let Some(kj) = brings(s2.target) {
                    foods.push((id, kj, s2.cheb, s2.dist2));
                }
            }
        }
        // most kJ, the nearest on a tie, then the lowest number
        let pick = |c: &[(u32, f64, i32, i32)]| -> Option<(u32, f64, i32, i32)> {
            let mut b: Option<(u32, f64, i32, i32)> = None;
            for f in c.iter() {
                let better = match b {
                    None => true,
                    Some((bid, bkj, bch, bd2)) => (f.1 > bkj) || (f.1 == bkj && ((f.2, f.3) < (bch, bd2) || ((f.2, f.3) == (bch, bd2) && f.0 < bid))),
                };
                if better {
                    b = Some(*f);
                }
            }
            b
        };
        // The lead's mend (LOG, 30 Nov): the food the decision is sorted by is the food the choice is aimed at, when it
        // is aimed at one (a take-in on it, an approach to it, a walk to within 1 cell of it); only otherwise the best
        // in view. An animal walking to the nearest food is on its way to food, not passing the richest one.
        let aimed: Vec<(u32, f64, i32, i32)> = match choice.which {
            Which::Option(i) => foods.iter().filter(|f| opts[i].target == Target::Thing(f.0) && matches!(opts[i].act, act::TAKEIN | act::APPROACH)).cloned().collect(),
            Which::GoTo(..) => match goto_cell {
                Some((gx, gy)) => foods
                    .iter()
                    .filter(|f| {
                        let t = &w.things[f.0 as usize];
                        (gx - t.x).abs().max((gy - t.y).abs()) <= 1
                    })
                    .cloned()
                    .collect(),
                None => Vec::new(),
            },
        };
        let best = pick(&aimed).or_else(|| pick(&foods));
        let mut offered = false;
        let mut rel = Rel::Not;
        let mut valued_nothing = false;
        if let Some((bid, _, _, _)) = best {
            let bt = Target::Thing(bid);
            let acts_on = |a: u8| matches!(a, act::APPROACH | act::STRIKE | act::PUSH | act::GRIP | act::TAKEIN);
            offered = opts.iter().any(|o| o.target == bt && acts_on(o.act));
            // its option: the take-in when there is one, else the approach
            let bopt = opts.iter().position(|o| o.target == bt && o.act == act::TAKEIN).or_else(|| opts.iter().position(|o| o.target == bt && o.act == act::APPROACH));
            if !explain.is_empty() {
                let min_total = explain.iter().filter(|e| e.option < opts.len()).map(|e| e.total).fold(f64::INFINITY, f64::min);
                valued_nothing = match bopt.and_then(|k| explain.iter().find(|e| e.option == k)) {
                    None => true,
                    Some(e) => e.source == 0 || e.total <= min_total,
                };
            }
            match choice.which {
                Which::Option(i) => {
                    if opts[i].target == bt {
                        if opts[i].act == act::TAKEIN {
                            rel = Rel::TakeIn;
                        } else if opts[i].act == act::APPROACH {
                            rel = Rel::Approach;
                        }
                    }
                }
                Which::GoTo(..) => {
                    if let Some((gx, gy)) = goto_cell {
                        let t = &w.things[bid as usize];
                        if (gx - t.x).abs().max((gy - t.y).abs()) <= 1 {
                            rel = Rel::GoTo;
                        }
                    }
                }
            }
        }
        // MEASURING only (H11, b): after a chosen approach to thing `id`: id, take-in on it offered (1/0), why not (as the
        // option list shows it, '-' when offered), its block (total;parts), the chosen option's block, the count of sensed
        // things within 1 cell (the list keeps at most the world's cap of them)
        let h11b = if h11_on() {
            Some(match prev_app {
                None => "-\t-\t-\t-\t-\t-".to_string(),
                Some(id) => {
                    let tk = opts.iter().position(|o| o.act == act::TAKEIN && o.target == Target::Thing(id));
                    let why = match tk {
                        Some(_) => "-",
                        None => {
                            let th = &w.things[id as usize];
                            if th.place != crate::things::Place::Ground {
                                match th.place {
                                    crate::things::Place::Held(..) => "held",
                                    crate::things::Place::Inside(_) => "inside",
                                    crate::things::Place::Under(_) => "under",
                                    _ => "gone",
                                }
                            } else if (th.x - c.x).abs().max((th.y - c.y).abs()) > 1 {
                                "beyond 1 cell"
                            } else if sensed.iter().any(|s2| s2.target == Target::Thing(id)) {
                                "sensed, no take-in option"
                            } else {
                                "within 1 cell, not sensed"
                            }
                        }
                    };
                    let tb = h11_block(tk.and_then(|k| explain.iter().find(|e| e.option == k)));
                    let cb = match choice.which {
                        Which::Option(i) => h11_block(explain.iter().find(|e| e.option == i)),
                        Which::GoTo(..) => h11_block(explain.iter().find(|e| e.option >= opts.len() && e.terms.iter().any(|(k, v)| k == "chosen" && *v == 1.0))),
                    };
                    let near = sensed.iter().filter(|s2| matches!(s2.target, Target::Thing(_)) && s2.cheb <= 1).count();
                    format!("{}\t{}\t{}\t{}\t{}\t{}", id, tk.is_some() as u8, why, tb, cb, near)
                }
            })
        } else {
            None
        };
        // MEASURING only (H12): pick_rnd t_chance ch_tot chosen_figure takein_figure takein_vs_chosen rank entries equal
        // highest ('-' where explain says nothing)
        let h12 = if h12_on() {
            let term = |e: Option<&OptionWhy>, n: &str| -> Option<f64> { e.and_then(|e| e.terms.iter().find(|(k, _)| k == n).map(|(_, v)| *v)) };
            let e0 = explain.iter().find(|e| e.option == 0);
            let f = |x: Option<f64>| x.map_or("-".to_string(), |v| format!("{:.9}", v));
            let ce = match choice.which {
                Which::Option(i) => explain.iter().find(|e| e.option == i),
                Which::GoTo(..) => explain.iter().find(|e| e.option >= opts.len() && e.terms.iter().any(|(k, v)| k == "chosen" && *v == 1.0)),
            };
            let cf = ce.map(|e| e.total);
            let tf = prev_app.and_then(|id| opts.iter().position(|o| o.act == act::TAKEIN && o.target == Target::Thing(id))).and_then(|k| explain.iter().find(|e| e.option == k)).map(|e| e.total);
            let cmp = match (tf, cf) {
                (Some(a), Some(b)) => if a > b { ">" } else if a == b { "=" } else { "<" },
                _ => "-",
            };
            let (rank, eq, hi) = match cf {
                Some(v) => (
                    (1 + explain.iter().filter(|e| e.total > v).count()).to_string(),
                    explain.iter().filter(|e| e.total == v).count().to_string(),
                    f(explain.iter().map(|e| e.total).fold(None, |m: Option<f64>, x| Some(m.map_or(x, |m| m.max(x))))),
                ),
                None => ("-".to_string(), "-".to_string(), "-".to_string()),
            };
            Some(format!(
                "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                term(e0, "pick_rnd").map_or("-".to_string(), |v| format!("{}", v)),
                f(term(e0, "t_chance")),
                f(term(e0, "ch_tot")),
                f(cf),
                f(tf),
                cmp,
                rank,
                explain.len(),
                eq,
                hi
            ))
        } else {
            None
        };
        // MEASURING only (H13): b_res b_wat, then for a chosen walk the brain made: walk_kind (place / front) f_dx f_dy
        // place_id place_n place_en place_wat place_wat_owed since_min rec_n rec_res rec_wat dist mins, the walk's entry's
        // nine parts per minute, guess optimism promise (per minute) and total; '-' where explain says nothing
        let h13 = if h13_on() {
            let e0 = explain.iter().find(|e| e.option == 0);
            let term = |e: Option<&OptionWhy>, n: &str| -> Option<f64> { e.and_then(|e| e.terms.iter().find(|(k, _)| k == n).map(|(_, v)| *v)) };
            let f = |x: Option<f64>| x.map_or("-".to_string(), |v| format!("{:.9}", v));
            let mut cols: Vec<String> = vec![f(term(e0, "h13_bres")), f(term(e0, "h13_bwat"))];
            let walk = matches!(choice.which, Which::GoTo(..)) && term(e0, "h13_front").is_some();
            if walk {
                let fr = term(e0, "h13_front") == Some(1.0);
                cols.push(if fr { "front" } else { "place" }.to_string());
                let i = |n: &str| term(e0, n).map_or("-".to_string(), |v| format!("{}", v as i64));
                cols.push(i("h13_fdx"));
                cols.push(i("h13_fdy"));
                cols.push(i("h13_pid"));
                for n in ["h13_pn", "h13_pen", "h13_pwat", "h13_pwatx", "h13_since", "h13_rn", "h13_rres", "h13_rwat", "h13_dist", "h13_mins"] {
                    cols.push(f(term(e0, n)));
                }
                let ce = explain.iter().find(|e| e.option >= opts.len() && e.terms.iter().any(|(k, v)| k == "chosen" && *v == 1.0));
                for n in ["res", "wat", "dmg", "tired", "cold", "changed", "novel", "future", "disagree"] {
                    cols.push(f(term(ce, n)));
                }
                cols.push(f(term(e0, "h13_v0")));
                cols.push(f(term(e0, "h13_op")));
                cols.push(f(term(e0, "h13_pr")));
                cols.push(f(ce.map(|e| e.total)));
            } else {
                cols.push(if matches!(choice.which, Which::GoTo(..)) { "?" } else { "-" }.to_string());
                for _ in 0..26 {
                    cols.push("-".to_string());
                }
            }
            Some(cols.join("\t"))
        } else {
            None
        };
        let key = match choice.which {
            Which::Option(_) => format!("{}{}", cact, match ctarget {
                Target::Thing(_) => "t",
                Target::Creature(_) => "c",
                Target::Water(..) => "w",
                _ => "",
            }),
            Which::GoTo(..) => "9".to_string(),
        };
        self.pending[ci] = Some(Dec {
            day,
            head,
            opts: lines,
            best: best.map(|b| (b.0, b.1)),
            offered,
            explains: !explain.is_empty(),
            valued_nothing,
            rel,
            chose_takein: cact == act::TAKEIN,
            win: key.clone(),
            key,
            h10: if h10_on() {
                Some(match ctarget {
                    Target::Thing(id) => (id.to_string(), w.tables.mats[w.things[id as usize].mat].name, if cact == act::TAKEIN { takein_reason(w, ci, id) } else { "-" }),
                    Target::Water(..) => ("w".to_string(), "water", "-"),
                    Target::Creature(j) => (format!("c{}", j), "-", "-"),
                    _ => ("-".to_string(), "-", "-"),
                })
            } else {
                None
            },
            freed: None,
            end: None,
            h11b,
            h11a: None,
            h12,
            h13,
        });
    }

    /// MEASURING only (H11, a): the take-in rule on the target as the act of creature `ci` ends (`end_rule`).
    pub fn set_end_rule(&mut self, ci: usize, s: String) {
        if let Some(Some(d)) = self.pending.get_mut(ci) {
            d.h11a = Some(s);
        }
    }

    /// MEASURING only (H10): the food the act of creature `ci` freed (`freed_of`), kept for its `h10` row.
    pub fn note_freed(&mut self, ci: usize, f: (usize, f64, String)) {
        if let Some(Some(d)) = self.pending.get_mut(ci) {
            // an act runs over several minutes: what each minute frees is added
            d.freed = Some(match d.freed.take() {
                None => f,
                Some((n, kj, ids)) if f.0 == 0 => (n, kj, ids),
                Some((0, kj, _)) => (f.0, kj + f.1, f.2),
                Some((n, kj, ids)) => (n + f.0, kj + f.1, format!("{},{}", ids, f.2)),
            });
        }
    }

    /// MEASURING only (H10): where the act's target is as the act of creature `ci` ends (`end_text`).
    pub fn set_end(&mut self, ci: usize, s: String) {
        if let Some(Some(d)) = self.pending.get_mut(ci) {
            d.end = Some(s);
        }
    }

    /// The act of creature `ci` has closed (`boundary::close`).
    pub fn closed(&mut self, ci: usize, op: &crate::boundary::OpenAct, minutes: i64) {
        let d = match self.pending.get_mut(ci).and_then(|p| p.take()) {
            Some(d) => d,
            None => return,
        };
        let counted = d.best.is_some() && !(d.chose_takein && op.energy_in > 0.0);
        let class: u8 = if !counted {
            0
        } else {
            match d.rel {
                Rel::TakeIn => 5,
                Rel::Approach | Rel::GoTo => {
                    if op.cut {
                        4
                    } else {
                        6
                    }
                }
                Rel::Not => {
                    if !d.offered {
                        1
                    } else if !d.explains {
                        7
                    } else if d.valued_nothing {
                        2
                    } else {
                        3
                    }
                }
            }
        };
        let empty = op.act == act::TAKEIN && op.energy_in == 0.0 && op.water_in == 0.0;
        let at: Vec<&str> = d.head.split('\t').collect();
        self.text.push_str(&d.head);
        self.text.push_str(&d.opts);
        self.text.push_str(&format!(
            "res\t{}\t{}\t{}\t{}\t{}\t{:.3}\t{:.4}\t{:.5}\t{}\t{}\t{}\t{}\n",
            at[1],
            at[2],
            at[3],
            at[4],
            minutes,
            op.energy_in,
            op.water_in,
            op.damage,
            op.cut as u8,
            empty as u8,
            class,
            d.best.map_or("-\t-".to_string(), |(id, kj)| format!("t{}\t{:.3}", id, kj))
        ));
        // MEASURING only (H10): h10 seed animal day minute act target_id material kJ_in litres_in freed_n freed_kJ
        // freed_ids end_cells end_within_reach end_place reason_if_empty
        if let Some((tid, mat, why)) = d.h10.as_ref() {
            let (fn_, fkj, fids) = d.freed.clone().unwrap_or((0, 0.0, "-".to_string()));
            let why = if op.act == act::TAKEIN && op.energy_in == 0.0 && op.water_in == 0.0 { *why } else { "-" };
            self.text.push_str(&format!(
                "h10\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.3}\t{:.4}\t{}\t{:.3}\t{}\t{}\t{}\n",
                at[1],
                at[2],
                at[3],
                at[4],
                op.act,
                tid,
                mat,
                op.energy_in,
                op.water_in,
                fn_,
                fkj,
                fids,
                d.end.clone().unwrap_or_else(|| "-\t-\t-".to_string()),
                why
            ));
        }
        // MEASURING only (H11): h11 seed animal day minute | a: end_rule height reach (approach to a thing only) | b:
        // prev_approach_id takein_offered why_not takein_block chosen_block things_within_1_sensed
        if let Some(b) = d.h11b.as_ref() {
            let a = if op.act == act::APPROACH { d.h11a.clone().unwrap_or_else(|| "-\t-\t-".to_string()) } else { "-\t-\t-".to_string() };
            self.text.push_str(&format!("h11\t{}\t{}\t{}\t{}\t{}\t{}\n", at[1], at[2], at[3], at[4], a, b));
        }
        if let Some(h) = d.h12.as_ref() {
            self.text.push_str(&format!("h12\t{}\t{}\t{}\t{}\t{}\n", at[1], at[2], at[3], at[4], h));
        }
        if let Some(h) = d.h13.as_ref() {
            self.text.push_str(&format!("h13\t{}\t{}\t{}\t{}\t{}\n", at[1], at[2], at[3], at[4], h));
        }
        let k = (d.day - 1) / 5;
        let e = self.tab[ci].entry(k).or_default();
        e.all += 1;
        if class > 0 {
            e.counted += 1;
            e.c[class as usize] += 1;
            if class == 3 || class == 7 {
                *e.win.entry(d.win.clone()).or_insert(0) += 1;
            }
        }
        let _ = d.key;
    }

    /// The run is over (after `World::finish`): this world's rows, then its table.
    pub fn finish(self) -> String {
        let mut s = self.text;
        for (ci, t) in self.tab.iter().enumerate() {
            for (k, e) in t.iter() {
                let win: Vec<String> = e.win.iter().map(|(a, n)| format!("{}:{}", a, n)).collect();
                s.push_str(&format!(
                    "tab\t{}\t{}\td{}-{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                    self.seed,
                    ci,
                    k * 5 + 1,
                    k * 5 + 5,
                    e.all,
                    e.counted,
                    e.c[1],
                    e.c[2],
                    e.c[3],
                    e.c[7],
                    e.c[4],
                    e.c[5],
                    e.c[6],
                    win.join(";")
                ));
            }
        }
        s
    }
}

/// The file's header lines.
pub fn header() -> String {
    let mut s = String::new();
    s.push_str("# dec\tseed\tanimal\tday\tminute\tr0..r7\tgut\toptions\tchosen\tact\ttarget\tcause_need\tcause_kind\tcause_strength\n");
    s.push_str("# opt\tseed\tanimal\tday\tminute\tindex\tact\ttarget\tdist\twithin_reach\tmaterial\tbrings_energy\tkJ\tsource\ttotal\ttrials\tterms\n");
    s.push_str("# res\tseed\tanimal\tday\tminute\tminutes\tkJ_in\tlitres_in\tharm\tcut_short\tempty_takein\tclass\tbest_food\tbest_kJ\n");
    s.push_str("# tab\tseed\tanimal\tdays\tdecisions\tcounted\tc1\tc2\tc3\tc23\tc4\tc5\tc6\twinners\n");
    if h10_on() {
        s.push_str("# h10\tseed\tanimal\tday\tminute\tact\ttarget_id\tmaterial\tkJ_in\tlitres_in\tfreed_n\tfreed_kJ\tfreed_ids\tend_cells\tend_within_reach\tend_place\treason_if_empty\n");
    }
    if h11_on() {
        s.push_str("# h11\tseed\tanimal\tday\tminute\tend_rule\tend_height\tend_reach\tprev_approach_id\ttakein_offered\twhy_not\ttakein_block\tchosen_block\tthings_within_1_sensed\n");
    }
    if h12_on() {
        s.push_str("# h12\tseed\tanimal\tday\tminute\tpick_rnd\tt_chance\tch_tot\tchosen_figure\ttakein_figure\ttakein_vs_chosen\trank\tentries\tequal\thighest\n");
    }
    if h13_on() {
        s.push_str("# h13\tseed\tanimal\tday\tminute\tb_res\tb_wat\twalk_kind\tf_dx\tf_dy\tplace_id\tplace_n\tplace_en\tplace_wat\tplace_wat_owed\tsince_min\trec_n\trec_res\trec_wat\tdist\tmins\tg_res\tg_wat\tg_dmg\tg_tired\tg_cold\tg_changed\tg_novel\tg_future\tg_disagree\tguess\toptimism\tpromise\ttotal\n");
    }
    s
}

/// The kit's row: the print agrees with itself (every decision has its options and its result; the table adds up), and
/// asking for it leaves the judge's text and the per-animal rows as they were.
pub fn check() -> (bool, String) {
    let e = crate::situations::E15::all();
    let (lo, hi, days) = (11u64, 12u64, 6i64);
    let mo0 = crate::judge::Meas { animals: true, ..Default::default() };
    let (t0, _, _, r0) = crate::judge::judge_a_c_full("grazer", "none", lo, hi, 2, true, true, days, 3, true, false, e, &crate::judge::A_MARKS, mo0, &[]);
    let mo1 = crate::judge::Meas { animals: true, decisions: Some((1, 20)), ..Default::default() };
    let (t1, _, _, r1, d1) = crate::judge::judge_a_c_all("grazer", "none", lo, hi, 2, true, true, days, 3, true, false, e, &crate::judge::A_MARKS, mo1, &[]);
    let same = t0 == t1 && r0 == r1;
    let (mut ndec, mut nres, mut nopt_ok, mut bad) = (0u64, 0u64, true, 0u64);
    let mut want_opts = 0u64;
    let mut have_opts = 0u64;
    let (mut counted_res, mut counted_tab) = (0u64, 0u64);
    let mut cls = [0u64; 8];
    let mut tab_cls = [0u64; 8];
    for l in d1.lines() {
        let f: Vec<&str> = l.split('\t').collect();
        match f[0] {
            "dec" => {
                if f.len() != 21 {
                    bad += 1;
                }
                ndec += 1;
                want_opts += f[14].parse::<u64>().unwrap_or(0);
            }
            "opt" => have_opts += 1,
            "res" => {
                nres += 1;
                let c: usize = f[11].parse().unwrap_or(0);
                if c > 7 {
                    bad += 1;
                } else {
                    cls[c] += 1;
                    if c > 0 {
                        counted_res += 1;
                    }
                }
            }
            "tab" => {
                counted_tab += f[5].parse::<u64>().unwrap_or(0);
                for (j, k) in [6usize, 7, 8, 9, 10, 11, 12].iter().enumerate() {
                    let n: u64 = f[*k].parse().unwrap_or(0);
                    let c = [1usize, 2, 3, 7, 4, 5, 6][j];
                    tab_cls[c] += n;
                }
            }
            _ => {}
        }
    }
    if want_opts != have_opts {
        nopt_ok = false;
    }
    let tab_ok = counted_res == counted_tab && (1..8).all(|c| cls[c] == tab_cls[c]);
    (same && ndec > 0 && ndec == nres && nopt_ok && tab_ok && bad == 0, format!("text and per-animal rows equal with it on {}, decisions {} and results {}, option rows {} of {}, table adds up {} ({} counted), bad rows {}", same, ndec, nres, have_opts, want_opts, tab_ok, counted_res, bad))
}
