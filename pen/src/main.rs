//! fickle-pen: one small pen, step 2. Commands: run, trace, twice, batch, remove, meetings.

mod body;
mod boundary;
mod diary;
mod materials;
mod meet;
mod mind;
mod replay;
mod report;
mod rng;
mod season;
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
    from_day: i64,
    from: i64,
    to: i64,
    at: i64,
    kind: String,
    years: i64,
    creatures_set: bool,
    settings: Settings,
    /// --minds NAME or a:6,b:6 (docs/BOUNDARY.md); none: every creature has the table mind
    minds: Option<String>,
    /// --acts FILE: keep the act log and write it there
    acts: Option<String>,
}

fn parse(args: &[String]) -> Args {
    let mut a = Args { seed: 1, days: 10, table_b: false, out: "pen/out".into(), seeds: (1, 1), creature: 1, day: 1, from_day: 1, from: 0, to: 1440, at: 20, kind: "rarest".into(), years: 2, creatures_set: false, settings: Settings::default(), minds: None, acts: None };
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
            "--from-day" => a.from_day = v.parse().unwrap(),
            "--from" => a.from = hm(&v),
            "--to" => a.to = hm(&v),
            "--hurt-share" => a.settings.hurt_share = v.parse().unwrap(),
            "--curiosity" => a.settings.curiosity = v.parse().unwrap(),
            "--bushes" => a.settings.bushes = v.parse().unwrap(),
            "--effort" => a.settings.effort = v.parse().unwrap(),
            "--watch-trust" => a.settings.watch_trust = v.parse().unwrap(),
            "--creatures" => {
                a.settings.creatures = v.parse().unwrap();
                a.creatures_set = true;
            }
            "--world" => a.settings.big = v == "big",
            "--lazy-rest" => a.settings.lazy_rest = v == "on" || v == "1" || v == "true",
            "--search" => a.settings.search = v.parse().unwrap(),
            "--years" => a.years = v.parse().unwrap(),
            "--at" => a.at = v.parse().unwrap(),
            "--kind" => a.kind = v,
            "--minds" => a.minds = Some(v),
            "--acts" => a.acts = Some(v),
            _ => {
                eprintln!("unknown flag {}", args[i]);
                std::process::exit(2);
            }
        }
        i += 2;
    }
    // the big pen has 12 creatures unless told otherwise
    if a.settings.big && !a.creatures_set {
        a.settings.creatures = 12;
    }
    a
}

fn hm(s: &str) -> i64 {
    let mut it = s.split(':');
    let h: i64 = it.next().unwrap().parse().unwrap();
    let m: i64 = it.next().map_or(0, |x| x.parse().unwrap());
    h * 60 + m
}

/// A new world with the minds asked for by --minds and the act log if --acts is given.
fn make_world(a: &Args, table_b: bool) -> World {
    let minds = match &a.minds {
        Some(spec) => boundary::parse_minds(spec, a.settings.creatures as usize).unwrap_or_else(|e| {
            eprintln!("{}", e);
            std::process::exit(2);
        }),
        None => vec![],
    };
    let mut w = World::new_with(a.seed, table_b, a.settings, &minds);
    if a.acts.is_some() {
        w.act_log = Some(vec![]);
    }
    w
}

/// Write the act log if --acts was given.
fn write_acts(a: &Args, w: &World) {
    if let (Some(path), Some(rows)) = (&a.acts, &w.act_log) {
        write(path, &boundary::log_text(rows));
    }
}

fn simulate(a: &Args, table_b: bool, trace: Option<TraceCfg>) -> (World, f64) {
    let mut w = make_world(a, table_b);
    w.trace = trace;
    let t0 = Instant::now();
    for _ in 0..(a.days * DAY) {
        w.tick();
    }
    w.finish();
    let el = t0.elapsed().as_secs_f64();
    write_acts(a, &w);
    (w, el)
}

