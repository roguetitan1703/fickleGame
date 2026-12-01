//! `judge`: the big pen of T2 (12 animals) lived for the whole 60 days from each of the three starts, over a range of
//! worlds (docs/LOG.md E8). Every start is counted at the same run day (60), so the three starts are one test.
//! Also the pen year that `evolve --lives v4` scores. Observation only: the worlds are T2's, run as T2 runs them.

use crate::situations::{t2_world, T2_STARTS};
use crate::world::*;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

/// What one 60-day pen year left: per animal and at three run days.
pub struct PenYear {
    /// animals alive at run days 30, 45 and 60 (the end)
    pub alive_at: [usize; 3],
    /// whole minutes lived per animal: an animal that dies in minute t (the tick numbered t) lived t minutes, so one that
    /// dies in minute 0 lived none; one alive at the end lived the whole run, YEAR x DAY
    pub lived: Vec<i64>,
    /// fat (kJ) per animal at the start
    pub fat0: Vec<f64>,
    /// fat (kJ) per animal at the end (for the dead: at death; not read)
    pub fat_end: Vec<f64>,
    pub alive_end: Vec<bool>,
    /// per animal: the cause of death, and for a death by damage the largest source of damage over its life
    pub causes: Vec<Option<(&'static str, &'static str)>>,
}

