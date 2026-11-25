//! fickle-kernel: the dish (docs/KERNEL.md section 7, docs/KERNEL-SPEC.md, docs/DISH.md).

mod act;
mod chem;
mod field;
mod mind;
mod recipe;
mod rng;
mod seed;
mod settings;
mod world;
mod evo;
mod png;
mod proofs;
mod sim;

use chem::Chem;
use settings::Settings;

fn arg<T: std::str::FromStr>(args: &[String], name: &str, def: T) -> T {
    for i in 0..args.len() {
        if args[i] == name && i + 1 < args.len() {
            if let Ok(v) = args[i + 1].parse() {
                return v;
            }
        }
    }
    def
}

fn settings_from(args: &[String]) -> Settings {
    let mut s = Settings::default();
    for i in 0..args.len() {
        if args[i] == "--set" && i + 1 < args.len() {
            let kv = &args[i + 1];
            if let Some((k, v)) = kv.split_once('=') {
                let v: f64 = v.parse().expect("bad value");
                s.set(k, v).unwrap_or_else(|e| panic!("{}", e));
            }
        }
    }
    s
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("help");
    let s = settings_from(&args);
    match cmd {
        "roll" => roll(arg(&args, "--world", 1u64), &s),
        "survey" => survey(arg(&args, "--worlds", 100u64), &s, args.iter().any(|a| a == "--sweep")),
        "seed-search" => {
            let w = arg(&args, "--world", 1u64);
            let b = arg(&args, "--budget", 20000u64);
            if let Some(i) = args.iter().position(|a| a == "--kind") {
                let ch = Chem::roll(w, &s);
                let mover = args.get(i + 1).map(|x| x == "mover").unwrap_or(false);
                let food = if mover { Some(seed::default_food()) } else { None };
                let (r, n) = seed::evolve(w, &s, &ch, mover, food, true);
                println!("{} after {} samples", if r.is_some() { "found" } else { "NOT found" }, n);
                return;
            }
            let f = seed::search(w, &s, b, true);
            println!("world {}: light-feeder {} after {} samples{}; mover {} after {} samples{}", w,
                if f.lf.is_some() { "found" } else { "NOT found" }, f.lf_samples, if f.evolved_lf { " (evolved from single parts)" } else { "" },
                if f.mover.is_some() { "found" } else { "NOT found" }, f.mover_samples, if f.evolved_mover { " (evolved from single parts)" } else { "" });
            let ch = Chem::roll(w, &s);
            if let Some(r) = &f.lf { println!("light-feeder recipe:\n{}", recipe::describe(r, &ch)); }
            if let Some(r) = &f.mover { println!("mover recipe:\n{}", recipe::describe(r, &ch)); }
        }
        "run" => {
            let code = arg(&args, "--world", 1u64);
            let years = arg(&args, "--years", 10u64);
            let mut w = match sim::build(code, &s) { Some(w) => w, None => { println!("world {}: seed search found no starting pair", code); return; } };
            println!("world {} {}", code, sim::settings_tag(&s));
            sim::print_header();
            let out: Option<String> = args.iter().position(|a| a == "--out").and_then(|i| args.get(i + 1).cloned());
            sim::run_years(&mut w, years, |w, r| {
                sim::print_row(r);
                if let Some(o) = &out { sim::picture(w, &format!("{}-y{}.png", o, r.year)); }
            });
            println!("{}", sim::describe_world_life(&w));
        }
        "picture" => {
            let code = arg(&args, "--world", 1u64);
            let year = arg(&args, "--year", 1u64);
            let out: String = args.iter().position(|a| a == "--out").and_then(|i| args.get(i + 1).cloned()).unwrap_or(format!("{}/world-{}-y{}.png", sim::OUT, code, year));
            let mut w = match sim::build(code, &s) { Some(w) => w, None => { println!("no seeds"); return; } };
            sim::run_years(&mut w, year, |_, _| {});
            sim::picture(&w, &out);
            println!("wrote {}", out);
        }
        "log" => {
            let code = arg(&args, "--world", 1u64);
            let years = arg(&args, "--years", 1u64);
            let out: String = args.iter().position(|a| a == "--out").and_then(|i| args.get(i + 1).cloned()).unwrap_or(format!("{}/log-{}.tsv", sim::OUT, code));
            let mut w = match sim::build(code, &s) { Some(w) => w, None => { println!("no seeds"); return; } };
            let f = std::fs::File::create(&out).expect("log file");
            let mut bw = std::io::BufWriter::new(f);
            use std::io::Write;
            writeln!(bw, "tick\tx\ty\tactor\tcluster\tpart\tmode\ttarget\theld\tchange\tdD").unwrap();
            w.hooks.log = Some(bw);
            sim::run_years(&mut w, years, |_, r| sim::print_row(r));
            println!("wrote {}", out);
        }
        "seeds" => {
            let n = arg(&args, "--n", 10usize);
            let maxc = arg(&args, "--max-code", 40u64);
            let th = arg(&args, "--threads", 4usize);
            let v = proofs::passing_worlds(n, &s, th, maxc);
            println!("passing worlds: {:?}", v);
        }
        "proofs" => {
            let only: Vec<u32> = args.iter().position(|a| a == "--only").and_then(|i| args.get(i + 1)).map(|x| x.split(',').filter_map(|y| y.parse().ok()).collect()).unwrap_or_default();
            let n = arg(&args, "--worlds", 10usize);
            let th = arg(&args, "--threads", 4usize);
            let my = arg(&args, "--max-years", 200u64);
            let mc = arg(&args, "--max-code", 60u64);
            proofs::run_all(&s, &only, n, th, my, mc);
        }
        "twice" => {
            let code = arg(&args, "--world", 1u64);
            let years = arg(&args, "--years", 2u64);
            let mut hs = vec![];
            for _ in 0..2 {
                let mut w = match sim::build(code, &s) { Some(w) => w, None => { println!("no seeds"); return; } };
                sim::run_years(&mut w, years, |_, _| {});
                hs.push((sim::state_hash(&w), proofs::living(&w)));
            }
            println!("world {} after {} years: run 1 hash {:016x} living {}, run 2 hash {:016x} living {} -> {}", code, years, hs[0].0, hs[0].1, hs[1].0, hs[1].1, if hs[0] == hs[1] { "bit-identical" } else { "DIFFERENT" });
        }
        "trial-file" => {
            let w = arg(&args, "--world", 1u64);
            let f: String = args.iter().position(|a| a == "--file").and_then(|i| args.get(i + 1).cloned()).unwrap();
            let r = sim::recipe_from_text(&std::fs::read_to_string(f).unwrap());
            let ch = Chem::roll(w, &s);
            println!("{}", recipe::describe(&r, &ch));
            let food = if args.iter().any(|a| a == "--food") { Some(seed::default_food()) } else { None };
            let t = seed::trial(w, &s, &r, food, 0);
            println!("{:?}", t);
        }
        "sweep-seeds" => {
            // per (elements, compounds): share of world codes where both ways of life are found,
            // and samples needed. --combos "4/12,8/24" limits the set.
            let codes = arg(&args, "--codes", 20u64);
            let th = arg(&args, "--threads", 4usize);
            let combos: Vec<(f64, f64)> = args.iter().position(|a| a == "--combos").and_then(|i| args.get(i + 1)).map(|x| x.split(',').filter_map(|c| c.split_once('/').map(|(a, b)| (a.parse().unwrap(), b.parse().unwrap()))).collect()).unwrap_or_else(|| {
                let mut v = vec![];
                for ne in [2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0] { for m in [1.5, 3.0, 6.0] { v.push((ne, ((ne * m) as f64).round().max(4.0).min(96.0))); } }
                v
            });
            for (ne, nc) in combos {
                let mut s2 = s.clone();
                s2.elements = ne;
                s2.compounds = nc;
                let list: Vec<u64> = (1..=codes).collect();
                let s3 = s2.clone();
                let res = proofs::par_map(&list, th, move |c| { let f = seed::search(c, &s3, 500, false); (f.lf.is_some(), f.mover.is_some(), f.lf_samples, f.mover_samples) });
                let both = res.iter().filter(|r| r.0 && r.1).count();
                let lf = res.iter().filter(|r| r.0).count();
                let mv = res.iter().filter(|r| r.1).count();
                let mean_l: f64 = res.iter().filter(|r| r.0).map(|r| r.2 as f64).sum::<f64>() / lf.max(1) as f64;
                let mean_m: f64 = res.iter().filter(|r| r.1).map(|r| r.3 as f64).sum::<f64>() / mv.max(1) as f64;
                println!("{}/{}: both found in {} of {} worlds; light-feeder in {} (mean samples {:.0}); mover in {} (mean samples {:.0})", ne, nc, both, codes, lf, mean_l, mv, mean_m);
            }
        }
        "profile" => {
            let code = arg(&args, "--world", 4u64);
            let secs = arg(&args, "--seconds", 600u64);
            let mut w = match sim::build(code, &s) { Some(w) => w, None => { println!("no seeds"); return; } };
            crate::rng::prof::ON.store(true, std::sync::atomic::Ordering::Relaxed);
            let t0 = std::time::Instant::now();
            let mut hours = 0u64;
            let mut lh = 0u64;
            while t0.elapsed().as_secs() < secs {
                lh += proofs::living(&w) as u64;
                w.step();
                hours += 1;
            }
            let tot = t0.elapsed().as_nanos() as f64;
            let g = |k| crate::rng::prof::get(k) as f64;
            println!("world {}: {} simulated hours, {} living-hours, {:.0} ns per living thing per hour in all", code, hours, lh, tot / lh as f64);
            println!("  physiology {:.0}%, perceive {:.0}%, rest of mind for things with mover or nerve {:.0}% (perceive included), mind for things with neither {:.0}%, field day {:.0}%, other {:.0}%",
                100.0 * g(0) / tot, 100.0 * g(1) / tot, 100.0 * g(7) / tot, 100.0 * g(6) / tot, 100.0 * g(5) / tot, 100.0 * (tot - g(0) - g(6) - g(7) - g(5)) / tot);
            println!("  living-hours of things with no mover and no nerve: {:.0}%; their cost {:.0} ns per hour each (physiology share not split)", 100.0 * g(8) / (g(8) + g(9)).max(1.0), g(6) / g(8).max(1.0));
        }
        "lf-only" => {
            // a dish of the evolved light-feeder alone (when no mover was found), for pace and cost
            let code = arg(&args, "--world", 3u64);
            let years = arg(&args, "--years", 3u64);
            let ch = Chem::roll(code, &s);
            let (r, n) = seed::evolve(code, &s, &ch, false, None, false);
            let r = match r { Some(r) => r, None => { println!("no light-feeder"); return; } };
            println!("light-feeder found after {} samples:\n{}", n, recipe::describe(&r, &ch));
            let mut w = world::World::new(code, s.clone());
            let rid = w.add_recipe(r);
            let mut d = rng::Draw::new(code, 0, 0, rng::p::SEED * 31);
            let size = w.size_m();
            for _ in 0..sim::START_LF {
                let x = d.range(0.0, size - 0.01);
                let y = d.range(0.0, size - 0.01);
                sim::place_seed(&mut w, rid, x, y, 0);
            }
            w.books0 = w.books();
            w.hooks.keep_meetings = false;
            crate::rng::prof::ON.store(true, std::sync::atomic::Ordering::Relaxed);
            let t0 = std::time::Instant::now();
            let mut lh = 0u64;
            let mut rows = vec![];
            sim::print_header();
            for _ in 0..years {
                for _ in 0..proofs::YEAR {
                    lh += proofs::living(&w) as u64;
                    w.step();
                }
                w.check_books();
                rows.push(proofs::census_row(&w));
                let (nl, mv, fd, cl, parts, nerve, pic, mg, dead) = sim::census(&w);
                println!("year {} living {} movers {} feeders {} clusters {} parts {:.2} nerve {:.2}% pic {:.1} max gen {} dead things {} births {} deaths {:?}", w.tick / proofs::YEAR, nl, mv, fd, cl.len(), parts, 100.0 * nerve, pic, mg, dead, w.ys.births, &w.ys.deaths[..7]);
                w.ys = world::YearStats::default();
                if nl == 0 { break; }
            }
            let tot = t0.elapsed().as_nanos() as f64;
            let g = |k| crate::rng::prof::get(k) as f64;
            println!("{} ns per living thing per hour; physiology {:.0}%, mind of deciding things {:.0}%, passive things' meetings {:.0}%, field {:.0}%; share of living-hours with no mover and no nerve {:.0}%", tot / lh.max(1) as f64, 100.0 * g(0) / tot, 100.0 * g(7) / tot, 100.0 * g(6) / tot, 100.0 * g(5) / tot, 100.0 * g(8) / (g(8) + g(9)).max(1.0));
            println!("  of which props {:.0}%, breed+grow {:.0}%", 100.0 * g(2) / tot, 100.0 * g(3) / tot);
            println!("{}", proofs::pace(&w, &rows));
        }
        "anchors" => {
            // 12.6: set the energy scale once, on a typical roll (mean living density of 100 rolls)
            let mut dens = 0.0;
            for w in 1..=100u64 { dens += Chem::roll(w, &s).living_bulk.density; }
            dens /= 100.0;
            let (catch, base, w_leaf, w_new) = anchor_values(&s, dens);
            println!("typical living density {:.0} kg/m3", dens);
            println!("(a) anchor part 5x5 cm, 1 mm thick, half catcher, a quarter lining, a quarter frame: weight {:.2} g, resting {:.4} W; catch share for 4x its resting cost over a day: {:.4}", dens * 2.5e-6 * 1000.0, w_leaf, catch);
            println!("(b) newborn 1 cm cube of equal tissue shares: weight {:.2} g, resting {:.5} W; store_base for 3 days of reserve: {:.0} kJ/kg", dens * 1e-6 * 1000.0, w_new, base);
            println!("current settings: catch_share {} store_base {}", s.catch_share, s.store_base);
            // 13.2 anchor: the first ancestor (1 cm cube, lining 1/12 of its surface) on ground of
            // typical wetness refills in a day what its uncovered surface loses in a day.
            let mut wets = vec![];
            for w in 1..=100u64 {
                let ch = Chem::roll(w, &s);
                if let Some(l) = ch.liquid {
                    let f = field::Field::new(w, &ch, &s, 64);
                    // a ground cell away from the pond
                    let i = (0..64 * 64).find(|&i| !f.pond[i]).unwrap();
                    let nc = ch.nc;
                    let tot: f64 = (0..nc).map(|c| f.ground[i * nc + c] * ch.comp[c].kg_per_mol).sum();
                    wets.push(f.ground[i * nc + l] * ch.comp[l].kg_per_mol / tot.max(1e-12));
                }
            }
            wets.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let wet = wets[wets.len() / 2];
            let surf = 6e-4;
            let lining = surf / chem::NT as f64;
            let soak = s.water_loss * surf / (lining * wet);
            println!("soak anchor: typical ground wetness (median of {} worlds with a liquid) {:.4}; soak = {:.4} kg per m2 of lining per hour at wetness 1 (current {})", wets.len(), wet, soak, s.soak);
        }
        "lf-search" => {
            // 13.3: per world, light-feeder, ground-feeder, alive without young, or dead and of what.
            // One result line per world as it finishes; worlds already in the file are skipped.
            let from = arg(&args, "--from", 1u64);
            let to = arg(&args, "--to", 100u64);
            let secs = arg(&args, "--secs", 240u64);
            let th = arg(&args, "--threads", 4usize);
            let file = format!("{}/search-results.tsv", sim::OUT);
            let _ = std::fs::create_dir_all(sim::OUT);
            let done: Vec<u64> = std::fs::read_to_string(&file).unwrap_or_default().lines().filter_map(|l| l.split('\t').next().and_then(|x| x.parse().ok())).collect();
            let codes: Vec<u64> = (from..=to).filter(|c| !done.contains(c)).collect();
            let s2 = s.clone();
            let f2 = file.clone();
            proofs::par_map(&codes, th, move |c| {
                let ch = Chem::roll(c, &s2);
                let anc = evo::ancestor(&ch, &s2);
                let s3 = s2.clone();
                let out = evo::evolve_from(c, &s2, &ch, &anc, 10_000_000, 1_000_000, secs, |r, salt| seed::trial(c, &s3, r, None, salt), evo::workable_life);
                let dir = format!("{}/seeds", sim::OUT);
                let _ = std::fs::create_dir_all(&dir);
                let outcome = match (&out.found, &out.found_trial) {
                    (Some(r), Some(t)) => {
                        let kind = if evo::workable_lf(t) { "lf" } else { "ground" };
                        let _ = std::fs::write(format!("{}/world-{}-{}.txt", dir, c, kind), sim::recipe_to_text(r));
                        if kind == "lf" { "light-feeder".to_string() } else { "ground-feeder".to_string() }
                    }
                    _ => {
                        if let Some(r) = &out.best_last {
                            let _ = std::fs::write(format!("{}/world-{}-best.txt", dir, c), sim::recipe_to_text(r));
                        }
                        match &out.best_last_trial {
                            // SPEC GAP 77: a best candidate alive with young but with no source above half
                            // is reported as its own outcome, "alive with young, mixed feeding"
                            Some(t) if t.alive && t.kids > 0 => "alive-with-young-mixed".to_string(),
                            Some(t) if t.alive => "alive-without-young".to_string(),
                            Some(t) if t.overflow => "dead:over-50000".to_string(),
                            Some(t) => format!("dead:{}", if t.cause < 9 { world::DEATH_NAMES[t.cause] } else { "other" }),
                            None => "dead:other".to_string(),
                        }
                    }
                };
                let lc: Vec<String> = out.last_causes.iter().map(|x| x.to_string()).collect();
                let line = format!("{}\t{}\t{}\t{}\t{:.0}\t{}\n", c, outcome, out.samples, out.rounds, out.secs, lc.join(","));
                use std::io::Write;
                if let Ok(mut fh) = std::fs::OpenOptions::new().create(true).append(true).open(&f2) {
                    let _ = fh.write_all(line.as_bytes());
                }
            });
            println!("Lead's expectation (13): some life (either kind) in at least 45 of 100 worlds.");
            println!("Search: from the rule-defined first ancestor (12.4); population 60, best 12 kept, rounds until found or {} s per world.", secs);
            let mut rows: Vec<(u64, String, u64, u64, f64)> = std::fs::read_to_string(&file).unwrap_or_default().lines().filter_map(|l| {
                let w: Vec<&str> = l.split('\t').collect();
                if w.len() < 6 { return None; }
                Some((w[0].parse().ok()?, w[1].to_string(), w[2].parse().ok()?, w[3].parse().ok()?, w[4].parse().ok()?))
            }).collect();
            rows.sort_by_key(|r| r.0);
            let mut counts: std::collections::BTreeMap<String, Vec<u64>> = Default::default();
            for (c, o, smp, rounds, secs) in &rows {
                println!("world {:3}: {} ({} samples, {} rounds, {:.0} s)", c, o, smp, rounds, secs);
                counts.entry(o.clone()).or_default().push(*c);
            }
            let life = counts.get("light-feeder").map(|v| v.len()).unwrap_or(0) + counts.get("ground-feeder").map(|v| v.len()).unwrap_or(0);
            println!();
            for (o, v) in &counts {
                println!("{}: {} worlds {:?}", o, v.len(), v);
            }
            println!("Some life in {} of {} worlds -> {}", life, rows.len(), if life >= 45 { "PASS" } else { "MISMATCH" });
        }
        "lf-dish" => {
            // step 4: fill the dish with the world's light-feeder for N years
            let code = arg(&args, "--world", 1u64);
            let years = arg(&args, "--years", 5u64);
            let path = format!("{}/seeds/world-{}-lf.txt", sim::OUT, code);
            let path2 = format!("{}/seeds/world-{}-ground.txt", sim::OUT, code);
            let r = match std::fs::read_to_string(&path).or_else(|_| std::fs::read_to_string(&path2)) { Ok(t) => sim::recipe_from_text(&t), Err(_) => { println!("world {}: no life found", code); return; } };
            let (w, rows, deaths) = lf_dish(code, &s, &r, years, true);
            let tot: u64 = deaths.iter().sum();
            let lv: Vec<String> = rows.iter().map(|x| format!("y{}:{}", x.0, x.1)).collect();
            let top = (0..9).max_by_key(|&k| deaths[k]).unwrap();
            let ratio = if rows.len() >= 5 && rows[1].1 > 0 { let v: Vec<f64> = rows[1..].iter().map(|x| x.1 as f64).collect(); v.iter().cloned().fold(0.0, f64::max) / v.iter().cloned().fold(f64::MAX, f64::min).max(1.0) } else { f64::INFINITY };
            println!("world {}: living by year {}; deaths {} ({}); largest cause {} {:.0}%; max/min living years 2-5 {:.1} -> {}",
                code, lv.join(" "), tot, (0..9).filter(|&k| deaths[k] > 0).map(|k| format!("{} {}", world::DEATH_NAMES[k], deaths[k])).collect::<Vec<_>>().join(", "),
                world::DEATH_NAMES[top], 100.0 * deaths[top] as f64 / tot.max(1) as f64, ratio,
                if ratio <= 3.0 && (deaths[top] as f64) <= 0.7 * tot as f64 { "AS EXPECTED" } else { "MISMATCH" });
            println!("{}", proofs::pace(&w, &rows));
        }
        "mover-search" => {
            let code = arg(&args, "--world", 1u64);
            let secs = arg(&args, "--secs", 600u64);
            let path = format!("{}/seeds/world-{}-lf.txt", sim::OUT, code);
            let lf = match std::fs::read_to_string(&path) { Ok(t) => sim::recipe_from_text(&t), Err(_) => { println!("world {}: no light-feeder", code); return; } };
            let (big, _, _) = lf_dish(code, &s, &lf, 1, false);
            let win = evo::window(&big);
            let nliving = win.things.iter().filter(|t| t.life.is_some()).count();
            let ch = big.ch.clone();
            let s2 = s.clone();
            let out = evo::evolve_from(code, &s, &ch, &lf, 20_000_000, 1_000_000, secs, |r, _salt| seed::trial_in(win.copy(), &s2, r, 20.0, 20.0), evo::workable_mover);
            println!("world {}: living dish window of 4x4 cells holds {} living; mover {} after {} rounds ({} samples, {:.0} s); last generation deaths {:?}", code, nliving, if out.found.is_some() { "FOUND" } else { "not found" }, out.rounds, out.samples, out.secs, &out.last_causes[..9]);
            if let Some(r) = &out.found {
                let _ = std::fs::write(format!("{}/seeds/world-{}-mover.txt", sim::OUT, code), sim::recipe_to_text(r));
                println!("road from the light-feeder:");
                for l in &out.road { println!("  {}", l); }
                println!("{}", recipe::describe(r, &ch));
            } else if let Some(r) = &out.best_last {
                let _ = std::fs::write(format!("{}/seeds/world-{}-mover-best.txt", sim::OUT, code), sim::recipe_to_text(r));
            }
        }
        "light-check" => {
            // 13.1 check: a lone body is paid as before (old formula: a x light x share)
            let code = arg(&args, "--world", 4u64);
            let ch = Chem::roll(code, &s);
            let r = evo::ancestor(&ch, &s);
            let mut w = world::World::new(code, s.clone());
            let rid = w.add_recipe(r);
            let id = sim::place_seed(&mut w, rid, 300.0, 300.0, 0);
            w.books0 = w.books();
            let mut old = 0.0;
            let mut new_gain = 0.0;
            for _ in 0..48 {
                let j = w.get(id).unwrap();
                let (a, g0) = { let l = w.things[j].life.as_ref().unwrap(); (l.pr.catcher_area, l.gained - l.gained_food) };
                old += a * field::Field::light(&s, w.tick) * s.catch_share * 3.6;
                w.step();
                let j = w.get(id).unwrap();
                let l = w.things[j].life.as_ref().unwrap();
                new_gain += (l.gained - l.gained_food) - g0;
            }
            println!("lone first ancestor, 48 hours: light paid {:.6} kJ under 13.1, {:.6} kJ by the old formula, ratio {:.8}", new_gain, old, new_gain / old);
        }
        "bodies" => {
            // facts about the lines found, one row per world (no long runs: the adult is worked out
            // from the plan at full size; ages, breeding and feeding come from one 30-day sandbox life)
            let from = arg(&args, "--from", 1u64);
            let to = arg(&args, "--to", 100u64);
            println!("world\tkind\tmass_kg\tlongest_m\theight_m\tcatcher_m2\tlining_m2\t{}\tv_ground\tv_liquid\tmover\tpicture_cap\tpicture_filled_day15\tyoung_per_brood\tyoung_kg\tbreed_level\tbirths_30d\tdays_between_births\tyoung_land_cells\trun_reaction\trun_reactants\tcell_mol\tused_mol_per_day\tadult_days_per_cell\tvented\tliquid", chem::TISSUE_NAMES.iter().map(|t| format!("share_{}", t)).collect::<Vec<_>>().join("\t"));
            for code in from..=to {
                let p1 = format!("{}/seeds/world-{}-lf.txt", sim::OUT, code);
                let p2 = format!("{}/seeds/world-{}-ground.txt", sim::OUT, code);
                let (kind, txt) = match std::fs::read_to_string(&p1) { Ok(t) => ("light-feeder", t), Err(_) => match std::fs::read_to_string(&p2) { Ok(t) => ("ground-feeder", t), Err(_) => continue } };
                let r = sim::recipe_from_text(&txt);
                let mut w = world::World::new_sized(code, s.clone(), 4);
                let rid = w.add_recipe(r.clone());
                let plan = w.recipes[rid].as_ref().unwrap().1.clone();
                let dens = w.ch.living_bulk.density;
                let parts: Vec<world::Part> = plan.parts.iter().map(|pp| {
                    let m = pp.len * pp.wid * pp.thick * dens * (1.0 - pp.incl_share);
                    let mut t = [0.0; chem::NT];
                    for k in 0..chem::NT { t[k] = m * pp.tissue[k]; }
                    world::Part { mark: pp.mark, parent: pp.parent, len: pp.len, wid: pp.wid, thick: pp.thick, edge: pp.edge, joint: pp.joint, tissue: t, comp: vec![], damage: 0.0, extra_e: 0.0 }
                }).collect();
                let pr = w.props(&parts, &plan);
                let longest = parts.iter().map(|p| p.len.max(p.wid).max(p.thick)).fold(0.0, f64::max);
                let lining: f64 = pr.parts.iter().map(|p| p.lining_area).sum();
                let tk: f64 = parts.iter().map(|p| p.tissue_kg()).sum::<f64>().max(1e-30);
                let shares: Vec<String> = (0..chem::NT).map(|k| format!("{:.3}", parts.iter().map(|p| p.tissue[k]).sum::<f64>() / tk)).collect();
                // one 30-day sandbox life
                let n = w.f.n;
                let cell = (0..n * n).map(|c| (c + 5) % (n * n)).find(|&c| !w.f.pond[c]).unwrap_or(0);
                let (x, y) = (((cell % n) as f64 + 0.5) * 10.0, ((cell / n) as f64 + 0.5) * 10.0);
                let yk = r.head.brood.young_kg.max(1e-5);
                let wat = w.ch.liquid.map(|l| s.water_cap * yk / w.ch.comp[l].kg_per_mol).unwrap_or(0.0);
                let id = w.newborn(rid, x, y, yk, yk * seed::START_KJ_PER_KG, wat, 0, 0, 0);
                w.books0 = w.books();
                w.soft_stop = true;
                let mut filled15 = 0usize;
                let mut births: Vec<u64> = vec![];
                let mut last_kids = 0;
                let mut run_e = 0.0;
                let mut hours_alive = 0.0;
                for h in 0..30 * 24u64 {
                    let j = match w.get(id) { Some(j) => j, None => break };
                    let l = match &w.things[j].life { Some(l) => l, None => break };
                    if h == 15 * 24 { filled15 = l.pic.entries.len(); }
                    if l.kids > last_kids { births.push(h); last_kids = l.kids; }
                    run_e = l.gained_food - l.gained_tissue;
                    hours_alive = h as f64 + 1.0;
                    w.step();
                    if w.overflow { break; }
                }
                let between = if births.len() >= 2 { format!("{:.1}", (births[births.len() - 1] - births[0]) as f64 / 24.0 / (births.len() - 1) as f64) } else { "n/a".into() };
                // ground-feeding: the run helper with the largest amount
                let mut runs: Vec<(usize, f64)> = vec![];
                for pp in &plan.parts { for &(k, t, a) in &pp.helpers { if k == recipe::H_RUN { runs.push((t, a)); } } }
                runs.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
                let (rr, reac, cellmol, used, days, vented) = match runs.first() {
                    Some(&(ri, _)) => {
                        let re = &w.ch.reac[ri];
                        let names: Vec<String> = re.left.iter().map(|&c| w.ch.comp_name(c)).collect();
                        let big = world::World::new_sized(code, s.clone(), 64);
                        let land = (0..64 * 64).find(|&i| !big.f.pond[i]).unwrap();
                        let nc = w.ch.nc;
                        let cm = re.left.iter().map(|&c| big.f.ground[land * nc + c] + big.f.air[c] / 4096.0).fold(f64::MAX, f64::min);
                        let per_day = if hours_alive > 0.0 { run_e / (hours_alive / 24.0) / (re.q * s.run_keep).max(1e-12) } else { 0.0 };
                        let vented = w.ch.vent.map(|v| v == ri || w.ch.reac[v].left.iter().any(|c| re.left.contains(c))).unwrap_or(false);
                        (format!("{} (gives {:.0})", ri, re.q), names.join("+"), cm, per_day, if per_day > 0.0 { cm / per_day } else { f64::INFINITY }, vented)
                    }
                    None => ("none".into(), "-".into(), 0.0, 0.0, f64::INFINITY, false),
                };
                println!("{}\t{}\t{:.3e}\t{:.4}\t{:.4}\t{:.3e}\t{:.3e}\t{}\t{:.4}\t{:.4}\t{}\t{}\t{}\t{}\t{:.3e}\t{:.2}\t{}\t{}\t0.0-0.28 (rule: +-2 m in x and y)\t{}\t{}\t{:.2}\t{:.4}\t{:.0}\t{}\t{}",
                    code, kind, pr.mass, longest, pr.height, pr.catcher_area, lining, shares.join("\t"), pr.v_ground, pr.v_liquid, world::is_mover(&pr) as u8,
                    pr.pic_cap, filled15, r.head.brood.number, r.head.brood.young_kg, r.head.brood.level, births.len(), between, rr, reac, cellmol, used, days, vented as u8, w.ch.liquid.is_some() as u8);
            }
        }
        "cost10k" => {
            // time per living thing per hour with about 10,000 of one line placed at once (24 hours)
            let code = arg(&args, "--world", 21u64);
            let p1 = format!("{}/seeds/world-{}-lf.txt", sim::OUT, code);
            let p2 = format!("{}/seeds/world-{}-ground.txt", sim::OUT, code);
            let r = sim::recipe_from_text(&std::fs::read_to_string(&p1).or_else(|_| std::fs::read_to_string(&p2)).unwrap());
            let mut w = world::World::new(code, s.clone());
            let rid = w.add_recipe(r);
            let mut d = rng::Draw::new(code, 0, 0, rng::p::SEED * 31);
            let size = w.size_m();
            for _ in 0..10_000 {
                let x = d.range(0.0, size - 0.01);
                let y = d.range(0.0, size - 0.01);
                sim::place_seed(&mut w, rid, x, y, 0);
            }
            w.books0 = w.books();
            for _ in 0..24 { w.step(); }
            let t0 = std::time::Instant::now();
            let mut lh = 0u64;
            for _ in 0..48 { lh += proofs::living(&w) as u64; w.step(); }
            println!("world {}: {:.2} microseconds per living thing per hour ({} living at the end)", code, t0.elapsed().as_secs_f64() * 1e6 / lh.max(1) as f64, proofs::living(&w));
        }
        "ground-trace" => {
            // 14: where a ground-feeder's income comes from, in one 30-day lone life in the sandbox
            let code = arg(&args, "--world", 2u64);
            let p2 = format!("{}/seeds/world-{}-ground.txt", sim::OUT, code);
            let r = sim::recipe_from_text(&std::fs::read_to_string(&p2).expect("no ground-feeder"));
            let mut w = world::World::new_sized(code, s.clone(), 4);
            let rid = w.add_recipe(r.clone());
            let plan = w.recipes[rid].as_ref().unwrap().1.clone();
            println!("world {} ground-feeder; run helpers:", code);
            for pp in &plan.parts { for &(k, t, a) in &pp.helpers { if k == recipe::H_RUN { let re = &w.ch.reac[t]; println!("  reaction {}: {} -> {} gives {:.1} kJ/mol, barrier {:.1}, amount {:.2}{}", t, re.left.iter().map(|&c| w.ch.comp_name(c)).collect::<Vec<_>>().join(" + "), re.right.iter().map(|&c| w.ch.comp_name(c)).collect::<Vec<_>>().join(" + "), re.q, re.b, a, if w.ch.vent == Some(t) { " (the vent reaction)" } else { "" }); } } }
            let n = w.f.n;
            let cell = (0..n * n).map(|c| (c + 5) % (n * n)).find(|&c| !w.f.pond[c]).unwrap_or(0);
            let nc = w.ch.nc;
            println!("  the trial cell at the start: ground of each run reactant (mol), air box share (mol):");
            for pp in &plan.parts { for &(k, t, _) in &pp.helpers { if k == recipe::H_RUN { for &c in &w.ch.reac[t].left { println!("    {}: ground {:.4}, air box per cell {:.4}, pond cell liquid {:.4}", w.ch.comp_name(c), w.f.ground[cell * nc + c], w.f.air[c] / (n * n) as f64, (0..n * n).find(|&i| w.f.pond[i]).map(|i| w.f.liquid[i * nc + c]).unwrap_or(0.0)); } } } }
            let (x, y) = (((cell % n) as f64 + 0.5) * 10.0, ((cell / n) as f64 + 0.5) * 10.0);
            let yk = r.head.brood.young_kg.max(1e-5);
            let wat = w.ch.liquid.map(|l| s.water_cap * yk / w.ch.comp[l].kg_per_mol).unwrap_or(0.0);
            let id = w.newborn(rid, x, y, yk, yk * seed::START_KJ_PER_KG, wat, 0, 0, 0);
            w.books0 = w.books();
            w.hooks.trace_on = true;
            let mut days = 0.0;
            for h in 0..30 * 24u64 {
                if w.get(id).and_then(|j| w.things[j].life.as_ref()).is_none() { break; }
                w.step();
                days = (h + 1) as f64 / 24.0;
            }
            let (el, en) = w.books();
            let expect = w.books0.1 + w.light_in - w.heat_out + w.source_en;
            let worst = (0..w.ch.ne).map(|e| (el[e] - w.books0.0[e] - w.source_el[e]).abs() / w.books0.0[e].abs().max(1.0)).fold(0.0, f64::max);
            let alive = w.get(id).and_then(|j| w.things[j].life.as_ref()).map(|l| (l.gained, l.gained_food, l.gained_tissue, l.kids)).unwrap_or((0.0, 0.0, 0.0, 0));
            println!("  lived {:.1} days in the sandbox (the line and its young); founder energy gained {:.3} kJ (light {:.3}, run {:.3}, tissue {:.3}), young {}", days, alive.0, alive.0 - alive.1, alive.1 - alive.2, alive.2, alive.3);
            println!("  taken in, all records, mol per day:");
            let src = ["ground", "pond", "air", "dead matter / things"];
            for ((sname, c), m) in &w.hooks.trace_in { if *m > 1e-9 { println!("    {:>20} from {:7}: {:.6}", w.ch.comp_name(*c), src[*sname as usize], m / days.max(1e-9)); } }
            println!("  reactions run, all records, per day:");
            for (r, (x, e)) in &w.hooks.trace_run { println!("    reaction {}: {:.6} mol/day, energy kept {:.4} kJ/day", r, x / days.max(1e-9), e / days.max(1e-9)); }
            println!("  books at the end: worst element drift {:.2e}, energy have-expect {:.4} kJ (relative {:.2e}); vent cells in the sandbox {}", worst, en - expect, (en - expect).abs() / w.books0.1.abs().max(1.0), w.vent_cells.len());
        }
        "settings" => {
            for (n, v, u, lo, hi, how, say) in s.rows() {
                println!("| {} | {} | {} | {}..{} | {} | {} |", n, v, u, lo, hi, how, say);
            }
        }
        _ => {
            println!("fickle-kernel roll|survey|seed-search|run|log|picture|proofs|settings  [--world N] [--set k=v]");
        }
    }
}

