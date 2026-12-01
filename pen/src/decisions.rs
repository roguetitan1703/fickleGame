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
//!   material (`-` when the target is not a thing, `water` for water, `held:` and the material for a release with no
//!   target), whether a take-in on it now would bring energy
//!   (it is food by the world's `Truth`: no wider than the mouth, not above its reach, no contents, a material that gives
//!   energy, and the dry matter fits the gut) and how many kJ it would bring; then the brain's `explain`: source, total,
//!   trials, terms (`name=value;...`), all blank when the brain says nothing of that option.
//! - `res`: one for each decision, what came back: seed, animal, day, minute, minutes spent, kJ in, litres in, harm, cut
//!   short (1/0), an empty take-in (1/0: a take-in that brought no energy and no water), the class of the decision (0 not
//!   counted, else 1 to 6, or 7 for "offered, not chosen" of a mind with no `explain`), the best food in view (thing
//!   number and kJ), and (H2b) whether the act changed its target and whether it lifted or moved it (1/0). The `dec` row
//!   ends (H2b) with how many things within 1 cell would bring energy now and did not at the animal's last printed
//!   decision.
//! - `tab`: at the end, one for each animal and five days (days 1 to 5, 6 to 10, ...): decisions, decisions counted, and the
//!   counts c1 c2 c3 c23 c4 c5 c6, and the acts that won in class 3 (and c23) as `act`+target letter:count.
//! - `k4` (MEASURING only, FICKLE_K4=1, in place of `dec`, `opt` and `res`): one row for each decision when its act
//!   closes: seed, animal, day, minute, act, target, the target's material, whether it is food (`b` a take-in on it now
//!   would bring energy, as `opt` says; `f` not that, and its material gives energy; `n` else, and for any other target),
//!   the damage reading at the decision, the brain's random-pick mark (`pick_rnd` of its explain, `-` when not given), the
//!   chosen option's total, the highest total of the other offered options and of the best walks to a place and to a block
//!   (for a chosen walk: of the offered options), the damage it carries at the decision, the world's booking of damage to
//!   it by source since its last printed close (or the start; `src=amount;...`, `-` when none), the minutes the act ran,
//!   its damage as the act booked it, the world's booking by source from the decision to the close, and the damage it
//!   carries and whether it is alive at the close.
//! - `ht` (MEASURING only, FICKLE_HT=1, beside the other rows): one row for each chosen take-in on a thing that can book
//!   damage when taken in (its material does harm now `h` or later `l`, or the thing is guarded `g`): the decision (the
//!   running numbers of such take-ins of this material and of this thing by this animal, the K4 fields, the best other
//!   option's total, act and material, the readings of reserve, water and damage), the brain's key and record before the
//!   decision and its guesses (from the brain's `explain` of the chosen option: `key_*`, `ht_*`, `g_*`, `sh_n` and the
//!   parts of the sum), the close (minutes, the act's damage, kJ in, the world's booking by source, damage and alive), and
//!   what the brain wrote to the record from this act (`hw_*` on the first option of the animal's next decision, and
//!   when; `-` when it died or the run ended first). The header line names the columns.
//! - `st` (MEASURING only, FICKLE_HT=1): one row for each chosen strike on a thing, written at its close: the decision
//!   (food mark as `k4`, the part and what it holds, the brain's key, record before and guesses from its `explain`, the
//!   totals, readings and parts of the sum), the close (the act's damage, the booking by source, damage, alive) and what
//!   the meeting rules reported of the thing struck (`meet::strike`: gave way, changed, share, depth in and back, text).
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
    /// MEASURING only (FICKLE_K4=1): the `k4` row up to the minutes, and the animal's booking of damage by source at the
    /// decision
    k4: Option<(String, BTreeMap<&'static str, f64>)>,
    /// MEASURING only (FICKLE_HT=1): the `ht` row's decision part and the booking of damage by source at the decision
    ht: Option<(String, BTreeMap<&'static str, f64>)>,
    /// MEASURING only (FICKLE_HT=1): the `st` row's decision part and the booking of damage by source at the decision
    st: Option<(String, BTreeMap<&'static str, f64>)>,
}

/// MEASURING only: FICKLE_HT=1 writes `ht` rows, one for each chosen take-in on a thing that can book damage when
/// taken in (read once; goes with FICKLE_K4=1).
pub fn ht_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("FICKLE_HT").map_or(false, |v| v == "1"))
}

