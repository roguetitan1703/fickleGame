//! `supply`: world A with no animals, and what its food grows (docs/LOG.md E11). Two runs of the same world: one in
//! which every food thing is taken away the minute it appears (what the ground yields if all of it is taken, the
//! paper's figure), and one left untouched (what grows when nothing is eaten: caps on hanging fruit and the like
//! then hold growth back). Observation only: the world runs as it always does; the taking-away is done between
//! ticks and books nothing.

use crate::things::Place;
use crate::world::*;

/// Kinds of food counted, by the label of the thing (report text only).
const KINDS: [&str; 10] = ["stand fruit (low bush)", "hopper", "leaf", "berry", "cap", "tree fruit", "nut kernel", "tuber", "grub", "comb"];
/// Open food as the paper counts it (docs/HAND-DAY.md section 2): fruit on the low stands, hoppers.
const OPEN: [usize; 2] = [0, 1];
/// Guarded food (section 3): fruit above bare reach, kernels, tubers, grubs, comb.
const GUARDED: [usize; 5] = [5, 6, 7, 8, 9];
/// Open, not in the paper's sums: leaves (harmless), berries and caps (both do harm).
const OTHER: [usize; 3] = [2, 3, 4];
const K_KERNEL: usize = 6;
const SEASONS: [&str; 4] = ["spring", "summer", "autumn", "hard season"];

fn kind_of(w: &World, id: usize) -> Option<usize> {
    let t = &w.things[id];
    match t.label {
        "fruit" => {
            if t.plant >= 0 && w.plants[t.plant as usize].label == "tree" {
                Some(5)
            } else {
                Some(0)
            }
        }
        "hopper" => Some(1),
        "leaf" => Some(2),
        "berry" => Some(3),
        "cap" => Some(4),
        "nut kernel" => Some(6),
        "tuber" => Some(7),
        "grub" => Some(8),
        "comb" => Some(9),
        _ => None,
    }
}

/// Take a food thing away: with the thing that holds it when that is loose (a nut, a tuft, a hive), so that whatever
/// grows it again can; alone when it is in or under a fixed thing or a stone (a log, a flat stone).
fn take(w: &mut World, id: usize) {
    match w.things[id].place {
        Place::Gone => {}
        Place::Inside(p) if !w.things[p as usize].fixed => {
            w.remove_with_contents(p, false);
        }
        _ => {
            w.remove_with_contents(id as u32, false);
        }
    }
}

struct Tally {
    /// kJ by season and kind
    kj: [[f64; 10]; 4],
    /// most kJ any 3 x 3 block of cells yielded in one day, by season: open food, and all harmless food
    block_open: [f64; 4],
    block_all: [f64; 4],
    /// the same for stand fruit alone
    block_stand: [f64; 4],
    /// day and centre cell of the season's largest open block
    block_open_at: [(i64, i32, i32); 4],
    /// mean over land cells of the distance (cells) to the nearest bearing stand: summed over days, days, lowest, highest
    dist: [(f64, u32, f64, f64); 4],
    /// stands bearing, summed over days
    bearing: [u64; 4],
    days: [u32; 4],
}

fn block_max(g: &[f64], gw: i32, gh: i32) -> (f64, i32, i32) {
    let mut best = (0.0, 0, 0);
    for y in 1..gh - 1 {
        for x in 1..gw - 1 {
            let mut s = 0.0;
            for yy in y - 1..=y + 1 {
                for xx in x - 1..=x + 1 {
                    s += g[(yy * gw + xx) as usize];
                }
            }
            if s > best.0 {
                best = (s, x, y);
            }
        }
    }
    best
}

