//! docs/LOG.md K6: per-animal readings of a judged world A (`judge --animals-out FILE`). It only reads: it makes no
//! draw and changes nothing in any thing, creature or mind. The world keeps it only when asked for
//! (`World::animals_rec`).
//!
//! Three kinds of row (one file, tab separated, first column says which): `animal` (one per animal), `block` (one per
//! animal and 20-day block it was alive in for any part), `food` (one per animal, material and `made`).
//!
//! `made`. The world keeps no record of where a thing came from, so the recorder keeps one flag per thing: set when an
//! act of any animal that changed its thing (struck loose, struck open, pushed loose, gripped loose, shaken down)
//! brought that thing out of a state in which a take-in could not reach it, namely (a) the act's thing was attached and
//! is not now (struck, pushed or gripped loose, or pulled up); (b) it lay inside or under the act's thing and no longer
//! does (taken out of a holder, freed by a break or a push); (c) it did not exist before the act (the pieces a break
//! makes); (d) it hung on the plant that was shaken and fell. Things that fell, grew or came to lie takeable by the
//! world's own clock, and things only lifted, carried or moved on the ground, carry no flag. A flag stays with the thing
//! for good; a take-in of a thing with the flag is `made` 1, else 0.

use crate::mind::{act, Opt, Target};
use crate::things::Place;
use crate::world::*;
use std::collections::{BTreeMap, HashSet};

pub struct Rec {
    kids: Vec<(u32, u32)>,
    seen_len: usize,
    kids_tick: i64,
    made: Vec<bool>,
    first_drink: Vec<Option<i64>>,
    drinks7: Vec<(u32, f64)>,
    bare3: Vec<u32>,
    dmg3: Vec<f64>,
    /// per animal, per block: acts, acts cut short, take-in acts, take-in acts that took in nothing
    acts: Vec<Vec<[u32; 4]>>,
    /// per animal: (material, made) -> (kJ, take-ins)
    foods: Vec<BTreeMap<(usize, bool), (f64, u32)>>,
    fat_marks: Vec<Vec<Option<f64>>>,
    block_fat: Vec<Vec<Option<f64>>>,
    /// per animal: the cells it has stood on, and per run day (index 0 is day 1) the cells entered for the first time
    cells: Vec<HashSet<(i32, i32)>>,
    newcells: Vec<Vec<u32>>,
    /// per animal, per run day: reserve at the day's end (none when dead then)
    day_fat: Vec<Vec<Option<f64>>>,
    /// per animal, per run day: the body's water deficit (L) at the day's end (none when dead then)
    day_dw: Vec<Vec<Option<f64>>>,
    /// per animal, per run day: the body's fat target (kJ) at the day's end (none when dead then)
    day_ft: Vec<Vec<Option<f64>>>,
    /// per animal, per run day (index 0 is day 1): litres that went into the gut with food, kJ taken in from things carrying the `made` flag
    day_food: Vec<Vec<(f64, f64)>>,
    first_food: Vec<Option<i64>>,
}

/// What is read before a meeting.
pub struct Pre {
    tid: u32,
    attached0: bool,
    len0: usize,
    contents: Vec<u32>,
    fruit: Vec<u32>,
}

pub struct BlockRes {
    pub start_day: i64,
    pub days: u64,
    pub kj: f64,
    pub litres: f64,
    pub rest: u64,
    pub moving: u64,
    pub handling: u64,
    pub litres_food: f64,
    pub kj_made: f64,
    pub acts: u32,
    pub cut: u32,
    pub takeins: u32,
    pub empty: u32,
    pub reserve: Option<f64>,
    pub alive_end: usize,
}

pub struct DayRes {
    pub day: usize,
    pub kj: f64,
    pub litres: f64,
    pub rest: u32,
    pub moving: u32,
    pub handling: u32,
    pub newcells: u32,
    pub reserve: Option<f64>,
    pub litres_food: f64,
    pub kj_made: f64,
    pub dw: Option<f64>,
    pub ft: Option<f64>,
}

