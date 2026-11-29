//! `water-probe --seeds A..B --inborn FILE [--animals N] [--days D] [--still-days D] [--threads T] --out FILE`
//! (docs/LOG.md E29, a reading only). In the exam world (EXAM flags, shape dealt), per world:
//! - from each animal's birthplace, the distance in cells to the nearest water cell of the pen (straight line and the
//!   larger of the two offsets), and its water reading at birth;
//! - N "still" animals (always rest, never drink): the minute each dies of thirst (how long no drinking takes to kill);
//! - N table animals given the inborn list, each with a probe that reads, at each of its decisions, whether the world
//!   lists water among what it perceives (`mind::sense`, the list the senses are made from), whether that row lies in its
//!   water box, and whether its next outcome brought water in. Per animal: the first minute water was perceived, whether
//!   it was ever in the box, whether it ever drank, and its death.

use crate::boundary::*;
use crate::mind::{self, Target};
use crate::world::*;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

#[derive(Clone, Default)]
struct Log {
    /// the world's minute (set by the loop before each tick)
    tick: i64,
    /// per animal: whether water is in its perceived list now (set by the loop for animals about to decide)
    water_now: Vec<bool>,
    first_seen: Vec<Option<i64>>,
    seen_decisions: Vec<u64>,
    min_cells: Vec<Option<f64>>,
    in_box: Vec<u64>,
    first_in_box: Vec<Option<i64>>,
    chose_water: Vec<u64>,
    drank: Vec<u64>,
    first_drank: Vec<Option<i64>>,
}

struct Probe {
    m: crate::table::TableAnimal,
    ci: usize,
    log: Arc<Mutex<Log>>,
    /// the last choice was a take-in on the water row
    took_water: bool,
}

impl Mind for Probe {
    fn name(&self) -> &'static str {
        crate::table::NAME
    }
    fn decide(&mut self, s: &Senses, last: Option<&Outcome>, d: &Draws, meter: &mut Meter) -> Choice {
        let mut l = self.log.lock().unwrap();
        let ci = self.ci;
        let tick = l.tick;
        if self.took_water {
            if last.map_or(false, |o| o.water_in > 0.0) {
                l.drank[ci] += 1;
                if l.first_drank[ci].is_none() {
                    l.first_drank[ci] = Some(tick);
                }
            }
        }
        self.took_water = false;
        let water = l.water_now[ci] && !s.things.is_empty();
        let wi = s.things.len().wrapping_sub(1);
        if water {
            l.seen_decisions[ci] += 1;
            if l.first_seen[ci].is_none() {
                l.first_seen[ci] = Some(tick);
            }
            let cells = s.things[wi].props[1];
            l.min_cells[ci] = Some(l.min_cells[ci].map_or(cells, |m: f64| m.min(cells)));
            let mut mm = Meter::default();
            if let Some(r) = s.things[wi].row.as_ref() {
                if self.m.in_box(r, crate::table::I_WATER_LO, crate::table::I_WATER_HI, &mut mm) {
                    l.in_box[ci] += 1;
                    if l.first_in_box[ci].is_none() {
                        l.first_in_box[ci] = Some(tick);
                    }
                }
            }
        }
        drop(l);
        let c = self.m.decide(s, last, d, meter);
        if water {
            if let Which::Option(i) = c.which {
                if s.options[i].target == Some(wi) {
                    let mut l = self.log.lock().unwrap();
                    l.chose_water[ci] += 1;
                    if s.options[i].act == crate::mind::act::TAKEIN {
                        self.took_water = true;
                    }
                }
            }
        }
        c
    }
    fn save(&self) -> Vec<u8> {
        self.m.save()
    }
    fn load(_bytes: &[u8]) -> Self {
        panic!("the probe is not loaded by name")
    }
    fn size_bytes(&self) -> usize {
        self.m.size_bytes()
    }
    fn inborn(&self) -> Vec<f64> {
        self.m.inborn()
    }
    fn set_inborn(&mut self, list: &[f64]) {
        self.m.set_inborn(list)
    }
}

fn opt_tick(t: Option<i64>) -> String {
    t.map_or("-".to_string(), |t| format!("{}", t))
}