fn run(seed: u64, days: i64, settings: Settings, harvest: bool) -> (Tally, String) {
    let mut w = World::new_with(seed, false, settings, &[]);
    let (gw, gh) = (w.gw, w.gh);
    // what the world was set up with
    let stands: Vec<usize> = (0..w.plants.len()).filter(|&i| w.plants[i].cycle > 0).collect();
    let mut gap = f64::INFINITY;
    for (a, &i) in stands.iter().enumerate() {
        for &j in stands[a + 1..].iter() {
            let (dx, dy) = ((w.plants[i].x - w.plants[j].x) as f64, (w.plants[i].y - w.plants[j].y) as f64);
            gap = gap.min((dx * dx + dy * dy).sqrt());
        }
    }
    let count = |label: &str| w.plants.iter().filter(|p| p.label == label && p.cycle == 0).count();
    let info = format!(
        "set-up: {} stands (closest two {:.2} cells apart; bearing on day 0: {}), {} other low bushes, {} trees, {} berry bushes, {} nut trees, {} root patches, {} hives; a stand's fruit {:.2} kJ, a tree's {:.2} kJ\n",
        stands.len(),
        if stands.len() > 1 { gap } else { 0.0 },
        stands.iter().filter(|&&i| w.plants[i].bearing(0)).count(),
        count("low bush"),
        count("tree"),
        count("berry bush"),
        count("nut tree"),
        w.patches.len(),
        w.hives.len(),
        stand_fruit_kj(&w),
        tree_fruit_kj(&w)
    );
    let land: Vec<(i32, i32)> = (0..gh).flat_map(|y| (0..gw).map(move |x| (x, y))).filter(|&(x, y)| w.terr(x, y) == 0).collect();
    if harvest {
        // the stock at the start is taken away unbooked: from then on only what grows is counted
        for id in 0..w.things.len() {
            if w.things[id].place != Place::Gone && kind_of(&w, id).is_some() {
                take(&mut w, id);
            }
        }
    }
    let mut ty = Tally { kj: [[0.0; 10]; 4], block_open: [0.0; 4], block_all: [0.0; 4], block_stand: [0.0; 4], block_open_at: [(0, 0, 0); 4], dist: [(0.0, 0, f64::INFINITY, 0.0); 4], bearing: [0; 4], days: [0; 4] };
    let mut g_open = vec![0.0; (gw * gh) as usize];
    let mut g_all = vec![0.0; (gw * gh) as usize];
    let mut g_stand = vec![0.0; (gw * gh) as usize];
    for t in 0..days * DAY {
        let s = w.season(t);
        if t % DAY == 0 {
            let day = t / DAY;
            ty.days[s] += 1;
            let on: Vec<(i32, i32)> = stands.iter().filter(|&&i| w.plants[i].bearing(day)).map(|&i| (w.plants[i].x, w.plants[i].y)).collect();
            ty.bearing[s] += on.len() as u64;
            if !on.is_empty() {
                let mut sum = 0.0;
                for &(x, y) in land.iter() {
                    let mut best = i32::MAX;
                    for &(a, b) in on.iter() {
                        best = best.min((a - x) * (a - x) + (b - y) * (b - y));
                    }
                    sum += (best as f64).sqrt();
                }
                let mean = sum / land.len() as f64;
                let d = &mut ty.dist[s];
                d.0 += mean;
                d.1 += 1;
                d.2 = d.2.min(mean);
                d.3 = d.3.max(mean);
            }
        }
        let n0 = w.things.len();
        w.tick();
        for id in n0..w.things.len() {
            if w.things[id].place == Place::Gone {
                continue;
            }
            if let Some(k) = kind_of(&w, id) {
                let kj = w.food_kj(id as u32);
                ty.kj[s][k] += kj;
                let c = (w.things[id].y * gw + w.things[id].x) as usize;
                if OPEN.contains(&k) {
                    g_open[c] += kj;
                }
                if k == 0 {
                    g_stand[c] += kj;
                }
                if k != 3 && k != 4 {
                    g_all[c] += kj;
                }
            }
        }
        if harvest {
            for id in n0..w.things.len() {
                if w.things[id].place != Place::Gone && kind_of(&w, id).is_some() {
                    take(&mut w, id);
                }
            }
        }
        if (t + 1) % DAY == 0 {
            let (bo, x, y) = block_max(&g_open, gw, gh);
            if bo > ty.block_open[s] {
                ty.block_open[s] = bo;
                ty.block_open_at[s] = (t / DAY, x, y);
            }
            ty.block_all[s] = ty.block_all[s].max(block_max(&g_all, gw, gh).0);
            ty.block_stand[s] = ty.block_stand[s].max(block_max(&g_stand, gw, gh).0);
            for g in [&mut g_open, &mut g_all, &mut g_stand] {
                for v in g.iter_mut() {
                    *v = 0.0;
                }
            }
        }
    }
    (ty, info)
}

fn stand_fruit_kj(w: &World) -> f64 {
    match w.plants.iter().find(|p| p.cycle > 0) {
        Some(p) => fruit_kj(w, p.fruit_kg),
        None => 0.0,
    }
}

fn tree_fruit_kj(w: &World) -> f64 {
    fruit_kj(w, 0.0)
}