/// Per kind of mind: creatures, alive at the end, decisions, mean minutes per act, mean meter and nanoseconds
/// per decision (boundary minds only).
fn minds_text(w: &World) -> String {
    let mut kinds: std::collections::BTreeMap<&str, (usize, usize, u64, i64, u64, u128)> = std::collections::BTreeMap::new();
    for c in w.creatures.iter() {
        let name = c.brain.as_ref().map_or(boundary::TABLE, |b| b.mind.name());
        let lived = match c.death {
            Some((t, _)) => t + 1,
            None => w.tick,
        };
        let e = kinds.entry(name).or_insert((0, 0, 0, 0, 0, 0));
        e.0 += 1;
        e.1 += c.alive as usize;
        e.3 += lived;
        if let Some(b) = c.brain.as_ref() {
            e.2 += b.decisions;
            e.4 += b.meter;
            e.5 += b.ns;
        }
    }
    let mut s = String::new();
    for (name, e) in kinds.iter() {
        if *name == boundary::TABLE {
            s.push_str(&format!("mind table: creatures {}, alive {}\n", e.0, e.1));
        } else {
            let d = e.2.max(1) as f64;
            s.push_str(&format!(
                "mind {}: creatures {}, alive {}, decisions {}, mean minutes per act {:.3}, meter per decision {:.2}, ns per decision {:.0}\n",
                name, e.0, e.1, e.2, e.3 as f64 / d, e.4 as f64 / d, e.5 as f64 / d
            ));
        }
    }
    s
}

fn write(path: &str, text: &str) {
    std::fs::write(path, text.as_bytes()).expect("write");
}