/// Run a made world for the whole year (YEAR days, as `run_t2_world` ticks it) and read what it left.
pub fn pen_year(mut w: World) -> PenYear {
    let total = YEAR * DAY;
    let fat0: Vec<f64> = w.creatures.iter().map(|c| c.body.fat).collect();
    let count = |w: &World| w.creatures.iter().filter(|c| c.alive).count();
    let mut alive_at = [0usize; 3];
    for t in 0..total {
        if t == 30 * DAY {
            alive_at[0] = count(&w);
        }
        if t == 45 * DAY {
            alive_at[1] = count(&w);
        }
        w.tick();
    }
    alive_at[2] = count(&w);
    w.finish();
    let lived = w.creatures.iter().map(|c| c.death.map_or(total, |(t, _)| t.min(total))).collect();
    let fat_end = w.creatures.iter().map(|c| c.body.fat).collect();
    let alive_end = w.creatures.iter().map(|c| c.alive).collect();
    let causes = w
        .creatures
        .iter()
        .map(|c| {
            c.death.map(|(_, cause)| {
                let mut main: (&'static str, f64) = ("-", 0.0);
                if cause == "damage" {
                    for (k, v) in c.dmg_src.iter() {
                        if *v > main.1 {
                            main = (*k, *v);
                        }
                    }
                }
                (cause, main.0)
            })
        })
        .collect();
    PenYear { alive_at, lived, fat0, fat_end, alive_end, causes }
}

/// min(1, fat at the end / fat at the start) of animal i (a start with no fat counts as kept when the end has any).
fn kept(p: &PenYear, i: usize) -> f64 {
    if p.fat0[i] <= 0.0 {
        return if p.fat_end[i] > 0.0 { 1.0 } else { 0.0 };
    }
    (p.fat_end[i] / p.fat0[i]).min(1.0).max(0.0)
}

/// Share of animal-days lived: minutes lived by all the animals / (animals x YEAR x DAY).
pub fn share_lived(p: &PenYear) -> f64 {
    let n = p.lived.len().max(1) as f64;
    p.lived.iter().sum::<i64>() as f64 / (n * (YEAR * DAY) as f64)
}

/// The judge's fat kept: the mean over the animals alive at the end of `kept`; none when nobody is alive.
pub fn fat_kept_living(p: &PenYear) -> Option<f64> {
    let alive: Vec<usize> = (0..p.lived.len()).filter(|&i| p.alive_end[i]).collect();
    if alive.is_empty() {
        None
    } else {
        Some(alive.iter().map(|&i| kept(p, i)).sum::<f64>() / alive.len() as f64)
    }
}

/// The training's fat kept: the mean over all the animals of `kept`, a dead animal counting 0.
pub fn fat_kept_all(p: &PenYear) -> f64 {
    let n = p.lived.len();
    if n == 0 {
        return 0.0;
    }
    (0..n).map(|i| if p.alive_end[i] { kept(p, i) } else { 0.0 }).sum::<f64>() / n as f64
}

/// marked: the lead's. The weight of the share of animal-days lived in the v4 training score.
pub const V4_LIVED: f64 = 0.7;
/// marked: the lead's. The weight of the fat kept (all 12 animals, the dead counting 0) in the v4 training score.
pub const V4_FAT: f64 = 0.3;

/// The v4 training score of one pen year (docs/LOG.md E8).
pub fn v4_score(p: &PenYear) -> f64 {
    V4_LIVED * share_lived(p) + V4_FAT * fat_kept_all(p)
}

/// mean, lowest, highest, half-width of the 95% interval (1.96 x sample sd / sqrt(n); 0 for one value).
fn stats(v: &[f64]) -> (f64, f64, f64, f64) {
    let n = v.len() as f64;
    let mean = v.iter().sum::<f64>() / n;
    let lo = v.iter().cloned().fold(f64::INFINITY, f64::min);
    let hi = v.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let half = if v.len() > 1 {
        let var = v.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / (n - 1.0);
        1.96 * var.sqrt() / n.sqrt()
    } else {
        0.0
    };
    (mean, lo, hi, half)
}

fn stat_line(name: &str, v: &[f64], dp: usize) -> String {
    let (m, lo, hi, h) = stats(v);
    format!("  {}: mean {:.*}, lowest {:.*}, highest {:.*}, 95% interval {:.*} to {:.*}\n", name, dp, m, dp, lo, dp, hi, dp, m - h, dp, m + h)
}

/// Seeds A..B touch the sealed worlds 101..130.
pub fn touches_sealed(lo: u64, hi: u64) -> bool {
    lo <= 130 && hi >= 101
}

/// The judge's text for `mind` over worlds lo..=hi (the genome, if any, is already set for the run; `genome` names it).
/// With `lives_out`, a life report per world and start is also written there (a second run of the same world).
pub fn judge_text(mind: &str, genome: &str, lo: u64, hi: u64, threads: usize, lives_out: Option<&str>) -> Result<String, String> {
    if let Some(dir) = lives_out {
        std::fs::create_dir_all(dir).map_err(|e| format!("--lives-out {}: {}", dir, e))?;
    }
    let jobs: Vec<(usize, u64)> = (0..3).flat_map(|v| (lo..=hi).map(move |s| (v, s))).collect();
    let results: Mutex<Vec<Option<PenYear>>> = Mutex::new((0..jobs.len()).map(|_| None).collect());
    let errors: Mutex<Vec<String>> = Mutex::new(vec![]);
    let next = AtomicUsize::new(0);
    std::thread::scope(|sc| {
        for _ in 0..threads.min(jobs.len()).max(1) {
            sc.spawn(|| loop {
                let k = next.fetch_add(1, Ordering::SeqCst);
                if k >= jobs.len() {
                    break;
                }
                let (v, s) = jobs[k];
                let py = pen_year(t2_world(v, s, mind));
                results.lock().unwrap()[k] = Some(py);
                if let Some(dir) = lives_out {
                    let path = format!("{}/life-{}-s{}-{}.txt", dir, mind, s, ["a", "b", "c"][v]);
                    let r = crate::life::report_text(mind, s, v).and_then(|t| std::fs::write(&path, t.as_bytes()).map_err(|e| format!("{}: {}", path, e)));
                    if let Err(e) = r {
                        errors.lock().unwrap().push(e);
                    }
                }
            });
        }
    });
    let errs = errors.into_inner().unwrap();
    if !errs.is_empty() {
        return Err(errs.join("; "));
    }
    let r: Vec<PenYear> = results.into_inner().unwrap().into_iter().map(|x| x.expect("every job ran")).collect();
    let n = (hi - lo + 1) as usize;
    let mut s = format!(
        "judge: mind {}, genome {}, worlds {}..{} ({}), starts a (year day {}), b (year day {}), c (year day {}); every start runs {} days ({} minutes) with 12 animals\n",
        mind,
        genome,
        lo,
        hi,
        n,
        T2_STARTS[0],
        T2_STARTS[1],
        T2_STARTS[2],
        YEAR,
        YEAR * DAY
    );
    s.push_str("intervals: mean +/- 1.96 x sd / sqrt(n), sd over worlds with n - 1; fat kept = min(1, fat at day 60 / own fat at the start) in kJ of fat\n");
    for v in 0..3 {
        let rows = &r[v * n..(v + 1) * n];
        s.push_str(&format!("\nstart {} (year day {}):\n", ["a", "b", "c"][v], T2_STARTS[v]));
        let alive: Vec<f64> = rows.iter().map(|p| p.alive_at[2] as f64).collect();
        let share: Vec<f64> = rows.iter().map(share_lived).collect();
        let fat: Vec<f64> = rows.iter().filter_map(fat_kept_living).collect();
        s.push_str(&stat_line("alive at day 60 (of 12)", &alive, 2));
        s.push_str(&stat_line("share of animal-days lived", &share, 4));
        if fat.is_empty() {
            s.push_str("  fat kept by those alive at day 60: none alive in any world\n");
        } else {
            let (m, lo2, hi2, h) = stats(&fat);
            s.push_str(&format!(
                "  fat kept by those alive at day 60: mean {:.4}, lowest {:.4}, highest {:.4}, 95% interval {:.4} to {:.4}, over {} worlds with anyone alive (none alive in {})\n",
                m,
                lo2,
                hi2,
                m - h,
                m + h,
                fat.len(),
                n - fat.len()
            ));
        }
        let m30 = rows.iter().map(|p| p.alive_at[0] as f64).sum::<f64>() / n as f64;
        let m45 = rows.iter().map(|p| p.alive_at[1] as f64).sum::<f64>() / n as f64;
        s.push_str(&format!("  alive at day 30: mean {:.2}; alive at day 45: mean {:.2}\n", m30, m45));
        let mut by: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
        let mut src: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
        for p in rows.iter() {
            for c in p.causes.iter().flatten() {
                let need = match c.0 {
                    "hunger" => "energy",
                    "thirst" => "water",
                    "damage" => "damage",
                    "cold" => "cold",
                    _ => "other",
                };
                *by.entry(need).or_default() += 1;
                if c.0 == "damage" {
                    *src.entry(c.1).or_default() += 1;
                }
            }
        }
        let g = |k: &str| by.get(k).copied().unwrap_or(0);
        s.push_str(&format!(
            "  deaths by cause, summed over the worlds: energy {}, water {}, damage {}, cold {}, other {} (the world records no death by cold: harm from cold is counted under damage)\n",
            g("energy"),
            g("water"),
            g("damage"),
            g("cold"),
            g("other")
        ));
        if !src.is_empty() {
            let t: Vec<String> = src.iter().map(|(k, v)| format!("{} {}", k, v)).collect();
            s.push_str(&format!("  deaths by damage, by the largest source of damage over the life: {}\n", t.join(", ")));
        }
        s.push_str("  per world: seed, alive at day 30, 45, 60, share of animal-days lived, fat kept by the living, deaths (cause@day)\n");
        for (i, p) in rows.iter().enumerate() {
            let mut d: Vec<(i64, String)> = vec![];
            for (ci, c) in p.causes.iter().enumerate() {
                if let Some((cause, _)) = c {
                    let need = match *cause {
                        "hunger" => "energy",
                        "thirst" => "water",
                        o => o,
                    };
                    let t = p.lived[ci];
                    d.push((t, format!("{}@d{}", need, t / DAY + 1)));
                }
            }
            d.sort();
            let deaths = if d.is_empty() { "none".to_string() } else { d.into_iter().map(|x| x.1).collect::<Vec<_>>().join(",") };
            let fk = fat_kept_living(p).map_or("none alive".to_string(), |f| format!("{:.4}", f));
            s.push_str(&format!("    {}\t{}\t{}\t{}\t{:.4}\t{}\t{}\n", lo + i as u64, p.alive_at[0], p.alive_at[1], p.alive_at[2], share_lived(p), fk, deaths));
        }
    }
    Ok(s)
}

// ---------- world A (docs/LOG.md E10) ----------

/// The run days at which world A is read (those past the run's end are not read or written): the ends of the first
/// year's spring, summer, autumn and hard season, then the second year's (docs/LOG.md E14).
pub const A_MARKS: [i64; 8] = [40, 75, 110, 160, 200, 235, 270, 320];
/// Days in a block of the per-world table.
pub const A_BLOCK: i64 = 20;

/// What one world A run left.
pub struct PenYearA {
    pub days: i64,
    /// animals alive at the marks (those past the run's end are not read)
    pub alive_at: Vec<usize>,
    /// mean fat (kJ) of those alive at each mark, none when nobody is
    pub fat_at: Vec<Option<f64>>,
    pub lived: Vec<i64>,
    pub fat0: Vec<f64>,
    pub fat_end: Vec<f64>,
    pub alive_end: Vec<bool>,
    pub causes: Vec<Option<(&'static str, &'static str)>>,
    /// at each mark, things lying on the ground (place ground, not attached) by material
    pub ground: Vec<Vec<u64>>,
    pub mat_names: Vec<&'static str>,
    /// decay's books by material (count, kJ) and things that wander gone of age (count, kJ)
    pub decay_n: Vec<u64>,
    pub decay_kj: Vec<f64>,
    pub aged: (u64, f64),
    /// per block of A_BLOCK days: kJ eaten, minutes resting, handling, moving (all summed over the animals' days
    /// with a budget), animal-days with a budget, alive at the block's end
    pub blocks: Vec<([f64; 4], u64, usize)>,
    /// per block: mean fat (kJ) of those alive at the block's end, none when nobody is
    pub block_fat: Vec<Option<f64>>,
    pub secs: f64,
    /// docs/LOG.md K6: per-animal readings, when asked for
    pub animals: Option<Vec<crate::animals::AnimalRes>>,
    /// docs/research/33, brief 1: the decision print's rows of this world, when asked for
    pub decisions: Option<String>,
    /// the push test's rows of this world (`--push-test N`), animal by animal; empty when off
    pub push: String,
    /// the known-dud count of each animal (`--measures on`, a reading only; by creature index, None without a brain)
    pub known: Vec<Option<crate::boundary::Known>>,
    /// the bite rows of this world (`--bites-out`), animal by animal; empty when off
    pub bites: String,
    /// arm M (`--records-out`, a reading only): one row per animal that counts its different records; empty when off
    pub records: String,
    /// the harm rows of this world (`--harm-rows on`, a reading only); empty when off
    pub harm: String,
    /// the habits sheet's rows of this world (`--habits on`, a reading only); empty when off
    pub habits: String,
    /// the minds' own report counts (`Mind::tallies`), summed over the animals; empty for every mind but the knower
    pub tallies: Vec<(u32, u64)>,
    /// docs/LOG.md E16: the ledger's text and (residual kJ, residual g, kJ grown and placed), when it was kept
    pub ledger: Option<(String, f64, f64, f64)>,
    /// docs/LOG.md E17: the measures' results, when they were kept
    pub meas: Option<crate::measures::Res>,
    /// per run day (index 0 is run day 1): kJ eaten summed over the animals, and animal-days with a budget (a reading
    /// only, for `--window`)
    pub daily_kj: Vec<f64>,
    pub daily_n: Vec<u64>,
    /// docs/LOG.md E30: per run day (index 0 is run day 1), take-ins closed and those that gave no energy and no water
    pub takein_daily: Vec<(u64, u64, u64)>,
    /// the second re-check: the material `--change harm --change-seed N` made harmful (none for the fixed swap)
    pub change_drawn: Option<&'static str>,
    /// docs/LOG.md E33 result: the candidates of the draw, each with its take-ins in the 20 days before the change.
    pub change_candidates: Vec<(&'static str, u64)>,
    /// docs/LOG.md third re-check: take-ins of the drawn food by all the animals, per run day (index 0 is day 1)
    pub drawn_daily: Vec<u64>,
    /// docs/LOG.md fourth re-check: take-ins of all food things (dry kJ above zero) by all the animals, per run day
    pub food_daily: Vec<u64>,
    /// docs/LOG.md fourth re-check: of the three most-eaten harmless foods, those the floor left out, and the animals
    /// alive at the change day
    pub change_floored: (Vec<(&'static str, u64)>, u64),
    /// docs/LOG.md E39: the drawn food's mean grams per take-in over the 20 days before the change, and the harm per gram
    /// worked out from it (set with --change harm, not with --change none)
    pub change_bite: (f64, f64),
    /// docs/LOG.md E39: take-ins of food materials (dry kJ above zero) in the 20 days before the change, by material and
    /// the look the row gave (name, material index, colour, smell, count)
    pub change_looks: Vec<(&'static str, usize, u8, u8, u64)>,
    /// the watching count's rows of this world (`--watch-out`), animal by animal; empty when off
    pub watch: String,
}

/// docs/LOG.md E17: the measures kept on a judged run, and measure 2's harness (the day every mind stops learning).
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Meas {
    pub on: bool,
    pub freeze_at: Option<i64>,
    /// `--freeze-learning-at D`: the run day at whose first minute every animal's brain is told `freeze_learning` once
    pub freeze_learning_at: Option<i64>,
    /// review four B4's control: the run day at whose first minute every living animal's mind is made afresh
    pub reborn_at: Option<i64>,
    /// review five B4: the run day at whose first minute every living animal's mind state is saved, to be loaded back at
    /// the first minute of every later day
    pub hold_at: Option<i64>,
    /// the second re-check of review six (`--resave on`, `--resave-at D`): every brain saved and loaded back each morning
    /// from the hold's day (or, with no hold, from day D)
    pub resave: bool,
    pub resave_at: Option<i64>,
    /// docs/LOG.md E27, E28 (`--window A..B`, a reading only): run days A to B (1 is the first) whose kJ eaten and
    /// animal-days lived are printed per world
    pub window: Option<(i64, i64)>,
    /// docs/LOG.md K6 (`--animals-out FILE`, a reading only): keep the per-animal readings
    pub animals: bool,
    /// docs/research/33, brief 1 (`--decisions-out FILE [--decisions-days A..B]`, a reading only): keep the decision print
    /// for these run days
    pub decisions: Option<(i64, i64)>,
    /// docs/ML-TASK.md section 4.2 (`--push-test N --push-out FILE`, a reading only): the push test at every N-th
    /// decision of each animal; 0 off
    pub push: u64,
    /// `--worlds-out FILE` (a reading only): one row per world from the per-animal readings (`world_rows`)
    pub worlds: bool,
    /// `--bites-out FILE` (a reading only): one row for each chosen take-in on a thing or water
    pub bites: bool,
    /// `--harm-rows on` (a reading only): the animals file ends with one `harm` row per animal, run day, source and by
    pub harm: bool,
    /// `--habits on` (a reading only): the animals file ends with the habits sheet's rows (`habits.rs`)
    pub habits: bool,
    /// `--change soft --change-at D` (a world change made in the boundary, `Brain::soft_from`): the run day D; None off
    pub soft_at: Option<i64>,
}

/// The push test's rows of the last `judge_a_c_all` (by world, then animal), for `--push-out`.
static PUSH_ROWS: Mutex<String> = Mutex::new(String::new());

/// The per-world rows of the last `judge_a_c_all`, for `--worlds-out`.
static WORLD_ROWS: Mutex<String> = Mutex::new(String::new());

/// The bite rows of the last `judge_a_c_all` (by world, then animal), for `--bites-out`.
static BITE_ROWS: Mutex<String> = Mutex::new(String::new());

/// Arm M: the record-count rows of the last `judge_a_c_all` (by world, then animal), for `--records-out`.
static RECORD_ROWS: Mutex<String> = Mutex::new(String::new());

/// The watching count's rows of the last `judge_a_c_all` (by world, then animal), for `--watch-out`.
static WATCH_ROWS: Mutex<String> = Mutex::new(String::new());

/// A world of two kinds of mind (`--mind2 NAME --mind2-count K [--inborn2 FILE] [--look-limit2 M]`): the last K animals
/// of each world run NAME, with its own inborn list and look limit. `watch_out`: every animal of the first mind keeps the
/// watching count of the second mind's animals (`--watch-out FILE`, a reading only).
#[derive(Clone, Debug, Default)]
pub struct Mind2 {
    pub name: String,
    pub count: u32,
    pub inborn: Vec<f64>,
    pub look_limit: Option<i64>,
    pub watch_out: bool,
}

/// Set by the judge's command line for one run of `judge_a_c_all` (None, the default, for every other caller: the kit and
/// any run without `--mind2`).
static MIND2: Mutex<Option<Mind2>> = Mutex::new(None);

/// Review five B5: the most inborn numbers the judge hands over.
pub const INBORN_MAX: usize = 64;
/// arms I and T only, behind `--past-cap on` (never an exam list): the longest list handed over
pub const INBORN_PAST_MAX: usize = 80;
/// The purpose number of the draw that shuffles an inborn list (`--inborn-shuffle SEED`).
const SHUFFLE_PURPOSE: u64 = 50;

/// Review five B5: the inborn list as the judge hands it over: refused when longer than INBORN_MAX; with a shuffle seed,
/// in an order shuffled by a seeded draw (each place from the last down takes a place drawn at or below it).
pub fn inborn_ready(list: Vec<f64>, shuffle: Option<u64>) -> Result<Vec<f64>, String> {
    inborn_hand(list, shuffle, false, None)
}

/// Review six: the grid the judge rounds every inborn number to (multiples of 1 / INBORN_GRID) and the bound it holds
/// it within (-INBORN_BOUND to INBORN_BOUND).
pub const INBORN_GRID: f64 = 256.0;
pub const INBORN_BOUND: f64 = 8.0;

/// Review six: an inborn number as the judge hands it over: rounded to the nearest multiple of 1/256 (halves away from
/// zero, by truncation) and held within -8 and 8.
pub fn inborn_round(x: f64) -> f64 {
    let q = x * INBORN_GRID;
    let r = if q >= 0.0 { (q + 0.5) as i64 } else { -((-q + 0.5) as i64) };
    (r as f64 / INBORN_GRID).max(-INBORN_BOUND).min(INBORN_BOUND)
}

/// `inborn_ready` with the lead's two further checks (review six): `zero` hands over all zeros of the same length;
/// `scale` multiplies every number by F before the rounding. Every number is then rounded and held (`inborn_round`);
/// a list holding a number that is not a number is refused.
pub fn inborn_hand(mut list: Vec<f64>, shuffle: Option<u64>, zero: bool, scale: Option<f64>) -> Result<Vec<f64>, String> {
    if list.len() > INBORN_MAX {
        return Err(format!("--inborn: the list has {} numbers; the judge hands over at most {} (review five B5)", list.len(), INBORN_MAX));
    }
    if list.iter().any(|x| x.is_nan()) || scale.map_or(false, |f| f.is_nan()) {
        return Err("--inborn: the list holds a number that is not a number".to_string());
    }
    for x in list.iter_mut() {
        let v = if zero { 0.0 } else { *x * scale.unwrap_or(1.0) };
        *x = inborn_round(v);
    }
    if let Some(seed) = shuffle {
        let mut d = crate::rng::Draw::new(seed, 0, 0, SHUFFLE_PURPOSE);
        for i in (1..list.len()).rev() {
            let j = d.below(i + 1);
            list.swap(i, j);
        }
    }
    Ok(list)
}

/// docs/LOG.md fourth re-check, item 2 (version 3.1): pairs of judge reports of the same worlds and the same
/// `--change-seed`, one with `--change none` and one with the change, read into one line per world. E and H: take-ins of
/// the drawn food F per animal over the window, unchanged and changed; T: take-ins of all food things per animal over the
/// window, in each run; share = F's take-ins / T; others = T - F's take-ins. A world counts if E >= 10; it passes if it
/// counts, the share changed is at most a tenth of the share unchanged, the others changed are at least half the others
/// unchanged and the animal-days lived in the window changed are at least 0.9 x unchanged. The last line is the verdict
/// (`learn_verdict`) over every world of every pair.
pub fn learn_check_text(pairs: &[(String, String)]) -> Result<String, String> {
    learn_check_lines(pairs, LEARN_LINES)
}

/// The three lines of item 2 (version 3.1), each a fraction (numerator, denominator): the share changed at most this of
/// the share unchanged; the other foods changed at least this of unchanged; the animal-days changed at least this of
/// unchanged. The fifth re-check: `learn-check` may try others from the same files.
pub const LEARN_LINES: [(u128, u128); 3] = [(1, 10), (1, 2), (9, 10)];

/// A line given as a decimal (`0.35`) as an exact fraction.
pub fn line_fraction(v: &str) -> Result<(u128, u128), String> {
    let bad = || format!("a line is a decimal number of at most 6 places, 0 or more, got {}", v);
    let (a, b) = v.split_once('.').unwrap_or((v, ""));
    if a.is_empty() && b.is_empty() || b.len() > 6 || !a.chars().all(|c| c.is_ascii_digit()) || !b.chars().all(|c| c.is_ascii_digit()) {
        return Err(bad());
    }
    let den = 10u128.pow(b.len() as u32);
    let num = format!("{}{}", a, b).parse::<u128>().map_err(|_| bad())?;
    Ok((num, den))
}

/// `learn_check_text` with the lines given.
pub fn learn_check_lines(pairs: &[(String, String)], lines: [(u128, u128); 3]) -> Result<String, String> {
    let [(sn, sd), (on, od), (dn, dd)] = lines;
    let frac = |n: u128, d: u128| n as f64 / d as f64;
    // seed, F, F's take-ins, F per animal, animal-days, T, T per animal
    type Row = (u64, String, u64, f64, f64, u64, f64);
    let read = |t: &str, which: &str| -> Result<(String, Vec<Row>), String> {
        let head = t.lines().find(|l| l.starts_with("item 2, run days")).ok_or(format!("the {} report has no item 2 lines (run judge with --change-seed N and --window A..B)", which))?;
        let mut rows = vec![];
        for l in t.lines().filter(|l| l.trim_start().starts_with("item2 ")) {
            let f: Vec<&str> = l.trim_start()["item2 ".len()..].split('\t').collect();
            if f.len() != 8 {
                return Err(format!("the {} report: an item 2 line of {} fields (version 3.1 has 8): {}", which, f.len(), l));
            }
            let bad = |x: &str| format!("the {} report: cannot read {} in {}", which, x, l);
            rows.push((
                f[0].parse().map_err(|_| bad("the seed"))?,
                f[2].to_string(),
                f[3].parse().map_err(|_| bad("the take-ins of F"))?,
                f[4].parse().map_err(|_| bad("the take-ins of F per animal"))?,
                f[5].parse().map_err(|_| bad("the animal-days"))?,
                f[6].parse().map_err(|_| bad("T"))?,
                f[7].parse().map_err(|_| bad("T per animal"))?,
            ));
        }
        Ok((head.split(':').next().unwrap_or("").to_string(), rows))
    };
    let mut s = String::new();
    let (mut n, mut counts, mut passes) = (0u32, 0u32, 0u32);
    let mut window: Option<String> = None;
    for (unchanged, changed) in pairs.iter() {
        let (hu, u) = read(unchanged, "unchanged")?;
        let (hc, c) = read(changed, "changed")?;
        if hu != hc || window.as_ref().map_or(false, |w| *w != hu) {
            return Err(format!("the reports read different windows: {} / {}", hu, hc));
        }
        if unchanged.lines().next().map_or(false, |l| l.contains("; change ")) || !changed.lines().next().map_or(false, |l| l.contains("; change harm")) {
            return Err("each --unchanged must be a report with --change none and each --changed one with --change harm".to_string());
        }
        if window.is_none() {
            s.push_str(&format!(
                "learn-check, item 2 (version 3.1), {}: per world: seed; the food F; E = take-ins of F per animal, unchanged; H = the same, changed; T unchanged; T changed (take-ins of all food things per animal); share unchanged = E / T; share changed = H / T; others unchanged = T - E; others changed = T - H; animal-days lived, unchanged; changed; counts (E >= 10); passes (counts, share changed <= {} x share unchanged, others changed >= {} x others unchanged and animal-days changed >= {} x unchanged); the three ratios: share changed / unchanged (- when the share unchanged is 0), others changed / unchanged (- when 0), animal-days changed / unchanged (- when 0)\n",
                &hu["item 2, ".len()..],
                frac(sn, sd),
                frac(on, od),
                frac(dn, dd)
            ));
            window = Some(hu.clone());
        }
        for ru in u.iter() {
            let rc = c.iter().find(|r| r.0 == ru.0).ok_or(format!("world {} is not in the changed report", ru.0))?;
            if rc.1 != ru.1 {
                return Err(format!("world {}: the two runs drew different foods ({} unchanged, {} changed)", ru.0, ru.1, rc.1));
            }
            let (e, h, tu, tc) = (ru.3, rc.3, ru.6, rc.6);
            let share = |f: f64, t: f64| if t > 0.0 { f / t } else { 0.0 };
            let (su, sc) = (share(e, tu), share(h, tc));
            let k = e >= 10.0;
            // on the whole take-ins (both runs have the same animals), the lines as exact fractions n/d: H/Tc <= (n/d)
            // E/Tu as d H Tu <= n E Tc; others changed >= (n/d) others unchanged as d (Tc - H) >= n (Tu - E); the
            // animal-days as printed
            let (fu, fc, tu_n, tc_n) = (ru.2 as u128, rc.2 as u128, ru.5 as u128, rc.5 as u128);
            let (ou, oc) = (tu_n - fu.min(tu_n), tc_n - fc.min(tc_n));
            let share_ok = sd * fc * tu_n <= sn * fu * tc_n;
            let others_ok = od * oc >= on * ou;
            let days_ok = rc.4 * dd as f64 >= ru.4 * dn as f64;
            let p = k && share_ok && others_ok && days_ok;
            let ratio = |a: f64, b: f64| if b > 0.0 { format!("{:.4}", a / b) } else { "-".to_string() };
            let r_share = if fu > 0 && tc_n > 0 { format!("{:.4}", (fc * tu_n) as f64 / (fu * tc_n) as f64) } else if fu > 0 { format!("{:.4}", 0.0) } else { "-".to_string() };
            let (r_others, r_days) = (ratio(oc as f64, ou as f64), ratio(rc.4, ru.4));
            n += 1;
            counts += k as u32;
            passes += p as u32;
            let yn = |b: bool| if b { "yes" } else { "no" };
            s.push_str(&format!(
                "    learn {}\t{}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{:.4}\t{:.4}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{}\t{}\t{}\t{}\t{}\n",
                ru.0,
                ru.1,
                e,
                h,
                tu,
                tc,
                su,
                sc,
                tu - e,
                tc - h,
                ru.4,
                rc.4,
                yn(k),
                yn(p),
                r_share,
                r_others,
                r_days
            ));
        }
    }
    s.push_str(&format!(
        "verdict: worlds that count {} of {}; worlds passed {} of {}; {} (PASS needs at least 8 that count and passed at least five sixths of those)\n",
        counts,
        n,
        passes,
        n,
        if learn_verdict(counts, passes) { "PASS" } else { "FAIL" }
    ));
    Ok(s)
}

/// Item 2 (version 3.1) passes when at least 8 worlds count and at least five sixths of those are passed.
pub fn learn_verdict(counting: u32, passed: u32) -> bool {
    counting >= 8 && 6 * passed >= 5 * counting
}

/// `learn-check --unchanged FILE --changed FILE [--unchanged FILE --changed FILE ...] [--out FILE]`: pairs taken in order.
pub fn learn_check_command(rest: &[String]) -> Result<(), String> {
    let usage = "learn-check --unchanged FILE --changed FILE [--unchanged FILE --changed FILE ...] [--share-line X (0.1)] [--others-line Y (0.5)] [--days-line Z (0.9)] [--out FILE]";
    let (mut u, mut c, mut out): (Vec<String>, Vec<String>, Option<String>) = (vec![], vec![], None);
    let mut lines = LEARN_LINES;
    let mut i = 0;
    while i < rest.len() {
        let v = rest.get(i + 1).cloned().ok_or(usage.to_string())?;
        match rest[i].as_str() {
            "--unchanged" => u.push(v),
            "--changed" => c.push(v),
            "--share-line" => lines[0] = line_fraction(&v)?,
            "--others-line" => lines[1] = line_fraction(&v)?,
            "--days-line" => lines[2] = line_fraction(&v)?,
            "--out" => out = Some(v),
            f => return Err(format!("unknown flag {}; {}", f, usage)),
        }
        i += 2;
    }
    if u.is_empty() || u.len() != c.len() {
        return Err(usage.to_string());
    }
    let mut pairs = vec![];
    for (fu, fc) in u.iter().zip(c.iter()) {
        let tu = std::fs::read_to_string(fu).map_err(|e| format!("{}: {}", fu, e))?;
        let tc = std::fs::read_to_string(fc).map_err(|e| format!("{}: {}", fc, e))?;
        pairs.push((tu, tc));
    }
    let s = learn_check_lines(&pairs, lines)?;
    match out {
        Some(o) => std::fs::write(&o, &s).map_err(|e| format!("{}: {}", o, e))?,
        None => print!("{}", s),
    }
    Ok(())
}

/// docs/LOG.md fourth re-check (item 2, version 3.1): take-ins of food things (dry kJ above zero) by all the animals, the
/// dead included, per run day (index 0 is day 1).
fn food_daily(w: &World) -> Vec<u64> {
    let mut v: Vec<u64> = vec![];
    for c in w.creatures.iter() {
        for (d, b) in c.budget.iter().enumerate() {
            if v.len() <= d {
                v.resize(d + 1, 0);
            }
            v[d] += b.nin.iter().enumerate().filter(|&(m, _)| m < w.tables.mats.len() && w.tables.mats[m].kj_dry > 0.0).map(|(_, &k)| k as u64).sum::<u64>();
        }
    }
    v
}

/// docs/LOG.md E39 (Agent B's point 4): per world, each food material taken in at least once in the 20 days before the
/// change with the look the thing's row gave at take-in (colour and smell numbers) and the count; the pairs of food
/// materials that showed the same look; any material that showed more than one look.
fn looks_text(r: &[PenYearA], lo: u64, at: i64) -> String {
    let mut s = format!(
        "looks at take-in in the {} days before the change on day {} (food materials taken in at least once; the colour and smell numbers a brain's row gives the thing taken in; take-ins by all the animals): per world: seed; material colour smell count, ...; then the pairs of food materials that showed one look; then the materials that showed more than one look\n",
        crate::world::HARM_INSTANCE_DAYS,
        at
    );
    let (mut shared_worlds, mut f_shared) = (0u32, 0u32);
    for (i, p) in r.iter().enumerate() {
        let seed = lo + i as u64;
        let l = &p.change_looks;
        let items: Vec<String> = l.iter().map(|x| format!("{} c{} s{} {}", x.0, x.2, x.3, x.4)).collect();
        s.push_str(&format!("    look {}\t{}\n", seed, if items.is_empty() { "none".to_string() } else { items.join(", ") }));
        let mut pairs: Vec<String> = vec![];
        let mut f_in = false;
        for a in 0..l.len() {
            for b in a + 1..l.len() {
                if l[a].1 != l[b].1 && l[a].2 == l[b].2 && l[a].3 == l[b].3 {
                    pairs.push(format!("{} and {} (c{} s{})", l[a].0, l[b].0, l[a].2, l[a].3));
                    if p.change_drawn == Some(l[a].0) || p.change_drawn == Some(l[b].0) {
                        f_in = true;
                    }
                }
            }
        }
        if !pairs.is_empty() {
            shared_worlds += 1;
        }
        if f_in {
            f_shared += 1;
        }
        s.push_str(&format!("    look-shared {}\t{}\tF {}{}\n", seed, if pairs.is_empty() { "none".to_string() } else { pairs.join("; ") }, p.change_drawn.unwrap_or("none"), if f_in { " (in a pair)" } else { "" }));
        let mut many: Vec<String> = vec![];
        for a in 0..l.len() {
            if l[..a].iter().any(|x| x.1 == l[a].1) {
                continue;
            }
            let looks: Vec<String> = l.iter().filter(|x| x.1 == l[a].1).map(|x| format!("c{} s{} {}", x.2, x.3, x.4)).collect();
            if looks.len() > 1 {
                many.push(format!("{}: {}", l[a].0, looks.join(", ")));
            }
        }
        s.push_str(&format!("    look-many {}\t{}\n", seed, if many.is_empty() { "none".to_string() } else { many.join("; ") }));
    }
    s.push_str(&format!("worlds where two food materials showed one look: {} of {}; with F one of them: {}\n", shared_worlds, r.len(), f_shared));
    s
}

/// docs/LOG.md third re-check: take-ins of the drawn food by all the animals (the dead included), per run day; empty when
/// nothing was drawn.
fn drawn_daily(w: &World) -> Vec<u64> {
    let f = match w.change_drawn {
        Some(f) => f,
        None => return vec![],
    };
    let mut v: Vec<u64> = vec![];
    for c in w.creatures.iter() {
        for (d, b) in c.budget.iter().enumerate() {
            if v.len() <= d {
                v.resize(d + 1, 0);
            }
            v[d] += b.nin.get(f).copied().unwrap_or(0) as u64;
        }
    }
    v
}

fn ground_counts(w: &World) -> Vec<u64> {
    let mut v = vec![0u64; w.tables.mats.len()];
    for t in w.things.iter() {
        if t.place == crate::things::Place::Ground && !t.attached {
            v[t.mat] += 1;
        }
    }
    v
}

#[allow(dead_code)]
pub fn pen_year_a(w: World, days: i64) -> PenYearA {
    pen_year_marks(w, days, &A_MARKS)
}

/// `pen_year_a` read at the run days `marks` (A_MARKS gives exactly `pen_year_a`).
pub fn pen_year_marks(mut w: World, days: i64, marks: &[i64]) -> PenYearA {
    let t0 = std::time::Instant::now();
    let total = days * DAY;
    let fat0: Vec<f64> = w.creatures.iter().map(|c| c.body.fat).collect();
    let count = |w: &World| w.creatures.iter().filter(|c| c.alive).count();
    let nm = marks.len();
    let mut alive_at = vec![0usize; nm];
    let mut fat_at = vec![None; nm];
    let mut ground = vec![vec![]; nm];
    let nblocks = ((days + A_BLOCK - 1) / A_BLOCK) as usize;
    let mut block_alive = vec![0usize; nblocks];
    let mut block_fat: Vec<Option<f64>> = vec![None; nblocks];
    // the watching count (`--watch-out`, a reading only): kept when any animal has one
    let watching = w.creatures.iter().any(|c| c.brain.as_ref().map_or(false, |b| b.watch_count.is_some()));
    for t in 0..=total {
        if t == 0 {
            if let Some(mut a) = w.animals_rec.take() {
                a.sample_cells(&w, 0);
                w.animals_rec = Some(a);
            }
        }
        if t % DAY == 0 {
            let d = t / DAY;
            if d > 0 {
                if let Some(mut a) = w.animals_rec.take() {
                    a.sample_day(&w, d as usize);
                    w.animals_rec = Some(a);
                }
            }
            // the habits sheet (`--habits on`, a reading): the living minds' beliefs after run days 40 and 109
            if w.habits.is_some() && (d == 40 || d == 109) {
                crate::habits::beliefs(&mut w, if d == 40 { "40" } else { "109" }, true);
            }
            for (k, &m) in marks.iter().enumerate() {
                if d == m {
                    if let Some(mut a) = w.animals_rec.take() {
                        a.sample_mark(&w, k);
                        w.animals_rec = Some(a);
                    }
                    alive_at[k] = count(&w);
                    ground[k] = ground_counts(&w);
                    if alive_at[k] > 0 {
                        fat_at[k] = Some(w.creatures.iter().filter(|c| c.alive).map(|c| c.body.fat).sum::<f64>() / alive_at[k] as f64);
                    }
                }
            }
            if d > 0 && (d % A_BLOCK == 0 || d == days) {
                let k = ((d - 1) / A_BLOCK) as usize;
                block_alive[k] = count(&w);
                if let Some(mut a) = w.animals_rec.take() {
                    a.sample_block(&w, k);
                    w.animals_rec = Some(a);
                }
                if block_alive[k] > 0 {
                    block_fat[k] = Some(w.creatures.iter().filter(|c| c.alive).map(|c| c.body.fat).sum::<f64>() / block_alive[k] as f64);
                }
            }
        }
        if t == total {
            break;
        }
        w.tick();
        if let Some(mut a) = w.animals_rec.take() {
            a.sample_cells(&w, (t / DAY) as usize);
            w.animals_rec = Some(a);
        }
        if watching {
            crate::boundary::watch_minute(&mut w);
        }
    }
    w.finish();
    // the habits sheet (`--habits on`, a reading): every mind's beliefs at the run's end (the dead: as they died)
    if w.habits.is_some() {
        crate::habits::beliefs(&mut w, "end", false);
    }
    let mut blocks = vec![([0.0; 4], 0u64, 0usize); nblocks];
    let mut daily_kj = vec![0.0; days as usize];
    let mut daily_n = vec![0u64; days as usize];
    for c in w.creatures.iter() {
        for (d, b) in c.budget.iter().enumerate() {
            if d < days as usize {
                daily_kj[d] += b.ein.iter().sum::<f64>();
                daily_n[d] += 1;
            }
            let k = d / A_BLOCK as usize;
            if k >= nblocks {
                continue;
            }
            blocks[k].0[0] += b.ein.iter().sum::<f64>();
            for j in 0..3 {
                blocks[k].0[1 + j] += b.mins[j] as f64;
            }
            blocks[k].1 += 1;
        }
    }
    for k in 0..nblocks {
        blocks[k].2 = block_alive[k];
    }
    let lived = w.creatures.iter().map(|c| c.death.map_or(total, |(t, _)| t.min(total))).collect();
    let fat_end = w.creatures.iter().map(|c| c.body.fat).collect();
    let alive_end = w.creatures.iter().map(|c| c.alive).collect();
    let causes = w
        .creatures
        .iter()
        .map(|c| {
            c.death.map(|(_, cause)| {
                let mut main: (&'static str, f64) = ("-", 0.0);
                if cause == "damage" {
                    for (k, v) in c.dmg_src.iter() {
                        if *v > main.1 {
                            main = (*k, *v);
                        }
                    }
                }
                (cause, main.0)
            })
        })
        .collect();
    let mat_names = w.tables.mats.iter().map(|m| m.name).collect();
    let mut decay_n = w.decay_n.clone();
    let mut decay_kj = w.decay_kj.clone();
    decay_n.resize(w.tables.mats.len(), 0);
    decay_kj.resize(w.tables.mats.len(), 0.0);
    let mut tallies = vec![];
    for c in w.creatures.iter() {
        if let Some(b) = c.brain.as_ref() {
            crate::knower::add_tallies(&mut tallies, &b.mind.tallies());
        }
    }
    let ledger = w.ledger.as_ref().map(|l| {
        let end = crate::ledger::Stock::of(&w);
        let (rk, rg) = l.residual(&end);
        (l.text(&end, "    "), rk, rg, l.grown.kj + l.placed.kj)
    });
    let meas = w.measures.take().map(|m| m.finish(&w));
    let animals = w.animals_rec.take().map(|a| a.finish(&w, days, &block_alive));
    let decisions = w.decisions_rec.take().map(|d| d.finish());
    let mut push = String::new();
    for c in w.creatures.iter_mut() {
        if let Some(b) = c.brain.as_mut() {
            push.push_str(&std::mem::take(&mut b.push_rows));
        }
    }
    let mut bites = String::new();
    let bites_on = w.creatures.iter().any(|c| c.brain.as_ref().map_or(false, |b| b.bite_rows.is_some()));
    for c in w.creatures.iter_mut() {
        if let Some(b) = c.brain.as_mut() {
            if let Some(r) = b.bite_rows.take() {
                bites.push_str(&r);
            }
        }
    }
    // W3 (a reading): with the bite rows, the damage each animal took by run day and source
    if bites_on {
        for (ci, c) in w.creatures.iter().enumerate() {
            for (&(d, src), &v) in c.dmg_day.iter() {
                bites.push_str(&format!("dmg\t{}\t{}\t{}\t{}\t{:.7}\n", w.seed, ci, d + 1, src, v));
            }
        }
    }
    // the harm rows (`--harm-rows on`, a reading): damage booked to each animal by run day, source and by; source is the
    // act, the thing and the name the booking gives, joined by `/` (`-` for none)
    let habits = crate::habits::finish(&mut w);
    let mut harm = String::new();
    if let Some(h) = w.harm_rows.take() {
        for (&(ci, d, a, th, src, by), &v) in h.iter() {
            harm.push_str(&format!("harm\t{}\t{}\t{}\t{}/{}/{}\t{}\t{:.7}\n", w.seed, ci, d + 1, a, th, src, by, v));
        }
    }
    // arm M (a reading): the different records each counting mind made by its 40th and 80th day and in all; a mark not
    // reached is the final count when the animal died before it, else `-`
    let mut records = String::new();
    for (ci, c) in w.creatures.iter().enumerate() {
        if let Some((d40, d80, all)) = c.brain.as_ref().and_then(|b| b.mind.records_made()) {
            let end = match c.death {
                Some((t, cause)) => format!("{}\t{}", t / DAY, cause),
                None => "alive\t-".to_string(),
            };
            let mk = |m: Option<usize>| match m {
                Some(v) => v.to_string(),
                None if c.death.is_some() => all.to_string(),
                None => "-".to_string(),
            };
            records.push_str(&format!("records\t{}\t{}\t{}\t{}\t{}\t{}\n", w.seed, ci, end, mk(d40), mk(d80), all));
        }
    }
    let known: Vec<Option<crate::boundary::Known>> = w.creatures.iter().map(|c| c.brain.as_ref().and_then(|b| b.known.as_ref().map(|k| (**k).clone()))).collect();
    let watch = if watching { crate::boundary::watch_rows(&w, w.seed, days) } else { String::new() };
    PenYearA { watch, days, alive_at, fat_at, lived, fat0, fat_end, alive_end, causes, ground, mat_names, decay_n, decay_kj, aged: (w.aged_n, w.aged_kj), blocks, block_fat, secs: t0.elapsed().as_secs_f64(), animals, decisions, push, known, bites, records, harm, habits, tallies, ledger, meas, daily_kj, daily_n, takein_daily: std::mem::take(&mut w.takein_daily), change_drawn: w.change_drawn.map(|m| w.tables.mats[m].name), change_candidates: w.change_candidates.iter().map(|&(m, k)| (w.tables.mats[m].name, k)).collect(), drawn_daily: drawn_daily(&w), food_daily: food_daily(&w), change_floored: (w.change_top3.iter().filter(|x| !w.change_candidates.contains(x)).map(|&(m, k)| (w.tables.mats[m].name, k)).collect(), w.change_alive), change_bite: (w.change_mean_g, w.change_harm_g), change_looks: w.change_looks.iter().filter(|x| x.0 < w.tables.mats.len() && w.tables.mats[x.0].kj_dry > 0.0).map(|&(m, c, s, k)| (w.tables.mats[m].name, m, c, s, k)).collect() }
}

fn need_of(cause: &str) -> &str {
    match cause {
        "hunger" => "energy",
        "thirst" => "water",
        o => o,
    }
}

/// The judge's text for world A (`world_a`), worlds lo..=hi, `days` days from year day 0; and the wall seconds of each
/// world's run (kept out of the text so that the text does not depend on the machine or the threads).
pub fn judge_a_text(mind: &str, genome: &str, lo: u64, hi: u64, threads: usize, decay: bool, days: i64) -> (String, Vec<f64>) {
    judge_a_food_text(mind, genome, lo, hi, threads, decay, false, days)
}

/// `judge_a_text` with food by rate on or off (off gives exactly the text of `judge_a_text`; on adds the setting to the
/// first line and each block's reserve to the per-world block table).
pub fn judge_a_food_text(mind: &str, genome: &str, lo: u64, hi: u64, threads: usize, decay: bool, food: bool, days: i64) -> (String, Vec<f64>) {
    judge_a_animals_text(mind, genome, lo, hi, threads, decay, food, days, 12)
}

/// `judge_a_food_text` with `animals` animals (12 gives exactly its text). A mind that keeps report counts (the knower)
/// adds them, summed over the worlds.
#[allow(clippy::too_many_arguments)]
pub fn judge_a_animals_text(mind: &str, genome: &str, lo: u64, hi: u64, threads: usize, decay: bool, food: bool, days: i64, animals: u32) -> (String, Vec<f64>) {
    judge_a_reach_text(mind, genome, lo, hi, threads, decay, food, days, animals, false, false)
}

/// `judge_a_animals_text` with the body's reach (docs/LOG.md E13) and the knower's passing over food another animal is
/// nearer to (both off give exactly its text; either on is added to the first line).
#[allow(clippy::too_many_arguments)]
pub fn judge_a_reach_text(mind: &str, genome: &str, lo: u64, hi: u64, threads: usize, decay: bool, food: bool, days: i64, animals: u32, reach: bool, yields: bool) -> (String, Vec<f64>) {
    judge_a_e15_text(mind, genome, lo, hi, threads, decay, food, days, animals, reach, yields, crate::situations::E15::default())
}

/// `judge_a_reach_text` with the settings of docs/LOG.md E15 (all off give exactly its text; each on is added to the
/// first line).
#[allow(clippy::too_many_arguments)]
pub fn judge_a_e15_text(mind: &str, genome: &str, lo: u64, hi: u64, threads: usize, decay: bool, food: bool, days: i64, animals: u32, reach: bool, yields: bool, e15: crate::situations::E15) -> (String, Vec<f64>) {
    judge_a_e16_text(mind, genome, lo, hi, threads, decay, food, days, animals, reach, yields, e15, &A_MARKS)
}

/// `judge_a_e15_text` read at the run days `marks` (A_MARKS gives exactly its text), with the settings of docs/LOG.md
/// E16 in `e15` (each off gives exactly its text; the ledger, when kept, adds a section).
#[allow(clippy::too_many_arguments)]
pub fn judge_a_e16_text(mind: &str, genome: &str, lo: u64, hi: u64, threads: usize, decay: bool, food: bool, days: i64, animals: u32, reach: bool, yields: bool, e15: crate::situations::E15, marks_at: &[i64]) -> (String, Vec<f64>) {
    let (s, secs, _) = judge_a_m_text(mind, genome, lo, hi, threads, decay, food, days, animals, reach, yields, e15, marks_at, Meas::default());
    (s, secs)
}

/// `judge_a_e16_text` with the measures of docs/LOG.md E17 (off gives exactly its text; on adds their section at the end)
/// and measure 2's harness; also the diary (empty with the measures off).
#[allow(clippy::too_many_arguments)]
pub fn judge_a_m_text(mind: &str, genome: &str, lo: u64, hi: u64, threads: usize, decay: bool, food: bool, days: i64, animals: u32, reach: bool, yields: bool, e15: crate::situations::E15, marks_at: &[i64], mo: Meas) -> (String, Vec<f64>, String) {
    judge_a_c_text(mind, genome, lo, hi, threads, decay, food, days, animals, reach, yields, e15, marks_at, mo, &[])
}

/// `judge_a_m_text` with an inborn list handed to every animal's mind at its making (review four A6; empty gives exactly
/// its text).
#[allow(clippy::too_many_arguments)]
pub fn judge_a_c_text(mind: &str, genome: &str, lo: u64, hi: u64, threads: usize, decay: bool, food: bool, days: i64, animals: u32, reach: bool, yields: bool, e15: crate::situations::E15, marks_at: &[i64], mo: Meas, inborn: &[f64]) -> (String, Vec<f64>, String) {
    let (s, secs, diary, _) = judge_a_c_full(mind, genome, lo, hi, threads, decay, food, days, animals, reach, yields, e15, marks_at, mo, inborn);
    (s, secs, diary)
}

/// `judge_a_c_text` and, with `mo.animals`, the per-animal rows of docs/LOG.md K6 (empty otherwise; the text is the same).
#[allow(clippy::too_many_arguments)]
pub fn judge_a_c_full(mind: &str, genome: &str, lo: u64, hi: u64, threads: usize, decay: bool, food: bool, days: i64, animals: u32, reach: bool, yields: bool, e15: crate::situations::E15, marks_at: &[i64], mo: Meas, inborn: &[f64]) -> (String, Vec<f64>, String, String) {
    let (s, secs, diary, rows, _) = judge_a_c_all(mind, genome, lo, hi, threads, decay, food, days, animals, reach, yields, e15, marks_at, mo, inborn);
    (s, secs, diary, rows)
}

/// `judge_a_c_full` and, with `mo.decisions`, the decision print's text (docs/research/33, brief 1; empty otherwise).
#[allow(clippy::too_many_arguments)]
pub fn judge_a_c_all(mind: &str, genome: &str, lo: u64, hi: u64, threads: usize, decay: bool, food: bool, days: i64, animals: u32, reach: bool, yields: bool, e15: crate::situations::E15, marks_at: &[i64], mo: Meas, inborn: &[f64]) -> (String, Vec<f64>, String, String, String) {
    let jobs: Vec<u64> = (lo..=hi).collect();
    let m2: Option<Mind2> = MIND2.lock().unwrap().clone();
    let results: Mutex<Vec<Option<PenYearA>>> = Mutex::new((0..jobs.len()).map(|_| None).collect());
    let next = AtomicUsize::new(0);
    std::thread::scope(|sc| {
        for _ in 0..threads.min(jobs.len()).max(1) {
            sc.spawn(|| loop {
                let k = next.fetch_add(1, Ordering::SeqCst);
                if k >= jobs.len() {
                    break;
                }
                let mut w = crate::situations::world_a_e15(jobs[k], mind, decay, food, animals, reach, yields, e15);
                // `--mind2`: the last K animals' minds made afresh under the second name (its own inborn list and look
                // limit), before anything else is set on the brains; with `--watch-out` every other animal counts them
                let n_all = w.creatures.len();
                let first2 = n_all - m2.as_ref().map_or(0, |m| (m.count as usize).min(n_all));
                if let Some(m) = m2.as_ref() {
                    for ci in first2..n_all {
                        if let Some(mut md) = crate::boundary::make(&m.name) {
                            if !m.inborn.is_empty() {
                                md.set_inborn(&m.inborn);
                            }
                            if let Some(l) = m.look_limit {
                                md.set_look_limit(l);
                            }
                            let born = w.creatures[ci].brain.as_ref().map_or((w.creatures[ci].x, w.creatures[ci].y), |b| b.born);
                            let mut b = crate::boundary::Brain::made_as(md, born, &m.name);
                            b.inborn = m.inborn.clone();
                            w.creatures[ci].brain = Some(Box::new(b));
                        }
                    }
                    if m.watch_out {
                        for ci in 0..first2 {
                            if let Some(b) = w.creatures[ci].brain.as_mut() {
                                b.watch_count = Some(Box::new(crate::boundary::WatchCount { of: (first2..n_all).collect(), ..Default::default() }));
                            }
                        }
                    }
                }
                if mo.on {
                    w.measures = Some(Box::new(crate::measures::Rec::new(&w)));
                }
                if mo.animals {
                    w.animals_rec = Some(Box::new(crate::animals::Rec::new(&w, marks_at.len(), ((days + A_BLOCK - 1) / A_BLOCK) as usize)));
                }
                if let Some(dd) = mo.decisions {
                    w.decisions_rec = Some(Box::new(crate::decisions::Rec::new(&w, dd)));
                }
                if mo.on {
                    for c in w.creatures.iter_mut() {
                        if let Some(b) = c.brain.as_mut() {
                            b.known = Some(Box::new(crate::boundary::Known::new()));
                        }
                    }
                }
                if mo.bites {
                    for c in w.creatures.iter_mut() {
                        if let Some(b) = c.brain.as_mut() {
                            b.bite_rows = Some(String::new());
                        }
                    }
                }
                if mo.harm {
                    w.harm_rows = Some(std::collections::BTreeMap::new());
                }
                if mo.habits {
                    w.habits = Some(Box::new(crate::habits::Habits::new(w.creatures.len())));
                }
                if mo.push > 0 {
                    for c in w.creatures.iter_mut() {
                        if let Some(b) = c.brain.as_mut() {
                            b.push_every = mo.push;
                        }
                    }
                }
                if let Some(d) = mo.soft_at {
                    for c in w.creatures.iter_mut() {
                        if let Some(b) = c.brain.as_mut() {
                            b.soft_from = Some(d * DAY);
                        }
                    }
                }
                w.freeze_at = mo.freeze_at;
                w.freeze_learning_at = mo.freeze_learning_at;
                w.reborn_at = mo.reborn_at;
                w.hold_at = mo.hold_at;
                w.resave_from = if mo.resave { mo.hold_at.or(mo.resave_at) } else { None };
                if !inborn.is_empty() {
                    if m2.is_some() {
                        // the first mind's animals only; the second mind's have their own list (`--inborn2`)
                        for c in w.creatures[..first2].iter_mut() {
                            if let Some(b) = c.brain.as_mut() {
                                b.mind.set_inborn(inborn);
                                b.inborn = inborn.to_vec();
                            }
                        }
                    } else {
                        crate::boundary::give_inborn(&mut w, inborn);
                    }
                }
                let py = pen_year_marks(w, days, marks_at);
                results.lock().unwrap()[k] = Some(py);
            });
        }
    });
    let r: Vec<PenYearA> = results.into_inner().unwrap().into_iter().map(|x| x.expect("every job ran")).collect();
    if mo.push > 0 {
        let mut p = crate::boundary::push_header();
        for y in r.iter() {
            p.push_str(&y.push);
        }
        *PUSH_ROWS.lock().unwrap() = p;
    }
    if mo.bites {
        let mut p = crate::boundary::bites_header();
        for y in r.iter() {
            p.push_str(&y.bites);
        }
        *BITE_ROWS.lock().unwrap() = p;
    }
    if crate::brains::brain_a::MEM_RULE.lock().unwrap().map_or(false, |m| m.2) {
        let mut p = "# records\tseed\tanimal\tdeath_day_or_alive\tcause\tby_day_40\tby_day_80\tall\n".to_string();
        for y in r.iter() {
            p.push_str(&y.records);
        }
        *RECORD_ROWS.lock().unwrap() = p;
    }
    if m2.as_ref().map_or(false, |m| m.watch_out) {
        let mut p = crate::boundary::watch_header();
        for y in r.iter() {
            p.push_str(&y.watch);
        }
        *WATCH_ROWS.lock().unwrap() = p;
    }
    let secs: Vec<f64> = r.iter().map(|p| p.secs).collect();
    let n = r.len();
    let cal = CAL_A;
    let marks: Vec<(usize, i64)> = marks_at.iter().cloned().enumerate().filter(|&(_, m)| m <= days).collect();
    let mut s = format!(
        "judge, world A: mind {}, genome {}, worlds {}..{} ({}); calendar {} days (spring from day {}, summer {}, autumn {}, hard season {}); decay {}{}{}{}{}; year day {} start; {} days ({} minutes) with {} animals\n",
        mind,
        genome,
        lo,
        hi,
        n,
        cal.year,
        cal.starts[0],
        cal.starts[1],
        cal.starts[2],
        cal.starts[3],
        if decay { "on (step 2)" } else { "off (step 1)" },
        if food { "; food by rate (step 3)" } else { "" },
        if reach { format!("; reach on (every thing and animal within reach, up to {}; then the {} nearest beyond)", REACH_A.cap, REACH_A.beyond) } else { String::new() },
        if yields { "; the knower passes over food another animal is nearer to" } else { "" },
        e15.header(),
        crate::situations::A_START + e15.start_day,
        days,
        days * DAY,
        animals
    );
    s.push_str("intervals: mean +/- 1.96 x sd / sqrt(n), sd over worlds with n - 1\n");
    if let Some(m) = m2.as_ref() {
        s.push_str(&format!(
            "two kinds of mind (--mind2): the last {} of the {} animals of each world run {}{}{}; the others run {}{}\n",
            m.count.min(animals),
            animals,
            m.name,
            if m.inborn.is_empty() { String::new() } else { format!(", given its own inborn list of {} numbers", m.inborn.len()) },
            m.look_limit.map_or(String::new(), |l| format!(", with a look limit of its own of {} minutes a day", l)),
            mind,
            if m.watch_out { "; every animal of the first mind keeps the watching count of the second's (--watch-out)" } else { "" }
        ));
    }
    if let Some(d) = mo.soft_at {
        s.push_str(&format!("change soft from run day {} (minute {}): a strike on a thing begun then or later does its striker no damage, for every animal (the damage booked to the act is taken back when it closes)\n", d, d * DAY));
    }
    if let Some(d) = mo.reborn_at {
        s.push_str(&format!("every living animal's mind made afresh (as at birth) at the first minute of day {}\n", d));
    }
    if let Some(d) = mo.hold_at {
        s.push_str(&format!("every living animal's mind state saved at the first minute of day {} and loaded back at the first minute of every later day\n", d));
    }
    if mo.resave {
        if let Some(d) = mo.hold_at.or(mo.resave_at) {
            s.push_str(&format!("resave on: from the first minute of day {} every living animal's brain is saved and loaded back at the first minute of every day (a held brain from the hold's save)\n", d));
        }
    }
    if e15.change_seed.is_some() {
        let names: Vec<String> = r.iter().enumerate().map(|(i, p)| format!("world {}: {}", lo + i as u64, p.change_drawn.unwrap_or("none"))).collect();
        s.push_str(&format!("harm's instance drawn by seed {}: {}\n", e15.change_seed.unwrap(), names.join("; ")));
        let cands: Vec<String> = r
            .iter()
            .enumerate()
            .map(|(i, p)| format!("world {}: {}", lo + i as u64, p.change_candidates.iter().map(|(n, k)| format!("{} {}", n, k)).collect::<Vec<_>>().join(", ")))
            .collect();
        s.push_str(&format!(
            "harm's candidates (take-ins in the {} days before the change; harmless foods only; of the three most, the most-eaten and those with at least {} per animal alive at the change day): {}\n",
            crate::world::HARM_INSTANCE_DAYS,
            crate::world::HARM_FLOOR,
            cands.join("; ")
        ));
        let fl: Vec<String> = r
            .iter()
            .enumerate()
            .filter(|(_, p)| !p.change_floored.0.is_empty())
            .map(|(i, p)| format!("world {}: {} (animals alive {})", lo + i as u64, p.change_floored.0.iter().map(|(n, k)| format!("{} {}", n, k)).collect::<Vec<_>>().join(", "), p.change_floored.1))
            .collect();
        s.push_str(&format!("left out by the floor: {}\n", if fl.is_empty() { "none".to_string() } else { fl.join("; ") }));
        // docs/LOG.md E39: one take-in of F's mean weight costs HARM_BITE
        let bites: Vec<String> = r
            .iter()
            .enumerate()
            .map(|(i, p)| match p.change_drawn {
                Some(f) => format!("world {}: {} mean {:.3} g per take-in, harm per gram {:.6}", lo + i as u64, f, p.change_bite.0, p.change_bite.1),
                None => format!("world {}: none", lo + i as u64),
            })
            .collect();
        s.push_str(&format!(
            "harm per take-in of F {} (harm per gram = {} / F's mean grams per take-in over the {} days before the change, all animals){}: {}\n",
            crate::world::HARM_BITE,
            crate::world::HARM_BITE,
            crate::world::HARM_INSTANCE_DAYS,
            if e15.change == CH_HARM { "; set" } else { "; worked out, not set (no change)" },
            bites.join("; ")
        ));
    }
    if !inborn.is_empty() {
        s.push_str(&format!("every mind given an inborn list of {} numbers at its making\n", inborn.len()));
    }
    s.push('\n');
    for &(k, m) in marks.iter() {
        let v: Vec<f64> = r.iter().map(|p| p.alive_at[k] as f64).collect();
        s.push_str(&stat_line(&format!("alive at day {} (of {})", m, animals), &v, 2));
    }
    for &(k, m) in marks.iter() {
        let v: Vec<f64> = r.iter().filter_map(|p| p.fat_at[k]).collect();
        if v.is_empty() {
            s.push_str(&format!("  reserve (fat, kJ) of those alive at day {}: none alive in any world\n", m));
        } else {
            let (mean, lo2, hi2, _) = stats(&v);
            s.push_str(&format!("  reserve (fat, kJ, not capped) of those alive at day {}: mean {:.0}, lowest {:.0}, highest {:.0} over {} worlds with anyone alive\n", m, mean, lo2, hi2, v.len()));
        }
    }
    let share: Vec<f64> = r.iter().map(|p| p.lived.iter().sum::<i64>() as f64 / (p.lived.len().max(1) as f64 * (days * DAY) as f64)).collect();
    s.push_str(&stat_line("share of animal-days lived", &share, 4));
    // reserve at the end: fat in kJ of those alive, not capped; its ratio to the own start; and the capped fat kept
    let mut fat_kj = vec![];
    let mut ratio = vec![];
    let mut capped = vec![];
    for p in r.iter() {
        let alive: Vec<usize> = (0..p.lived.len()).filter(|&i| p.alive_end[i]).collect();
        if alive.is_empty() {
            continue;
        }
        let na = alive.len() as f64;
        fat_kj.push(alive.iter().map(|&i| p.fat_end[i]).sum::<f64>() / na);
        ratio.push(alive.iter().map(|&i| p.fat_end[i] / p.fat0[i]).sum::<f64>() / na);
        capped.push(alive.iter().map(|&i| (p.fat_end[i] / p.fat0[i]).min(1.0).max(0.0)).sum::<f64>() / na);
    }
    let fat_start = r.iter().map(|p| p.fat0.iter().sum::<f64>() / p.fat0.len().max(1) as f64).sum::<f64>() / n as f64;
    if fat_kj.is_empty() {
        s.push_str(&format!("  reserve at day {}: none alive in any world (reserve at the start {:.0} kJ)\n", days, fat_start));
    } else {
        s.push_str(&format!("  reserve at day {} (fat, kJ; per world the mean over those alive; {} worlds with anyone alive; start {:.0} kJ):\n", days, fat_kj.len(), fat_start));
        s.push_str(&stat_line("  reserve in kJ, not capped", &fat_kj, 0));
        s.push_str(&stat_line("  reserve / own reserve at the start, not capped", &ratio, 4));
        s.push_str(&stat_line("  fat kept, capped at 1 (the old judge's figure)", &capped, 4));
    }
    // deaths by cause, with the day
    let mut by: std::collections::BTreeMap<String, Vec<i64>> = std::collections::BTreeMap::new();
    let mut src: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
    for p in r.iter() {
        for (ci, c) in p.causes.iter().enumerate() {
            if let Some((cause, main)) = c {
                by.entry(need_of(cause).to_string()).or_default().push(p.lived[ci] / DAY + 1);
                if *cause == "damage" {
                    *src.entry(main).or_default() += 1;
                }
            }
        }
    }
    if by.is_empty() {
        s.push_str("  deaths: none\n");
    }
    for (cause, ds) in by.iter_mut() {
        ds.sort();
        s.push_str(&format!("  deaths by {}: {} over the worlds; day of death median {}, earliest {}, latest {}\n", cause, ds.len(), ds[ds.len() / 2], ds[0], ds[ds.len() - 1]));
    }
    if !src.is_empty() {
        let t: Vec<String> = src.iter().map(|(k, v)| format!("{} {}", k, v)).collect();
        s.push_str(&format!("  deaths by damage, by the largest source of damage over the life: {}\n", t.join(", ")));
    }
    // decay's books
    let nm = r[0].mat_names.len();
    let dkj: Vec<f64> = r.iter().map(|p| p.decay_kj.iter().sum::<f64>()).collect();
    s.push_str(&stat_line("food removed by decay, kJ per world", &dkj, 0));
    let aged: Vec<f64> = r.iter().map(|p| p.aged.1).collect();
    s.push_str(&stat_line("food removed as things that wander reach the end of their life, kJ per world", &aged, 0));
    let mut by_mat = vec![];
    for m in 0..nm {
        let cnt = r.iter().map(|p| p.decay_n[m]).sum::<u64>() as f64 / n as f64;
        let kj = r.iter().map(|p| p.decay_kj[m]).sum::<f64>() / n as f64;
        if cnt > 0.0 {
            by_mat.push(format!("{} {:.1} things, {:.0} kJ", r[0].mat_names[m], cnt, kj));
        }
    }
    if !by_mat.is_empty() {
        s.push_str(&format!("  removed by decay, mean per world by material: {}\n", by_mat.join("; ")));
    }
    s.push_str(&format!("  things that wander gone of age, mean per world: {:.1}\n", r.iter().map(|p| p.aged.0).sum::<u64>() as f64 / n as f64));
    // the mind's own counts (the knower's ways), summed over the worlds
    let mut tallies = vec![];
    for p in r.iter() {
        crate::knower::add_tallies(&mut tallies, &p.tallies);
    }
    // MEASURING only: kept for `--tallies-out` (the text is as before)
    if let Ok(mut g) = LAST_TALLIES.lock() {
        *g = tallies.clone();
    }
    if !tallies.is_empty() {
        s.push_str(&format!("\nsummed over the {} worlds: ", n));
        s.push_str(&crate::knower::tally_text(&tallies));
        s.push_str(&crate::finder::tally_text(&tallies));
    }
    // things lying on the ground
    s.push_str("\nthings lying on the ground (place ground, not attached; contents not counted), mean over the worlds:\n");
    s.push_str(&format!("  {:<20}", "material"));
    for &(_, m) in marks.iter() {
        s.push_str(&format!("\tday {}", m));
    }
    s.push('\n');
    let mut tot = vec![0.0; marks.len()];
    for mi in 0..nm {
        let vals: Vec<f64> = marks.iter().map(|&(k, _)| r.iter().map(|p| p.ground[k].get(mi).cloned().unwrap_or(0) as f64).sum::<f64>() / n as f64).collect();
        if vals.iter().all(|&v| v == 0.0) {
            continue;
        }
        s.push_str(&format!("  {:<20}", r[0].mat_names[mi]));
        for (j, v) in vals.iter().enumerate() {
            s.push_str(&format!("\t{:.1}", v));
            tot[j] += v;
        }
        s.push('\n');
    }
    s.push_str(&format!("  {:<20}", "all"));
    for v in tot.iter() {
        s.push_str(&format!("\t{:.1}", v));
    }
    s.push('\n');
    // per world
    s.push_str("\nper world: seed, alive at the marks, share of animal-days lived, reserve kJ of the living (mean), food removed by decay kJ, deaths (cause@day)\n");
    for (i, p) in r.iter().enumerate() {
        let mut d: Vec<(i64, String)> = vec![];
        for (ci, c) in p.causes.iter().enumerate() {
            if let Some((cause, _)) = c {
                d.push((p.lived[ci], format!("{}@d{}", need_of(cause), p.lived[ci] / DAY + 1)));
            }
        }
        d.sort();
        let deaths = if d.is_empty() { "none".to_string() } else { d.into_iter().map(|x| x.1).collect::<Vec<_>>().join(",") };
        let alive: Vec<usize> = (0..p.lived.len()).filter(|&j| p.alive_end[j]).collect();
        let res = if alive.is_empty() { "none alive".to_string() } else { format!("{:.0}", alive.iter().map(|&j| p.fat_end[j]).sum::<f64>() / alive.len() as f64) };
        let al: Vec<String> = marks.iter().map(|&(k, _)| p.alive_at[k].to_string()).collect();
        s.push_str(&format!("    {}\t{}\t{:.4}\t{}\t{:.0}\t{}\n", lo + i as u64, al.join("\t"), share[i], res, p.decay_kj.iter().sum::<f64>(), deaths));
    }
    // docs/LOG.md E27, E28: the window's intake and animal-days lived, a reading only
    if let Some((a, b)) = mo.window {
        let (a, b) = (a.max(1), b.min(days));
        s.push_str(&format!(
            "\nwindow, run days {} to {} (a reading only): per world: seed; kJ eaten by all the animals; animal-days lived (minutes lived in the window / {}); kJ eaten per animal-day lived; animal-days with a budget; kJ eaten per animal per day of the window, the dead counted as eating nothing (kJ / (animals x {} days)); take-ins in the window; of them, those that gave no energy and no water; take-ins over the whole run; of them, those that gave nothing; take-ins in the window that did damage (harmful bites)\n",
            a, b, DAY, b - a + 1
        ));
        for (i, p) in r.iter().enumerate() {
            let kj: f64 = (a - 1..b).map(|d| p.daily_kj.get(d as usize).copied().unwrap_or(0.0)).sum();
            let nb: u64 = (a - 1..b).map(|d| p.daily_n.get(d as usize).copied().unwrap_or(0)).sum();
            let (t0, t1) = ((a - 1) * DAY, b * DAY);
            let mins: i64 = p.lived.iter().map(|&l| (l.min(t1) - t0).max(0)).sum();
            let ad = mins as f64 / DAY as f64;
            let per = if ad > 0.0 { format!("{:.1}", kj / ad) } else { "-".to_string() };
            let n = p.lived.len().max(1) as f64;
            let per_all = kj / (n * (b - a + 1) as f64);
            let tw: (u64, u64, u64) = (a - 1..b).filter_map(|d| p.takein_daily.get(d as usize)).fold((0, 0, 0), |s, x| (s.0 + x.0, s.1 + x.1, s.2 + x.2));
            let ta: (u64, u64) = p.takein_daily.iter().fold((0, 0), |s, x| (s.0 + x.0, s.1 + x.1));
            s.push_str(&format!("    window {}\t{:.0}\t{:.3}\t{}\t{}\t{:.1}\t{}\t{}\t{}\t{}\t{}\n", lo + i as u64, kj, ad, per, nb, per_all, tw.0, tw.1, ta.0, ta.1, tw.2));
        }
        // docs/LOG.md third re-check, item 2 (version 3): the drawn food's take-ins over the window, read the same way
        // with the change and with --change none (`learn-check` reads two such files)
        if e15.change_seed.is_some() {
            s.push_str(&format!(
                "item 2, run days {} to {}: per world: seed; the candidates with their take-ins in the {} days before day {}; the food F drawn; take-ins of F in the window (all the animals); take-ins of F per animal ({} animals); animal-days lived in the window; T, take-ins of all food things (dry kJ above zero) in the window (all the animals); T per animal\n",
                a, b, crate::world::HARM_INSTANCE_DAYS, e15.change_at, animals
            ));
            for (i, p) in r.iter().enumerate() {
                let fw: u64 = (a - 1..b).map(|d| p.drawn_daily.get(d as usize).copied().unwrap_or(0)).sum();
                let tw: u64 = (a - 1..b).map(|d| p.food_daily.get(d as usize).copied().unwrap_or(0)).sum();
                let (t0, t1) = ((a - 1) * DAY, b * DAY);
                let mins: i64 = p.lived.iter().map(|&l| (l.min(t1) - t0).max(0)).sum();
                let cands: Vec<String> = p.change_candidates.iter().map(|(n, k)| format!("{} {}", n, k)).collect();
                s.push_str(&format!(
                    "    item2 {}\t{}\t{}\t{}\t{:.3}\t{:.3}\t{}\t{:.3}\n",
                    lo + i as u64,
                    cands.join(", "),
                    p.change_drawn.unwrap_or("none"),
                    fw,
                    fw as f64 / animals.max(1) as f64,
                    mins as f64 / DAY as f64,
                    tw,
                    tw as f64 / animals.max(1) as f64
                ));
            }
            // the fifth re-check: the wide learner's extra materials marked harmful (how many marks over its animals)
            let wide: Vec<String> = r
                .iter()
                .enumerate()
                .filter_map(|(i, p)| {
                    let m: Vec<String> = p
                        .tallies
                        .iter()
                        .filter(|e| e.0 >= crate::finder::T_WIDE_BASE && e.0 < crate::finder::T_WIDE_BASE + 1_000_000)
                        .map(|e| format!("{} x{}", p.mat_names.get((e.0 - crate::finder::T_WIDE_BASE) as usize).copied().unwrap_or("?"), e.1))
                        .collect();
                    if m.is_empty() {
                        None
                    } else {
                        Some(format!("world {}: {}", lo + i as u64, m.join(", ")))
                    }
                })
                .collect();
            if !wide.is_empty() {
                s.push_str(&format!("the wide learner's extra materials marked harmful (marks over its animals): {}\n", wide.join("; ")));
            }
            s.push_str(&looks_text(&r, lo, e15.change_at));
        }
        s.push_str("per world: seed; mean fat (kJ) of the living at the marks (- when none alive)");
        for &(_, m) in marks.iter() {
            s.push_str(&format!(" d{}", m));
        }
        s.push('\n');
        for (i, p) in r.iter().enumerate() {
            let f: Vec<String> = marks.iter().map(|&(k, _)| p.fat_at[k].map_or("-".to_string(), |x| format!("{:.0}", x))).collect();
            s.push_str(&format!("    fat {}\t{}\n", lo + i as u64, f.join("\t")));
        }
    }
    // docs/LOG.md E16: the ledger of each world, when kept
    if r.iter().any(|p| p.ledger.is_some()) {
        s.push_str("\nledger (docs/LOG.md E16), per world, from the first minute to the last:\n");
        for (i, p) in r.iter().enumerate() {
            if let Some((text, rk, rg, grown)) = p.ledger.as_ref() {
                s.push_str(&format!("  world {}: residual {:.6} kJ ({:.3e} of the {:.0} kJ grown and placed), {:.6} g of dry matter\n", lo + i as u64, rk, rk / grown, grown, rg));
                s.push_str(text);
            }
        }
    }
    s.push_str(&format!(
        "\nper world and block of {} days (per animal-day lived in the block: kJ eaten, minutes resting / handling / moving; alive at the block's end{}):\n",
        A_BLOCK,
        if food { "; reserve (fat, kJ) of those alive at the block's end, mean" } else { "" }
    ));
    for (i, p) in r.iter().enumerate() {
        let cells: Vec<String> = p
            .blocks
            .iter()
            .enumerate()
            .map(|(k, (v, ad, al))| {
                let a = (*ad).max(1) as f64;
                let res = if !food {
                    String::new()
                } else {
                    match p.block_fat[k] {
                        Some(f) => format!(", reserve {:.0}", f),
                        None => ", reserve -".to_string(),
                    }
                };
                format!("d{}-{}: {:.0} kJ, {:.0}/{:.0}/{:.0} min, alive {}{}", k as i64 * A_BLOCK + 1, ((k as i64 + 1) * A_BLOCK).min(p.days), v[0] / a, v[1] / a, v[2] / a, v[3] / a, al, res)
            })
            .collect();
        s.push_str(&format!("    {}: {}\n", lo + i as u64, cells.join("; ")));
    }
    // docs/LOG.md E17: the measures, when kept
    let mut diary = String::new();
    let ms: Vec<&crate::measures::Res> = r.iter().filter_map(|p| p.meas.as_ref()).collect();
    if ms.len() == r.len() && !ms.is_empty() {
        if let Some(d) = mo.freeze_at {
            s.push_str(&format!("\nmeasure 2's harness: every mind told to stop learning at the first minute of day {}\n", d));
        }
        let (t, d) = crate::measures::text(mind, lo, &ms);
        s.push_str(&t);
        diary = d;
        s.push_str(&known_text(&r));
    }
    if mo.worlds {
        *WORLD_ROWS.lock().unwrap() = world_rows(mind, lo, hi, days, animals, &marks, &r);
    }
    let mut rows = String::new();
    if mo.animals {
        match m2.as_ref() {
            None => {
                rows.push_str(&crate::animals::header(&marks));
                for (i, p) in r.iter().enumerate() {
                    if let Some(a) = p.animals.as_ref() {
                        rows.push_str(&crate::animals::text(lo + i as u64, a, &marks));
                    }
                }
            }
            Some(m) => {
                // a world of two kinds of mind (`--mind2`): the animal, block and day rows end with the animal's mind
                let first = animals.saturating_sub(m.count) as usize;
                let h = crate::animals::header(&marks);
                rows.push_str(h.trim_end_matches('\n'));
                rows.push_str("\tmind (animal, block and day rows; --mind2)\n");
                for (i, p) in r.iter().enumerate() {
                    if let Some(a) = p.animals.as_ref() {
                        for l in crate::animals::text(lo + i as u64, a, &marks).lines() {
                            rows.push_str(l);
                            let f: Vec<&str> = l.splitn(4, '\t').collect();
                            if matches!(f[0], "animal" | "block" | "day") && f.len() > 2 {
                                let ci: usize = f[2].parse().unwrap_or(0);
                                rows.push('\t');
                                rows.push_str(if ci >= first { &m.name } else { mind });
                            }
                            rows.push('\n');
                        }
                    }
                }
            }
        }
        // the known-dud count's rows, a kind of their own after all the others (`grep -v '^known'` gives the file without it)
        if mo.on {
            rows.push_str(&known_rows(lo, &r));
        }
        // the harm rows (`--harm-rows on`), after all the others (`grep -v '^harm'` gives the file without them)
        if mo.harm {
            for p in r.iter() {
                rows.push_str(&p.harm);
            }
        }
        // the habits sheet's rows (`--habits on`: kinds hact, hfresh, hbel, hday; habits.rs), after all the others
        if mo.habits {
            for p in r.iter() {
                rows.push_str(&p.habits);
            }
        }
    }
    let mut drows = String::new();
    if mo.decisions.is_some() {
        drows.push_str(&crate::decisions::header());
        for p in r.iter() {
            if let Some(d) = p.decisions.as_ref() {
                drows.push_str(d);
            }
        }
    }
    (s, secs, diary, rows, drows)
}

/// The known-dud count's thirds of the life in the judge's text: run days 1-13, 14-26, 27-40, days 14-40, all days.
const KNOWN_SPANS: [(&str, &[usize]); 5] = [("d1-13", &[0]), ("d14-26", &[1]), ("d27-40", &[2]), ("d14-40", &[1, 2]), ("all", &[0, 1, 2, 3])];

/// The known-dud count summed over the animals and worlds (`--measures on`): for each act, by third of the life, the
/// uses on a thing a day lived and the shares (i) to (v).
fn known_text(r: &[PenYearA]) -> String {
    use crate::boundary::KNOWN_NAMES;
    let mut days = [0u64; 4];
    let mut n = [[[0u64; 11]; 4]; 6];
    for p in r.iter() {
        for k in p.known.iter().flatten() {
            for t in 0..4 {
                days[t] += k.days[t] as u64;
                for a in 0..6 {
                    for c in 0..11 {
                        n[a][t][c] += k.n[a][t][c];
                    }
                }
            }
        }
    }
    let mut s = String::from("\nknown duds (a reading only): each decision's act on a thing (or water), sorted by what the world's truth and the animal's own\n");
    s.push_str("completed acts say of that thing: (i) a take-in on it brings energy or water now (the decision print's marks; for every act the\n");
    s.push_str("take-in mark of the thing); not (i): (ii) a known dud (this animal completed 5 or more acts of that kind on that material, none\n");
    s.push_str("brought anything), (iii) tried 1 to 4 times, none brought anything, (iv) never tried, (v) a material that has paid this animal\n");
    s.push_str("before with that act. per act and span: animal-days, uses on a thing a day, shares (i) to (v), uses on no thing; for (v) the\n");
    s.push_str("uses within reach (1 cell) and with the fullness reading a half or over\n");
    for (a, name) in KNOWN_NAMES.iter().enumerate() {
        for (span, ts) in KNOWN_SPANS.iter() {
            let ad: u64 = ts.iter().map(|&t| days[t]).sum();
            let mut c = [0u64; 11];
            for &t in ts.iter() {
                for j in 0..11 {
                    c[j] += n[a][t][j];
                }
            }
            if ad == 0 {
                continue;
            }
            let u = c[0].max(1) as f64;
            let v = c[5].max(1) as f64;
            s.push_str(&format!(
                "  {} {}: animal-days {}, uses {} ({:.2} a day); (i) {:.1}% (ii) {:.1}% (iii) {:.1}% (iv) {:.1}% (v) {:.1}%; no thing {}; (v) within reach {:.1}%, full a half or over {:.1}%\n",
                name,
                span,
                ad,
                c[0],
                c[0] as f64 / ad as f64,
                100.0 * c[1] as f64 / u,
                100.0 * c[2] as f64 / u,
                100.0 * c[3] as f64 / u,
                100.0 * c[4] as f64 / u,
                100.0 * c[5] as f64 / u,
                c[6],
                100.0 * (c[9] + c[10]) as f64 / v,
                100.0 * (c[8] + c[10]) as f64 / v
            ));
        }
    }
    s
}

/// The known-dud count's rows of the per-animal file: a column row, then per world, animal, act and third of the life
/// (run days 1-13, 14-26, 27-40, 41 on) the days it decided on and the cells `boundary::KNOWN_CELLS`.
fn known_rows(lo: u64, r: &[PenYearA]) -> String {
    use crate::boundary::{KNOWN_NAMES, KNOWN_CELLS};
    let mut s = String::from("known\tseed\tanimal\tact\tdays_from\tdays");
    for c in KNOWN_CELLS.iter() {
        s.push('\t');
        s.push_str(c);
    }
    s.push('\n');
    for (i, p) in r.iter().enumerate() {
        let thirds = if p.days > 40 { 4 } else { 3 };
        for (ci, k) in p.known.iter().enumerate() {
            if let Some(k) = k {
                for (a, name) in KNOWN_NAMES.iter().enumerate() {
                    for t in 0..thirds {
                        s.push_str(&format!("known\t{}\t{}\t{}\t{}\t{}", lo + i as u64, ci, name, [1, 14, 27, 41][t], k.days[t]));
                        for c in k.n[a][t].iter() {
                            s.push_str(&format!("\t{}", c));
                        }
                        s.push('\n');
                    }
                }
            }
        }
    }
    s
}

/// The per-world rows (`--worlds-out FILE`): from each world's per-animal readings, so they agree with the per-animal
/// file. Born: the animals the file has a row for (founders and any born later); animal-days and kJ eaten: the sums of
/// its block rows; kJ a day lived: their ratio; alive: alive at the end of the run; at or above birth fat: alive, and
/// fat at the last mark at or above fat at mark 0, each rounded to whole kJ as the file prints them (`-` without a mark
/// 0); deaths by the cause the world gave (thirst, hunger, damage of any source, any other).
fn world_rows(mind: &str, lo: u64, hi: u64, days: i64, animals: u32, marks: &[(usize, i64)], r: &[PenYearA]) -> String {
    let m0 = marks.iter().find(|&&(_, m)| m == 0).map(|&(k, _)| k);
    let ml = marks.last().map(|&(k, _)| k);
    let mut s = format!("# per-world rows (judge --worlds-out): mind {}, worlds {}..{}, {} days, {} animals to a world at the start\n", mind, lo, hi, days, animals);
    s.push_str("# born: animal rows of the per-animal file; animal_days, kJ: sums of its block rows; kJ_a_day: their ratio; alive: at the end of the run;\n");
    s.push_str("# fat_up: alive with fat at the last mark at or above fat at mark 0 (whole kJ, - without mark 0); deaths by the world's cause\n");
    s.push_str("# world\tseed\tborn\tanimal_days\tkJ\tkJ_a_day\talive\tfat_up\tthirst\thunger\tdamage\tother\n");
    for (i, p) in r.iter().enumerate() {
        let a = match p.animals.as_ref() {
            Some(a) => a,
            None => continue,
        };
        let (mut ad, mut kj, mut alive, mut up) = (0u64, 0.0f64, 0u32, 0u32);
        let mut deaths = [0u32; 4];
        for x in a.iter() {
            for b in x.blocks.iter() {
                ad += b.days;
                kj += b.kj;
            }
            match x.death.as_ref() {
                None => {
                    alive += 1;
                    let f = |k: Option<usize>| k.and_then(|k| x.fat_marks.get(k).copied().flatten()).map(|v| format!("{:.0}", v).parse::<f64>().unwrap_or(0.0));
                    if let (Some(f0), Some(fl)) = (f(m0), f(ml)) {
                        if fl >= f0 {
                            up += 1;
                        }
                    }
                }
                Some((_, c)) => {
                    let k = if c == "water" {
                        0
                    } else if c == "energy" {
                        1
                    } else if c.starts_with("damage") {
                        2
                    } else {
                        3
                    };
                    deaths[k] += 1;
                }
            }
        }
        let upt = if m0.is_some() { up.to_string() } else { "-".to_string() };
        s.push_str(&format!(
            "world\t{}\t{}\t{}\t{:.3}\t{:.3}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            lo + i as u64,
            a.len(),
            ad,
            kj,
            if ad > 0 { kj / ad as f64 } else { 0.0 },
            alive,
            upt,
            deaths[0],
            deaths[1],
            deaths[2],
            deaths[3]
        ));
    }
    s
}

/// "on" or "off" for a flag.
/// MEASURING only: the minds' report counts of the last world-A judge run, summed over the worlds (`--tallies-out`)
static LAST_TALLIES: std::sync::Mutex<Vec<(u32, u64)>> = std::sync::Mutex::new(Vec::new());

pub fn on_off(flag: &str, v: &str) -> Result<bool, String> {
    match v {
        "on" => Ok(true),
        "off" => Ok(false),
        _ => Err(format!("{} on|off, got {}", flag, v)),
    }
}

/// `judge --mind NAME [--genome FILE] --seeds A..B [--threads N] --out FILE [--lives-out DIR] [--sealed] [--world a [--decay on]]`
pub fn judge_command(rest: &[String], genome: Option<&str>) -> Result<(), String> {
    let usage = "judge --mind NAME [--genome FILE] --seeds A..B [--threads N] --out FILE [--lives-out DIR] [--sealed] [--world a [--decay on|off] [--food old|rate] [--days D] [--animals N] [--reach on|off] [--yield on|off (default: as --reach)] [--look-limit M] [--readings plain|old] [--tired cost|off] [--looks dealt|fixed] [--dead body|off] [--ledger on|off] [--change NAME --change-at D] [--start-day Y] [--fat-limit F] [--sizes dealt|fixed] [--ground dealt|fixed] [--marks D,D,...] [--measures on|off] [--diary FILE] [--animals-out FILE] [--decisions-out FILE [--decisions-days A..B]] [--push-out FILE [--push-test N (default 20)]] [--bites-out FILE] [--forget fewest|oldest] [--mem 256|1024] [--blend count|evidence|evidence-reserve][--records-out FILE] [--pick-harm X] [--harm-rows on|off] [--habits on|off][--worlds-out FILE] [--mind2 NAME --mind2-count K [--inborn2 FILE] [--look-limit2 M] [--watch-out FILE]] [--change soft --change-at D] [--freeze-at D] [--freeze-learning-at D] [--contract 1|2|3 [--watch on|off] [--contract-off clock,rows,reserve,order,sort,touch,appetite (appetite: contract 3 only) (for diagnosis only: those parts of contract 2 as under contract 1)]] [--reborn-at D] [--hold-at D] [--inborn FILE (at most 64 numbers; each rounded to a multiple of 1/256 within -8 and 8) [--inborn-shuffle SEED] [--inborn-zero on|off] [--inborn-scale F]] [--told new|old] [--window A..B]]";
    let mut mo = Meas::default();
    let mut inborn: Vec<f64> = vec![];
    let mut shuffle: Option<u64> = None;
    let mut inborn_zero = false;
    let mut inborn_scale: Option<f64> = None;
    let mut diary_out: Option<String> = None;
    let mut animals_out: Option<String> = None;
    let mut tallies_out: Option<String> = None;
    let mut past_cap = false;
    let mut decisions_out: Option<String> = None;
    let mut decisions_days: (i64, i64) = (1, 20);
    let mut push_out: Option<String> = None;
    let mut bites_out: Option<String> = None;
    let mut worlds_out: Option<String> = None;
    let mut watch_out: Option<String> = None;
    let mut soft = false;
    let mut tender_lines: Option<(f64, f64)> = None;
    let (mut forget_oldest, mut mem_n, mut records_out): (Option<bool>, Option<usize>, Option<String>) = (None, None, None);
    let mut pick_harm: Option<f64> = None;
    // the harm rows (a reading only): off unless `--harm-rows on`
    let mut harm_rows = false;
    // the habits sheet (a reading only): off unless `--habits on`
    let mut habits_on = false;
    // arm E: how the brain-a family's guess mixes the general part and the record (false: by the count, today's rule)
    let mut blend_evidence = false;
    let mut blend_ev_reserve = false;
    let (mut mind2, mut mind2_count, mut inborn2_file, mut look_limit2): (Option<String>, Option<u32>, Option<String>, Option<i64>) = (None, None, None, None);
    let mut push_every: Option<u64> = None;
    let mut marks: Vec<i64> = A_MARKS.to_vec();
    let mut e15 = crate::situations::E15::default();
    let (mut mind, mut seeds, mut threads, mut out, mut lives, mut sealed) = (String::new(), None, 1usize, String::new(), None, false);
    let (mut world_a, mut decay, mut days, mut food, mut animals) = (false, false, CAL_A.year, false, 12u32);
    let (mut reach, mut yields): (bool, Option<bool>) = (false, None);
    let mut i = 0;
    while i < rest.len() {
        let f = rest[i].as_str();
        if f == "--sealed" {
            sealed = true;
            i += 1;
            continue;
        }
        let v = rest.get(i + 1).cloned().ok_or(format!("{} needs a value; {}", f, usage))?;
        // `--change soft` is made in the boundary (not one of the world's changes); its day is `--change-at D`
        if f == "--change" && v == "soft" {
            soft = true;
            i += 2;
            continue;
        }
        if e15.flag(f, &v)? {
            i += 2;
            continue;
        }
        match f {
            "--mind" => mind = v,
            "--seeds" => {
                let (a, b) = v.split_once("..").ok_or(format!("--seeds A..B, got {}", v))?;
                let a: u64 = a.parse().map_err(|_| format!("--seeds A..B, got {}", v))?;
                let b: u64 = b.parse().map_err(|_| format!("--seeds A..B, got {}", v))?;
                if a > b {
                    return Err(format!("--seeds A..B with A at most B, got {}", v));
                }
                seeds = Some((a, b));
            }
            "--threads" => threads = v.parse::<usize>().ok().filter(|&t| t >= 1).ok_or(format!("--threads N (1 or more), got {}", v))?,
            "--out" => out = v,
            "--lives-out" => lives = Some(v),
            "--world" => {
                world_a = match v.as_str() {
                    "a" => true,
                    "old" | "t2" => false,
                    _ => return Err(format!("--world a (or old), got {}", v)),
                }
            }
            "--decay" => decay = v == "on",
            "--food" => {
                food = match v.as_str() {
                    "rate" => true,
                    "old" => false,
                    _ => return Err(format!("--food rate (or old), got {}", v)),
                }
            }
            "--days" => days = v.parse::<i64>().ok().filter(|&d| d >= 1).ok_or(format!("--days D, got {}", v))?,
            "--animals" => animals = v.parse::<u32>().ok().filter(|&n| (1..=12).contains(&n)).ok_or(format!("--animals N (1 to 12), got {}", v))?,
            "--reach" => reach = on_off("--reach", &v)?,
            "--yield" => yields = Some(on_off("--yield", &v)?),
            "--measures" => mo.on = on_off("--measures", &v)?,
            "--diary" => diary_out = Some(v),
            "--animals-out" => animals_out = Some(v),
            "--tallies-out" => tallies_out = Some(v),
            "--past-cap" => past_cap = on_off("--past-cap", &v)?,
            "--decisions-out" => decisions_out = Some(v),
            "--push-out" => push_out = Some(v),
            "--bites-out" => bites_out = Some(v),
            // arm M: which record leaves a full memory of the brain-a family, its size, and the count of different records
            "--forget" => {
                forget_oldest = Some(match v.as_str() {
                    "fewest" => false,
                    "oldest" => true,
                    _ => return Err(format!("--forget fewest|oldest, got {}", v)),
                })
            }
            "--blend" => {
                (blend_evidence, blend_ev_reserve) = match v.as_str() {
                    "count" => (false, false),
                    "evidence" => (true, false),
                    "evidence-reserve" => (true, true),
                    _ => return Err(format!("--blend count|evidence|evidence-reserve, got {}", v)),
                }
            }
            // arm P: the bar on a random pick's blended damage guess (units of the damage reading); absent: today's draw
            "--pick-harm" => pick_harm = Some(v.parse::<f64>().ok().filter(|x| x.is_finite()).ok_or(format!("--pick-harm X (a number), got {}", v))?),
            "--habits" => {
                habits_on = match v.as_str() {
                    "on" => true,
                    "off" => false,
                    _ => return Err(format!("--habits on|off, got {}", v)),
                }
            }
            "--harm-rows" => {
                harm_rows = match v.as_str() {
                    "on" => true,
                    "off" => false,
                    _ => return Err(format!("--harm-rows on|off, got {}", v)),
                }
            }
            "--mem" => mem_n =Some(v.parse::<usize>().ok().filter(|&n| n == 256 || n == 1024).ok_or(format!("--mem 256|1024, got {}", v))?),
            "--records-out" => records_out = Some(v),
            "--watch-out" => watch_out = Some(v),
            "--mind2" => mind2 = Some(v),
            "--mind2-count" => mind2_count = Some(v.parse::<u32>().ok().filter(|&k| k > 0).ok_or(format!("--mind2-count K (a whole number above 0), got {}", v))?),
            "--inborn2" => inborn2_file = Some(v),
            "--look-limit2" => look_limit2 = Some(v.parse::<i64>().ok().filter(|&m| m >= 0).ok_or(format!("--look-limit2 M (minutes, 0 for none), got {}", v))?),
            "--worlds-out" => worlds_out = Some(v),
            // the Tender's two lines (the lead's limits: water share 1/3 to 1/2, reserve line 0.85 to 1)
            "--tender-lines" => {
                let p: Vec<f64> = v.split(',').filter_map(|x| x.parse::<f64>().ok()).collect();
                if p.len() != 2 || !(p[0] >= 1.0 / 3.0 - 1e-9 && p[0] <= 0.5) || !(p[1] >= 0.85 - 1e-9 && p[1] <= 1.0) {
                    return Err(format!("--tender-lines WATER,RESERVE (water 1/3 to 0.5, reserve 0.85 to 1), got {}", v));
                }
                tender_lines = Some((p[0], p[1]));
            }
            "--push-test" => push_every = Some(v.parse::<u64>().ok().filter(|&n| n >= 1).ok_or(format!("--push-test N (every N-th decision, N at least 1), got {}", v))?),
            "--decisions-days" => {
                let (a, b) = v.split_once("..").ok_or(format!("--decisions-days A..B, got {}", v))?;
                let a: i64 = a.parse().map_err(|_| format!("--decisions-days A..B, got {}", v))?;
                let b: i64 = b.parse().map_err(|_| format!("--decisions-days A..B, got {}", v))?;
                if a < 1 || a > b {
                    return Err(format!("--decisions-days A..B with 1 <= A <= B, got {}", v));
                }
                decisions_days = (a, b);
            }
            "--freeze-at" => mo.freeze_at = Some(v.parse::<i64>().ok().filter(|&d| d >= 0).ok_or(format!("--freeze-at D (a run day), got {}", v))?),
            "--freeze-learning-at" => mo.freeze_learning_at = Some(v.parse::<i64>().ok().filter(|&d| d >= 0).ok_or(format!("--freeze-learning-at D (a run day), got {}", v))?),
            "--reborn-at" => mo.reborn_at = Some(v.parse::<i64>().ok().filter(|&d| d >= 0).ok_or(format!("--reborn-at D (a run day), got {}", v))?),
            "--hold-at" => mo.hold_at = Some(v.parse::<i64>().ok().filter(|&d| d >= 0).ok_or(format!("--hold-at D (a run day), got {}", v))?),
            "--resave" => mo.resave = on_off("--resave", &v)?,
            "--resave-at" => mo.resave_at = Some(v.parse::<i64>().ok().filter(|&d| d >= 0).ok_or(format!("--resave-at D (a run day), got {}", v))?),
            "--inborn-shuffle" => shuffle = Some(v.parse::<u64>().map_err(|_| format!("--inborn-shuffle SEED (a whole number), got {}", v))?),
            "--inborn-zero" => inborn_zero = on_off("--inborn-zero", &v)?,
            "--inborn-scale" => inborn_scale = Some(v.parse::<f64>().ok().filter(|f| !f.is_nan()).ok_or(format!("--inborn-scale F (a number), got {}", v))?),
            "--window" => {
                let (a, b) = v.split_once("..").ok_or(format!("--window A..B, got {}", v))?;
                let a: i64 = a.parse().map_err(|_| format!("--window A..B, got {}", v))?;
                let b: i64 = b.parse().map_err(|_| format!("--window A..B, got {}", v))?;
                if a < 1 || a > b {
                    return Err(format!("--window A..B with 1 <= A <= B, got {}", v));
                }
                mo.window = Some((a, b));
            }
            "--inborn" => {
                let text = std::fs::read_to_string(&v).map_err(|e| format!("--inborn {}: {}", v, e))?;
                let mut list = vec![];
                for (n, l) in text.lines().enumerate() {
                    let l = l.trim();
                    if l.is_empty() {
                        continue;
                    }
                    list.push(l.parse::<f64>().map_err(|_| format!("--inborn {}: line {} is not a number: {}", v, n + 1, l))?);
                }
                inborn = list;
            }
            "--marks" => {
                marks = v.split(',').map(|x| x.parse::<i64>().map_err(|_| format!("--marks D,D,..., got {}", v))).collect::<Result<Vec<i64>, String>>()?;
            }
            _ => return Err(format!("unknown flag {}; {}", f, usage)),
        }
        i += 2;
    }
    let yields = yields.unwrap_or(reach);
    if mind.is_empty() || out.is_empty() {
        return Err(usage.to_string());
    }
    if (shuffle.is_some() || inborn_zero || inborn_scale.is_some()) && inborn.is_empty() {
        return Err("--inborn-shuffle, --inborn-zero and --inborn-scale need --inborn FILE".to_string());
    }
    // review five B5: at most 64 inborn numbers, shuffled when asked; review six: each rounded to a multiple of 1/256
    // and held within -8 and 8, after the all-zeros list or the scale when asked
    // arms I and T (30 Nov): a list past the cap is handed over only with `--past-cap on`, and the text then says it is
    // not an exam list; the numbers past the cap are rounded and held as the others are
    let n_listed = inborn.len();
    let inborn = if past_cap && n_listed > INBORN_MAX {
        if n_listed > INBORN_PAST_MAX {
            return Err(format!("--inborn: the list has {} numbers; with --past-cap on at most {}", n_listed, INBORN_PAST_MAX));
        }
        if shuffle.is_some() {
            return Err("--inborn-shuffle is not taken with a list past the cap".to_string());
        }
        let rest: Vec<f64> = inborn[INBORN_MAX..].to_vec();
        let mut head = inborn_hand(inborn[..INBORN_MAX].to_vec(), None, inborn_zero, inborn_scale)?;
        if rest.iter().any(|x| x.is_nan()) {
            return Err("--inborn: the list holds a number that is not a number".to_string());
        }
        head.extend(rest.iter().map(|&x| inborn_round(if inborn_zero { 0.0 } else { x * inborn_scale.unwrap_or(1.0) })));
        head
    } else {
        inborn_hand(inborn, shuffle, inborn_zero, inborn_scale)?
    };
    let (lo, hi) = seeds.ok_or(usage.to_string())?;
    if !crate::boundary::known(&mind) {
        return Err(format!("unknown mind {}", mind));
    }
    if touches_sealed(lo, hi) && !sealed {
        return Err(format!("seeds {}..{} include the sealed worlds 101..130; give --sealed to run them", lo, hi));
    }
    if !world_a && (decay || food || days != CAL_A.year || animals != 12 || reach || yields || e15 != crate::situations::E15::default() || marks != A_MARKS.to_vec() || mo != Meas::default() || diary_out.is_some() || !inborn.is_empty()) {
        return Err("--decay, --food, --days, --animals, --reach, --yield, --look-limit, --readings, --tired, --looks, --contract, --watch, --measures, --diary, --freeze-at, --reborn-at, --hold-at, --inborn and --inborn-shuffle are for --world a".to_string());
    }
    if animals_out.is_some() && !world_a {
        return Err("--animals-out is for --world a".to_string());
    }
    if worlds_out.is_some() && !world_a {
        return Err("--worlds-out is for --world a".to_string());
    }
    // the per-world rows are made from the per-animal readings (a reading only; the text is the same)
    mo.animals = animals_out.is_some() || worlds_out.is_some();
    mo.worlds = worlds_out.is_some();
    if decisions_out.is_some() && !world_a {
        return Err("--decisions-out is for --world a".to_string());
    }
    if decisions_out.is_some() {
        mo.decisions = Some(decisions_days);
    }
    // the push test: `--push-out FILE` turns it on, at every 20th decision unless `--push-test N` says otherwise
    if push_every.is_some() && push_out.is_none() {
        return Err("--push-test N needs --push-out FILE".to_string());
    }
    if push_out.is_some() {
        if !world_a {
            return Err("--push-out is for --world a".to_string());
        }
        mo.push = push_every.unwrap_or(20);
    }
    if bites_out.is_some() {
        if !world_a {
            return Err("--bites-out is for --world a".to_string());
        }
        mo.bites = true;
    }
    if harm_rows {
        if !world_a || animals_out.is_none() {
            return Err("--harm-rows on is for --world a with --animals-out".to_string());
        }
        mo.harm = true;
    }
    if habits_on {
        if !world_a || animals_out.is_none() {
            return Err("--habits on is for --world a with --animals-out".to_string());
        }
        mo.habits = true;
    }
    if diary_out.is_some() && !mo.on {
        return Err("--diary needs --measures on".to_string());
    }
    if e15.plain && !crate::boundary::reads_plain(&mind) {
        return Err(crate::boundary::plain_refusal(&mind));
    }
    if e15.contract2 && !e15.plain {
        return Err("--contract 2 needs --readings plain".to_string());
    }
    if e15.contract3 && e15.fat_clock_built {
        return Err("--fat-clock built is refused with --contract 3 (contract 3's fat clock runs early)".to_string());
    }
    if e15.watch && !e15.contract2 {
        return Err("--watch is a setting of --contract 2".to_string());
    }
    if e15.contract_off != 0 && !e15.contract2 {
        return Err("--contract-off (for diagnosis only) is a setting of --contract 2".to_string());
    }
    // review four A8: under contract 2 only the named tools may ask for the whole world or the truth
    if e15.contract2 {
        if let Some(m) = crate::boundary::make(&mind) {
            if let Some(why) = crate::boundary::contract_refusal_as(m.as_ref(), &mind) {
                return Err(why);
            }
        }
    }
    if soft {
        if !world_a {
            return Err("--change soft is for --world a".to_string());
        }
        mo.soft_at = Some(e15.change_at);
    }
    // a world of two kinds of mind (`--mind2 NAME --mind2-count K [--inborn2 FILE] [--look-limit2 M]`, `--watch-out FILE`)
    let m2: Option<Mind2> = match mind2.as_ref() {
        None => {
            if mind2_count.is_some() || inborn2_file.is_some() || look_limit2.is_some() || watch_out.is_some() {
                return Err("--mind2-count, --inborn2, --look-limit2 and --watch-out need --mind2 NAME".to_string());
            }
            None
        }
        Some(n2) => {
            if !world_a {
                return Err("--mind2 is for --world a".to_string());
            }
            let k = mind2_count.ok_or("--mind2 NAME needs --mind2-count K".to_string())?;
            if k > animals {
                return Err(format!("--mind2-count {} is more than the {} animals of a world", k, animals));
            }
            if crate::boundary::make(n2).is_none() || n2 == crate::net::NAME || mind == crate::net::NAME {
                return Err(format!("--mind2 {}: not a boundary mind the judge can make (and not net)", n2));
            }
            if e15.plain && !crate::boundary::reads_plain(n2) {
                return Err(crate::boundary::plain_refusal(n2));
            }
            if e15.contract2 {
                if let Some(m) = crate::boundary::make(n2) {
                    if let Some(why) = crate::boundary::contract_refusal_as(m.as_ref(), n2) {
                        return Err(why);
                    }
                }
            }
            if n2 == crate::finder::NAME_FLINCH || n2 == crate::finder::NAME_MAJORITY {
                return Err("--mind2: the finder that rests while hurt and the majority finder need --told old for the whole world; not made as a second mind".to_string());
            }
            let mut inb2 = vec![];
            if let Some(f) = inborn2_file.as_ref() {
                let text = std::fs::read_to_string(f).map_err(|e| format!("--inborn2 {}: {}", f, e))?;
                for (n, l) in text.lines().enumerate() {
                    let l = l.trim();
                    if l.is_empty() {
                        continue;
                    }
                    inb2.push(l.parse::<f64>().map_err(|_| format!("--inborn2 {}: line {} is not a number: {}", f, n + 1, l))?);
                }
                inb2 = inborn_hand(inb2, None, false, None)?;
            }
            Some(Mind2 { name: n2.clone(), count: k, inborn: inb2, look_limit: look_limit2, watch_out: watch_out.is_some() })
        }
    };
    *MIND2.lock().unwrap() = m2.clone();
    *crate::finder::TENDER_LINES.lock().unwrap() = tender_lines;
    let mem_rule = if forget_oldest.is_some() || mem_n.is_some() || records_out.is_some() {
        if !world_a {
            return Err("--forget, --mem and --records-out are for --world a".to_string());
        }
        Some((forget_oldest.unwrap_or(false), mem_n.unwrap_or(256), records_out.is_some()))
    } else {
        None
    };
    *crate::brains::brain_a::MEM_RULE.lock().unwrap() = mem_rule;
    *crate::brains::brain_a::BLEND_EVIDENCE.lock().unwrap() = blend_evidence;
    *crate::brains::brain_a::BLEND_EV_RESERVE.lock().unwrap() = blend_ev_reserve;
    if pick_harm.is_some() && !world_a {
        return Err("--pick-harm is for --world a".to_string());
    }
    *crate::brains::brain_a::PICK_HARM.lock().unwrap() = pick_harm;
    *crate::brains::brain_a::HABITS.lock().unwrap() = habits_on;
    let text = if world_a {
        if lives.is_some() {
            return Err("--lives-out is not made for world A".to_string());
        }
        let t0 = std::time::Instant::now();
        if (e15.change == CH_MOVE || e15.change == CH_HARM_STAND) && !food {
            return Err("--change move and harm-stand act on the stands of --food rate".to_string());
        }
        // docs/LOG.md fourth re-check: the finder that rests while hurt is the finder left with the old rule
        if mind == crate::finder::NAME_FLINCH || mind == crate::finder::NAME_MAJORITY {
            e15.told_old = true;
        }
        if e15.change_seed.is_some() && e15.change != CH_HARM && e15.change != CH_NONE {
            return Err("--change-seed draws an instance of --change harm (or, with --change none, makes the same draw and changes nothing)".to_string());
        }
        if mo.resave && mo.hold_at.is_none() && mo.resave_at.is_none() {
            return Err("--resave on needs --hold-at D or --resave-at D (the first morning it applies)".to_string());
        }
        let (mut t, secs, diary, animal_rows, decision_rows) = judge_a_c_all(&mind, genome.unwrap_or("none"), lo, hi, threads, decay, food, days, animals, reach, yields, e15, &marks, mo, &inborn);
        if let Some(sd) = shuffle {
            t.push_str(&format!("\nthe inborn list was handed over in an order shuffled by the seeded draw of seed {}\n", sd));
        }
        if inborn_zero {
            t.push_str("\nthe inborn list was handed over as all zeros (--inborn-zero on)\n");
        }
        if let Some(f) = inborn_scale {
            t.push_str(&format!("\nevery inborn number was multiplied by {} before the rounding (--inborn-scale)\n", f));
        }
        if inborn.len() > INBORN_MAX {
            t.push_str(&format!("\nthe inborn list holds {} numbers, past the judge's cap of {} (--past-cap on): NOT AN EXAM LIST\n", inborn.len(), INBORN_MAX));
        }
        if !inborn.is_empty() {
            let l: Vec<String> = inborn.iter().map(|x| format!("{}", x)).collect();
            t.push_str(&format!("the inborn list as handed over (each a multiple of 1/256 within -8 and 8): {}\n", l.join(" ")));
        }
        if let Some(p) = animals_out.as_ref() {
            if let Some(dir) = std::path::Path::new(p).parent() {
                if !dir.as_os_str().is_empty() {
                    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {}", p, e))?;
                }
            }
            std::fs::write(p, animal_rows.as_bytes()).map_err(|e| format!("{}: {}", p, e))?;
        }
        if let Some(p) = tallies_out.as_ref() {
            let g = LAST_TALLIES.lock().map(|g| g.clone()).unwrap_or_default();
            let rows: String = g.iter().map(|(c, v)| format!("{}\t{}\n", c, v)).collect();
            std::fs::write(p, rows.as_bytes()).map_err(|e| format!("{}: {}", p, e))?;
        }
        if let Some(p) = decisions_out.as_ref() {
            if let Some(dir) = std::path::Path::new(p).parent() {
                if !dir.as_os_str().is_empty() {
                    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {}", p, e))?;
                }
            }
            std::fs::write(p, decision_rows.as_bytes()).map_err(|e| format!("{}: {}", p, e))?;
        }
        if let Some(p) = push_out.as_ref() {
            if let Some(dir) = std::path::Path::new(p).parent() {
                if !dir.as_os_str().is_empty() {
                    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {}", p, e))?;
                }
            }
            let rows = std::mem::take(&mut *PUSH_ROWS.lock().unwrap());
            std::fs::write(p, rows.as_bytes()).map_err(|e| format!("{}: {}", p, e))?;
        }
        if let Some(p) = worlds_out.as_ref() {
            if let Some(dir) = std::path::Path::new(p).parent() {
                if !dir.as_os_str().is_empty() {
                    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {}", p, e))?;
                }
            }
            let rows = std::mem::take(&mut *WORLD_ROWS.lock().unwrap());
            std::fs::write(p, rows.as_bytes()).map_err(|e| format!("{}: {}", p, e))?;
        }
        if let Some(p) = records_out.as_ref() {
            if let Some(dir) = std::path::Path::new(p).parent() {
                if !dir.as_os_str().is_empty() {
                    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {}", p, e))?;
                }
            }
            let rows = std::mem::take(&mut *RECORD_ROWS.lock().unwrap());
            std::fs::write(p, rows.as_bytes()).map_err(|e| format!("{}: {}", p, e))?;
        }
        if let Some(p) = bites_out.as_ref() {
            if let Some(dir) = std::path::Path::new(p).parent() {
                if !dir.as_os_str().is_empty() {
                    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {}", p, e))?;
                }
            }
            let rows = std::mem::take(&mut *BITE_ROWS.lock().unwrap());
            std::fs::write(p, rows.as_bytes()).map_err(|e| format!("{}: {}", p, e))?;
        }
        if let Some(p) = diary_out.as_ref() {
            if let Some(dir) = std::path::Path::new(p).parent() {
                if !dir.as_os_str().is_empty() {
                    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {}", p, e))?;
                }
            }
            std::fs::write(p, diary.as_bytes()).map_err(|e| format!("{}: {}", p, e))?;
        }
        if let Some(p) = watch_out.as_ref() {
            if let Some(dir) = std::path::Path::new(p).parent() {
                if !dir.as_os_str().is_empty() {
                    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {}", p, e))?;
                }
            }
            let rows = std::mem::take(&mut *WATCH_ROWS.lock().unwrap());
            std::fs::write(p, rows.as_bytes()).map_err(|e| format!("{}: {}", p, e))?;
        }
        if let Some(m) = m2.as_ref() {
            if !m.inborn.is_empty() {
                let l: Vec<String> = m.inborn.iter().map(|x| format!("{}", x)).collect();
                t.push_str(&format!("the second mind's inborn list as handed over (--inborn2; each a multiple of 1/256 within -8 and 8): {}\n", l.join(" ")));
            }
        }
        if m2.as_ref().map_or(false, |m| m.name == crate::finder::NAME_TENDER) {
            let (ws, rl) = tender_lines.unwrap_or((crate::finder::TENDER_WATER_SHARE, crate::finder::TENDER_RESERVE_LINE));
            t.push_str(&format!("the tender tends only with its water store at or above {:.4} of full and its reserve at or above {:.4} of its starting reserve; otherwise it chooses as the finder\n", ws, rl));
        }
        *MIND2.lock().unwrap() = None;
        *crate::finder::TENDER_LINES.lock().unwrap() = None;
        if let Some((o, n, _)) = mem_rule {
            t.push_str(&format!("arm M: the brain-a family's memory holds {} records; a full memory throws out {}\n", n, if o { "the record longest untouched (then fewer uses, then the older)" } else { "the record with the fewest uses (then the older)" }));
        }
        if blend_ev_reserve {
            t.push_str("arm E2: the brain-a family mixes the general part and a record of 2 or more by the evidence for the reserve only (water, damage and the widening of the guessed harm by the count)\n");
        } else if blend_evidence {
            t.push_str("arm E: the brain-a family mixes the general part and a record of 2 or more by the evidence (reserve, water, damage)\n");
        }
        *crate::brains::brain_a::MEM_RULE.lock().unwrap() = None;
        *crate::brains::brain_a::BLEND_EVIDENCE.lock().unwrap() = false;
        *crate::brains::brain_a::BLEND_EV_RESERVE.lock().unwrap() = false;
        t.push_str(&format!("\nwall: {:.1} s in all with {} threads; one world's {}-day run {:.1} s mean (lowest {:.1}, highest {:.1})\n", t0.elapsed().as_secs_f64(), threads, days, secs.iter().sum::<f64>() / secs.len() as f64, secs.iter().cloned().fold(f64::INFINITY, f64::min), secs.iter().cloned().fold(0.0, f64::max)));
        t
    } else {
        judge_text(&mind, genome.unwrap_or("none"), lo, hi, threads, lives.as_deref())?
    };
    if let Some(dir) = std::path::Path::new(&out).parent() {
        if !dir.as_os_str().is_empty() {
            std::fs::create_dir_all(dir).map_err(|e| format!("{}: {}", out, e))?;
        }
    }
    std::fs::write(&out, text.as_bytes()).map_err(|e| format!("{}: {}", out, e))?;
    Ok(())
}
