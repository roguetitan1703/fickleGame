//! fickle-pen: one small pen, step 1. Commands: run, trace, twice, meetings.

mod body;
mod diary;
mod materials;
mod meet;
mod mind;
mod report;
mod rng;
mod things;
mod world;

use std::time::Instant;
use world::*;

struct Args {
    seed: u64,
    days: i64,
    table_b: bool,
    out: String,
    seeds: (u64, u64),
    creature: usize,
    day: i64,
    from: i64,
    to: i64,
    settings: Settings,
}

fn parse(args: &[String]) -> Args {
    let mut a = Args { seed: 1, days: 10, table_b: false, out: "pen/out".into(), seeds: (1, 1), creature: 1, day: 1, from: 0, to: 1440, settings: Settings::default() };
    let mut i = 0;
    while i < args.len() {
        let v = args.get(i + 1).cloned().unwrap_or_default();
        match args[i].as_str() {
            "--seed" => a.seed = v.parse().unwrap(),
            "--days" => a.days = v.parse().unwrap(),
            "--table" => a.table_b = v == "B",
            "--out" => a.out = v,
            "--seeds" => {
                let (lo, hi) = v.split_once("..").expect("--seeds A..B");
                a.seeds = (lo.parse().unwrap(), hi.parse().unwrap());
            }
            "--creature" => a.creature = v.parse().unwrap(),
            "--day" => a.day = v.parse().unwrap(),
            "--from" => a.from = hm(&v),
            "--to" => a.to = hm(&v),
            "--hurt-share" => a.settings.hurt_share = v.parse().unwrap(),
            "--curiosity" => a.settings.curiosity = v.parse().unwrap(),
            "--bushes" => a.settings.bushes = v.parse().unwrap(),
            "--effort" => a.settings.effort = v.parse().unwrap(),
            _ => {
                eprintln!("unknown flag {}", args[i]);
                std::process::exit(2);
            }
        }
        i += 2;
    }
    a
}

fn hm(s: &str) -> i64 {
    let mut it = s.split(':');
    let h: i64 = it.next().unwrap().parse().unwrap();
    let m: i64 = it.next().map_or(0, |x| x.parse().unwrap());
    h * 60 + m
}

fn simulate(a: &Args, table_b: bool, trace: Option<TraceCfg>) -> (World, f64) {
    let mut w = World::new(a.seed, table_b, a.settings);
    w.trace = trace;
    let t0 = Instant::now();
    for _ in 0..(a.days * DAY) {
        w.tick();
    }
    w.finish();
    (w, t0.elapsed().as_secs_f64())
}

fn write(path: &str, text: &str) {
    std::fs::write(path, text.as_bytes()).expect("write");
}

