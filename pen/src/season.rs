//! The season-report command: runs the big pen for some years over several seeds and writes plain numbers.
//! It only reads the world after each tick; it changes nothing in it.

use crate::mind::act;
use crate::report;
use crate::things::Place;
use crate::world::*;
use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

const SEASON_NAMES: [&str; 4] = ["spring", "summer", "autumn", "winter"];

#[derive(Default)]
struct SeedRes {
    seed: u64,
    /// alive at the end of each season, in order
    alive: Vec<usize>,
    /// (creature, tick, cause text, cause class)
    deaths: Vec<(usize, i64, String, String)>,
    /// per season: creature-night-ticks, in a cell with cover >= 0.3, within 1 m of another creature
    night: [[u64; 3]; 4],
    /// mean store at the end of the last day of spring and of autumn, per year: (spring, autumn)
    store: Vec<(f64, f64)>,
    /// mean whole-day cost per season (kJ), with its count of creature-days; energy taken in per pen day by season
    cost: [(f64, f64); 4],
    ein_per_day: [f64; 4],
    /// cells holding 5 or more loose sticks or logs last moved by a creature: (x, y, count, winter nights rested in)
    piles: Vec<(i32, i32, usize, usize)>,
    kinds_total: usize,
    kinds_plain: usize,
    kinds_listed: usize,
    kinds_surprise: usize,
    habits: Vec<String>,
    wall_per_day: f64,
}

/// Food energy (kJ) the plants and the grub-bearing things can deliver in one day of a season (upper bound: one
/// item at every growth or drop time, as if all were taken at once).
pub fn food_on_offer(w: &World, season: usize) -> f64 {
    let bit = 1u8 << season;
    let item = |proto: usize| -> f64 {
        let t = &w.protos[proto];
        let mut e = w.tables.mats[t.mat].energy * t.weight * 1000.0;
        if let Some((cp, true)) = t.birth {
            let c = &w.protos[cp];
            e += w.tables.mats[c.mat].energy * c.weight * 1000.0;
        }
        e
    };
    let mut total = 0.0;
    for p in w.plants.iter() {
        if p.seasons & bit == 0 {
            continue;
        }
        if p.every > 0 {
            total += DAY as f64 / p.every as f64 * item(p.proto);
        }
        if p.drop_every > 0 {
            total += DAY as f64 / p.drop_every as f64 * item(p.proto);
        }
    }
    for t in w.things.iter() {
        if let Some(r) = &t.regen {
            if r.seasons & bit != 0 {
                total += DAY as f64 / r.every as f64 * item(r.child);
            }
        }
    }
    total
}