pub struct AnimalRes {
    pub days: Vec<DayRes>,
    pub death: Option<(i64, String)>,
    pub first_drink: Option<i64>,
    pub drinks7: (u32, f64),
    pub first_food: Option<i64>,
    pub litres_food7: f64,
    pub bare3: u32,
    pub dmg3: f64,
    pub fat_marks: Vec<Option<f64>>,
    pub blocks: Vec<BlockRes>,
    pub foods: Vec<(&'static str, f64, u32, bool)>,
}

impl Rec {
    pub fn new(w: &World, nmarks: usize, nblocks: usize) -> Rec {
        let n = w.creatures.len();
        Rec {
            kids: vec![],
            seen_len: 0,
            kids_tick: -1,
            made: vec![],
            first_drink: vec![None; n],
            drinks7: vec![(0, 0.0); n],
            bare3: vec![0; n],
            dmg3: vec![0.0; n],
            acts: vec![vec![[0; 4]; nblocks]; n],
            foods: (0..n).map(|_| BTreeMap::new()).collect(),
            fat_marks: vec![vec![None; nmarks]; n],
            block_fat: vec![vec![None; nblocks]; n],
            cells: (0..n).map(|_| HashSet::new()).collect(),
            newcells: vec![vec![]; n],
            day_fat: vec![vec![]; n],
            day_dw: vec![vec![]; n],
            day_ft: vec![vec![]; n],
            day_food: vec![vec![]; n],
            first_food: vec![None; n],
        }
    }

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

    fn flag(&mut self, id: u32) {
        let i = id as usize;
        if self.made.len() <= i {
            self.made.resize(i + 1, false);
        }
        self.made[i] = true;
    }

    /// Before the meeting of an act of a creature (called by the world as the act resolves).
    pub fn pre(&mut self, w: &World, o: &Opt) -> Option<Pre> {
        let id = match o.target {
            Target::Thing(id) => id,
            _ => return None,
        };
        let mut pre = Pre { tid: id, attached0: false, len0: w.things.len(), contents: vec![], fruit: vec![] };
        match o.act {
            act::TAKEIN => {}
            act::STRIKE | act::PUSH | act::GRIP => {
                self.refresh_kids(w);
                let t = &w.things[id as usize];
                pre.attached0 = t.attached;
                pre.contents = self.contents(w, id);
                if o.act == act::STRIKE && t.plant >= 0 {
                    pre.fruit = w.plants[t.plant as usize].fruit.iter().cloned().filter(|&f| w.things[f as usize].attached && w.things[f as usize].place == Place::Ground).collect();
                }
            }
            _ => return None,
        }
        Some(pre)
    }

    /// After the meeting.
    pub fn post(&mut self, w: &World, ci: usize, o: &Opt, pre: Pre, out: &crate::meet::Outcome) {
        if o.act == act::TAKEIN {
            if out.ate {
                let m = w.things[pre.tid as usize].mat;
                let made = self.made.get(pre.tid as usize).copied().unwrap_or(false);
                let e = self.foods[ci].entry((m, made)).or_insert((0.0, 0));
                e.0 += out.energy_in;
                e.1 += 1;
                let day = (w.tick / DAY).max(0) as usize;
                let v = &mut self.day_food[ci];
                if v.len() <= day {
                    v.resize(day + 1, (0.0, 0.0));
                }
                v[day].0 += w.things[pre.tid as usize].weight * w.tables.mats[m].water;
                if made {
                    v[day].1 += out.energy_in;
                }
            }
            return;
        }
        if !(out.changed || out.broke) {
            return;
        }
        if pre.attached0 && !w.things[pre.tid as usize].attached {
            self.flag(pre.tid);
        }
        for &k in pre.contents.iter() {
            if !matches!(w.things[k as usize].place, Place::Inside(q) | Place::Under(q) if q == pre.tid) {
                self.flag(k);
            }
        }
        for id in pre.len0..w.things.len() {
            self.flag(id as u32);
        }
        for &f in pre.fruit.iter() {
            if !w.things[f as usize].attached {
                self.flag(f);
            }
        }
    }

