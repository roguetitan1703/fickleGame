//! fickle-lab: runs the world engine under controlled and random conditions and reports problems
//! and surprises with nobody watching. It reaches the engine only through `sim.rs`.
//!
//!   fickle-lab bench   [--only NAME]           Part A, controlled experiments (and their detectors)
//!   fickle-lab sweep   [--years 30]            Part C, every dial over 7 values on 2 seeds
//!   fickle-lab explore [--worlds 60 --years 40] Part D, random worlds and interventions
//!   fickle-lab replay  --seed N [dials] [--years Y] [--event KIND --event-year Y --event-x X --event-y Y]
//!   fickle-lab report                           assemble out/lab/report.md from the parts
//!   fickle-lab all                              everything above, then the report
//!   fickle-lab dtest   [--trials 200]          synthetic tests of the discovery detectors
//!   fickle-lab discover --world N --years Y [--w 96] [--set k=v ...] [--compare]   one world's findings
//!   fickle-lab search  --worlds N --years Y [--random] [--name NAME]   novelty search (or random sampling)
//!   fickle-lab long    --worlds 5 --years 1000  new kinds of finding per century
//!   fickle-lab compare A.json B.json             signatures and coverage of descriptor space
//!   fickle-lab museum  [--museum DIR] [--from a.json,b.json] [--top 40]   the museum page
//! Common: --out DIR (default out/lab), --threads N (default 4). Discovery archives live in OUT/discover.

mod archive;
mod bench;
mod discover_cmd;
mod detect;
mod dtest;
mod json;
mod museum;
mod record;
mod report;
mod runs;
mod search;
mod sim;
mod util;

use util::arg;

fn bench_cmd(args: &[String], out: &str, threads: usize) {
    let only = args.iter().position(|a| a == "--only").and_then(|i| args.get(i + 1)).cloned();
    let r = bench::run_all(only.clone(), out, threads);
    let mut md = String::new();
    let mut checks = String::new();
    let mut anomalies = Vec::new();
    for c in &r {
        md.push_str(&c.md);
        for k in &c.checks {
            let line = format!("[{}] {}: {} -- {}", if k.pass { "PASS" } else { "MISMATCH" }, k.exp, k.what, k.nums);
            println!("{}", line);
            md.push_str(&format!("- **{}** {}: {}\n", if k.pass { "PASS" } else { "MISMATCH" }, k.what, k.nums));
            checks.push_str(&line);
            checks.push('\n');
        }
        md.push('\n');
        anomalies.extend(c.anomalies.iter().cloned());
    }
    if only.is_none() {
        std::fs::write(format!("{}/bench.md", out), md).unwrap();
        std::fs::write(format!("{}/bench-checks.txt", out), checks).unwrap();
        report::save_anomalies(&format!("{}/anomalies-bench.tsv", out), &anomalies);
    } else {
        print!("{}", md);
        for a in &anomalies {
            println!("anomaly [{}] {} {}: {}", a.detector, a.field, a.run, a.text);
        }
    }
}

fn sweep_cmd(args: &[String], out: &str, threads: usize) {
    let years: u64 = arg(args, "--years", 30);
    let r = runs::sweep(years, &[1, 2], threads);
    std::fs::write(format!("{}/sweep.md", out), &r.md).unwrap();
    std::fs::write(format!("{}/sweep-cliffs.txt", out), r.cliffs.join("\n")).unwrap();
    report::save_anomalies(&format!("{}/anomalies-sweep.tsv", out), &r.anomalies);
    for c in &r.cliffs {
        println!("{}", c);
    }
}

fn explore_cmd(args: &[String], out: &str, threads: usize) {
    let n: usize = arg(args, "--worlds", 60);
    let years: u64 = arg(args, "--years", 40);
    let r = runs::explore(n, years, threads, out);
    std::fs::write(format!("{}/explore.md", out), &r.md).unwrap();
    std::fs::write(format!("{}/explore-summary.txt", out), &r.summary).unwrap();
    report::save_anomalies(&format!("{}/anomalies-explore.tsv", out), &r.anomalies);
    println!("{}", r.summary);
}