fn run_seed(seed: u64, years: i64, base: &crate::Args) -> SeedRes {
    let mut w = World::new(seed, base.table_b, base.settings);
    let n = w.creatures.len();
    let mut r = SeedRes { seed, ..Default::default() };
    let total_ticks = years * YEAR * DAY;
    let mut rest_nights: BTreeMap<(i32, i32), BTreeSet<i64>> = BTreeMap::new();
    let t0 = Instant::now();
    for _ in 0..total_ticks {
        w.tick();
        let t = w.tick - 1; // the tick just done
        let m = t % DAY;
        let day = t / DAY;
        let season = season_of(t);
        let night = m >= 1080 || m < 360;
        if night {
            for ci in 0..n {
                let c = &w.creatures[ci];
                if !c.alive {
                    continue;
                }
                let s = &mut r.night[season];
                s[0] += 1;
                if w.cell_cover(c.x, c.y) >= 0.3 {
                    s[1] += 1;
                }
                if w.company_at(ci, c.x, c.y) >= 1 {
                    s[2] += 1;
                }
                if season == 3 {
                    if let Some(pd) = c.pending.as_ref() {
                        if pd.opt.act == act::REST {
                            let nid = if m >= 1080 { day } else { day - 1 };
                            rest_nights.entry((c.x, c.y)).or_default().insert(nid);
                        }
                    }
                }
            }
        }
        // end of a season
        if w.tick % (15 * DAY) == 0 {
            r.alive.push(w.creatures.iter().filter(|c| c.alive).count());
            let end_day = (day + YEAR_START) % YEAR;
            let mean_store = || {
                let live: Vec<f64> = w.creatures.iter().filter(|c| c.alive).map(|c| c.energy).collect();
                if live.is_empty() {
                    0.0
                } else {
                    live.iter().sum::<f64>() / live.len() as f64
                }
            };
            // a run starts in summer: each pair is (end of the next spring, end of this autumn)
            if end_day == 44 {
                r.store.push((0.0, mean_store()));
            } else if end_day == 14 {
                if let Some(l) = r.store.last_mut() {
                    l.0 = mean_store();
                }
            }
        }
    }
    w.finish();
    r.wall_per_day = t0.elapsed().as_secs_f64() / (years * YEAR) as f64;
    // deaths
    for (ci, c) in w.creatures.iter().enumerate() {
        if let Some((t, cause)) = c.death {
            let (text, class) = match cause {
                "hunger" => ("starved".to_string(), "starved".to_string()),
                "thirst" => ("thirst".to_string(), "thirst".to_string()),
                _ => {
                    let mut best: Option<(&str, f64)> = None;
                    for (k, v) in c.dmg_src.iter() {
                        if best.map_or(true, |b| *v > b.1) {
                            best = Some((*k, *v));
                        }
                    }
                    let src = best.map_or("none recorded", |b| b.0);
                    (format!("damage (largest source: {})", src), format!("damage: {}", src))
                }
            };
            r.deaths.push((ci, t, text, class));
        }
    }
    // costs by season: whole creature-days alive, rest + moving + acts + the cold's extra burn
    let mut sums = [(0.0f64, 0.0f64); 4];
    let mut ein = [0.0f64; 4];
    let mut ein_days = [0.0f64; 4];
    for d in 0..(years * YEAR) as usize {
        let s = (((d as i64 + YEAR_START) % YEAR) / 15) as usize;
        let mut any = false;
        for c in w.creatures.iter() {
            if let Some(b) = c.budget.get(d) {
                ein[s] += b.ein.iter().sum::<f64>();
                any = true;
                if let Some((t, _)) = c.death {
                    if t / DAY <= d as i64 {
                        continue;
                    }
                }
                sums[s].0 += b.rest + b.mv + b.act + b.cold;
                sums[s].1 += 1.0;
            }
        }
        if any {
            ein_days[s] += 1.0;
        }
    }
    for s in 0..4 {
        r.cost[s] = (if sums[s].1 > 0.0 { sums[s].0 / sums[s].1 } else { 0.0 }, sums[s].1);
        r.ein_per_day[s] = if ein_days[s] > 0.0 { ein[s] / ein_days[s] } else { 0.0 };
    }
    // piles of sticks and logs last moved by a creature
    let mut cells: BTreeMap<(i32, i32), usize> = BTreeMap::new();
    for t in w.things.iter() {
        if t.place == Place::Ground && t.by_creature && (t.label == "stick" || t.label == "log") {
            *cells.entry((t.x, t.y)).or_default() += 1;
        }
    }
    for ((x, y), k) in cells {
        if k >= 5 {
            let nights = rest_nights.get(&(x, y)).map_or(0, |s| s.len());
            r.piles.push((x, y, k, nights));
        }
    }
    let ks = report::kinds_of(&w);
    r.kinds_total = ks.total;
    r.kinds_plain = ks.plain;
    r.kinds_listed = ks.listed;
    r.kinds_surprise = ks.surprise.len();
    for row in report::kind_rows(&w) {
        r.habits.push(row.text);
    }
    r
}

fn pct(a: u64, b: u64) -> String {
    if b == 0 {
        "n/a".to_string()
    } else {
        format!("{:.4}", a as f64 / b as f64)
    }
}