fn fruit_kj(w: &World, kg: f64) -> f64 {
    let proto = &w.protos[P_FRUIT];
    let m = &w.tables.mats[proto.mat];
    let kg = if kg > 0.0 { kg } else { proto.weight };
    kg * (1.0 - m.water) * 1000.0 * m.kj_dry
}

fn table(ty: &Tally, harvest: bool) -> String {
    let mut s = String::new();
    s.push_str(&format!("  {:<34}", "kJ a day, whole ground"));
    for k in 0..4 {
        s.push_str(&format!("\t{} ({} d)", SEASONS[k], ty.days[k]));
    }
    s.push('\n');
    let per = |k: usize, v: f64| if ty.days[k] > 0 { v / ty.days[k] as f64 } else { 0.0 };
    let row = |s: &mut String, name: &str, f: &dyn Fn(usize) -> f64| {
        s.push_str(&format!("  {:<34}", name));
        for k in 0..4 {
            s.push_str(&format!("\t{:.0}", f(k)));
        }
        s.push('\n');
    };
    for (i, name) in KINDS.iter().enumerate() {
        row(&mut s, name, &|k| per(k, ty.kj[k][i]));
    }
    row(&mut s, "OPEN (stand fruit + hoppers)", &|k| per(k, OPEN.iter().map(|&i| ty.kj[k][i]).sum()));
    row(&mut s, "GUARDED (tree fruit, kernel, tuber, grub, comb)", &|k| per(k, GUARDED.iter().map(|&i| ty.kj[k][i]).sum()));
    row(&mut s, "other open (leaf, berry, cap)", &|k| per(k, OTHER.iter().map(|&i| ty.kj[k][i]).sum()));
    // the hard season's guarded food with the autumn's kernels spread over it
    let autumn_kernels = ty.kj[2][K_KERNEL];
    let hard_with_nuts = if ty.days[3] > 0 { (GUARDED.iter().map(|&i| ty.kj[3][i]).sum::<f64>() + autumn_kernels) / ty.days[3] as f64 } else { 0.0 };
    s.push_str(&format!("  hard season guarded with the autumn's kernels ({:.0} kJ) spread over its {} days: {:.0} kJ a day\n", autumn_kernels, ty.days[3], hard_with_nuts));
    row(&mut s, "most kJ of open food, a 3x3 block, a day", &|k| ty.block_open[k]);
    row(&mut s, "  of stand fruit alone", &|k| ty.block_stand[k]);
    row(&mut s, "most kJ of harmless food, 3x3 block, a day", &|k| ty.block_all[k]);
    s.push_str("  (the open maximum at: ");
    let at: Vec<String> = (0..4).map(|k| format!("{} run day {} centre ({}, {})", SEASONS[k], ty.block_open_at[k].0 + 1, ty.block_open_at[k].1, ty.block_open_at[k].2)).collect();
    s.push_str(&at.join("; "));
    s.push_str(")\n");
    s.push_str(&format!("  {:<34}", "stands bearing, mean a day"));
    for k in 0..4 {
        s.push_str(&format!("\t{:.1}", if ty.days[k] > 0 { ty.bearing[k] as f64 / ty.days[k] as f64 } else { 0.0 }));
    }
    s.push('\n');
    s.push_str(&format!("  {:<34}", "cells to nearest bearing stand"));
    for k in 0..4 {
        let d = ty.dist[k];
        if d.1 == 0 {
            s.push_str("\t-");
        } else {
            s.push_str(&format!("\t{:.2} ({:.2}-{:.2})", d.0 / d.1 as f64, d.2, d.3));
        }
    }
    s.push('\n');
    if !harvest {
        s.push_str("  (left untouched, hanging fruit fills each plant's cap and growth stops until fruit falls; the figures are what grew, not what could)\n");
    }
    s
}

/// docs/LOG.md E24: the three ways of a world's sizes compared: fixed, dealt with the supply held, dealt with the supply
/// dealt (as before E24).
const WAYS: [&str; 3] = ["fixed", "held", "dealt"];

