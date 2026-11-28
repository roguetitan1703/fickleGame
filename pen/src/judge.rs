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

/// `judge --mind NAME [--genome FILE] --seeds A..B [--threads N] --out FILE [--lives-out DIR] [--sealed]`
pub fn judge_command(rest: &[String], genome: Option<&str>) -> Result<(), String> {
    let usage = "judge --mind NAME [--genome FILE] --seeds A..B [--threads N] --out FILE [--lives-out DIR] [--sealed]";
    let (mut mind, mut seeds, mut threads, mut out, mut lives, mut sealed) = (String::new(), None, 1usize, String::new(), None, false);
    let mut i = 0;
    while i < rest.len() {
        let f = rest[i].as_str();
        if f == "--sealed" {
            sealed = true;
            i += 1;
            continue;
        }
        let v = rest.get(i + 1).cloned().ok_or(format!("{} needs a value; {}", f, usage))?;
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
            _ => return Err(format!("unknown flag {}; {}", f, usage)),
        }
        i += 2;
    }
    if mind.is_empty() || out.is_empty() {
        return Err(usage.to_string());
    }
    let (lo, hi) = seeds.ok_or(usage.to_string())?;
    if !crate::boundary::known(&mind) {
        return Err(format!("unknown mind {}", mind));
    }
    if touches_sealed(lo, hi) && !sealed {
        return Err(format!("seeds {}..{} include the sealed worlds 101..130; give --sealed to run them", lo, hi));
    }
    let text = judge_text(&mind, genome.unwrap_or("none"), lo, hi, threads, lives.as_deref())?;
    if let Some(dir) = std::path::Path::new(&out).parent() {
        if !dir.as_os_str().is_empty() {
            std::fs::create_dir_all(dir).map_err(|e| format!("{}: {}", out, e))?;
        }
    }
    std::fs::write(&out, text.as_bytes()).map_err(|e| format!("{}: {}", out, e))?;
    Ok(())
}
