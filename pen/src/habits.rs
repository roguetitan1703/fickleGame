//! The habits sheet's print (`judge --habits on`, the lead's design of 1 Dec, docs/LOG.md "the habits sheet"). A reading
//! only: it makes no draw and changes nothing in any thing, creature or mind; no choice, record or sum reads it. The world
//! keeps it only when asked for (`World::habits`); its rows end the animals file (`judge --animals-out`).
//!
//! Rows (tab separated, the first field says which):
//! - `hact`: one per act of every animal, written when the act closes (`boundary::close`);
//! - `hfresh`: one per decision at which the mind's own Make test ran (brain-a family only): the tokens it found takeable
//!   after the act that just closed and not at that act's decision;
//! - `hday`: one per animal and run day it was alive in: minutes alive, minutes with the water reading under a half,
//!   minutes moving (the world's moving minute, as the budget counts it);
//! - `hbel`: the mind's ten keys chosen most with its blended guesses (`Mind::beliefs`), at the first minute after run
//!   days 40 and 109 for the living and at the run's end for all (brain-a family only).

use crate::boundary::OpenAct;
use crate::mind::{act, Target};
use crate::world::*;
use std::collections::BTreeMap;

pub struct Habits {
    pub rows: String,
    /// per (animal, run day from 0): minutes alive, minutes with the water reading under 0.5, minutes moving
    pub mins: BTreeMap<(usize, i64), [u32; 3]>,
    /// per animal: the start minute of the act that closed last
    pub last_tick0: Vec<i64>,
    /// per animal: the record key of the act now open, when the mind has one
    pub key: Vec<Option<u128>>,
}

impl Habits {
    pub fn new(n: usize) -> Habits {
        Habits { rows: String::new(), mins: BTreeMap::new(), last_tick0: vec![-1; n], key: vec![None; n] }
    }
}

fn mat_name(w: &World, id: Option<u32>) -> &'static str {
    match id {
        Some(i) => w.tables.mats[w.things[i as usize].mat].name,
        None => "-",
    }
}

/// The `hact` row of an act of animal `ci` that has just closed. `change`: the Outcome's change of the readings;
/// `r1`: the readings at the close; `end`: N (the next decision), D (death) or R (the run's end).
pub fn act_row(w: &mut World, ci: usize, op: &OpenAct, minutes: i64, change: &[f64], r1: &[f64], end: &str) {
    let (kind, tid) = match op.opt.target {
        Target::Thing(id) => ("thing", Some(id)),
        Target::Creature(_) => ("creature", None),
        Target::Water(..) => ("water", None),
        Target::Block(..) => ("block", None),
        Target::None => ("none", None),
    };
    let tok = match tid {
        Some(id) => crate::boundary::token_of(w, ci, id as u64),
        None => 0,
    };
    let held = op.held0.get(op.opt.part as usize).copied().flatten();
    let made = match (op.act, tid) {
        (a, Some(id)) if a == act::TAKEIN => match w.animals_rec.as_ref() {
            Some(r) => {
                if r.made_of(id) {
                    "1"
                } else {
                    "0"
                }
            }
            None => "-",
        },
        _ => "-",
    };
    let key = w.habits.as_ref().and_then(|h| h.key.get(ci).copied().flatten());
    let p0 = op.plain0.as_ref();
    let g = |v: Option<&Vec<f64>>, k: usize| v.and_then(|x| x.get(k).copied()).map_or("-".to_string(), |x| format!("{:.6}", x));
    let r1v = r1.to_vec();
    let row = format!(
        "hact\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.4}\t{:.5}\t{:.7}\t{}\t{}\t{:.7}\t{:.7}\t{:.7}\t{}\t{}\t{}\t{}\t{}\t{}\n",
        w.seed,
        ci,
        op.tick0 / DAY + 1,
        op.tick0 % DAY,
        op.tick0,
        minutes,
        end,
        op.act,
        op.opt.part,
        kind,
        mat_name(w, tid),
        mat_name(w, held),
        tok,
        op.by,
        key.map_or("-".to_string(), |k| format!("{:x}", k)),
        op.energy_in,
        op.water_in,
        op.damage,
        op.changed as u8,
        made,
        change.first().copied().unwrap_or(0.0),
        change.get(1).copied().unwrap_or(0.0),
        change.get(2).copied().unwrap_or(0.0),
        g(p0, 0),
        g(p0, 1),
        g(p0, 5),
        g(Some(&r1v), 0),
        g(Some(&r1v), 1),
        is_day(op.tick0) as u8
    );
    if let Some(h) = w.habits.as_mut() {
        h.rows.push_str(&row);
        if let Some(t) = h.last_tick0.get_mut(ci) {
            *t = op.tick0;
        }
    }
}

/// After animal `ci`'s mind decided: keep the key of the act it chose, and write the `hfresh` row when its Make test ran.
pub fn decided(w: &mut World, ci: usize) {
    let (key, fresh) = match w.creatures[ci].brain.as_ref() {
        Some(b) => (b.mind.chosen_key(), b.mind.make_fresh()),
        None => (None, None),
    };
    let (seed, tick) = (w.seed, w.tick);
    if let Some(h) = w.habits.as_mut() {
        if let Some(k) = h.key.get_mut(ci) {
            *k = key;
        }
        if let Some(f) = fresh {
            let l: Vec<String> = f.iter().map(|t| t.to_string()).collect();
            let t0 = h.last_tick0.get(ci).copied().unwrap_or(-1);
            h.rows.push_str(&format!("hfresh\t{}\t{}\t{}\t{}\t{}\t{}\n", seed, ci, t0, tick, f.len(), if l.is_empty() { "-".to_string() } else { l.join(",") }));
        }
    }
}

/// The `hbel` rows of every animal with a mind (`living_only`: the living ones), labelled `at`.
pub fn beliefs(w: &mut World, at: &str, living_only: bool) {
    let mut s = String::new();
    for (ci, c) in w.creatures.iter().enumerate() {
        if living_only && !c.alive {
            continue;
        }
        if let Some(b) = c.brain.as_ref() {
            for (k, n, g) in b.mind.beliefs() {
                s.push_str(&format!("hbel\t{}\t{}\t{}\t{}\t{:x}\t{}\t{:.7}\t{:.7}\t{:.7}\n", w.seed, ci, at, w.tick, k, n, g[0], g[1], g[2]));
            }
        }
    }
    if let Some(h) = w.habits.as_mut() {
        h.rows.push_str(&s);
    }
}

/// The rows of one world, in the order kept, then the `hday` rows.
pub fn finish(w: &mut World) -> String {
    let seed = w.seed;
    match w.habits.take() {
        Some(h) => {
            let mut s = h.rows;
            for (&(ci, d), m) in h.mins.iter() {
                s.push_str(&format!("hday\t{}\t{}\t{}\t{}\t{}\t{}\n", seed, ci, d + 1, m[0], m[1], m[2]));
            }
            s
        }
        None => String::new(),
    }
}