    /// An act of creature `ci` has closed (called by `boundary::close`).
    pub fn closed(&mut self, ci: usize, op: &crate::boundary::OpenAct) {
        let day = (op.tick0 / DAY).max(0);
        let k = (day / crate::judge::A_BLOCK) as usize;
        if let Some(b) = self.acts[ci].get_mut(k) {
            b[0] += 1;
            if op.cut {
                b[1] += 1;
            }
            if op.act == act::TAKEIN {
                b[2] += 1;
                if op.energy_in == 0.0 && op.water_in == 0.0 {
                    b[3] += 1;
                }
            }
        }
        if op.water_in > 0.0 {
            if self.first_drink[ci].is_none() {
                self.first_drink[ci] = Some(op.tick0);
            }
            if day < 7 {
                self.drinks7[ci].0 += 1;
                self.drinks7[ci].1 += op.water_in;
            }
        }
        if op.act == act::TAKEIN && op.energy_in > 0.0 && self.first_food[ci].is_none() {
            self.first_food[ci] = Some(op.tick0);
        }
        if day < 3 {
            if op.act == act::STRIKE && op.held0.get(op.opt.part as usize).copied().flatten().is_none() {
                self.bare3[ci] += 1;
            }
            self.dmg3[ci] += op.damage;
        }
    }

    /// The cells each living animal stands on, read at the start of the run (`day` 0) and after each minute (`day` is the run
    /// day, 0 for the first, of the minute just lived); a cell counts on the day it is first entered.
    pub fn sample_cells(&mut self, w: &World, day: usize) {
        for (ci, c) in w.creatures.iter().enumerate() {
            if !c.alive {
                continue;
            }
            if self.cells[ci].insert((c.x, c.y)) {
                if self.newcells[ci].len() <= day {
                    self.newcells[ci].resize(day + 1, 0);
                }
                self.newcells[ci][day] += 1;
            }
        }
    }

    /// At the first minute of run day `d` (1 or more): the reserves at the end of day `d` (as 1-based day `d`).
    pub fn sample_day(&mut self, w: &World, d: usize) {
        for (ci, c) in w.creatures.iter().enumerate() {
            let v = &mut self.day_fat[ci];
            if v.len() < d {
                v.resize(d, None);
            }
            v[d - 1] = if c.alive { Some(c.body.fat) } else { None };
            let v = &mut self.day_dw[ci];
            if v.len() < d {
                v.resize(d, None);
            }
            v[d - 1] = if c.alive { Some(c.body.dw) } else { None };
            let v = &mut self.day_ft[ci];
            if v.len() < d {
                v.resize(d, None);
            }
            v[d - 1] = if c.alive { Some(c.body.fat_target()) } else { None };
        }
    }

    /// At the first minute of run day `d`, mark number `k`.
    pub fn sample_mark(&mut self, w: &World, k: usize) {
        for (ci, c) in w.creatures.iter().enumerate() {
            self.fat_marks[ci][k] = if c.alive { Some(c.body.fat) } else { None };
        }
    }

    /// At the end of block `k`.
    pub fn sample_block(&mut self, w: &World, k: usize) {
        for (ci, c) in w.creatures.iter().enumerate() {
            self.block_fat[ci][k] = if c.alive { Some(c.body.fat) } else { None };
        }
    }