/// MEASURING only: FICKLE_K4=1 writes `k4` rows in place of `dec`, `opt` and `res` (read once).
pub fn k4_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("FICKLE_K4").map_or(false, |v| v == "1"))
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
    /// H2b (a reading): per animal, the things in view that would bring energy at its last printed decision
    prev_food: Vec<Option<Vec<u32>>>,
    /// MEASURING only (FICKLE_K4=1): per animal, its booking of damage by source at its last printed close
    k4_last: Vec<BTreeMap<&'static str, f64>>,
    /// MEASURING only (FICKLE_HT=1): per animal, an `ht` row closed and waiting for what the brain wrote (read at its next
    /// decision); the running numbers of take-ins by (animal, material) and (animal, thing)
    ht_wait: Vec<Option<String>>,
    ht_nmat: BTreeMap<(usize, &'static str), u32>,
    ht_nid: BTreeMap<(usize, u32), u32>,
}

/// MEASURING only (FICKLE_HT=1): a term of an explanation, `-` when not given (and when the brain marked it not written)
fn term_txt(e: Option<&OptionWhy>, n: &str) -> String {
    match e.and_then(|e| e.terms.iter().find(|t| t.0 == n)) {
        Some(t) if t.1 > -1.0e17 => format!("{}", t.1),
        _ => "-".to_string(),
    }
}

