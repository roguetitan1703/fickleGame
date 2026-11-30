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
}

/// MEASURING only (H4): with FICKLE_H4=1 the decision print adds `tki` rows (per take-in option on a thing: the thing,
/// its guard, contents, the guard's what-if damage for this take-in, the Truth's harm) and a `dsrc` row at each animal's
/// first decision of a day (the world's booking of its damage by source so far); brain_a's explain adds the weight of
/// its damage part; the animals record writes each animal's booking at the end to stderr.
pub fn h4_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("FICKLE_H4").map_or(false, |v| v == "1"))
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
        Rec { seed: w.seed, days, pending: (0..n).map(|_| None).collect(), text: String::new(), tab: (0..n).map(|_| BTreeMap::new()).collect(), dsrc_day: vec![0; n] }
    }

    /// Creature `ci` has chosen (`boundary::decide`, after the act is begun): read it all, change nothing.
    pub fn decided(&mut self, w: &World, ci: usize, s: &Senses, opts: &[Opt], choice: &Choice) {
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
        let at = format!("{}\t{}\t{}\t{}", self.seed, ci, day, w.tick % DAY);
        // MEASURING only (opening print, FICKLE_OPEN=1): `hld` rows: seed animal day minute thing material distance
        // food-held kJ-held offered; one for each thing the animal senses within 1 cell, or that an offered strike, push
        // or grip aims at, that holds food (`World::held_food`); offered: the strikes, pushes and grips offered on it as
        // act:index (comma separated, `-` none). Written after the options. Brain-a's extra numbers for the opening print
        // (`o_*`, `v_*`) are kept in the option rows only at decisions with such a thing within 1 cell.
        let mut hld_text = String::new();
        let mut hld_near = false;
        if crate::world::open_on() {
            let mut ids: Vec<u32> = sensed
                .iter()
                .filter_map(|s2| match s2.target {
                    Target::Thing(id) if s2.cheb <= 1 => Some(id),
                    _ => None,
                })
                .collect();
            for o in opts.iter() {
                if let (act::STRIKE | act::PUSH | act::GRIP, Target::Thing(id)) = (o.act, o.target) {
                    ids.push(id);
                }
            }
            ids.sort();
            ids.dedup();
            let kp = w.kid_pairs(Some(&ids));
            for &id in ids.iter() {
                let (n, kj, _) = w.held_food(id, &kp);
                if n == 0 {
                    continue;
                }
                let offered: Vec<String> = opts
                    .iter()
                    .enumerate()
                    .filter(|(_, o)| o.target == Target::Thing(id) && matches!(o.act, act::STRIKE | act::PUSH | act::GRIP))
                    .map(|(i, o)| format!("{}:{}", o.act, i))
                    .collect();
                let dd = cheb_to(w, ci, &sensed, Target::Thing(id));
                if dd.map_or(false, |d| d <= 1) {
                    hld_near = true;
                }
                hld_text.push_str(&format!(
                    "hld\t{}\t{}\t{}\t{}\t{}\t{:.3}\t{}\n",
                    at,
                    id,
                    w.tables.mats[w.things[id as usize].mat].name,
                    dd.map_or(String::new(), |d| d.to_string()),
                    n,
                    kj,
                    if offered.is_empty() { "-".to_string() } else { offered.join(",") }
                ));
            }
        }
        let keep_term = |n: &str| hld_near || !(n.starts_with("o_") || n.starts_with("v_now") || n.starts_with("v_af"));
        // the options
        let mut lines = String::new();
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
                    let terms: Vec<String> = e.terms.iter().filter(|(n, _)| keep_term(n)).map(|(n, v)| format!("{}={:.4}", n, v)).collect();
                    lines.push_str(&format!("\t{}\t{:.4}\t{}\t{}\n", e.source, e.total, e.trials, terms.join(";")));
                }
                None => lines.push_str("\t\t\t\t\n"),
            }
        }
        // MEASURING only (H3): a brain's entries past the offered options (brain_a's walks, with FICKLE_GOTO=1), as `gto`
        // rows: seed, animal, day, minute, index, total, trials, terms. None without that setting.
        for e in explain.iter().filter(|e| e.option >= opts.len()) {
            let terms: Vec<String> = e.terms.iter().map(|(n, v)| format!("{}={:.4}", n, v)).collect();
            lines.push_str(&format!("gto\t{}\t{}\t{:.4}\t{}\t{}\n", at, e.option, e.total, e.trials, terms.join(";")));
        }
        lines.push_str(&hld_text);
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
            if self.dsrc_day[ci] != day {
                self.dsrc_day[ci] = day;
                let mut ks: Vec<(&&str, &f64)> = c.dmg_src.iter().collect();
                ks.sort_by(|a, b| a.0.cmp(b.0));
                let s: Vec<String> = ks.iter().map(|(k, v)| format!("{}={:.6}", k, v)).collect();
                lines.push_str(&format!("dsrc\t{}\t{:.6}\t{}\n", at, c.damage, s.join(";")));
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
        });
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