pub fn season_report(a: &crate::Args) {
    let years = a.years;
    let mut out = String::new();
    let mut res: Vec<SeedRes> = vec![];
    for seed in a.seeds.0..=a.seeds.1 {
        res.push(run_seed(seed, years, a));
        eprintln!("seed {} done", seed);
    }
    let n_cr = a.settings.creatures as usize;
    let nseasons = (years * 4) as usize;
    out.push_str(&format!(
        "season-report: seeds {}..{}, {} years of {} days, world {}, creatures {}, table {}\n",
        a.seeds.0,
        a.seeds.1,
        years,
        YEAR,
        if a.settings.big { "big" } else { "small" },
        n_cr,
        if a.table_b { "B" } else { "A" }
    ));
    // a. alive at the end of each season, causes of death
    out.push_str(&format!("\na. alive at the end of each season (of {}), per seed:\n", n_cr));
    let label = |i: usize| format!("y{} {}", i / 4 + 1, SEASON_NAMES[(i + 1) % 4]);
    for r in res.iter() {
        let cells: Vec<String> = (0..nseasons).map(|i| format!("{} {}", label(i), r.alive.get(i).map_or("-".to_string(), |v| v.to_string()))).collect();
        out.push_str(&format!("  seed {}: {}\n", r.seed, cells.join(", ")));
    }
    let tot: Vec<String> = (0..nseasons).map(|i| format!("{} {}", label(i), res.iter().map(|r| r.alive.get(i).cloned().unwrap_or(0)).sum::<usize>())).collect();
    out.push_str(&format!("  totals over seeds (of {}): {}\n", n_cr * res.len(), tot.join(", ")));
    out.push_str("  deaths (creature, day, season of that year, cause):\n");
    let mut classes: BTreeMap<String, usize> = BTreeMap::new();
    for r in res.iter() {
        for (ci, t, text, class) in r.deaths.iter() {
            let d = t / DAY;
            out.push_str(&format!("    seed {} creature {} day {} ({} of year {}): {}\n", r.seed, ci + 1, d + 1, SEASON_NAMES[season_of(*t)], d / YEAR + 1, text));
            *classes.entry(class.clone()).or_default() += 1;
        }
    }
    let alive_end: usize = res.iter().map(|r| r.alive.last().cloned().unwrap_or(0)).sum();
    out.push_str(&format!("  death causes, all seeds: {}; alive at the end {} of {}\n", if classes.is_empty() { "none".to_string() } else { classes.iter().map(|(k, v)| format!("{} {}", k, v)).collect::<Vec<_>>().join(", ") }, alive_end, n_cr * res.len()));
    // b, c
    out.push_str("\nb. share of creature-night-ticks (18:00-06:00) spent in a cell with cover >= 0.3, winter against summer:\n");
    let mut tb = [[0u64; 3]; 4];
    for r in res.iter() {
        out.push_str(&format!("  seed {}: winter {} ({} ticks), summer {} ({} ticks)\n", r.seed, pct(r.night[3][1], r.night[3][0]), r.night[3][0], pct(r.night[1][1], r.night[1][0]), r.night[1][0]));
        for s in 0..4 {
            for k in 0..3 {
                tb[s][k] += r.night[s][k];
            }
        }
    }
    out.push_str(&format!("  total: winter {} ({} ticks), summer {} ({} ticks)\n", pct(tb[3][1], tb[3][0]), tb[3][0], pct(tb[1][1], tb[1][0]), tb[1][0]));
    out.push_str("\nc. share of creature-night-ticks within 1 m of another living creature, winter against summer:\n");
    for r in res.iter() {
        out.push_str(&format!("  seed {}: winter {}, summer {}\n", r.seed, pct(r.night[3][2], r.night[3][0]), pct(r.night[1][2], r.night[1][0])));
    }
    out.push_str(&format!("  total: winter {}, summer {}\n", pct(tb[3][2], tb[3][0]), pct(tb[1][2], tb[1][0])));
    // d
    out.push_str("\nd. mean energy store (kJ) of living creatures at the end of the last day of spring and of autumn, each year:\n");
    for r in res.iter() {
        let cells: Vec<String> = r.store.iter().enumerate().map(|(y, (sp, au))| format!("y{} spring {:.0} autumn {}", y + 1, sp, if *au > 0.0 || r.alive.len() > y * 4 + 2 { format!("{:.0}", au) } else { "-".to_string() })).collect();
        out.push_str(&format!("  seed {}: {}\n", r.seed, cells.join(", ")));
    }
    for y in 0..years as usize {
        let sp: Vec<f64> = res.iter().filter_map(|r| r.store.get(y).map(|v| v.0)).collect();
        let au: Vec<f64> = res.iter().filter_map(|r| r.store.get(y).map(|v| v.1)).filter(|v| *v > 0.0).collect();
        let mean = |v: &Vec<f64>| if v.is_empty() { 0.0 } else { v.iter().sum::<f64>() / v.len() as f64 };
        out.push_str(&format!("  mean over seeds (seeds with someone alive): y{} spring {:.0} autumn {:.0}\n", y + 1, mean(&sp.into_iter().filter(|v| *v > 0.0).collect()), mean(&au)));
    }
    // e
    out.push_str("\ne. cells holding 5 or more loose sticks or logs whose last move was a creature's release or push (end of run), and winter nights a creature rested in each:\n");
    let mut any = false;
    for r in res.iter() {
        for (x, y, k, nights) in r.piles.iter() {
            any = true;
            out.push_str(&format!("  seed {} cell {},{}: {} things, {} winter nights rested in\n", r.seed, x, y, k, nights));
        }
    }
    if !any {
        out.push_str("  none\n");
    }
    // f
    out.push_str("\nf. mean day cost in kJ per creature by season (rest + moving + acts + cold burn; whole days alive), and energy taken in per pen day (all creatures):\n");
    let mut ct = [(0.0f64, 0.0f64); 4];
    let mut et = [0.0f64; 4];
    for r in res.iter() {
        let cells: Vec<String> = (0..4).map(|s| format!("{} {:.0} (in {:.0})", SEASON_NAMES[s], r.cost[s].0, r.ein_per_day[s])).collect();
        out.push_str(&format!("  seed {}: {}\n", r.seed, cells.join(", ")));
        for s in 0..4 {
            ct[s].0 += r.cost[s].0 * r.cost[s].1;
            ct[s].1 += r.cost[s].1;
            et[s] += r.ein_per_day[s];
        }
    }
    let cells: Vec<String> = (0..4).map(|s| format!("{} {:.0} over {} creature-days (in {:.0} per pen day)", SEASON_NAMES[s], if ct[s].1 > 0.0 { ct[s].0 / ct[s].1 } else { 0.0 }, ct[s].1, et[s] / res.len().max(1) as f64)).collect();
    out.push_str(&format!("  totals: {}\n", cells.join("; ")));
    // g
    out.push_str("\ng. the diary's kinds of habit per seed (all kinds, plain eating, on the lead's list, surprise), and habit texts whose act is not \"take in\":\n");
    for r in res.iter() {
        out.push_str(&format!("  seed {}: kinds {} (plain eating {}, on the list {}, surprise {})\n", r.seed, r.kinds_total, r.kinds_plain, r.kinds_listed, r.kinds_surprise));
        for h in r.habits.iter() {
            out.push_str(&format!("      {}\n", h));
        }
    }
    // food on offer
    {
        let w = World::new(a.seeds.0, a.table_b, a.settings);
        out.push_str(&format!("\nfood on offer per day by season (kJ, upper bound from growth and drop times; 12 creatures eat about 12 x 1750 = {} a day):\n", 12 * 1750));
        let cells: Vec<String> = (0..4).map(|s| format!("{} {:.0} ({:.2} x)", SEASON_NAMES[s], food_on_offer(&w, s), food_on_offer(&w, s) / (12.0 * 1750.0))).collect();
        out.push_str(&format!("  {}\n", cells.join(", ")));
        // what stands there at the start (fruit, nuts, grubs inside logs and under stones; not poison)
        let mut stock = 0.0;
        for t in w.things.iter() {
            let m = &w.tables.mats[t.mat];
            if t.place != Place::Gone && m.energy > 0.0 && m.harm < 0.01 {
                stock += m.energy * t.weight * 1000.0;
            }
        }
        out.push_str(&format!("  standing food at the start of the run: {:.0} kJ ({:.2} x one day of 12 x 1750)\n", stock, stock / (12.0 * 1750.0)));
        out.push_str(&format!("  plants {}, fruit interval {} ticks, creatures {}\n", w.plants.len(), BIG_FRUIT_EVERY, w.creatures.len()));
    }
    // h
    out.push_str("\nh. wall time per pen day:\n");
    let mean_wall = res.iter().map(|r| r.wall_per_day).sum::<f64>() / res.len().max(1) as f64;
    out.push_str(&format!("  {} creatures, mean over the {} seed runs (sampling included): {:.3} s per pen day\n", n_cr, res.len(), mean_wall));
    for cr in [12u32, 50] {
        let mut s = a.settings;
        s.creatures = cr;
        let mut w = World::new(1, a.table_b, s);
        let days = 20;
        let t0 = Instant::now();
        let mut first = 0.0;
        let mut d_first = 0;
        for t in 0..days * DAY {
            w.tick();
            if t + 1 == 2 * DAY {
                first = t0.elapsed().as_secs_f64();
                d_first = w.decisions;
            }
        }
        let el = t0.elapsed().as_secs_f64();
        let alive = w.creatures.iter().filter(|c| c.alive).count();
        out.push_str(&format!(
            "  {} creatures, seed 1, from the start: first 2 days {:.3} s per pen day ({} decisions); all {} days {:.3} s per pen day ({} decisions, {} alive at the end)\n",
            cr,
            first / 2.0,
            d_first,
            days,
            el / days as f64,
            w.decisions,
            alive
        ));
    }
    // most survivors
    let mut best = (0usize, 0u64);
    for r in res.iter() {
        let al = r.alive.last().cloned().unwrap_or(0);
        if al > best.0 || best.1 == 0 {
            best = (al, r.seed);
        }
    }
    out.push_str(&format!("\nseed with most survivors at the end: {} ({} alive)\n", best.1, best.0));
    std::fs::create_dir_all(&a.out).expect("out dir");
    std::fs::write(format!("{}/season-report.txt", a.out), out.as_bytes()).expect("write");
    println!("{}", out);
}