/// A dish of 300 of one light-feeder, run for `years`; living by year and deaths by cause.
pub fn lf_dish(code: u64, s: &Settings, r: &recipe::Recipe, years: u64, verbose: bool) -> (world::World, Vec<(u64, usize, usize, usize)>, [u64; 9]) {
    let mut w = world::World::new(code, s.clone());
    let rid = w.add_recipe(r.clone());
    // 15.6: laid by hand as a number of bodies over a list of cells, cut into records by N
    let bodies = std::env::var("KBODIES").ok().and_then(|x| x.parse::<u64>().ok()).unwrap_or(5_000_000);
    let ncells = std::env::var("KCELLS").ok().and_then(|x| x.parse::<usize>().ok()).unwrap_or(300);
    let nrec0 = if std::env::var("KOLDLAY").is_ok() {
        // for the check against section 14 only: 300 seeds at drawn spots, as 14.6 laid them
        let mut d = rng::Draw::new(code, 0, 0, rng::p::SEED * 31);
        let size = w.size_m();
        for _ in 0..sim::START_LF {
            let x = d.range(0.0, size - 0.01);
            let y = d.range(0.0, size - 0.01);
            sim::place_seed(&mut w, rid, x, y, 0);
        }
        sim::START_LF
    } else {
        sim::lay_by_hand(&mut w, rid, bodies, ncells)
    };
    let bodies0: u64 = w.things.iter().filter(|t| t.life.is_some() && !t.gone).map(|t| t.n).sum();
    let (mut born_all, mut died_all) = (0u64, 0u64);
    w.books0 = w.books();
    if verbose {
        let pl = &w.recipes[rid].as_ref().unwrap().1;
        println!("  recipe full count N = {} (cover {}, cell light caught {:.3} W, adult resting cost plus upkeep {:.6} W); laid {} bodies over {} cells in {} records", pl.full_n, s.cover, w.p_cell(), w.p_body(pl), bodies, ncells, nrec0);
    }
    // 15.5: lines that began as one body with a changed recipe
    let mut line_max: std::collections::BTreeMap<u64, u64> = std::collections::BTreeMap::new();
    let mut line_30: std::collections::BTreeMap<u64, bool> = std::collections::BTreeMap::new();
    let limit = std::env::var("KDISH_SECS").ok().and_then(|x| x.parse::<u64>().ok()).unwrap_or(u64::MAX);
    let t0 = std::time::Instant::now();
    let mut rows = vec![];
    let mut deaths = [0u64; 9];
    let mut dbodies = [0u64; 9];
    for _ in 0..years {
        w.ys = world::YearStats::default();
        let mut stopped = false;
        let ty = std::time::Instant::now();
        let mut rh = 0u64; // living-record hours this year
        for _ in 0..proofs::YEAR {
            rh += proofs::living(&w) as u64;
            w.step();
            if w.tick % 24 == 0 && !w.hooks.err_lines.is_empty() {
                let laid: std::collections::BTreeMap<u64, u64> = w.hooks.err_lines.iter().cloned().collect();
                let mut now: std::collections::BTreeMap<u64, u64> = std::collections::BTreeMap::new();
                for t in &w.things {
                    if let Some(l) = &t.life {
                        if !t.gone && laid.contains_key(&l.lineage) {
                            *now.entry(l.lineage).or_insert(0) += t.n;
                        }
                    }
                }
                for (&line, &at) in laid.iter() {
                    let b = now.get(&line).copied().unwrap_or(0);
                    let m = line_max.entry(line).or_insert(0);
                    *m = (*m).max(b);
                    if w.tick >= at + 30 * 24 && !line_30.contains_key(&line) {
                        line_30.insert(line, b > 0);
                    }
                }
            }
            if std::env::var("KMEM").is_ok() && w.tick % 50 == 0 {
                let live = w.things.iter().filter(|t| !t.gone && t.life.is_some()).count();
                let dead = w.things.iter().filter(|t| !t.gone && t.life.is_none()).count();
                let gone = w.things.iter().filter(|t| t.gone).count();
                let parts: usize = w.things.iter().filter(|t| !t.gone).map(|t| t.parts.len()).sum();
                let comp: usize = w.things.iter().filter(|t| !t.gone).flat_map(|t| t.parts.iter()).map(|p| p.comp.len()).sum();
                let ins: usize = w.things.iter().filter(|t| !t.gone).map(|t| t.inside.len()).sum();
                let pic: usize = w.things.iter().filter_map(|t| t.life.as_ref()).map(|l| l.pic.entries.len()).sum();
                let grid: usize = w.grid.iter().map(|g| g.len()).sum();
                eprintln!("KMEM sizes thing {} life {} part {} rss {}", std::mem::size_of::<world::Thing>(), std::mem::size_of::<world::Life>(), std::mem::size_of::<world::Part>(), std::fs::read_to_string("/proc/self/status").unwrap_or_default().lines().find(|l| l.starts_with("VmRSS")).unwrap_or("").to_string());
                {
                    use std::mem::size_of;
                    let mut by = [0usize; 8];
                    for t in &w.things { by[0] += t.parts.capacity() * size_of::<world::Part>() + t.parts.iter().map(|p| p.comp.capacity() * 16).sum::<usize>(); if let Some(l) = &t.life { by[1] += l.pic.entries.capacity() * size_of::<mind::Entry>() + l.pic.hashes.capacity() * 8; by[2] += l.seen.capacity() * size_of::<world::Seen>(); by[3] += l.pr.parts.capacity() * size_of::<world::PartProps>(); by[4] += l.others.rows.capacity() * 32 + l.places.rows.capacity() * 40; by[5] += (l.meet_fell.capacity() + l.takes_by_smell.capacity() + l.harsh_meals.capacity() + l.recent_meets.capacity() + l.young.capacity()) * 16 + l.pool.capacity() * 8; } }
                    for r in w.recipes.iter().flatten() { by[6] += r.0.genes.capacity() * 64 + r.1.parts.capacity() * size_of::<recipe::PartPlan>() + r.1.sketches.capacity() * size_of::<recipe::Sketch>(); }
                    by[7] = w.hooks.meetings.capacity() * 64 + w.hooks.dead.capacity() * 128 + w.hooks.parents.len() * 24 + w.hooks.gen_len.capacity() * 8 + w.grid.iter().map(|g| g.capacity() * 4).sum::<usize>();
                    eprintln!("KMEM bytes parts {} pic {} seen {} props {} others/places {} stats {} recipes {} hooks/grid {}", by[0], by[1], by[2], by[3], by[4], by[5], by[6], by[7]);
                }
                eprintln!("KMEM tick {} things {} live {} dead {} gone {} parts {} comp {} inside {} pic {} grid {} recipes {} index {}", w.tick, w.things.len(), live, dead, gone, parts, comp, ins, pic, grid, w.recipes.len(), w.index.len());
            }
            if t0.elapsed().as_secs() > limit {
                stopped = true;
                break;
            }
        }
        if stopped {
            println!("  STOPPED after {} s of machine time at tick {} (year {:.2})", limit, w.tick, w.tick as f64 / proofs::YEAR as f64);
            break;
        }
        w.check_books();
        for k in 0..9 {
            deaths[k] += w.ys.deaths[k];
            dbodies[k] += w.ys.death_bodies[k];
        }
        born_all += w.ys.births;
        died_all += w.ys.death_bodies.iter().sum::<u64>();
        if verbose {
            let have: u64 = w.things.iter().filter(|t| t.life.is_some() && !t.gone).map(|t| t.n).sum();
            println!("  bodies ledger: laid {} + born {} - died {} = {}; living {} ({})", bodies0, born_all, died_all, bodies0 as i64 + born_all as i64 - died_all as i64, have, if bodies0 as i64 + born_all as i64 - died_all as i64 == have as i64 { "conserved" } else { "NOT CONSERVED" });
        }
        rows.push(proofs::census_row(&w));
        if verbose {
            let (mut ha, mut a, mut hs, mut nb, mut nr) = (0.0, 0.0, 0.0, 0.0, 0usize);
            for t in &w.things {
                if let Some(l) = &t.life {
                    if !t.gone {
                        let n = t.n as f64;
                        ha += l.pr.height * l.pr.catcher_area * n;
                        a += l.pr.catcher_area * n;
                        hs += l.pr.height * n;
                        nb += n;
                        nr += 1;
                    }
                }
            }
            let h = if a > 0.0 { ha / a } else if nb > 0.0 { hs / nb } else { 0.0 };
            // mean crowding over occupied cells (cells holding catcher area), from this hour's sums
            let ga = field::CELL_M * field::CELL_M;
            let occ: Vec<f64> = w.light_a.iter().filter(|&&x| x > 0.0).map(|&x| x / (x + ga)).collect();
            let cm = if occ.is_empty() { 0.0 } else { occ.iter().sum::<f64>() / occ.len() as f64 };
            // share of bodies within 3 cells of a vent (14, ground-feeders)
            let n64 = w.f.n as i64;
            let mut near = 0.0;
            for t in &w.things {
                if t.life.is_some() && !t.gone {
                    let c = w.f.idx(t.x, t.y) as i64;
                    let (cx, cy) = (c % n64, c / n64);
                    if w.vent_cells.iter().any(|&v| { let (vx, vy) = (v as i64 % n64, v as i64 / n64); (vx - cx).abs() <= 3 && (vy - cy).abs() <= 3 }) {
                        near += t.n as f64;
                    }
                }
            }
            println!("  year {}: records {}, bodies {}, births {} bodies in {} records, deaths in records {:?}, deaths in bodies {:?}, mean crowding {:.4} over {} occupied cells, mean height {:.4} m, share of bodies within 3 cells of a vent {:.3}",
                w.tick / proofs::YEAR, nr, nb, w.ys.births, w.ys.birth_records, &w.ys.deaths[..7], &w.ys.death_bodies[..7], cm, occ.len(), h, if nb > 0.0 { near / nb } else { 0.0 });
            // 15: occupied = cells holding a living record; crowding A/(A+G) over those cells
            let mut held = vec![false; w.f.n * w.f.n];
            for t in &w.things {
                if t.life.is_some() && !t.gone {
                    held[w.f.idx(t.x, t.y)] = true;
                }
            }
            let oc: Vec<usize> = (0..held.len()).filter(|&c| held[c]).collect();
            let cm2 = if oc.is_empty() { 0.0 } else { oc.iter().map(|&c| w.light_a[c] / (w.light_a[c] + ga)).sum::<f64>() / oc.len() as f64 };
            let judged = line_30.len();
            let lasted = line_30.values().filter(|&&x| x).count();
            let best = line_max.iter().max_by_key(|x| *x.1).map(|(&l, &b)| (l, b)).unwrap_or((0, 0));
            println!("  year {} (15): occupied cells {}, mean crowding over occupied cells {:.4}, joins so far {}; single-body changed records laid so far {}, judged at 30 days {}, lasted 30 days {}, largest body total of such a line {} (line {})",
                w.tick / proofs::YEAR, oc.len(), cm2, w.joins, w.hooks.err_lines.len(), judged, lasted, best.1, best.0);
        }
        if verbose {
            let us = ty.elapsed().as_secs_f64() * 1e6;
            println!("  machine time this year {:.0} s over {} living-record hours: {:.1} microseconds per record per hour", us / 1e6, rh, us / rh.max(1) as f64);
        }
        if proofs::living(&w) == 0 {
            break;
        }
    }
    if verbose {
        println!("  deaths over the run in bodies {:?}", &dbodies[..7]);
    }
    let _ = deaths;
    (w, rows, dbodies)
}