    /// The run is over (after `World::finish`): each animal's readings. `block_alive`: animals alive in the world at each
    /// block's end (as the judge counts them).
    pub fn finish(self, w: &World, days: i64, block_alive: &[usize]) -> Vec<AnimalRes> {
        let nblocks = ((days + crate::judge::A_BLOCK - 1) / crate::judge::A_BLOCK) as usize;
        let mut out = vec![];
        for (ci, c) in w.creatures.iter().enumerate() {
            // MEASURING only (H4, FICKLE_H4=1): the world's booking of this animal's damage by source, at the end, to stderr
            if crate::decisions::h4_on() {
                let s: Vec<String> = c.dmg_src.iter().map(|(k, v)| format!("{}={:.6}", k, v)).collect();
                eprintln!("DSRC_END\t{}\t{}\t{:.6}\t{}", w.seed, ci, c.damage, s.join(";"));
            }
            let death = c.death.map(|(t, cause)| {
                let need = match cause {
                    "hunger" => "energy",
                    "thirst" => "water",
                    o => o,
                };
                let mut s = need.to_string();
                if cause == "damage" {
                    let mut main: (&'static str, f64) = ("-", 0.0);
                    for (k, v) in c.dmg_src.iter() {
                        if *v > main.1 {
                            main = (*k, *v);
                        }
                    }
                    s.push_str(&format!(" (largest source {})", main.0));
                }
                (t, s)
            });
            let mut blocks = vec![];
            for k in 0..nblocks {
                let mut b = BlockRes { start_day: k as i64 * crate::judge::A_BLOCK + 1, days: 0, kj: 0.0, litres: 0.0, rest: 0, moving: 0, handling: 0, litres_food: 0.0, kj_made: 0.0, acts: 0, cut: 0, takeins: 0, empty: 0, reserve: self.block_fat[ci][k], alive_end: block_alive.get(k).copied().unwrap_or(0) };
                for (d, bd) in c.budget.iter().enumerate() {
                    if d / crate::judge::A_BLOCK as usize != k {
                        continue;
                    }
                    b.days += 1;
                    b.kj += bd.ein.iter().sum::<f64>();
                    b.litres += bd.win;
                    b.rest += bd.mins[0] as u64;
                    b.handling += bd.mins[1] as u64;
                    let df = self.day_food[ci].get(d).copied().unwrap_or((0.0, 0.0));
                    b.litres_food += df.0;
                    b.kj_made += df.1;
                    b.moving += bd.mins[2] as u64;
                }
                let a = self.acts[ci][k];
                b.acts = a[0];
                b.cut = a[1];
                b.takeins = a[2];
                b.empty = a[3];
                if b.days > 0 {
                    blocks.push(b);
                }
            }
            let days_res = c
                .budget
                .iter()
                .enumerate()
                .filter(|&(d, _)| d < days as usize)
                .map(|(d, bd)| DayRes { day: d + 1, kj: bd.ein.iter().sum::<f64>(), litres: bd.win, rest: bd.mins[0], moving: bd.mins[2], handling: bd.mins[1], newcells: self.newcells[ci].get(d).copied().unwrap_or(0), reserve: self.day_fat[ci].get(d).copied().flatten(), litres_food: self.day_food[ci].get(d).map_or(0.0, |x| x.0), kj_made: self.day_food[ci].get(d).map_or(0.0, |x| x.1), dw: self.day_dw[ci].get(d).copied().flatten(), ft: self.day_ft[ci].get(d).copied().flatten() })
                .collect();
            let foods = self.foods[ci].iter().map(|(&(m, made), &(kj, n))| (w.tables.mats[m].name, kj, n, made)).collect();
            out.push(AnimalRes { days: days_res, death, first_drink: self.first_drink[ci], drinks7: self.drinks7[ci], first_food: self.first_food[ci], litres_food7: self.day_food[ci].iter().take(7).map(|x| x.0).sum(), bare3: self.bare3[ci], dmg3: self.dmg3[ci], fat_marks: self.fat_marks[ci].clone(), blocks, foods });
        }
        out
    }
}

/// The header line: the first three columns are common; from the fourth each cell names the field of each kind of row.
pub fn header(marks: &[(usize, i64)]) -> String {
    let mut animal: Vec<String> = ["death_day", "cause_of_death", "first_drink_minute", "drinks_d1_7", "litres_d1_7", "first_food_minute", "litres_food_d1_7", "bare_strikes_d1_3", "own_act_damage_d1_3"].iter().map(|s| s.to_string()).collect();
    for (_, m) in marks {
        animal.push(format!("fat_kJ_d{}", m));
    }
    let block: Vec<String> = ["block_start_day", "days_alive", "kJ_in", "litres_in", "min_resting", "min_moving", "min_handling", "acts", "acts_cut_short", "takeins", "takeins_empty", "reserve_kJ_at_block_end", "animals_alive_at_block_end", "litres_in_food", "kJ_in_made"].iter().map(|s| s.to_string()).collect();
    let day: Vec<String> = ["day", "kJ_in", "litres_in", "min_resting", "min_moving", "min_handling", "new_cells", "reserve_kJ_at_day_end", "litres_in_food", "kJ_in_made", "water_deficit_L_at_day_end", "fat_target_kJ_at_day_end"].iter().map(|s| s.to_string()).collect();
    let food: Vec<String> = ["material", "kJ_in", "takeins", "made"].iter().map(|s| s.to_string()).collect();
    let n = animal.len().max(block.len()).max(food.len()).max(day.len());
    let mut cells = vec!["kind".to_string(), "seed".to_string(), "animal".to_string()];
    for j in 0..n {
        let mut parts = vec![];
        if let Some(x) = animal.get(j) {
            parts.push(format!("animal={}", x));
        }
        if let Some(x) = block.get(j) {
            parts.push(format!("block={}", x));
        }
        if let Some(x) = day.get(j) {
            parts.push(format!("day={}", x));
        }
        if let Some(x) = food.get(j) {
            parts.push(format!("food={}", x));
        }
        cells.push(parts.join("|"));
    }
    cells.join("\t") + "\n"
}

fn day_text(t: i64) -> String {
    let x10 = t * 10 / DAY;
    format!("{}.{}", 1 + x10 / 10, x10 % 10)
}

/// One world's rows: per animal (number from 0, its place in the world's list), its `animal` row, then its `block` rows,
/// then its `food` rows.
pub fn text(seed: u64, r: &[AnimalRes], marks: &[(usize, i64)]) -> String {
    let mut s = String::new();
    for (ci, a) in r.iter().enumerate() {
        let dd = a.death.as_ref().map_or("alive".to_string(), |d| day_text(d.0));
        let cause = a.death.as_ref().map_or("-".to_string(), |d| d.1.clone());
        let fd = a.first_drink.map_or("never".to_string(), |m| m.to_string());
        let fat: Vec<String> = marks.iter().map(|&(k, _)| a.fat_marks.get(k).copied().flatten().map_or("-".to_string(), |f| format!("{:.0}", f))).collect();
        let ff = a.first_food.map_or("never".to_string(), |m| m.to_string());
        s.push_str(&format!("animal\t{}\t{}\t{}\t{}\t{}\t{}\t{:.4}\t{}\t{:.4}\t{}\t{:.4}", seed, ci, dd, cause, fd, a.drinks7.0, a.drinks7.1, ff, a.litres_food7, a.bare3, a.dmg3));
        for f in fat {
            s.push('\t');
            s.push_str(&f);
        }
        s.push('\n');
        for b in a.blocks.iter() {
            s.push_str(&format!(
                "block\t{}\t{}\t{}\t{}\t{:.3}\t{:.4}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.4}\t{:.3}\n",
                seed,
                ci,
                b.start_day,
                b.days,
                b.kj,
                b.litres,
                b.rest,
                b.moving,
                b.handling,
                b.acts,
                b.cut,
                b.takeins,
                b.empty,
                b.reserve.map_or("-".to_string(), |f| format!("{:.1}", f)),
                b.alive_end,
                b.litres_food,
                b.kj_made
            ));
        }
        for d in a.days.iter() {
            s.push_str(&format!("day\t{}\t{}\t{}\t{:.3}\t{:.4}\t{}\t{}\t{}\t{}\t{}\t{:.4}\t{:.3}\t{}\t{}\n", seed, ci, d.day, d.kj, d.litres, d.rest, d.moving, d.handling, d.newcells, d.reserve.map_or("-".to_string(), |f| format!("{:.1}", f)), d.litres_food, d.kj_made, d.dw.map_or("-".to_string(), |f| format!("{:.4}", f)), d.ft.map_or("-".to_string(), |f| format!("{:.1}", f))));
        }
        for (name, kj, n, made) in a.foods.iter() {
            s.push_str(&format!("food\t{}\t{}\t{}\t{:.3}\t{}\t{}\n", seed, ci, name, kj, n, if *made { 1 } else { 0 }));
        }
    }
    s
}

/// The kit's row: the rows agree with each other and with the judge's block lines, and asking for them leaves the text as
/// it was.
pub fn sums_check() -> (bool, String) {
    let e = crate::situations::E15::all();
    let (lo, hi, days) = (11u64, 12u64, 45i64);
    let (t0, _, _) = crate::judge::judge_a_c_text("random", "none", lo, hi, 2, true, true, days, 12, true, false, e, &crate::judge::A_MARKS, crate::judge::Meas::default(), &[]);
    let mo = crate::judge::Meas { animals: true, ..Default::default() };
    let (t1, _, _, rows) = crate::judge::judge_a_c_full("random", "none", lo, hi, 2, true, true, days, 12, true, false, e, &crate::judge::A_MARKS, mo, &[]);
    let same = t0 == t1;
    // per (seed, block): animal-days, kJ, resting, handling, moving from the block rows and from the day rows
    type Sums = BTreeMap<(u64, usize), (u64, f64, u64, u64, u64)>;
    let (mut blk, mut day): (Sums, Sums) = (BTreeMap::new(), BTreeMap::new());
    for l in rows.lines().skip(1) {
        let f: Vec<&str> = l.split('\t').collect();
        let seed: u64 = f[1].parse().unwrap_or(0);
        if f[0] == "block" {
            let k = (f[3].parse::<i64>().unwrap_or(1) - 1) as usize / crate::judge::A_BLOCK as usize;
            let b = blk.entry((seed, k)).or_insert((0, 0.0, 0, 0, 0));
            b.0 += f[4].parse::<u64>().unwrap_or(0);
            b.1 += f[5].parse::<f64>().unwrap_or(0.0);
            b.2 += f[7].parse::<u64>().unwrap_or(0);
            b.3 += f[9].parse::<u64>().unwrap_or(0);
            b.4 += f[8].parse::<u64>().unwrap_or(0);
        } else if f[0] == "day" {
            let k = (f[3].parse::<i64>().unwrap_or(1) - 1) as usize / crate::judge::A_BLOCK as usize;
            let b = day.entry((seed, k)).or_insert((0, 0.0, 0, 0, 0));
            b.0 += 1;
            b.1 += f[4].parse::<f64>().unwrap_or(0.0);
            b.2 += f[6].parse::<u64>().unwrap_or(0);
            b.3 += f[8].parse::<u64>().unwrap_or(0);
            b.4 += f[7].parse::<u64>().unwrap_or(0);
        }
    }
    let days_ok = blk.len() == day.len() && !blk.is_empty() && blk.iter().all(|(k, a)| day.get(k).map_or(false, |b| a.0 == b.0 && (a.1 - b.1).abs() <= 1e-6 * a.1.max(1.0) && a.2 == b.2 && a.3 == b.3 && a.4 == b.4));
    // the judge's block lines: "    SEED: d1-20: KJ kJ, R/H/M min, alive N, reserve X; ..."
    let mut lines_ok = true;
    let mut checked = 0;
    if let Some(part) = t1.split("per world and block of").nth(1) {
        for l in part.lines().skip(1).take((hi - lo + 1) as usize) {
            let (sd, rest) = match l.trim().split_once(": ") {
                Some(x) => x,
                None => continue,
            };
            let seed: u64 = sd.parse().unwrap_or(0);
            for (k, cell) in rest.split("; ").enumerate() {
                let nums: Vec<f64> = cell.split(|c: char| !(c.is_ascii_digit() || c == '.')).filter(|x| !x.is_empty() && x.chars().any(|c| c.is_ascii_digit())).filter_map(|x| x.parse().ok()).collect();
                // d1-20 gives 1 and 20, then kJ, R, H, M
                if nums.len() < 6 {
                    lines_ok = false;
                    continue;
                }
                let a = blk.get(&(seed, k)).copied().unwrap_or((0, 0.0, 0, 0, 0));
                let n = a.0.max(1) as f64;
                let want = [a.1 / n, a.2 as f64 / n, a.3 as f64 / n, a.4 as f64 / n];
                for j in 0..4 {
                    if (want[j] - nums[2 + j]).abs() > 0.5000001 {
                        lines_ok = false;
                    }
                }
                checked += 1;
            }
        }
    }
    (same && days_ok && lines_ok && checked > 0, format!("text equal {}, day rows sum to block rows {} ({} block sums), block rows agree with the judge's lines {} ({} cells)", same, days_ok, blk.len(), lines_ok, checked))
}
