//! `admit` (review five B7, docs/LOG.md E23 to E25): the scripted scale read per world in the exam world.
//!
//! `admit --seeds A..B --animals N --out FILE`: for each world, N patient finders, N restless finders, N grazers and N
//! sleepers, each in their own run of the exam world with shapes dealt (EXAM + `--shape dealt`, 320 days); per world each
//! kind's alive at day 160 and 320, and "admitted" only if all N patient finders are alive at day 320, no grazer and no
//! sleeper is alive at day 160, and the restless finders have lost at least two by day 320 (that last clause dropped
//! with `--restless-clause off`, docs/LOG.md E26).
//!
//! `admit --tool NAME --animals N --seeds A..B --days D --out FILE [world flags]`: one tool in the exam world (flags as
//! the judge's E15 flags change it), per world: the fruit's kind factor, alive and the mean fat of the living at days 75,
//! 110, 160, 270 and 320 (those within the run), and deaths (cause@day).
//!
//! EXAM is the judge's `--world a --decay on --food rate --reach on --readings plain --tired cost --looks dealt
//! --contract 2 --sizes dealt --ground dealt --dead body --measures on`, with `--yield` as `--reach` (the judge's
//! default). The measures only read (kit check "the measures only read") and are not kept here. Tools: patient (the
//! finder with a look limit of 120 minutes), restless (the finder with none), grazer, thrifty, sleeper, knower.
//! The sleeper is made as a thrifty grazer and its mind replaced by the sleeper's before the first minute (boundary.rs,
//! which makes minds by name, is not changed here); the reasons check, a report only, is off in its worlds.

use crate::judge::{pen_year_marks, touches_sealed, PenYearA};
use crate::situations::E15;
use crate::world::*;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

/// The run days read by the admission.
const MARKS: [i64; 4] = [110, 160, 270, 320];
/// The run days read by the tool form (docs/LOG.md E26 adds day 75).
const TOOL_MARKS: [i64; 5] = [75, 110, 160, 270, 320];

/// The exam world's settings beyond world A with decay, food by rate and reach (see the module's note).
pub fn exam() -> E15 {
    E15 { plain: true, tired: true, looks: true, dead: true, contract2: true, sizes: true, ground: true, ..E15::default() }
}

/// The tools a run may hold.
const TOOLS: [&str; 6] = ["patient", "restless", "grazer", "thrifty", "sleeper", "knower"];

/// The world for `n` animals of tool `tool` with settings `e` (its look limit set by the tool for the finders).
pub fn world_of(seed: u64, tool: &str, n: u32, mut e: E15) -> World {
    let made = match tool {
        "patient" => {
            e.look_limit = 120;
            crate::finder::NAME
        }
        "restless" => {
            e.look_limit = 0;
            crate::finder::NAME
        }
        "sleeper" => "thrifty",
        t => t,
    };
    let mut w = crate::situations::world_a_e15(seed, made, true, true, n, true, true, e);
    if tool == "sleeper" {
        // the reasons check (a report only; it remakes a mind by its name, which boundary.rs does not know) is left off
        w.t14 = false;
        for c in w.creatures.iter_mut() {
            if let Some(b) = c.brain.as_mut() {
                b.mind = Box::new(crate::scripted::Sleeper::new());
            }
        }
    }
    w
}