/// The anchor part's catch share for (a) and the store_base for (b) at a given living density.
/// SPEC GAP 69: "thin part, half catcher" = 5x5 cm, 1 mm, catcher 1/2, lining 1/4, frame 1/4;
/// "newborn" = the first ancestor's part (1 cm cube, equal tissue shares); light over a day at
/// mid-season; no wear.
pub fn anchor_values(s: &Settings, dens: f64) -> (f64, f64, f64, f64) {
    use chem::*;
    let up = |t: usize| world::upkeep(s, t);
    let m1 = dens * 2.5e-6;
    let w1 = s.rest_b * rng::p075(m1) + m1 * (0.5 * up(T_CATCHER) + 0.25 * up(T_LINING) + 0.25 * up(T_FRAME));
    let mut day = 0.0;
    for h in 0..24u64 {
        day += field::daylight(h);
    }
    let light_j = s.light_peak * day * 3600.0 * 0.5 * 0.0025;
    let catch = 4.0 * w1 * 86400.0 / light_j;
    let m2 = dens * 1e-6;
    let mut ups = 0.0;
    for t in 0..NT {
        ups += up(t) / NT as f64;
    }
    let w2 = s.rest_b * rng::p075(m2) + m2 * ups;
    let need_kj = 3.0 * w2 * 86.4;
    let base = ((need_kj - m2 / NT as f64 * s.store_density) / m2).max(0.0);
    (catch, base, w1, w2)
}