/// One world's text.
fn world_text(seed: u64, n: u32, days: i64, still_days: i64, inborn: &[f64]) -> String {
    let mut e = crate::admit::exam();
    e.shape = true;
    let mut s = String::new();
    // birthplaces and water readings at birth
    let w = crate::situations::world_a_e15(seed, crate::table::NAME, true, true, n, true, true, e);
    let cells: Vec<(i32, i32)> = w.water_blocks.iter().flatten().cloned().collect();
    let mut eu = vec![];
    let mut ch = vec![];
    let mut need = vec![];
    for ci in 0..w.creatures.len() {
        let c = &w.creatures[ci];
        let mut best = (i64::MAX, 0i32);
        for &(x, y) in cells.iter() {
            let d2 = ((x - c.x) * (x - c.x) + (y - c.y) * (y - c.y)) as i64;
            if d2 < best.0 {
                best = (d2, (x - c.x).abs().max((y - c.y).abs()));
            }
        }
        eu.push((best.0 as f64).sqrt());
        ch.push(best.1 as f64);
        need.push(readings(&w, ci)[1]);
    }
    let mm = |v: &[f64]| (v.iter().cloned().fold(f64::INFINITY, f64::min), v.iter().sum::<f64>() / v.len() as f64, v.iter().cloned().fold(f64::NEG_INFINITY, f64::max));
    let (a, b, c) = mm(&eu);
    let (a2, b2, c2) = mm(&ch);
    let (a3, b3, c3) = mm(&need);
    s.push_str(&format!(
        "world {}: birthplace to nearest water, cells straight line min {:.1} mean {:.1} max {:.1}; larger offset min {:.0} mean {:.1} max {:.0}; per animal {}; water reading at birth min {:.4} mean {:.4} max {:.4}\n",
        seed,
        a,
        b,
        c,
        a2,
        b2,
        c2,
        eu.iter().map(|x| format!("{:.1}", x)).collect::<Vec<_>>().join(" "),
        a3,
        b3,
        c3
    ));
    // still animals: thirst
    let mut w = crate::situations::world_a_e15(seed, "still", true, true, n, true, true, e);
    w.t14 = false;
    for _ in 0..still_days * DAY {
        w.tick();
        if w.creatures.iter().all(|c| !c.alive) {
            break;
        }
    }
    let deaths: Vec<String> = w.creatures.iter().map(|c| c.death.map_or("alive".to_string(), |(t, k)| format!("{}@min{} (day {:.2})", k, t, t as f64 / DAY as f64))).collect();
    s.push_str(&format!("  still (rests, never drinks), {} days at most: {}\n", still_days, deaths.join(", ")));
    // table animals with the probe
    let mut w = crate::situations::world_a_e15(seed, crate::table::NAME, true, true, n, true, true, e);
    w.t14 = false;
    let na = w.creatures.len();
    let log = Arc::new(Mutex::new(Log {
        water_now: vec![false; na],
        first_seen: vec![None; na],
        seen_decisions: vec![0; na],
        min_cells: vec![None; na],
        in_box: vec![0; na],
        first_in_box: vec![None; na],
        chose_water: vec![0; na],
        drank: vec![0; na],
        first_drank: vec![None; na],
        tick: 0,
    }));
    for ci in 0..na {
        if let Some(b) = w.creatures[ci].brain.as_mut() {
            let mut m = crate::table::TableAnimal::new();
            m.set_inborn(inborn);
            b.mind = Box::new(Probe { m, ci, log: log.clone(), took_water: false });
            b.inborn = inborn.to_vec();
        }
    }
    for _ in 0..days * DAY {
        {
            let mut l = log.lock().unwrap();
            l.tick = w.tick;
            for ci in 0..na {
                let c = &w.creatures[ci];
                l.water_now[ci] = c.alive && c.doing.is_none() && mind::sense(&w, ci).last().map_or(false, |x| matches!(x.target, Target::Water(..)));
            }
        }
        w.tick();
        if w.creatures.iter().all(|c| !c.alive) {
            break;
        }
    }
    let l = log.lock().unwrap();
    let ever = (0..na).filter(|&ci| l.first_seen[ci].is_some()).count();
    let boxed = (0..na).filter(|&ci| l.first_in_box[ci].is_some()).count();
    let drank = (0..na).filter(|&ci| l.first_drank[ci].is_some()).count();
    s.push_str(&format!(
        "  table animals ({} days at most): water ever in the perceived list {} of {}; ever in the water box {}; ever drank {}; never perceived {}, perceived but never in the box {}, in the box but never drank {}\n",
        days,
        ever,
        na,
        boxed,
        drank,
        na - ever,
        ever - boxed,
        boxed - drank
    ));
    for ci in 0..na {
        let c = &w.creatures[ci];
        s.push_str(&format!(
            "    animal {}: first perceived water at minute {}; decisions with water perceived {}; nearest it was perceived {} cells; decisions with it in the box {} (first minute {}); choices aimed at it {}; drinks {} (first minute {}); death {}\n",
            ci,
            opt_tick(l.first_seen[ci]),
            l.seen_decisions[ci],
            l.min_cells[ci].map_or("-".to_string(), |x| format!("{}", x)),
            l.in_box[ci],
            opt_tick(l.first_in_box[ci]),
            l.chose_water[ci],
            l.drank[ci],
            opt_tick(l.first_drank[ci]),
            c.death.map_or("alive".to_string(), |(t, k)| format!("{}@min{} (day {})", k, t, t / DAY + 1))
        ));
    }
    s
}