/// Run every job (seed, tool) for `days` days with `threads` threads; results in the order of the jobs.
fn run_jobs(jobs: &[(u64, &'static str)], n: u32, days: i64, e: E15, threads: usize, all: &[i64]) -> Vec<PenYearA> {
    let marks: Vec<i64> = all.iter().cloned().filter(|&m| m <= days).collect();
    let results: Mutex<Vec<Option<PenYearA>>> = Mutex::new((0..jobs.len()).map(|_| None).collect());
    let next = AtomicUsize::new(0);
    std::thread::scope(|sc| {
        for _ in 0..threads.min(jobs.len()).max(1) {
            sc.spawn(|| loop {
                let k = next.fetch_add(1, Ordering::SeqCst);
                if k >= jobs.len() {
                    break;
                }
                let w = world_of(jobs[k].0, jobs[k].1, n, e);
                let py = pen_year_marks(w, days, &marks);
                results.lock().unwrap()[k] = Some(py);
            });
        }
    });
    results.into_inner().unwrap().into_iter().map(|x| x.expect("every job ran")).collect()
}

fn deaths(p: &PenYearA) -> String {
    let mut d: Vec<(i64, String)> = vec![];
    for (ci, c) in p.causes.iter().enumerate() {
        if let Some((cause, _)) = c {
            let need = match *cause {
                "hunger" => "energy",
                "thirst" => "water",
                o => o,
            };
            d.push((p.lived[ci], format!("{}@d{}", need, p.lived[ci] / DAY + 1)));
        }
    }
    d.sort();
    if d.is_empty() {
        "none".to_string()
    } else {
        d.into_iter().map(|x| x.1).collect::<Vec<_>>().join(",")
    }
}

fn parse_seeds(v: &str) -> Result<(u64, u64), String> {
    let (a, b) = v.split_once("..").ok_or(format!("--seeds A..B, got {}", v))?;
    let a: u64 = a.parse().map_err(|_| format!("--seeds A..B, got {}", v))?;
    let b: u64 = b.parse().map_err(|_| format!("--seeds A..B, got {}", v))?;
    if a > b {
        return Err(format!("--seeds A..B with A at most B, got {}", v));
    }
    if touches_sealed(a, b) {
        return Err(format!("seeds {}..{} include the sealed worlds 101..130", a, b));
    }
    Ok((a, b))
}

pub fn command(rest: &[String]) -> Result<(), String> {
    let usage = "admit --seeds A..B --animals N [--restless-clause on|off] [--threads T] --out FILE [world flags] | admit --tool patient|restless|grazer|thrifty|sleeper|knower --animals N --seeds A..B --days D [--threads T] --out FILE [world flags]";
    let mut e = exam();
    let (mut seeds, mut n, mut days, mut threads, mut out, mut tool) = (None, 0u32, 320i64, 4usize, String::new(), None::<&'static str>);
    let mut shape_given = false;
    let mut restless = true;
    let mut i = 0;
    while i < rest.len() {
        let f = rest[i].as_str();
        let v = rest.get(i + 1).cloned().ok_or(format!("{} needs a value; {}", f, usage))?;
        shape_given |= f == "--shape";
        if e.flag(f, &v)? {
            i += 2;
            continue;
        }
        match f {
            "--seeds" => seeds = Some(parse_seeds(&v)?),
            "--animals" => n = v.parse::<u32>().ok().filter(|&n| (1..=12).contains(&n)).ok_or(format!("--animals N (1 to 12), got {}", v))?,
            "--days" => days = v.parse::<i64>().ok().filter(|&d| d >= 1).ok_or(format!("--days D, got {}", v))?,
            "--threads" => threads = v.parse::<usize>().ok().filter(|&t| (1..=4).contains(&t)).ok_or(format!("--threads T (1 to 4), got {}", v))?,
            "--out" => out = v,
            "--restless-clause" => {
                restless = match v.as_str() {
                    "on" => true,
                    "off" => false,
                    _ => return Err(format!("--restless-clause on|off, got {}", v)),
                }
            }
            "--tool" => tool = Some(TOOLS.iter().find(|t| **t == v).copied().ok_or(format!("--tool one of {:?}, got {}", TOOLS, v))?),
            _ => return Err(format!("unknown flag {}; {}", f, usage)),
        }
        i += 2;
    }
    let (lo, hi) = seeds.ok_or(usage.to_string())?;
    if n == 0 || out.is_empty() {
        return Err(usage.to_string());
    }
    // the admission form runs with shapes dealt unless told otherwise
    if tool.is_none() && !shape_given {
        e.shape = true;
    }
    let t0 = std::time::Instant::now();
    let mut s = match tool {
        Some(t) => tool_text(t, lo, hi, n, days, e, threads),
        None => admit_text(lo, hi, n, e, threads, restless),
    };
    s.push_str(&format!("\nwall: {:.1} s with {} threads\n", t0.elapsed().as_secs_f64(), threads));
    if let Some(dir) = std::path::Path::new(&out).parent() {
        if !dir.as_os_str().is_empty() {
            std::fs::create_dir_all(dir).map_err(|e| format!("{}: {}", out, e))?;
        }
    }
    std::fs::write(&out, s.as_bytes()).map_err(|e| format!("{}: {}", out, e))?;
    Ok(())
}

fn opt0(v: Option<f64>) -> String {
    v.map_or("-".to_string(), |f| format!("{:.0}", f))
}

/// The tool form's text.
fn tool_text(tool: &'static str, lo: u64, hi: u64, n: u32, days: i64, e: E15, threads: usize) -> String {
    let jobs: Vec<(u64, &'static str)> = (lo..=hi).map(|s| (s, tool)).collect();
    let r = run_jobs(&jobs, n, days, e, threads, &TOOL_MARKS);
    let marks: Vec<i64> = TOOL_MARKS.iter().cloned().filter(|&m| m <= days).collect();
    let mut s = format!("admit --tool: {} x {}, worlds {}..{}, {} days; world A, decay on, food by rate, reach on{}\n", n, tool, lo, hi, days, e.header());
    s.push_str("per world: seed; fruit kind factor; alive at");
    for m in marks.iter() {
        s.push_str(&format!(" d{}", m));
    }
    s.push_str("; mean fat (kJ) of the living at");
    for m in marks.iter() {
        s.push_str(&format!(" d{}", m));
    }
    s.push_str("; deaths (cause@day)\n");
    for (k, p) in r.iter().enumerate() {
        let seed = lo + k as u64;
        let w = world_of(seed, tool, n, e);
        let fruit = if e.sizes { w.kind_factor(P_FRUIT) } else { 1.0 };
        let al: Vec<String> = p.alive_at.iter().map(|a| a.to_string()).collect();
        let fa: Vec<String> = p.fat_at.iter().map(|f| opt0(*f)).collect();
        s.push_str(&format!("  {}\t{:.3}\t{}\t{}\t{}\n", seed, fruit, al.join(" "), fa.join(" "), deaths(p)));
    }
    let nw = r.len() as f64;
    s.push_str("mean over the worlds: alive at");
    for (j, m) in marks.iter().enumerate() {
        s.push_str(&format!(" d{} {:.2};", m, r.iter().map(|p| p.alive_at[j] as f64).sum::<f64>() / nw));
    }
    s.push('\n');
    s
}

/// The kinds the admission runs, in the order they are printed.
const ADMIT: [&str; 4] = ["patient", "restless", "grazer", "sleeper"];

/// The admission form's text: 320 days, marks 110, 160, 270, 320 (160 is the second, 320 the fourth).
fn admit_text(lo: u64, hi: u64, n: u32, e: E15, threads: usize, restless: bool) -> String {
    let jobs: Vec<(u64, &'static str)> = (lo..=hi).flat_map(|s| ADMIT.iter().map(move |t| (s, *t))).collect();
    let r = run_jobs(&jobs, n, 320, e, threads, &MARKS);
    let mut s = format!("admit: worlds {}..{}, {} animals of each kind in its own run, 320 days; world A, decay on, food by rate, reach on{}\n", lo, hi, n, e.header());
    if restless {
        s.push_str(&format!("admitted: all {} patient finders alive at day 320, no grazer and no sleeper alive at day 160, and the restless finders at most {} alive at day 320\n", n, n.saturating_sub(2)));
    } else {
        s.push_str(&format!("admitted (restless clause off): all {} patient finders alive at day 320, no grazer and no sleeper alive at day 160\n", n));
    }
    s.push_str("per world: seed; alive at day 160 / 320: patient, restless, grazer, sleeper; admitted\n");
    let mut count = 0;
    for (k, seed) in (lo..=hi).enumerate() {
        let p: Vec<&PenYearA> = (0..4).map(|j| &r[k * 4 + j]).collect();
        let a = |j: usize, m: usize| p[j].alive_at[m];
        let ok = a(0, 3) == n as usize && a(2, 1) == 0 && a(3, 1) == 0 && (!restless || a(1, 3) + 2 <= n as usize);
        if ok {
            count += 1;
        }
        s.push_str(&format!(
            "  {}\tpatient {}/{}\trestless {}/{}\tgrazer {}/{}\tsleeper {}/{}\t{}\n",
            seed,
            a(0, 1),
            a(0, 3),
            a(1, 1),
            a(1, 3),
            a(2, 1),
            a(2, 3),
            a(3, 1),
            a(3, 3),
            if ok { "admitted" } else { "not admitted" }
        ));
    }
    s.push_str(&format!("admitted: {} of {} worlds\n", count, hi - lo + 1));
    s
}