fn describe_colour(c: &[f64; 3]) -> &'static str {
    let (r, g, b) = (c[0], c[1], c[2]);
    let mx = r.max(g).max(b);
    let mn = r.min(g).min(b);
    if mx - mn < 0.15 {
        if mx > 0.66 {
            "pale"
        } else if mx > 0.33 {
            "grey"
        } else {
            "dark"
        }
    } else if mx == r {
        if g > b + 0.15 { "orange" } else { "red" }
    } else if mx == g {
        if b > r { "teal" } else { "green" }
    } else if r > g { "violet" } else { "blue" }
}

pub fn roll(world: u64, s: &Settings) {
    let ch = Chem::roll(world, s);
    println!("World {}: {} elements, {} compounds, usual warmth {:.1}", world, ch.ne, ch.nc, ch.warmth);
    println!("\nElements (own energy h, pool's own energy ref, share of matter):");
    for (e, x) in ch.el.iter().enumerate() {
        println!(
            "  {}  h {:7.1}  ref {:7.1}  share {:4.1}%  density {:5.0}  hardness {:9.0}  harsh {:.2}",
            (b'A' + e as u8) as char, x.h, x.refe, 100.0 * x.share, x.density, x.hardness, x.harsh
        );
    }
    println!("\nCompounds (stored energy H, H-ref = what taking it up gives, bulk behaviour):");
    for c in 0..ch.nc {
        let x = &ch.comp[c];
        let b = &x.bulk;
        let state = if b.melt >= ch.warmth {
            "solid"
        } else if b.volatile >= s.volatile_air {
            "airy"
        } else {
            "liquid"
        };
        println!(
            "  {:12} H {:8.1}  H-ref {:7.1}  {:6} {:6} dens {:5.0} hard {:9.0} sticky {:.2} dissolves {:.2} airy {:.2} harsh {:.2} smell {}{}  start {:.0} mol",
            ch.comp_name(c), x.h, ch.uptake_gain(c), state, describe_colour(&b.colour), b.density, b.hardness, b.sticky,
            b.dissolve, b.volatile, b.harsh, x.smell, if x.flammable { "  FLAMMABLE" } else { "" }, x.start
        );
    }
    match ch.liquid {
        Some(l) => println!("\nThe world's liquid: {}", ch.comp_name(l)),
        None => println!("\nNo liquid: a dry world."),
    }
    println!("Common air compounds: {:?}", ch.air_common.iter().map(|&c| ch.comp_name(c)).collect::<Vec<_>>());
    println!("Living matter: {} (ref {:.1} per mol, density {:.0}, hardness {:.0})", ch.formula(&ch.living), ch.living_ref, ch.living_bulk.density, ch.living_bulk.hardness);
    let mut exo: Vec<&chem::Reaction> = ch.reac.iter().filter(|r| r.q > 0.0).collect();
    exo.sort_by(|a, b| b.q.partial_cmp(&a.q).unwrap());
    println!("\nReactions that give off energy: {} of {} listed", exo.len(), ch.reac.len());
    for r in exo.iter() {
        let l: Vec<String> = r.left.iter().map(|&c| ch.comp_name(c)).collect();
        let rt: Vec<String> = r.right.iter().map(|&c| ch.comp_name(c)).collect();
        let f = Chem::speed(ch.warmth, r.b);
        println!("  {} -> {}   gives {:.1}  barrier {:.1}  speed at usual warmth {:.3}", l.join(" + "), rt.join(" + "), r.q, r.b, f);
    }
    let fl: Vec<String> = (0..ch.nc).filter(|&c| ch.comp[c].flammable).map(|c| ch.comp_name(c)).collect();
    println!("\nFlammable: {}", if fl.is_empty() { "nothing".to_string() } else { fl.join(", ") });
    let (t, r) = ch.incomes();
    println!("Energy incomes on offer: {} by taking up (must be 0), {} helped-only reactions by running", t.len(), r.len());
    println!("Ash step: {} of {} reactions ran unaided; released {:.3e} kJ ({:.4} of |stored|)", ch.unaided.len(), ch.reac.len(), ch.ash_released, ch.ash_released / ch.stored_before.abs().max(1e-9));
    if let Some(v) = ch.vent {
        let l: Vec<String> = ch.reac[v].left.iter().map(|&c| ch.comp_name(c)).collect();
        println!("Vents release: {} (reaction gives {:.1}, barrier {:.1})", l.join(" + "), ch.reac[v].q, ch.reac[v].b);
    }
    println!("Living matter smells of class {}", ch.living_smell);
}

