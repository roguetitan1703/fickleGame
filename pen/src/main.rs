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
    creature: usize,
    day: i64,
    from: i64,
    to: i64,
    settings: Settings,
}

fn parse(args: &[String]) -> Args {
    let mut a = Args { seed: 1, days: 10, table_b: false, out: "pen/out".into(), creature: 1, day: 1, from: 0, to: 1440, settings: Settings::default() };
    let mut i = 0;
    while i < args.len() {
        let v = args.get(i + 1).cloned().unwrap_or_default();
        match args[i].as_str() {
            "--seed" => a.seed = v.parse().unwrap(),
            "--days" => a.days = v.parse().unwrap(),
            "--table" => a.table_b = v == "B",
            "--out" => a.out = v,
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