fn main() {
    let argv: Vec<String> = std::env::args().collect();
    let cmd = argv.get(1).cloned().unwrap_or_default();
    let rest: Vec<String> = argv.iter().skip(2).cloned().collect();
    match cmd.as_str() {
        "run" => {
            let a = parse(&rest);
            let (w, el) = simulate(&a, a.table_b, None);
            let other = if a.table_b { Some(simulate(&a, false, None).0) } else { None };
            let tests = meet::fixed_tests();
            std::fs::create_dir_all(&a.out).expect("out dir");
            let summary = report::summary_text(&w, a.days, el, other.as_ref(), &tests);
            write(&format!("{}/summary.txt", a.out), &summary);
            write(&format!("{}/diary.txt", a.out), &(w.diary.lines.join("\n") + "\n"));
            write(&format!("{}/budget.txt", a.out), &report::budget_text(&w, a.days));
            write(&format!("{}/settings.txt", a.out), &report::settings_text(&w, a.days));
            println!("{}", summary);
        }
        "trace" => {
            let a = parse(&rest);
            let cfg = TraceCfg { ci: a.creature - 1, day: a.day - 1, from: a.from, to: a.to };
            let (w, _) = simulate(&Args { days: a.day, ..parse(&rest) }, a.table_b, Some(cfg));
            for l in w.trace_lines.iter() {
                println!("{}", l);
            }
        }
        "twice" => {
            let a = parse(&rest);
            let (w1, _) = simulate(&a, a.table_b, None);
            let (w2, _) = simulate(&a, a.table_b, None);
            let (h1, h2) = (w1.state_hash(), w2.state_hash());
            println!("hash 1 {:016x}\nhash 2 {:016x}\nequal {}", h1, h2, h1 == h2);
        }
        "batch" => {
            let a = parse(&rest);
            std::fs::create_dir_all(&a.out).expect("out dir");
            let mut lines = String::new();
            let mut alive_tot = 0usize;
            let mut all_tot = 0usize;
            let mut item_seeds = [0usize; 8];
            let mut surprise_seeds: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
            for seed in a.seeds.0..=a.seeds.1 {
                let sa = Args { seed, ..parse(&rest) };
                let (w, _) = simulate(&sa, sa.table_b, None);
                let alive = w.creatures.iter().filter(|c| c.death.is_none()).count();
                alive_tot += alive;
                all_tot += w.creatures.len();
                let mut causes: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
                for c in &w.creatures {
                    if let Some((_, cause)) = c.death {
                        *causes.entry(cause).or_default() += 1;
                    }
                }
                let deaths: Vec<String> = causes.iter().map(|(k, v)| format!("{} {}", k, v)).collect();
                let e1 = report::mean_day_cost(&w, sa.days);
                let (_, _, ratio) = report::learn_figures(&w, sa.days);
                let ks = report::kinds_of(&w);
                let found = report::found_items(&w);
                let mut names = vec![];
                for i in 0..8 {
                    if found[i] {
                        item_seeds[i] += 1;
                        names.push(format!("{}", i + 1));
                    }
                }
                for (t, _, _) in ks.surprise.iter() {
                    *surprise_seeds.entry(t.clone()).or_default() += 1;
                }
                lines.push_str(&format!(
                    "seed {}: alive {} of {}, deaths [{}], exp1 mean day cost {:.1} kJ, exp3 ratio {:.3}, kinds of habit {}, surprise score {}, expected-list items found [{}]\n",
                    seed,
                    alive,
                    w.creatures.len(),
                    if deaths.is_empty() { "none".to_string() } else { deaths.join(", ") },
                    e1,
                    ratio,
                    ks.total,
                    ks.surprise.len(),
                    names.join(" ")
                ));
                eprintln!("seed {} done", seed);
            }
            lines.push_str(&format!("totals: creatures alive {} of {}\n", alive_tot, all_tot));
            lines.push_str("expected-list item, seeds where found:\n");
            for i in 0..8 {
                if i == 7 {
                    lines.push_str(&format!("    {} {}: not detected by the program\n", i + 1, diary::ITEMS[i]));
                } else {
                    lines.push_str(&format!("    {} {}: {}\n", i + 1, diary::ITEMS[i], item_seeds[i]));
                }
            }
            lines.push_str("surprise kinds, seeds in which it appeared (most common first):\n");
            let mut sv: Vec<(String, usize)> = surprise_seeds.into_iter().collect();
            sv.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
            for (t, n) in sv {
                lines.push_str(&format!("    {}: {}\n", t, n));
            }
            write(&format!("{}/batch.txt", a.out), &lines);
            println!("{}", lines);
        }
        "meetings" => {
            for t in meet::fixed_tests() {
                println!("{}: {} -> {}", t.name, t.text, if t.pass { "pass" } else { "mismatch" });
            }
            let w = meet::fixed_tests();
            let _ = w;
            let tb = materials::table(false);
            let b = body::seed_body(&tb);
            for pt in [&b[1], &b[2], &b[4], &b[6]] {
                println!("strike energy {}: {:.2} J", pt.name, pt.strike_energy(0.0));
            }
        }
        _ => {
            eprintln!("commands: run --seed S --days N --table A|B --out DIR | trace --seed S --creature C --day D [--from HH:MM --to HH:MM] | twice --seed S --days N | meetings");
            std::process::exit(2);
        }
    }
}