pub struct RollStats {
    pub exo: usize,
    pub reac: usize,
    pub hspread: f64,
    pub fast: f64,
    pub liquid: bool,
    pub none: f64,
    pub biggest: f64,
    pub incomes: usize,
    pub unaided_share: f64,
    pub ash_share: f64,
    pub helped_left: usize,
    pub airy: bool,
    pub build_days: f64,
    pub harsh_n: usize,
    pub harsh_max: f64,
}

/// 12.6: days of the anchor part's surplus needed to build its own weight from this world's
/// ground (build energy of its tissues plus building blocks from the commonest compound holding
/// each living element). SPEC GAP 73 for the bookkeeping of a compound that brings several
/// living elements (its cost is shared per living atom).
pub fn build_days(ch: &Chem, s: &Settings) -> f64 {
    use chem::*;
    let m = ch.living_bulk.density * 2.5e-6;
    let up = |t: usize| world::upkeep(s, t);
    let w = s.rest_b * rng::p075(m) + m * (0.5 * up(T_CATCHER) + 0.25 * up(T_LINING) + 0.25 * up(T_FRAME));
    let mut day = 0.0;
    for h in 0..24u64 {
        day += field::daylight(h);
    }
    let light = s.catch_share * s.light_peak * day * 3600.0 * 0.5 * 0.0025;
    let surplus_kj = (light - w * 86400.0) / 1000.0;
    if surplus_kj <= 0.0 {
        return f64::INFINITY;
    }
    let build = m * (0.5 * world::build_cost(s, T_CATCHER) + 0.25 * world::build_cost(s, T_LINING) + 0.25 * world::build_cost(s, T_FRAME));
    let mol = m / ch.living_kg_per_mol;
    let mut blocks = 0.0;
    for e in 0..ch.ne {
        if ch.living[e] == 0 {
            continue;
        }
        let best = (0..ch.nc).filter(|&c| ch.comp[c].count[e] > 0 && ch.comp[c].start > 0.0).max_by(|&a, &b| ch.comp[a].start.partial_cmp(&ch.comp[b].start).unwrap());
        let c = match best {
            Some(c) => c,
            None => return f64::INFINITY,
        };
        let living_atoms: f64 = (0..ch.ne).filter(|&f| ch.living[f] > 0).map(|f| ch.comp[c].count[f] as f64).sum();
        let cost = (-ch.uptake_gain(c)).max(0.0);
        blocks += mol * ch.living[e] as f64 * cost / living_atoms.max(1.0);
    }
    (build + blocks) / surplus_kj
}