pub fn command(rest: &[String]) -> Result<(), String> {
    let usage = "water-probe --seeds A..B --inborn FILE [--animals N] [--days D] [--still-days D] [--threads T] --out FILE";
    let (mut seeds, mut n, mut days, mut still_days, mut threads, mut out, mut inborn) = (None, 8u32, 30i64, 15i64, 4usize, String::new(), vec![]);
    let mut i = 0;
    while i < rest.len() {
        let f = rest[i].as_str();
        let v = rest.get(i + 1).cloned().ok_or(format!("{} needs a value; {}", f, usage))?;
        match f {
            "--seeds" => {
                let (a, b) = v.split_once("..").ok_or(format!("--seeds A..B, got {}", v))?;
                let a: u64 = a.parse().map_err(|_| format!("--seeds A..B, got {}", v))?;
                let b: u64 = b.parse().map_err(|_| format!("--seeds A..B, got {}", v))?;
                if a > b || crate::judge::touches_sealed(a, b) {
                    return Err(format!("--seeds A..B with A at most B and not touching 101..130, got {}", v));
                }
                seeds = Some((a, b));
            }
            "--animals" => n = v.parse::<u32>().ok().filter(|&k| (1..=12).contains(&k)).ok_or(format!("--animals N, got {}", v))?,
            "--days" => days = v.parse::<i64>().ok().filter(|&d| d >= 1).ok_or(format!("--days D, got {}", v))?,
            "--still-days" => still_days = v.parse::<i64>().ok().filter(|&d| d >= 1).ok_or(format!("--still-days D, got {}", v))?,
            "--threads" => threads = v.parse::<usize>().ok().filter(|&t| (1..=4).contains(&t)).ok_or(format!("--threads T (1 to 4), got {}", v))?,
            "--out" => out = v,
            "--inborn" => {
                let text = std::fs::read_to_string(&v).map_err(|e| format!("--inborn {}: {}", v, e))?;
                let list: Vec<f64> = text.lines().map(|l| l.trim()).filter(|l| !l.is_empty()).map(|l| l.parse::<f64>().map_err(|_| format!("--inborn: not a number: {}", l))).collect::<Result<_, _>>()?;
                inborn = crate::judge::inborn_ready(list, None)?;
            }
            _ => return Err(format!("unknown flag {}; {}", f, usage)),
        }
        i += 2;
    }
    let (lo, hi) = seeds.ok_or(usage.to_string())?;
    if out.is_empty() {
        return Err(usage.to_string());
    }
    let t0 = std::time::Instant::now();
    let jobs: Vec<u64> = (lo..=hi).collect();
    let texts: Mutex<Vec<String>> = Mutex::new(vec![String::new(); jobs.len()]);
    let next = AtomicUsize::new(0);
    std::thread::scope(|sc| {
        for _ in 0..threads.min(jobs.len()).max(1) {
            sc.spawn(|| loop {
                let k = next.fetch_add(1, Ordering::SeqCst);
                if k >= jobs.len() {
                    break;
                }
                let t = world_text(jobs[k], n, days, still_days, &inborn);
                texts.lock().unwrap()[k] = t;
            });
        }
    });
    let mut s = format!("water-probe: worlds {}..{}, {} animals, exam world (EXAM flags, shape dealt); a reading only\n", lo, hi, n);
    for t in texts.into_inner().unwrap() {
        s.push_str(&t);
    }
    s.push_str(&format!("wall: {:.1} s with {} threads\n", t0.elapsed().as_secs_f64(), threads));
    std::fs::write(&out, s.as_bytes()).map_err(|e| format!("{}: {}", out, e))?;
    Ok(())
}
