//! `table-fit --seeds A..B [--days D] [--animals N] [--threads T] --out FILE [--report FILE]` (docs/LOG.md E27): sets
//! the table animal's inborn list mechanically. In each exam world (EXAM flags with shape dealt) it runs N grazers (a
//! measuring tool) for D days, each with a recorder attached that keeps only what the contract shows: for every take-in
//! the grazer chose, the row of the thing as it was perceived when it chose, and what it was told back at its next
//! decision (kJ, litres, harm). Then: the food box is the per-place least and greatest (on the table animal's scale) over
//! take-ins that gave energy and no harm; the water box the same over take-ins that gave water and no energy (a fruit
//! gives water too; see the report for the box over every take-in that gave water). Each lower bound is rounded down and
//! each upper bound up to a multiple of 1/256, so the judge's rounding leaves them as they are. The day-length threshold
//! is the inner day length sense on the first day of world A's hard season. No number is set by hand afterwards.
//!
//! E30: the food box also bounds hardness, recorded as known at the take-in (the hardness the take-in made known when it
//! touched the thing); take-ins that did not make it known are left out of that place's bounds.

use crate::boundary::*;
use crate::table::{I_FOOD_HI, I_FOOD_LO, I_THRESHOLD, I_WATER_HI, I_WATER_LO, K_HARD, NP, NW, N_INBORN, PLACES, SCALE};
use crate::world::*;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

/// One take-in as the recorder saw it: the row as perceived, and what it was told back.
#[derive(Clone, Copy)]
struct Rec {
    row: Row24,
    energy: f64,
    water: f64,
    harm: f64,
}

/// A grazer with a recorder attached. It decides as the grazer; the recorder reads only the senses and outcomes the
/// contract gives. It calls itself "grazer" and saves as the grazer does (the reasons check is off in its worlds).
struct Recorder {
    g: crate::scripted::Grazer,
    pending: Option<Row24>,
    out: Arc<Mutex<Vec<Rec>>>,
    /// E30: this animal's index, and the hardness each animal's last take-in made known (the fit's loop writes it once
    /// the take-in has touched the thing; -1 when it did not)
    ci: usize,
    hard: Arc<Mutex<Vec<f64>>>,
}

impl Recorder {
    fn note(&mut self, s: &Senses, last: Option<&Outcome>, c: &Choice) {
        if let (Some(mut row), Some(o)) = (self.pending.take(), last) {
            // E30: hardness as known at the take-in
            let h = std::mem::replace(&mut self.hard.lock().unwrap()[self.ci], -1.0);
            if h >= 0.0 {
                row[PLACES[K_HARD]] = h;
            }
            self.out.lock().unwrap().push(Rec { row, energy: o.energy_in, water: o.water_in, harm: o.damage });
        }
        if let Which::Option(i) = c.which {
            let o = &s.options[i];
            if o.act == crate::mind::act::TAKEIN {
                if let Some(ti) = o.target {
                    self.pending = s.things[ti].row;
                }
            }
        }
    }
}

impl Mind for Recorder {
    fn name(&self) -> &'static str {
        "grazer"
    }
    fn reads_truth(&self) -> bool {
        true
    }
    fn decide(&mut self, s: &Senses, last: Option<&Outcome>, d: &Draws, meter: &mut Meter) -> Choice {
        let c = self.g.decide(s, last, d, meter);
        self.note(s, last, &c);
        c
    }
    fn decide_true(&mut self, s: &Senses, t: &Truth, last: Option<&Outcome>, d: &Draws, meter: &mut Meter) -> Choice {
        let c = self.g.decide_true(s, t, last, d, meter);
        self.note(s, last, &c);
        c
    }
    fn save(&self) -> Vec<u8> {
        self.g.save()
    }
    fn load(_bytes: &[u8]) -> Self {
        panic!("the recorder is not loaded by name")
    }
    fn size_bytes(&self) -> usize {
        self.g.size_bytes()
    }
}

/// The inner day length sense on a year day of world A's calendar (the formula the world's sense uses).
fn daylen_sense(year_day: i64) -> f64 {
    CAL_A.day_length(true, 0, year_day).0 / DAY as f64
}

fn floor256(x: f64) -> f64 {
    (x * 256.0).floor() / 256.0
}
fn ceil256(x: f64) -> f64 {
    (x * 256.0).ceil() / 256.0
}