pub fn roll_stats(ch: &Chem, s: &Settings) -> RollStats {
    let exo = ch.reac.iter().filter(|r| r.q > 0.0).count();
    let n = ch.nc as f64;
    let mean: f64 = ch.comp.iter().map(|c| c.h).sum::<f64>() / n;
    let var: f64 = ch.comp.iter().map(|c| (c.h - mean) * (c.h - mean)).sum::<f64>() / n;
    let fast = if ch.reac.is_empty() {
        0.0
    } else {
        ch.reac.iter().filter(|r| Chem::speed(ch.warmth, r.b) > s.fast_share).count() as f64 / ch.reac.len() as f64
    };
    let (none, biggest) = ch.graph_stats();
    let (t, r) = ch.incomes();
    let airy = (0..ch.nc).any(|c| ch.comp[c].bulk.volatile >= s.volatile_air && ch.comp[c].start > 0.0);
    RollStats {
        exo,
        reac: ch.reac.len(),
        hspread: var.sqrt(),
        fast,
        liquid: ch.liquid.is_some(),
        none,
        biggest,
        incomes: t.len() + r.len(),
        unaided_share: ch.unaided_share,
        ash_share: if ch.stored_before != 0.0 { ch.ash_released / ch.stored_before.abs() } else { 0.0 },
        helped_left: r.len(),
        airy,
        build_days: build_days(ch, s),
        harsh_n: ch.comp.iter().filter(|c| c.bulk.harsh > 0.0).count(),
        harsh_max: ch.comp.iter().map(|c| c.bulk.harsh).fold(0.0, f64::max),
    }
}