fn main() {
    let argv: Vec<String> = std::env::args().collect();
    let cmd = argv.get(1).cloned().unwrap_or_default();
    let rest: Vec<String> = argv.iter().skip(2).cloned().collect();
    // commands that make their own worlds do not honour --minds or --acts: say so instead of ignoring them
    if matches!(cmd.as_str(), "remove" | "replay" | "season-report" | "meetings") && rest.iter().any(|s| s == "--minds" || s == "--acts") {
        eprintln!("the {} command does not honour --minds or --acts", cmd);
        std::process::exit(2);
    }
    match cmd.as_str() {
        "run" => {
            let a = parse(&rest);
            let (w, el) = simulate(&a, a.table_b, None);
            let other = if a.table_b { Some(simulate(&a, false, None).0) } else { None };
            let tests = meet::fixed_tests();
            std::fs::create_dir_all(&a.out).expect("out dir");
            let summary = report::summary_text(&w, a.days, el, other.as_ref(), &tests);
            write(&format!("{}/summary.txt", a.out), &summary);
            write(&format!("{}/diary.txt", a.out), &(w.diary.lines.join("\n") + "\n" + &report::holders_text(&w)));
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
        "hash" => {
            // one run: the state hash at the end of --days and the wall time of the tick loop
            let a = parse(&rest);
            let (w, el) = simulate(&a, a.table_b, None);
            println!("seed {} days {} hash {:016x} wall {:.3}", a.seed, a.days, w.state_hash(), el);
            if a.minds.is_some() {
                print!("{}", minds_text(&w));
            }
            if w.act_log.is_some() {
                let (rows, dec, worst) = boundary::log_check(&w);
                println!("act log: rows {}; boundary rows {}, boundary decisions {}, largest needs mismatch between rows {:.3e}", w.act_log.as_ref().unwrap().len(), rows, dec, worst);
            }
        }
        "saveload" => {
            // check 6: save every boundary mind at day --at, load it back, run on; against the unbroken run
            let a = parse(&rest);
            let (w1, _) = simulate(&a, a.table_b, None);
            let mut w = make_world(&a, a.table_b);
            for _ in 0..(a.at * DAY) {
                w.tick();
            }
            let mut n = 0;
            let mut bytes = 0;
            let mut living = 0;
            for c in w.creatures.iter_mut() {
                if let Some(b) = c.brain.as_mut() {
                    living += c.alive as usize;
                    let saved = b.mind.save();
                    bytes += saved.len();
                    b.mind = boundary::load_named(b.mind.name(), &saved).expect("load");
                    n += 1;
                }
            }
            for _ in 0..((a.days - a.at) * DAY) {
                w.tick();
            }
            w.finish();
            let (h1, h2) = (w1.state_hash(), w.state_hash());
            println!("seed {} days {}: unbroken {:016x}; saved and loaded {} minds ({} alive, {} bytes) at day {}: {:016x}; equal {}", a.seed, a.days, h1, n, living, bytes, a.at, h2, h1 == h2);
        }
        "season-report" => {
            let a = parse(&rest);
            season::season_report(&a);
        }
        "replay" => {
            let a = parse(&rest);
            replay::replay(a.seed, a.table_b, a.settings, a.from_day, a.days, &a.out);
        }
        "batch" => {
            let a = parse(&rest);
            std::fs::create_dir_all(&a.out).expect("out dir");
            let mut lines = String::new();
            let mut alive_tot = 0usize;
            let mut all_tot = 0usize;
            let n_items = diary::ITEMS.len();
            let mut item_seeds = vec![0usize; n_items];
            let mut surprise_seeds: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
            // step 2 totals
            struct Agg {
                seeds: usize,
                holders: usize,
                spans: Vec<i64>,
            }
            let mut groups: std::collections::BTreeMap<String, Agg> = std::collections::BTreeMap::new();
            let (mut caps_ever, mut caps_sum, mut caps_ok, mut caps_creatures, mut caps_seeds_ok) = (0usize, 0usize, 0usize, 0usize, 0usize);
            let (mut early_tot, mut early_creatures) = (0usize, 0usize);
            let (mut kpc_all, mut kpc_np, mut nseeds, mut wall) = (0.0f64, 0.0f64, 0usize, 0.0f64);
            let mut early_list: Vec<String> = vec![];
            let mut cost_sum = 0.0;
            for seed in a.seeds.0..=a.seeds.1 {
                let sa = Args { seed, ..parse(&rest) };
                let (w, el) = simulate(&sa, sa.table_b, None);
                nseeds += 1;
                wall += el;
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
                cost_sum += e1;
                let (_, _, ratio) = report::learn_figures(&w, sa.days);
                let ks = report::kinds_of(&w);
                let found = report::found_items(&w);
                let mut names = vec![];
                for i in 0..n_items {
                    if found[i] {
                        item_seeds[i] += 1;
                        names.push(format!("{}", i + 1));
                    }
                }
                for (t, _, _) in ks.surprise.iter() {
                    *surprise_seeds.entry(t.clone()).or_default() += 1;
                }
                // lines 13 to 15
                for (name, g) in report::habit_groups(&w) {
                    let mut ticks: Vec<i64> = g.values().cloned().collect();
                    ticks.sort();
                    let h = g.keys().filter(|&&c| w.creatures[c as usize].alive).count();
                    let e = groups.entry(name).or_insert(Agg { seeds: 0, holders: 0, spans: vec![] });
                    e.seeds += 1;
                    e.holders += h;
                    if ticks.len() >= 3 {
                        e.spans.push(ticks[2] / DAY - ticks[0] / DAY);
                    }
                }
                let cs = report::caps_stats(&w);
                let n = w.creatures.len();
                let ever = cs.iter().filter(|c| c.0 > 0).count();
                let ok = cs.iter().filter(|c| c.1 <= 2).count();
                caps_ever += ever;
                caps_sum += cs.iter().map(|c| c.0).sum::<usize>();
                caps_ok += ok;
                caps_creatures += n;
                if ok * 6 >= 5 * n {
                    caps_seeds_ok += 1;
                }
                let early = report::early_deaths(&w);
                early_tot += early;
                early_creatures += n;
                early_list.push(format!("{}", early));
                let (ka, kn) = report::kinds_per_creature(&w);
                kpc_all += ka;
                kpc_np += kn;
                lines.push_str(&format!(
                    "seed {}: alive {} of {}, deaths [{}], exp1 mean day cost {:.1} kJ, exp3 ratio {:.3}, kinds of habit {}, surprise score {}, expected-list items found [{}], caps {} (creatures with any {}), deaths in first 5 days {}, kinds per creature {:.2} (not plain eating {:.2}), wall {:.1} s\n",
                    seed,
                    alive,
                    w.creatures.len(),
                    if deaths.is_empty() { "none".to_string() } else { deaths.join(", ") },
                    e1,
                    ratio,
                    ks.total,
                    ks.surprise.len(),
                    names.join(" "),
                    cs.iter().map(|c| c.0).sum::<usize>(),
                    ever,
                    early,
                    ka,
                    kn,
                    el
                ));
                eprintln!("seed {} done", seed);
            }
            lines.push_str(&format!("totals: creatures alive {} of {}\n", alive_tot, all_tot));
            lines.push_str(&format!("settings: watch_trust {} creatures {} days {} seeds {}..{}\n", a.settings.watch_trust, a.settings.creatures, a.days, a.seeds.0, a.seeds.1));
            lines.push_str(&format!("1 mean day cost over seeds {:.1} kJ; wall time per seed {:.2} s\n", cost_sum / nseeds.max(1) as f64, wall / nseeds.max(1) as f64));
            lines.push_str("expected-list item, seeds where found:\n");
            for i in 0..n_items {
                if diary::undetected(i) {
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
            lines.push_str("13 habits that are not plain eating, over seeds (holders alive at the end, summed; median days from first to third holder over the seeds with 3 or more holders):\n");
            let mut gv: Vec<(String, Agg)> = groups.into_iter().collect();
            gv.sort_by(|x, y| y.1.holders.cmp(&x.1.holders).then(x.0.cmp(&y.0)));
            let mut shown = 0;
            for (name, g) in gv.iter() {
                let listed = diary::ITEMS.contains(&name.as_str());
                if shown >= 20 && !listed {
                    continue;
                }
                shown += 1;
                let mut sp = g.spans.clone();
                sp.sort();
                let med = if sp.is_empty() {
                    "none".to_string()
                } else if sp.len() % 2 == 1 {
                    format!("{}", sp[sp.len() / 2])
                } else {
                    format!("{:.1}", (sp[sp.len() / 2 - 1] + sp[sp.len() / 2]) as f64 / 2.0)
                };
                lines.push_str(&format!("    {}: seeds {}, holders {}, seeds with 3+ holders {}, median days first to third {}\n", name, g.seeds, g.holders, sp.len(), med));
            }
            if gv.len() > shown {
                lines.push_str(&format!("    ({} further kinds not shown)\n", gv.len() - shown));
            }
            lines.push_str(&format!(
                "14 caps: creatures that ever took one {} of {}; caps taken in {}; creatures with at most 2 caps after their first {} of {}; seeds where at least 5 of 6 creatures (scaled) did {} of {}\n",
                caps_ever, caps_creatures, caps_sum, caps_ok, caps_creatures, caps_seeds_ok, nseeds
            ));
            lines.push_str(&format!("15 deaths in the first 5 days: {} of {} creatures; per seed [{}]\n", early_tot, early_creatures, early_list.join(" ")));
            lines.push_str(&format!("kinds of habit per creature (alive at end, mean over seeds): {:.3}; not plain eating {:.3}\n", kpc_all / nseeds.max(1) as f64, kpc_np / nseeds.max(1) as f64));
            write(&format!("{}/batch.txt", a.out), &lines);
            println!("{}", lines);
        }
        "remove" => {
            let a = parse(&rest);
            let mut w = World::new(a.seed, a.table_b, a.settings);
            for _ in 0..(a.at * DAY) {
                w.tick();
            }
            // kinds of habit that are not plain eating, with at least one holder alive now
            let mut pick: Option<(diary::Kind, Vec<u8>)> = None;
            for (kind, r) in w.diary.kinds.iter() {
                if kind.act == mind::act::TAKEIN {
                    continue;
                }
                let hs: Vec<u8> = r.creatures.keys().cloned().filter(|&c| w.creatures[c as usize].alive).collect();
                if hs.is_empty() {
                    continue;
                }
                if pick.as_ref().map_or(true, |p| hs.len() < p.1.len()) {
                    pick = Some((*kind, hs));
                }
            }
            let (kind, holders) = match pick {
                Some(p) => p,
                None => {
                    println!("seed {}: no kind of habit with a holder at day {}", a.seed, a.at);
                    return;
                }
            };
            let text = w.diary.kinds[&kind].text.clone();
            let victims: Vec<usize> = if a.kind == "none" {
                (0..w.creatures.len()).filter(|&c| w.creatures[c].alive && !holders.contains(&(c as u8))).take(holders.len()).collect()
            } else {
                holders.iter().map(|&c| c as usize).collect()
            };
            for &v in &victims {
                w.die(v, "removed");
            }
            let t_remove = w.tick;
            for _ in 0..((a.days - a.at) * DAY) {
                w.tick();
            }
            w.finish();
            let r = &w.diary.kinds[&kind];
            let alive_h = r.creatures.keys().filter(|&&c| w.creatures[c as usize].alive).count();
            let mut later: Vec<i64> = r.creatures.values().cloned().filter(|&t| t > t_remove).collect();
            later.sort();
            println!(
                "seed {} kind [{}] had {} holders at day {}; removed {} ({}) {:?}; at day {}: holders alive {}, took it up after removal {}, first of those day {}; back {}",
                a.seed,
                text,
                holders.len(),
                a.at,
                victims.len(),
                if a.kind == "none" { "non-holders" } else { "holders" },
                victims.iter().map(|v| v + 1).collect::<Vec<_>>(),
                a.days,
                alive_h,
                later.len(),
                later.first().map_or("none".to_string(), |t| (t / DAY + 1).to_string()),
                if alive_h > 0 { "yes" } else { "no" }
            );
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