/// docs/LOG.md E24, `supply --compare on --seeds A..B`: world A (decay on, food by rate, the ground dealt) with no
/// animals, worlds lo..=hi, each run with sizes fixed, dealt with the supply held, and dealt with the supply dealt; both
/// of `run`'s ways (every food thing taken away as it appears; left untouched). Per world and kind of food: kJ grown a
/// day over the run, and held against fixed.
fn compare(lo: u64, hi: u64, days: i64, threads: usize) -> String {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Mutex;
    let jobs: Vec<(u64, usize, bool)> = (lo..=hi).flat_map(|s| (0..3).flat_map(move |v| [true, false].into_iter().map(move |h| (s, v, h)))).collect();
    let results: Mutex<Vec<Option<[f64; 10]>>> = Mutex::new((0..jobs.len()).map(|_| None).collect());
    let next = AtomicUsize::new(0);
    std::thread::scope(|sc| {
        for _ in 0..threads.min(jobs.len()).max(1) {
            sc.spawn(|| loop {
                let k = next.fetch_add(1, Ordering::SeqCst);
                if k >= jobs.len() {
                    break;
                }
                let (seed, v, harvest) = jobs[k];
                let mut st = crate::situations::settings_a_food(true, true);
                st.creatures = 0;
                st.ground_dealt = true;
                st.sizes_dealt = v > 0;
                st.supply_held = v == 1;
                let (ty, _) = run(seed, days, st, harvest);
                let nd: u32 = ty.days.iter().sum();
                let mut per = [0.0; 10];
                for (kind, p) in per.iter_mut().enumerate() {
                    *p = (0..4).map(|s| ty.kj[s][kind]).sum::<f64>() / nd.max(1) as f64;
                }
                results.lock().unwrap()[k] = Some(per);
            });
        }
    });
    let r: Vec<[f64; 10]> = results.into_inner().unwrap().into_iter().map(|x| x.expect("every job ran")).collect();
    let at = |seed: u64, v: usize, harvest: bool| -> [f64; 10] { r[jobs.iter().position(|j| *j == (seed, v, harvest)).unwrap()] };
    let mut s = format!("supply --compare: world A with no animals (decay on, food by rate, the ground dealt), worlds {}..{}, {} days from year day 0; kJ of food grown a day over the run, by kind; sizes {}, {}, {} (held: dealt with the supply held; dealt: dealt with the supply dealt, as before E24)\n", lo, hi, days, WAYS[0], WAYS[1], WAYS[2]);
    for harvest in [true, false] {
        s.push_str(if harvest { "\n1. every food thing taken away the minute it appears (what the ground yields at its rates):\n" } else { "\n2. left untouched (caps on what hangs, stands or lies then hold growth back):\n" });
        s.push_str("  per world and kind: fixed / held / dealt kJ a day; held against fixed (%); dealt against fixed (%)\n");
        let mut worst = [(0.0f64, 0u64); 10];
        let mut worst_dealt = [0.0f64; 10];
        for seed in lo..=hi {
            let (f, h, d) = (at(seed, 0, harvest), at(seed, 1, harvest), at(seed, 2, harvest));
            s.push_str(&format!("  world {}:", seed));
            for k in 0..10 {
                let e = if f[k] > 0.0 { 100.0 * (h[k] / f[k] - 1.0) } else { 0.0 };
                let ed = if f[k] > 0.0 { 100.0 * (d[k] / f[k] - 1.0) } else { 0.0 };
                if e.abs() > worst[k].0.abs() {
                    worst[k] = (e, seed);
                }
                worst_dealt[k] = worst_dealt[k].max(ed.abs());
                s.push_str(&format!(" {} {:.0}/{:.0}/{:.0} ({:+.1}%, {:+.1}%);", KINDS[k], f[k], h[k], d[k], e, ed));
            }
            s.push('\n');
        }
        s.push_str("  largest difference of held from fixed over the worlds, by kind (and the world); the largest of dealt from fixed:\n");
        let mut all = (0.0f64, 0u64, 0usize);
        for k in 0..10 {
            s.push_str(&format!("    {:<24}\theld {:+.2}% (world {})\tdealt {:.1}%\n", KINDS[k], worst[k].0, worst[k].1, worst_dealt[k]));
            if worst[k].0.abs() > all.0.abs() {
                all = (worst[k].0, worst[k].1, k);
            }
        }
        s.push_str(&format!("  worst of all: {} {:+.2}% in world {}; every kind within 5% in every world: {}\n", KINDS[all.2], all.0, all.1, all.0.abs() <= 5.0));
    }
    s
}