pub fn survey(n: u64, s: &Settings, sweep: bool) {
    println!("Roll survey, {} worlds at {} elements / {} compounds", n, s.elements, s.compounds);
    println!("world  reactions  energy-giving  H-spread  fast-share  unaided-before-ash  ash-released/|stored|  helped-only-left  liquid  airy  build-days  harsh-compounds  worst-harsh");
    let mut acc = (0.0, 0.0, 0.0, 0.0, 0usize, 0.0);
    let mut acc2 = (0.0, 0.0, 0usize);
    let mut bd: Vec<f64> = vec![];
    let mut hn: Vec<usize> = vec![];
    let mut exos = vec![];
    for w in 1..=n {
        let ch = Chem::roll(w, s);
        let st = roll_stats(&ch, s);
        println!("{:5}  {:9}  {:13}  {:8.1}  {:10.2}  {:18.2}  {:21.4}  {:16}  {:6}  {:4}  {:10.2}  {:15}  {:.3}", w, st.reac, st.exo, st.hspread, st.fast, st.unaided_share, st.ash_share, st.helped_left, if st.liquid { "yes" } else { "no" }, if st.airy { "yes" } else { "no" }, st.build_days, st.harsh_n, st.harsh_max);
        bd.push(st.build_days);
        hn.push(st.harsh_n);
        acc2.0 += st.unaided_share;
        acc2.1 += st.ash_share;
        acc2.2 += st.airy as usize;
        acc.0 += st.reac as f64;
        acc.1 += st.exo as f64;
        acc.2 += st.hspread;
        acc.3 += st.fast;
        acc.4 += st.liquid as usize;
        acc.5 += st.incomes as f64;
        exos.push(st.exo);
    }
    exos.sort();
    let nf = n as f64;
    println!(
        "\nSummary: mean reactions {:.1}, mean energy-giving {:.1} (median {}, none in {} worlds), mean H spread {:.1}, mean share fast at usual warmth {:.2}, worlds with a liquid {} of {}, mean energy incomes {:.1}",
        acc.0 / nf, acc.1 / nf, exos[exos.len() / 2], exos.iter().filter(|&&x| x == 0).count(), acc.2 / nf, acc.3 / nf, acc.4, n, acc.5 / nf
    );
    let easy = bd.iter().filter(|&&x| x < 1.0).count();
    let dead = bd.iter().filter(|&&x| x > 60.0).count();
    let mut bs = bd.clone();
    bs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let mut hs = hn.clone();
    hs.sort();
    println!("Days of anchor surplus to build own weight: median {:.2}; too easy (under 1 day) {}, in range {}, dead (over 60) {}. Harsh compounds per world: median {}, range {}-{}.", bs[bs.len() / 2], easy, bd.len() - easy - dead, dead, hs[hs.len() / 2], hs[0], hs[hs.len() - 1]);
    println!("Mean share of reactions fast enough to run unaided (before the ash step) {:.3}; mean energy released by the ash step as a share of the field's |stored energy| {:.4}; mean helped-only energy-giving reactions left (incl. vented) {:.1}; worlds with at least one airy compound {} of {}", acc2.0 / nf, acc2.1 / nf, acc.5 / nf, acc2.2, n);
    if sweep {
        sweep_table(s);
    }
}