fn report_cmd(out: &str) {
    let read = |f: &str| std::fs::read_to_string(format!("{}/{}", out, f)).unwrap_or_else(|_| format!("({} not run yet)\n", f));
    let mut all = Vec::new();
    for p in ["bench", "sweep", "explore"] {
        all.extend(report::load_anomalies(&format!("{}/anomalies-{}.tsv", out, p)));
    }
    let ranked = report::ranked(&all);
    let checks = read("bench-checks.txt");
    let mism: Vec<&str> = checks.lines().filter(|l| l.starts_with("[MISMATCH]")).collect();
    let mut md = String::from("# The lab: report on the current core\n\nWritten by `fickle-lab` (crate `lab/`). Every number below was measured by the lab; nothing was tuned or fixed. LAB marks a control the lab applied by overwriting state between the engine's own steps; no rule was changed.\n\n");
    md.push_str(&format!("## Summary\n\n- Bench checks: {} PASS, {} MISMATCH.\n- Anomalies: {} found across all runs, in {} kinds; top 20 below.\n\n", checks.lines().filter(|l| l.starts_with("[PASS]")).count(), mism.len(), all.len(), ranked.len()));
    md.push_str("### Mismatches\n\n");
    for m in &mism {
        md.push_str(&format!("- {}\n", m.trim_start_matches("[MISMATCH] ")));
    }
    md.push_str("\n## Standing water on land\n\n");
    md.push_str(&report::standing_water_rules());
    md.push_str("The measurements are in the bench sections water-ground, water-slope, water-saturated, water-rest, rain-ground and ridge below.\n\n");
    md.push_str("## Top anomalies (Part B), grouped by kind and ranked\n\n");
    md.push_str(&report::anomaly_table(&ranked, 20));
    md.push_str("\n<details><summary>All anomaly kinds</summary>\n\n");
    md.push_str(&report::anomaly_table(&ranked, ranked.len()));
    md.push_str("\n</details>\n\n## Part A: bench experiments\n\n");
    md.push_str(&read("bench.md"));
    md.push_str("\n## Part C: sweeps\n\n### Cliffs and reversals (detector 6)\n\n");
    for l in read("sweep-cliffs.txt").lines() {
        md.push_str(&format!("- {}\n", l));
    }
    md.push_str("\n");
    md.push_str(&read("sweep.md"));
    md.push_str("\n## Part D: discovery\n\n");
    md.push_str(&read("explore.md"));
    std::fs::write(format!("{}/report.md", out), md).unwrap();
    println!("wrote {}/report.md ({} anomalies, {} kinds)", out, all.len(), ranked.len());
    print!("{}", report::anomaly_table(&ranked, 20));
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let out: String = arg(&args, "--out", "out/lab".to_string());
    let threads: usize = arg(&args, "--threads", 4);
    std::fs::create_dir_all(format!("{}/bench", out)).unwrap();
    std::fs::create_dir_all(format!("{}/explore", out)).unwrap();
    let t0 = std::time::Instant::now();
    match args.get(1).map(|s| s.as_str()) {
        Some("bench") => bench_cmd(&args, &out, threads),
        Some("sweep") => sweep_cmd(&args, &out, threads),
        Some("explore") => explore_cmd(&args, &out, threads),
        Some("replay") => runs::replay(&args, &out),
        Some("report") => report_cmd(&out),
        Some("discover") => discover_cmd::discover(&args),
        Some("search") => search::search(&args, &out, threads),
        Some("long") => search::long(&args, &out, threads),
        Some("compare") => search::compare_cmd(&args),
        Some("museum") => museum::museum_cmd(&args, &out),
        Some("dtest") => {
            let t: usize = arg(&args, "--trials", 200);
            let md = dtest::render(&dtest::table(t));
            std::fs::create_dir_all(format!("{}/discover", out)).unwrap();
            std::fs::write(format!("{}/discover/dtest.md", out), &md).unwrap();
            print!("{}", md);
        }
        Some("all") => {
            bench_cmd(&args, &out, threads);
            sweep_cmd(&args, &out, threads);
            explore_cmd(&args, &out, threads);
            report_cmd(&out);
        }
        _ => {
            println!("usage: fickle-lab bench|sweep|explore|replay|report|all|dtest|discover|search|long|compare|museum  (see lab/src/main.rs)");
            return;
        }
    }
    eprintln!("done in {:.0}s", t0.elapsed().as_secs_f32());
}