/// MEASURING only (FICKLE_HT=1): the parts of the sum, 0 when the explanation leaves a part out (it drops zeros)
fn why_txt(e: Option<&OptionWhy>) -> String {
    const N: [&str; 12] = ["res", "wat", "dmg", "tired", "cold", "changed", "novel", "future", "disagree", "optimism", "look", "make"];
    match e {
        Some(e) => N.iter().map(|n| e.terms.iter().find(|t| t.0 == *n).map_or("0".to_string(), |t| format!("{}", t.1))).collect::<Vec<_>>().join("\t"),
        None => vec!["-"; 12].join("\t"),
    }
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
        Rec { seed: w.seed, days, pending: (0..n).map(|_| None).collect(), text: String::new(), tab: (0..n).map(|_| BTreeMap::new()).collect(), prev_food: (0..n).map(|_| None).collect(), k4_last: (0..n).map(|_| BTreeMap::new()).collect(), ht_wait: (0..n).map(|_| None).collect(), ht_nmat: BTreeMap::new(), ht_nid: BTreeMap::new() }
    }

    /// Creature `ci` has chosen (`boundary::decide`, after the act is begun): read it all, change nothing.
    pub fn decided(&mut self, w: &World, ci: usize, s: &Senses, opts: &[Opt], choice: &Choice) {
        let day = w.tick / DAY + 1;
        // MEASURING only (FICKLE_HT=1): a closed `ht` row of this animal gets what the brain wrote to the take-in's record,
        // which the brain prints on the first option of this, the animal's next decision (printed days or not)
        if ht_on() {
            if let Some(row) = self.ht_wait.get_mut(ci).and_then(|r| r.take()) {
                let ex: Vec<OptionWhy> = w.creatures[ci].brain.as_ref().map_or(vec![], |b| b.mind.explain());
                let e0 = ex.iter().find(|e| e.option == 0);
                let hw: Vec<String> = ["hw_look", "hw_nb", "hw_n", "hw_cut", "hw_yd_u", "hw_ydmg_u", "hw_yres_u", "hw_ywat_u", "hw_mdmg_u", "hw_mres_u", "hw_tdf_u", "hw_mfdmg_u"].iter().map(|n| term_txt(e0, n)).collect();
                self.text.push_str(&format!("{}\t{}:{}\t{}\n", row, day, w.tick % DAY, hw.join("\t")));
            }
        }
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
                    let m = w.tables.mats[w.things[id as usize].mat].name.to_string();
                    match brings(o.target) {
                        Some(k) => (m, 1, k),
                        None => (m, 0, 0.0),
                    }
                }
                Target::Water(..) => ("water".to_string(), 0, 0.0),
                // H2b (a reading): a release with no target names what the part holds, as `held:` and its material
                Target::None if o.act == act::RELEASE => match c.held.get(o.part as usize).copied().flatten() {
                    Some(id) => (format!("held:{}", w.tables.mats[w.things[id as usize].mat].name), 0, 0.0),
                    None => ("-".to_string(), 0, 0.0),
                },
                _ => ("-".to_string(), 0, 0.0),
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
        // H2b (a reading): how many things within 1 cell would bring energy now and did not at this animal's last printed
        // decision (`-` at its first)
        let newfood = match &self.prev_food[ci] {
            Some(pf) => foods.iter().filter(|f| f.2 <= 1 && !pf.contains(&f.0)).count().to_string(),
            None => "-".to_string(),
        };
        self.prev_food[ci] = Some(foods.iter().map(|f| f.0).collect());
        head.pop();
        head.push_str(&format!("\t{}\n", newfood));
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
                let min_total = explain.iter().map(|e| e.total).fold(f64::INFINITY, f64::min);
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
        let key = match choice.which {
            Which::Option(_) => format!("{}{}", cact, match ctarget {
                Target::Thing(_) => "t",
                Target::Creature(_) => "c",
                Target::Water(..) => "w",
                _ => "",
            }),
            Which::GoTo(..) => "9".to_string(),
        };
        // MEASURING only (FICKLE_K4=1): the compact row and the booking of damage at the decision
        let k4 = if k4_on() {
            let o0: Option<&OptionWhy> = explain.iter().find(|e| e.option == 0);
            let term = |n: &str| -> Option<f64> { o0.and_then(|e| e.terms.iter().find(|t| t.0 == n).map(|t| t.1)) };
            let (cmat, cbr) = match ctarget {
                Target::Thing(id) if chosen >= 0 => {
                    let m = &w.tables.mats[w.things[id as usize].mat];
                    (m.name.to_string(), if brings(ctarget).is_some() { 'b' } else if m.kj_dry > 0.0 { 'f' } else { 'n' })
                }
                Target::Water(..) => ("water".to_string(), 'n'),
                _ => ("-".to_string(), 'n'),
            };
            let ctot = if chosen >= 0 { explain.iter().find(|e| e.option == chosen as usize).map(|e| e.total) } else { term("ch_tot") };
            let mut best_other: Option<f64> = None;
            for e in explain.iter() {
                if e.option as i64 != chosen {
                    best_other = Some(best_other.map_or(e.total, |b: f64| b.max(e.total)));
                }
            }
            if chosen >= 0 {
                for n in ["wp_tot", "wb_tot"] {
                    if let Some(v) = term(n) {
                        best_other = Some(best_other.map_or(v, |b: f64| b.max(v)));
                    }
                }
            }
            let f = |v: Option<f64>| v.map_or("-".to_string(), |x| format!("{:.6}", x));
            let row = format!(
                "k4\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                self.seed,
                ci,
                day,
                w.tick % DAY,
                cact,
                ttext,
                cmat,
                cbr,
                s.needs.get(2).map_or("-".to_string(), |v| format!("{:.7}", v)),
                term("pick_rnd").map_or("-".to_string(), |v| format!("{}", v as i64)),
                f(ctot),
                f(best_other)
            );
            // the booking since this animal's last close (or since the start), and the damage it carries now
            let mut gap: Vec<String> = Vec::new();
            for (src, v1) in c.dmg_src.iter() {
                let dv = v1 - self.k4_last[ci].get(src).copied().unwrap_or(0.0);
                if dv != 0.0 {
                    gap.push(format!("{}={:.9}", src, dv));
                }
            }
            let row = format!("{}\t{:.9}\t{}", row, c.damage, if gap.is_empty() { "-".to_string() } else { gap.join(";") });
            Some((row, c.dmg_src.clone()))
        } else {
            None
        };
        // MEASURING only (FICKLE_HT=1): a chosen take-in on a thing that can book damage when taken in: its material does
        // harm now or later, or the thing is guarded (a guard and contents)
        let ht = match ctarget {
            Target::Thing(id) if ht_on() && chosen >= 0 && cact == act::TAKEIN => {
                let th = &w.things[id as usize];
                let m = &w.tables.mats[th.mat];
                let why = format!("{}{}{}", if m.harm > 0.0 { "h" } else { "" }, if m.late_harm > 0.0 { "l" } else { "" }, if th.guard > 0.0 && th.payload > 0.0 { "g" } else { "" });
                if why.is_empty() {
                    None
                } else {
                    let nm = self.ht_nmat.entry((ci, m.name)).or_insert(0);
                    *nm += 1;
                    let nm = *nm;
                    let ni = self.ht_nid.entry((ci, id)).or_insert(0);
                    *ni += 1;
                    let ni = *ni;
                    let ec = explain.iter().find(|e| e.option == chosen as usize);
                    let e0 = explain.iter().find(|e| e.option == 0);
                    let t0 = |n: &str| -> Option<f64> { e0.and_then(|e| e.terms.iter().find(|t| t.0 == n).map(|t| t.1)) };
                    // the best other: the highest total among the other offered options, then the best walks to a place
                    // and to a block (act 9, `place` / `block`)
                    let mut bo: Option<(f64, String, String)> = None;
                    for e in explain.iter() {
                        if e.option as i64 != chosen && bo.as_ref().map_or(true, |b| e.total > b.0) {
                            let o = &opts[e.option];
                            let mat = match o.target {
                                Target::Thing(j) => w.tables.mats[w.things[j as usize].mat].name.to_string(),
                                Target::Water(..) => "water".to_string(),
                                Target::Creature(j) => format!("animal{}", j),
                                _ => "-".to_string(),
                            };
                            bo = Some((e.total, o.act.to_string(), mat));
                        }
                    }
                    for (n, lab) in [("wp_tot", "place"), ("wb_tot", "block")] {
                        if let Some(v) = t0(n) {
                            if bo.as_ref().map_or(true, |b| v > b.0) {
                                bo = Some((v, act::GOTO.to_string(), lab.to_string()));
                            }
                        }
                    }
                    let r = |k: usize| s.needs.get(k).map_or("-".to_string(), |v| format!("{:.7}", v));
                    let mut row = format!(
                        "ht\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.9}",
                        self.seed,
                        ci,
                        day,
                        w.tick % DAY,
                        id,
                        m.name,
                        why,
                        nm,
                        ni,
                        t0("pick_rnd").map_or("-".to_string(), |v| format!("{}", v as i64)),
                        ec.map_or("-".to_string(), |e| format!("{:.6}", e.total)),
                        bo.as_ref().map_or("-".to_string(), |b| format!("{:.6}", b.0)),
                        bo.as_ref().map_or("-".to_string(), |b| b.1.clone()),
                        bo.as_ref().map_or("-".to_string(), |b| b.2.clone()),
                        r(0),
                        r(1),
                        r(2),
                        c.damage
                    );
                    for n in ["key_look", "ht_hlook", "ht_act", "key_part", "key_reach", "hard", "ht_rn", "ht_rmd_u", "ht_rmr_u", "ht_rmw_u", "g_dmgf_u", "g_resf_u", "sh_n", "g_dmgs_u", "g_ress_u", "ht_ts", "ht_gd", "ht_spd_u", "g_dmg_u", "g_res_u", "g_wat_u", "ht_fdmg_u", "ht_wid_u", "g_dmgw_u"] {
                        row.push('\t');
                        row.push_str(&term_txt(ec, n));
                    }
                    row.push('\t');
                    row.push_str(&why_txt(ec));
                    row.push('\t');
                    row.push_str(&term_txt(ec, "k6_div"));
                    Some((row, c.dmg_src.clone()))
                }
            }
            _ => None,
        };
        // MEASURING only (FICKLE_HT=1): a chosen strike on a thing, the `st` row's decision part
        let st = match ctarget {
            Target::Thing(id) if ht_on() && chosen >= 0 && cact == act::STRIKE => {
                let o = &opts[chosen as usize];
                let th = &w.things[id as usize];
                let m = &w.tables.mats[th.mat];
                let food = if brings(ctarget).is_some() { 'b' } else if m.kj_dry > 0.0 { 'f' } else { 'n' };
                let (pname, held) = match c.parts.get(o.part as usize) {
                    Some(p) => (p.name.to_string(), match c.held.get(o.part as usize).copied().flatten() {
                        Some(h) => w.tables.mats[w.things[h as usize].mat].name.to_string(),
                        None => "-".to_string(),
                    }),
                    None => ("-".to_string(), "-".to_string()),
                };
                let ec = explain.iter().find(|e| e.option == chosen as usize);
                let e0 = explain.iter().find(|e| e.option == 0);
                let t0 = |n: &str| -> Option<f64> { e0.and_then(|e| e.terms.iter().find(|t| t.0 == n).map(|t| t.1)) };
                let mut bo: Option<(f64, String, String)> = None;
                for e in explain.iter() {
                    if e.option as i64 != chosen && bo.as_ref().map_or(true, |b| e.total > b.0) {
                        let oo = &opts[e.option];
                        let mat = match oo.target {
                            Target::Thing(j) => w.tables.mats[w.things[j as usize].mat].name.to_string(),
                            Target::Water(..) => "water".to_string(),
                            Target::Creature(j) => format!("animal{}", j),
                            _ => "-".to_string(),
                        };
                        bo = Some((e.total, oo.act.to_string(), mat));
                    }
                }
                for (n, lab) in [("wp_tot", "place"), ("wb_tot", "block")] {
                    if let Some(v) = t0(n) {
                        if bo.as_ref().map_or(true, |b| v > b.0) {
                            bo = Some((v, act::GOTO.to_string(), lab.to_string()));
                        }
                    }
                }
                let r = |k: usize| s.needs.get(k).map_or("-".to_string(), |v| format!("{:.7}", v));
                let mut row = format!(
                    "st\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                    self.seed,
                    ci,
                    day,
                    w.tick % DAY,
                    id,
                    m.name,
                    food,
                    t0("pick_rnd").map_or("-".to_string(), |v| format!("{}", v as i64)),
                    o.part,
                    pname,
                    held
                );
                for n in ["key_look", "key_hlook", "key_part", "key_reach", "t_hard", "ht_rn", "ht_rmd_u", "ht_rmr_u", "w_df_u", "sh_n", "w_ds_u", "ht_ts", "ht_spd_u", "g_dmg_u", "w_dwide_u"] {
                    row.push('\t');
                    row.push_str(&term_txt(ec, n));
                }
                row.push_str(&format!(
                    "\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.9}\t",
                    ec.map_or("-".to_string(), |e| format!("{:.6}", e.total)),
                    bo.as_ref().map_or("-".to_string(), |b| format!("{:.6}", b.0)),
                    bo.as_ref().map_or("-".to_string(), |b| b.1.clone()),
                    bo.as_ref().map_or("-".to_string(), |b| b.2.clone()),
                    r(0),
                    r(1),
                    r(2),
                    c.damage
                ));
                row.push_str(&why_txt(ec));
                row.push('\t');
                row.push_str(&term_txt(ec, "k6_div"));
                Some((row, c.dmg_src.clone()))
            }
            _ => None,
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
            k4,
            ht,
            st,
        });
    }

    /// The act of creature `ci` has closed (`boundary::close`).
    /// `cr` is the animal now (read for the MEASURING `k4` row only: its booking of damage by source and its damage).
    pub fn closed(&mut self, ci: usize, op: &crate::boundary::OpenAct, minutes: i64, cr: &Creature) {
        let d = match self.pending.get_mut(ci).and_then(|p| p.take()) {
            Some(d) => d,
            None => return,
        };
        if let Some((row, ds0)) = &d.k4 {
            let ds1 = &cr.dmg_src;
            let mut parts: Vec<String> = Vec::new();
            for (src, v1) in ds1.iter() {
                let dv = v1 - ds0.get(src).copied().unwrap_or(0.0);
                if dv != 0.0 {
                    parts.push(format!("{}={:.9}", src, dv));
                }
            }
            self.text.push_str(&format!("{}\t{}\t{:.9}\t{}\t{:.9}\t{}\n", row, minutes, op.damage, if parts.is_empty() { "-".to_string() } else { parts.join(";") }, cr.damage, cr.alive as u8));
            self.k4_last[ci] = ds1.clone();
        }
        // MEASURING only (FICKLE_HT=1): the `st` row's close part, with what the meeting rules said of the thing struck
        if let Some((row, ds0)) = &d.st {
            let mut parts: Vec<String> = Vec::new();
            for (src, v1) in cr.dmg_src.iter() {
                let dv = v1 - ds0.get(src).copied().unwrap_or(0.0);
                if dv != 0.0 {
                    parts.push(format!("{}={:.9}", src, dv));
                }
            }
            self.text.push_str(&format!(
                "{}\t{}\t{:.9}\t{}\t{:.9}\t{}\t{}\t{}\t{}\t{:.9}\t{:.9}\t{}\n",
                row,
                minutes,
                op.damage,
                if parts.is_empty() { "-".to_string() } else { parts.join(";") },
                cr.damage,
                cr.alive as u8,
                op.m_broke as u8,
                op.m_changed as u8,
                op.share.map_or("-".to_string(), |v| format!("{:.6}", v)),
                op.m_depth,
                op.m_back,
                if op.m_text.is_empty() { "-".to_string() } else { op.m_text.replace('\t', " ") }
            ));
        }
        // MEASURING only (FICKLE_HT=1): the close part; the row waits for what the brain writes at the animal's next
        // decision (written now, with `-`, when it is dead)
        if let Some((row, ds0)) = &d.ht {
            let mut parts: Vec<String> = Vec::new();
            for (src, v1) in cr.dmg_src.iter() {
                let dv = v1 - ds0.get(src).copied().unwrap_or(0.0);
                if dv != 0.0 {
                    parts.push(format!("{}={:.9}", src, dv));
                }
            }
            let full = format!("{}\t{}\t{:.9}\t{:.3}\t{}\t{:.9}\t{}", row, minutes, op.damage, op.energy_in, if parts.is_empty() { "-".to_string() } else { parts.join(";") }, cr.damage, cr.alive as u8);
            if cr.alive {
                self.ht_wait[ci] = Some(full);
            } else {
                self.text.push_str(&format!("{}\t-{}\n", full, "\t-".repeat(12)));
            }
        }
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
        if d.k4.is_none() {
        self.text.push_str(&d.head);
        self.text.push_str(&d.opts);
        self.text.push_str(&format!(
            "res\t{}\t{}\t{}\t{}\t{}\t{:.3}\t{:.4}\t{:.5}\t{}\t{}\t{}\t{}\t{}\t{}\n",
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
            d.best.map_or("-\t-".to_string(), |(id, kj)| format!("t{}\t{:.3}", id, kj)),
            op.changed as u8,
            op.took as u8
        ));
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
        // MEASURING only (FICKLE_HT=1): rows still waiting at the run's end (no later decision): `-` for the brain's write
        for r in self.ht_wait.iter().flatten() {
            s.push_str(&format!("{}\t-{}\n", r, "\t-".repeat(12)));
        }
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
    s.push_str("# dec\tseed\tanimal\tday\tminute\tr0..r7\tgut\toptions\tchosen\tact\ttarget\tcause_need\tcause_kind\tcause_strength\tnew_food_near\n");
    s.push_str("# opt\tseed\tanimal\tday\tminute\tindex\tact\ttarget\tdist\twithin_reach\tmaterial\tbrings_energy\tkJ\tsource\ttotal\ttrials\tterms\n");
    s.push_str("# res\tseed\tanimal\tday\tminute\tminutes\tkJ_in\tlitres_in\tharm\tcut_short\tempty_takein\tclass\tbest_food\tbest_kJ\ttarget_changed\tmoved\n");
    s.push_str("# tab\tseed\tanimal\tdays\tdecisions\tcounted\tc1\tc2\tc3\tc23\tc4\tc5\tc6\twinners\n");
    if ht_on() {
        s.push_str("# st\tseed\tanimal\tday\tminute\tthing\tmaterial\tfood\tpick_rnd\tpart\tpart_name\tpart_holds\tkey_look\tkey_hlook\tkey_part\tkey_reach\thard\trec_n\trec_mean_dmg_u\trec_mean_res_u\trec_at_level_dmg_u\tplain_n\tgen_dmg_u\tgen_share\tgen_spread_dmg_u\tblend_dmg_u\twidened_dmg_u\tchosen_total\tbest_other_total\tbest_other_act\tbest_other_material\tr_res\tr_wat\tr_dmg\tdamage_carried\tres\twat\tdmg\ttired\tcold\tchanged\tnovel\tfuture\tdisagree\toptimism\tlook\tmake\tdivisor\tminutes\tact_damage\tbooked_by_source\tdamage_at_close\talive_at_close\tout_broke\tout_changed\tout_share\tout_depth\tout_back_depth\tout_text\n");
        s.push_str("# ht\tseed\tanimal\tday\tminute\tthing\tmaterial\tharm_by\tn_material\tn_thing\tpick_rnd\tchosen_total\tbest_other_total\tbest_other_act\tbest_other_material\tr_res\tr_wat\tr_dmg\tdamage_carried\tkey_look\tkey_hlook\tkey_act\tkey_part\tkey_reach\thard\trec_n\trec_mean_dmg_u\trec_mean_res_u\trec_mean_wat_u\trec_at_level_dmg_u\trec_at_level_res_u\tplain_n\tgen_dmg_u\tgen_res_u\tgen_share\tgen_share_dmg\tgen_spread_dmg_u\tblend_dmg_u\tblend_res_u\tblend_wat_u\twiden_later_u\twiden_spread_u\twidened_dmg_u\tres\twat\tdmg\ttired\tcold\tchanged\tnovel\tfuture\tdisagree\toptimism\tlook\tmake\tdivisor\tminutes\tact_damage\tkJ_in\tbooked_by_source\tdamage_at_close\talive_at_close\twritten_at\tw_look\tw_n_before\tw_n_after\tw_cut\tw_out_dmg_u\tw_learnt_dmg_u\tw_learnt_res_u\tw_learnt_wat_u\tw_mean_dmg_u\tw_mean_res_u\tw_later_target_u\tw_mean_later_dmg_u\n");
    }
    if k4_on() {
        s.push_str("# k4\tseed\tanimal\tday\tminute\tact\ttarget\tmaterial\tfood\tr2\tpick_rnd\tchosen_total\tbest_other_total\tdamage_at_decision\tbooked_since_last_close\tminutes\tact_damage\tbooked_by_source\tdamage_at_close\talive_at_close\n");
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
                if f.len() != 22 {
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