pub fn sweep_table(s: &Settings) {
    println!("\nSweep (50 world codes each). Lead's expectation: with 2 to 3 elements almost every compound converts to every other (one connected group); with 16 elements and few compounds the graph breaks into islands.");
    println!("elements compounds | reactions  no-reaction-share  largest-group-share  incomes  liquid-share");
    for &ne in &[2usize, 3, 4, 6, 8, 12, 16] {
        for &m in &[1.5f64, 3.0, 6.0] {
            let nc = ((ne as f64) * m).round().max(4.0).min(96.0);
            let mut s2 = s.clone();
            s2.elements = ne as f64;
            s2.compounds = nc;
            let mut a = [0.0f64; 5];
            let mut real_nc = 0.0;
            for w in 1..=50u64 {
                let ch = Chem::roll(w, &s2);
                let st = roll_stats(&ch, &s2);
                a[0] += st.reac as f64;
                a[1] += st.none;
                a[2] += st.biggest;
                a[3] += st.incomes as f64;
                a[4] += st.liquid as u32 as f64;
                real_nc += ch.nc as f64;
            }
            println!(
                "{:8} {:9} | {:9.1}  {:17.2}  {:19.2}  {:7.1}  {:12.2}   (compounds actually found: {:.1})",
                ne, nc, a[0] / 50.0, a[1] / 50.0, a[2] / 50.0, a[3] / 50.0, a[4] / 50.0, real_nc / 50.0
            );
        }
    }
}