/// Per-place least and greatest, on the table animal's scale, over the records passing `keep`; none if no record does.
/// Hardness not known (below 0) is left out of its place's bounds; `hard_n` counts the records whose hardness was known.
fn bounds(recs: &[Rec], keep: impl Fn(&Rec) -> bool) -> (usize, usize, Option<([f64; NP], [f64; NP])>) {
    let mut lo = [f64::INFINITY; NP];
    let mut hi = [f64::NEG_INFINITY; NP];
    let (mut n, mut hard_n) = (0, 0);
    for r in recs.iter().filter(|r| keep(r)) {
        n += 1;
        for k in 0..NP {
            let raw = r.row[PLACES[k]];
            if k == K_HARD {
                if raw < 0.0 {
                    continue;
                }
                hard_n += 1;
            }
            let v = raw * SCALE[k];
            lo[k] = lo[k].min(v);
            hi[k] = hi[k].max(v);
        }
    }
    (n, hard_n, if n > 0 { Some((lo, hi)) } else { None })
}

const PLACE_NAMES: [&str; NP] = ["length / trunk", "width / trunk", "height - bare reach (m)", "colour / 32", "smell / 32", "hardness / 4"];

pub fn command(rest: &[String]) -> Result<(), String> {
    let usage = "table-fit --seeds A..B [--days D] [--animals N] [--threads T] --out FILE [--report FILE]";
    let (mut seeds, mut days, mut n, mut threads, mut out, mut report) = (None, 110i64, 8u32, 4usize, String::new(), None::<String>);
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
            "--days" => days = v.parse::<i64>().ok().filter(|&d| d >= 1).ok_or(format!("--days D, got {}", v))?,
            "--animals" => n = v.parse::<u32>().ok().filter(|&k| (1..=12).contains(&k)).ok_or(format!("--animals N, got {}", v))?,
            "--threads" => threads = v.parse::<usize>().ok().filter(|&t| (1..=4).contains(&t)).ok_or(format!("--threads T (1 to 4), got {}", v))?,
            "--out" => out = v,
            "--report" => report = Some(v),
            _ => return Err(format!("unknown flag {}; {}", f, usage)),
        }
        i += 2;
    }
    let (lo, hi) = seeds.ok_or(usage.to_string())?;
    if out.is_empty() {
        return Err(usage.to_string());
    }
    let t0 = std::time::Instant::now();
    let mut e = crate::admit::exam();
    e.shape = true;
    let jobs: Vec<u64> = (lo..=hi).collect();
    let per: Mutex<Vec<Vec<Rec>>> = Mutex::new(vec![vec![]; jobs.len()]);
    let next = AtomicUsize::new(0);
    std::thread::scope(|sc| {
        for _ in 0..threads.min(jobs.len()).max(1) {
            sc.spawn(|| loop {
                let k = next.fetch_add(1, Ordering::SeqCst);
                if k >= jobs.len() {
                    break;
                }
                let mut w = crate::situations::world_a_e15(jobs[k], "grazer", true, true, n, true, true, e);
                w.t14 = false;
                let buf = Arc::new(Mutex::new(vec![]));
                let hard = Arc::new(Mutex::new(vec![-1.0; w.creatures.len()]));
                for (ci, c) in w.creatures.iter_mut().enumerate() {
                    if let Some(b) = c.brain.as_mut() {
                        b.mind = Box::new(Recorder { g: crate::scripted::Grazer::new(), pending: None, out: buf.clone(), ci, hard: hard.clone() });
                    }
                }
                for _ in 0..days * DAY {
                    w.tick();
                    // E30: a take-in begun this minute that touched its thing made its hardness known
                    for ci in 0..w.creatures.len() {
                        if let Some(op) = w.creatures[ci].open.as_ref() {
                            if op.act == crate::mind::act::TAKEIN && op.tick0 == w.tick - 1 {
                                if let crate::mind::Target::Thing(id) = op.opt.target {
                                    if w.creatures[ci].touched.contains(&id) {
                                        let h = w.hard(&w.things[id as usize]);
                                        hard.lock().unwrap()[ci] = h;
                                    }
                                }
                            }
                        }
                    }
                }
                let v = buf.lock().unwrap().clone();
                per.lock().unwrap()[k] = v;
            });
        }
    });
    let per = per.into_inner().unwrap();
    let recs: Vec<Rec> = per.iter().flatten().cloned().collect();
    let (nf, nf_hard, food) = bounds(&recs, |r| r.energy > 0.0 && r.harm == 0.0);
    let (nw, _, water) = bounds(&recs, |r| r.water > 0.0 && r.energy == 0.0);
    let (nwl, _, water_lit) = bounds(&recs, |r| r.water > 0.0);
    let (food, water) = match (food, water) {
        (Some(f), Some(w)) => (f, w),
        _ => return Err(format!("no take-in recorded for a box (food {}, water {})", nf, nw)),
    };
    if nf_hard == 0 {
        return Err(format!("no food take-in made its hardness known ({} food take-ins)", nf));
    }
    let thr = daylen_sense(CAL_A.starts[3]);
    let mut list = vec![0.0; N_INBORN];
    list[I_THRESHOLD] = thr;
    for k in 0..NP {
        list[I_FOOD_LO + k] = floor256(food.0[k]);
        list[I_FOOD_HI + k] = ceil256(food.1[k]);
    }
    for k in 0..NW {
        list[I_WATER_LO + k] = floor256(water.0[k]);
        list[I_WATER_HI + k] = ceil256(water.1[k]);
    }
    let text: String = list.iter().map(|x| format!("{}\n", x)).collect();
    if let Some(dir) = std::path::Path::new(&out).parent() {
        if !dir.as_os_str().is_empty() {
            std::fs::create_dir_all(dir).map_err(|e| format!("{}: {}", out, e))?;
        }
    }
    std::fs::write(&out, text.as_bytes()).map_err(|e| format!("{}: {}", out, e))?;
    // the report
    let handed = crate::judge::inborn_round(thr);
    // as the table animal's rule reads it: the first day below the threshold after a day above it
    let lie = (1..CAL_A.year).find(|&d| daylen_sense(d) < handed && (0..d).any(|e| daylen_sense(e) > handed));
    let wake = lie.and_then(|l| (l + 1..l + CAL_A.year).find(|&d| daylen_sense(d % CAL_A.year) > handed));
    let mut r = format!("table-fit: worlds {}..{}, {} grazers with a recorder each, {} days; exam world (EXAM flags, shape dealt)\n", lo, hi, n, days);
    r.push_str(&format!("take-ins recorded: {} (per world: {})\n", recs.len(), per.iter().map(|v| v.len().to_string()).collect::<Vec<_>>().join(" ")));
    r.push_str(&format!("take-ins that gave energy and no harm (food box): {}; that gave water and no energy (water box): {}; that gave water at all: {}\n", nf, nw, nwl));
    r.push_str(&format!("take-ins that gave harm: {}; that gave nothing: {}\n", recs.iter().filter(|x| x.harm > 0.0).count(), recs.iter().filter(|x| x.energy == 0.0 && x.water == 0.0 && x.harm == 0.0).count()));
    r.push_str(&format!(
        "food take-ins whose hardness was known at the take-in: {} of {}; take-ins of any kind whose hardness was known: {} of {}\n",
        nf_hard,
        nf,
        recs.iter().filter(|x| x.row[PLACES[K_HARD]] >= 0.0).count(),
        recs.len()
    ));
    r.push_str("place\tfood least\tfood greatest\twater least\twater greatest\t(written: food lo, hi; water lo, hi)\n");
    for k in 0..NP {
        let wb = if k < NW { format!("{:.6}\t{:.6}", water.0[k], water.1[k]) } else { "-\t-".to_string() };
        let ww = if k < NW { format!("{} {}", list[I_WATER_LO + k], list[I_WATER_HI + k]) } else { "- -".to_string() };
        r.push_str(&format!("{} (row place {}, x {})\t{:.6}\t{:.6}\t{}\t({} {} {})\n", PLACE_NAMES[k], PLACES[k], SCALE[k], food.0[k], food.1[k], wb, list[I_FOOD_LO + k], list[I_FOOD_HI + k], ww));
    }
    if let Some((l, h)) = water_lit {
        r.push_str("the box over every take-in that gave water (not used; a fruit gives water too):\n");
        for k in 0..NW {
            r.push_str(&format!("  {}\t{:.6}\t{:.6}\n", PLACE_NAMES[k], l[k], h[k]));
        }
    }
    r.push_str(&format!(
        "day-length threshold: the inner day length sense on year day {} (first of the hard season) {:.6}; as the judge hands it over {}; it reads below that first on year day {:?} and above it again on year day {:?}\n",
        CAL_A.starts[3], thr, handed, lie, wake
    ));
    r.push_str(&format!("inborn list ({} numbers) written to {}\n", list.len(), out));
    r.push_str(&format!("wall: {:.1} s with {} threads\n", t0.elapsed().as_secs_f64(), threads));
    match report {
        Some(p) => std::fs::write(&p, r.as_bytes()).map_err(|e| format!("{}: {}", p, e))?,
        None => print!("{}", r),
    }
    Ok(())
}