/// `supply [--seed N] [--days D] [--decay on|off] [--food rate|old] --out FILE`, or `supply --compare on --seeds A..B
/// [--days D] [--threads T] --out FILE`
pub fn supply_command(rest: &[String]) -> Result<(), String> {
    let usage = "supply [--seed N] [--days D] [--decay on|off] [--food rate|old] --out FILE | supply --compare on --seeds A..B [--days D] [--threads T] --out FILE";
    let (mut seed, mut days, mut decay, mut food, mut out) = (11u64, CAL_A.year, true, true, String::new());
    let (mut cmp, mut seeds, mut threads) = (false, None, 4usize);
    let mut i = 0;
    while i < rest.len() {
        let v = rest.get(i + 1).cloned().ok_or(format!("{} needs a value; {}", rest[i], usage))?;
        match rest[i].as_str() {
            "--seed" => seed = v.parse().map_err(|_| format!("--seed N, got {}", v))?,
            "--days" => days = v.parse::<i64>().ok().filter(|&d| d >= 1).ok_or(format!("--days D, got {}", v))?,
            "--decay" => decay = v == "on",
            "--food" => food = v == "rate",
            "--out" => out = v,
            "--compare" => cmp = crate::judge::on_off("--compare", &v)?,
            "--threads" => threads = v.parse::<usize>().ok().filter(|&t| (1..=4).contains(&t)).ok_or(format!("--threads T (1 to 4), got {}", v))?,
            "--seeds" => {
                let (a, b) = v.split_once("..").ok_or(format!("--seeds A..B, got {}", v))?;
                let a: u64 = a.parse().map_err(|_| format!("--seeds A..B, got {}", v))?;
                let b: u64 = b.parse().map_err(|_| format!("--seeds A..B, got {}", v))?;
                seeds = Some((a, b));
            }
            f => return Err(format!("unknown flag {}; {}", f, usage)),
        }
        i += 2;
    }
    if out.is_empty() {
        return Err(usage.to_string());
    }
    if cmp {
        let (lo, hi) = seeds.ok_or(usage.to_string())?;
        if lo > hi || crate::judge::touches_sealed(lo, hi) {
            return Err(format!("--seeds {}..{}: A at most B, and not the sealed worlds 101..130", lo, hi));
        }
        let t0 = std::time::Instant::now();
        let mut s = compare(lo, hi, days, threads);
        s.push_str(&format!("\nwall: {:.1} s with {} threads\n", t0.elapsed().as_secs_f64(), threads));
        if let Some(dir) = std::path::Path::new(&out).parent() {
            if !dir.as_os_str().is_empty() {
                std::fs::create_dir_all(dir).map_err(|e| format!("{}: {}", out, e))?;
            }
        }
        std::fs::write(&out, s.as_bytes()).map_err(|e| format!("{}: {}", out, e))?;
        return Ok(());
    }
    if crate::judge::touches_sealed(seed, seed) {
        return Err(format!("seed {} is one of the sealed worlds 101..130", seed));
    }
    let mut settings = crate::situations::settings_a_food(decay, food);
    settings.creatures = 0;
    let t0 = std::time::Instant::now();
    let ((ta, info), (tb, _)) = std::thread::scope(|sc| {
        let a = sc.spawn(move || run(seed, days, settings, true));
        let b = sc.spawn(move || run(seed, days, settings, false));
        (a.join().unwrap(), b.join().unwrap())
    });
    let mut s = format!(
        "supply, world A with no animals: world {}, {} days from year day {}; decay {}; food {}\n",
        seed,
        days,
        settings.year_start,
        if decay { "on" } else { "off" },
        if food { "by rate (step 3)" } else { "old" }
    );
    s.push_str(&info);
    s.push_str("food counted as it appears (kJ of the food itself; a nut's kernel, a tuft's tuber, a hive's comb); a 3x3 block's figure is the food that appeared in its nine cells in one day\n");
    s.push_str("paper targets (docs/LOG.md E11): open about 12,600 a day in the growing seasons (stands 10,800 + hoppers); guarded about 15,600; hard season guarded about 5,900 with the autumn's nuts over 50 days; no 3x3 block over 370\n");
    s.push_str("\n1. every food thing taken away the minute it appears (the start's stock taken away unbooked at minute 0):\n");
    s.push_str(&table(&ta, true));
    s.push_str("\n2. left untouched:\n");
    s.push_str(&table(&tb, false));
    s.push_str(&format!("\nwall: {:.1} s (the two runs side by side)\n", t0.elapsed().as_secs_f64()));
    if let Some(dir) = std::path::Path::new(&out).parent() {
        if !dir.as_os_str().is_empty() {
            std::fs::create_dir_all(dir).map_err(|e| format!("{}: {}", out, e))?;
        }
    }
    std::fs::write(&out, s.as_bytes()).map_err(|e| format!("{}: {}", out, e))?;
    Ok(())
}
