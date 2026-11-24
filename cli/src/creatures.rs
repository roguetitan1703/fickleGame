//! Animals: a trace of one world (`fickle creatures`) and the expectations of the first slice
//! (`fickle creatures-check`).

use fickle_core::animals::{self, Act, GENES, G_COAT, G_GUT, NG};
use fickle_core::chronicle;
use fickle_core::engine;
use fickle_core::gen::{new_world, Options};
use fickle_core::World;

fn arg<T: std::str::FromStr>(args: &[String], key: &str, default: T) -> T {
    args.iter().position(|a| a == key).and_then(|i| args.get(i + 1)).and_then(|v| v.parse().ok()).unwrap_or(default)
}

/// Deaths by cause and births, counted from the chronicle's recent list (since a given hour).
pub fn tally(wd: &World, since: u64) -> ([[u32; 7]; 2], u32, u32) {
    let mut d = [[0u32; 7]; 2];
    let (mut born, mut kills) = (0, 0);
    for e in wd.animals.chron.events.iter().filter(|e| e.hour >= since) {
        match e.kind {
            chronicle::Kind::Died => {
                let t = &e.text;
                let k = if t.contains("of hunger") { 0 } else if t.contains("of thirst") { 1 } else if t.contains("of cold") { 2 } else if t.contains("of heat") { 3 } else if t.contains("killed by") { 4 } else if t.contains("old age") { 5 } else { 6 };
                d[t.contains("hunter, ") as usize][k] += 1;
            }
            chronicle::Kind::Born => born += 1,
            chronicle::Kind::FirstKill => kills += 1,
            _ => {}
        }
    }
    (d, born, kills)
}

pub fn means(wd: &World, stock: usize) -> [f32; NG] {
    let mut m = [0.0f32; NG];
    let mut n = 0.0;
    for c in wd.animals.list.iter().filter(|c| c.alive && ((c.g[G_GUT] >= 0.5) as usize) == stock) {
        for k in 0..NG {
            m[k] += c.g[k];
        }
        n += 1.0;
    }
    if n > 0.0 {
        for v in m.iter_mut() {
            *v /= n;
        }
    }
    m
}

pub fn trace(args: &[String]) {
    let seed: u64 = arg(args, "--seed", 21);
    let years: u64 = arg(args, "--years", 10);
    let cells: usize = arg(args, "--cells", 128);
    let mut set = fickle_core::settings::Settings::default();
    let mut pairs = Vec::new();
    for (k, a) in args.iter().enumerate() {
        if a == "--set" {
            if let Some(v) = args.get(k + 1) {
                pairs.push(v.clone());
            }
        }
    }
    set.apply(&pairs).unwrap();
    let t0 = std::time::Instant::now();
    animals::DEBUG.store(arg(args, "--follow", 0u32), std::sync::atomic::Ordering::Relaxed);
    let mut wd = new_world(Options { seed, set, ..Options::default() }.sized(cells));
    println!("seed {} made in {:.1}s; {} creatures", seed, t0.elapsed().as_secs_f32(), wd.animals.list.len());
    let spy = wd.steps_per_year();
    let mut since = 0;
    for y in 1..=years {
        let n0 = wd.animals.nanos;
        let t1 = std::time::Instant::now();
        // per day: the share of plant-eaters doing each thing at midday and at midnight
        let mut acts = [[0u32; 10]; 2];
        for d in 0..spy {
            wd.run(1);
            if d % 30 == 15 {
                for (slot, hh) in [(0usize, 12u64), (1, 0)] {
                    while wd.animals.hour % 24 != hh {
                        animals::advance_hour(&mut wd);
                    }
                    for c in wd.animals.list.iter().filter(|c| c.alive && c.g[G_GUT] < 0.5) {
                        acts[slot][c.act as usize] += 1;
                    }
                }
            }
        }
        let ms_day = (wd.animals.nanos - n0) as f64 / 1e6 / spy as f64;
        let pa: Vec<String> = animals::PROF_A.iter().map(|p| format!("{:.1}", p.swap(0, std::sync::atomic::Ordering::Relaxed) as f64 / 1e6 / spy as f64)).collect();
        println!("        ms/day by part (buckets, creatures, carcasses, observer | sense, food, scores, act, body): {}", pa.join(" "));
        let (p, f) = animals::counts(&wd);
        let (d, born, fk) = tally(&wd, since);
        since = wd.animals.hour;
        let a = |s: usize| {
            let t: u32 = acts[s].iter().sum::<u32>().max(1);
            format!("rest {:.0}% drink {:.0}% graze {:.0}% flee {:.0}% herd {:.0}% kin {:.0}% mate {:.0}% wander {:.0}%", 100.0 * acts[s][Act::Rest as usize] as f32 / t as f32, 100.0 * acts[s][Act::Drink as usize] as f32 / t as f32, 100.0 * acts[s][Act::Graze as usize] as f32 / t as f32, 100.0 * acts[s][Act::Flee as usize] as f32 / t as f32, 100.0 * acts[s][Act::Herd as usize] as f32 / t as f32, 100.0 * acts[s][Act::Kin as usize] as f32 / t as f32, 100.0 * acts[s][Act::Mate as usize] as f32 / t as f32, 100.0 * acts[s][Act::Wander as usize] as f32 / t as f32)
        };
        let books = wd.book.years.last().map(|b| (b.err[engine::N_ANIMAL], b.err[engine::N_CARCASS], b.err[engine::W_ANIMAL], b.err[engine::N_LIVING])).unwrap_or_default();
        let st = |s: usize| {
            let v: Vec<&fickle_core::animals::Creature> = wd.animals.list.iter().filter(|c| c.alive && ((c.g[G_GUT] >= 0.5) as usize) == s).collect();
            let n = v.len().max(1) as f32;
            let e: f32 = v.iter().map(|c| c.energy / (wd.set.fat_store * c.mass)).sum::<f32>() / n;
            let w: f32 = v.iter().map(|c| (c.water / (wd.set.water_store * c.mass) as f64) as f32).sum::<f32>() / n;
            let m: f32 = v.iter().map(|c| c.mass / c.g[0]).sum::<f32>() / n;
            let pr = v.iter().filter(|c| c.preg > 0).count();
            format!("energy {:.2} water {:.2} grown {:.2} pregnant {}", e, w, m, pr)
        };
        println!(
            "yr {:>3} plant-eaters {:>5} hunters {:>4} | born {:>4} | first kills {} | animal {:.1} ms/day, world {:.1} s/yr | books {:.1e} {:.1e} {:.1e} {:.1e}",
            y, p, f, born, fk, ms_day, t1.elapsed().as_secs_f32(), books.0, books.1, books.2, books.3
        );
        for s in 0..2 {
            println!("        {} died: hunger {} thirst {} cold {} heat {} killed {} age {} wounds {} | {}", chronicle::stock_word(s), d[s][0], d[s][1], d[s][2], d[s][3], d[s][4], d[s][5], d[s][6], st(s));
        }
        println!("        noon: {}\n        midnight: {}", a(0), a(1));
    }
    for s in 0..2 {
        let m = means(&wd, s);
        let v: Vec<String> = (0..NG).map(|k| format!("{} {:.2}", GENES[k].name, m[k])).collect();
        println!("{} means: {}", chronicle::stock_word(s), v.join(", "));
    }
    let _ = G_COAT;
    let th: Vec<String> = wd.animals.chron.events.iter().filter(|e| e.kind == chronicle::Kind::Died && e.text.contains("thirst")).take(8).map(|e| e.a.to_string()).collect();
    println!("died of thirst (ids): {}", th.join(" "));
    if args.iter().any(|a| a == "--hunters") {
        for e in wd.animals.chron.events.iter().filter(|e| e.text.contains("hunter")).take(80) {
            println!("H {}", e.text);
        }
    }
    let ev = chronicle::all(&wd);
    for e in ev.iter().rev().take(25) {
        println!("  {}{}", if e.first { "* " } else { "  " }, e.text);
    }
}

// ---- the expectations ----

const SEEDS: [u64; 10] = [3, 9, 14, 21, 1, 5, 7, 11, 17, 25];

#[derive(Default, Clone)]
struct Run {
    seed: u64,
    hunters0: f32,
    /// Living (plant-eaters, hunters) at the end of each year, from year 0.
    counts: Vec<(usize, usize)>,
    /// Gene means per stock at years 0, 25, 50.
    genes: Vec<[[f32; NG]; 2]>,
    /// Per quarter of the year: (sum of plant-eaters' mean distance to fresh water, samples, land rain sum).
    quarter: [(f64, f64, f64); 4],
    /// Day-active creatures between dusk and dawn: (resting, all).
    night: (u64, u64),
    /// Plant mass, kg/m2, mean over cells within 5 km of fresh water, at year 30 (mean of 4 samples).
    near_water_mass: f64,
    /// Mean land temperature over the run.
    land_heat: f64,
    /// Largest book error of any stock in any year.
    books: f64,
    deaths: [[u32; 7]; 2],
    ms_day: f64,
}

/// Distance from a point to the nearest fresh drinkable water cell, metres (0 inside one), searched up to 6 cells.
fn water_distance(wd: &World, water: &[bool], x: f32, y: f32) -> f32 {
    let i = animals::cell_of(wd, x, y);
    let (cx, cy) = ((i % wd.w) as i32, (i / wd.w) as i32);
    let mut best = f32::MAX;
    for dy in -6..=6i32 {
        for dx in -6..=6i32 {
            let (a, b) = (cx + dx, cy + dy);
            if a < 0 || b < 0 || a >= wd.w as i32 || b >= wd.h as i32 || !water[b as usize * wd.w + a as usize] {
                continue;
            }
            let (x0, y0) = (a as f32 * wd.cell_m, b as f32 * wd.cell_m);
            let gx = (x0 - x).max(x - x0 - wd.cell_m).max(0.0);
            let gy = (y0 - y).max(y - y0 - wd.cell_m).max(0.0);
            best = best.min((gx * gx + gy * gy).sqrt());
        }
    }
    best.min(7.0 * wd.cell_m)
}

fn fresh(wd: &World) -> Vec<bool> {
    (0..wd.w * wd.h).map(|i| wd.sea_hold(i) < 0.5 && wd.water[i] >= wd.set.drink_min).collect()
}

fn near_water_mass(wd: &World) -> f64 {
    let f = fresh(wd);
    let (mut s, mut n) = (0.0f64, 0.0f64);
    for y in 1..wd.h - 1 {
        for x in 1..wd.w - 1 {
            let i = y * wd.w + x;
            if wd.sea_hold(i) >= 0.5 {
                continue;
            }
            // the cell itself or a side neighbour holds fresh water: its nearest part is within 5 km of that water at 8 km cells
            if f[i] || f[i - 1] || f[i + 1] || f[i - wd.w] || f[i + wd.w] {
                s += wd.bio[i] as f64;
                n += 1.0;
            }
        }
    }
    s / n.max(1.0)
}

fn one(seed: u64, hunters: Option<f32>, years: u64, cells: usize) -> Run {
    let mut set = fickle_core::settings::Settings::default();
    if let Some(h) = hunters {
        set.flesh_eaters = h;
    }
    let mut wd = new_world(Options { seed, set, ..Options::default() }.sized(cells));
    let mut r = Run { seed, hunters0: wd.set.flesh_eaters, ..Default::default() };
    let c0 = animals::counts(&wd);
    r.counts.push(c0);
    r.genes.push([means(&wd, 0), means(&wd, 1)]);
    let spy = wd.steps_per_year();
    let (mut heat, mut hn) = (0.0f64, 0.0f64);
    let mut since = 0u64;
    let n0 = wd.animals.nanos;
    for y in 1..=years {
        for d in 0..spy {
            wd.run(1);
            if d % 10 == 5 {
                // where the plant-eaters are against fresh water, and the season's rain on land
                let q = ((d % 360) / 90) as usize;
                let f = fresh(&wd);
                let (mut s, mut n) = (0.0f64, 0.0f64);
                for c in wd.animals.list.iter().filter(|c| c.alive && c.g[G_GUT] < 0.5) {
                    s += water_distance(&wd, &f, c.x, c.y) as f64;
                    n += 1.0;
                }
                let (mut rain, mut ln) = (0.0f64, 0.0f64);
                for i in 0..wd.w * wd.h {
                    if wd.sea_hold(i) < 0.5 {
                        rain += wd.rain[i] as f64;
                        heat += wd.heat[i] as f64;
                        ln += 1.0;
                    }
                }
                hn += ln;
                if n > 0.0 && y > 2 {
                    r.quarter[q].0 += s / n;
                    r.quarter[q].1 += 1.0;
                }
                r.quarter[q].2 += rain / ln.max(1.0);
            }
            if d % 30 == 20 {
                // two hours after midnight: who is resting among those active by day
                while wd.animals.hour % 24 != 2 {
                    animals::advance_hour(&mut wd);
                }
                for c in wd.animals.list.iter().filter(|c| c.alive && c.g[animals::G_NIGHT] < 0.5) {
                    r.night.1 += 1;
                    if c.act == Act::Rest {
                        r.night.0 += 1;
                    }
                }
            }
            if y == 30 && d % 90 == 45 {
                r.near_water_mass += near_water_mass(&wd) / 4.0;
            }
        }
        r.counts.push(animals::counts(&wd));
        if y == 25 || y == 50 {
            r.genes.push([means(&wd, 0), means(&wd, 1)]);
        }
        let (d, _, _) = tally(&wd, since);
        since = wd.animals.hour;
        for s in 0..2 {
            for k in 0..7 {
                r.deaths[s][k] += d[s][k];
            }
        }
        if let Some(b) = wd.book.years.last() {
            for s in 0..engine::NS {
                if engine::STOCKS[s].group != engine::Group::Heat && b.held(s).abs() > 1.0 { // an emptied stock (all animals dead) has no scale to judge an error against
                    r.books = r.books.max(b.err[s].abs());
                }
            }
        }
    }
    r.land_heat = heat / hn.max(1.0);
    r.ms_day = (wd.animals.nanos - n0) as f64 / 1e6 / (years * spy) as f64;
    r
}

/// A fingerprint of every creature: ids, positions, bodies, stores and genes, bit for bit.
fn creature_hash(wd: &World) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut eat = |v: u64| {
        h ^= v;
        h = h.wrapping_mul(0x100_0000_01b3);
    };
    for c in wd.animals.list.iter() {
        eat(c.id as u64);
        eat(c.x.to_bits() as u64);
        eat(c.y.to_bits() as u64);
        eat(c.mass.to_bits() as u64);
        eat(c.energy.to_bits() as u64);
        eat(c.water.to_bits());
        eat(c.nut.to_bits());
        for g in c.g.iter() {
            eat(g.to_bits() as u64);
        }
    }
    for k in wd.animals.carcs.iter() {
        eat(k.nut.to_bits());
    }
    h
}

fn pool<T: Send, F: Fn(usize) -> T + Sync>(n: usize, threads: usize, f: F) -> Vec<T> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let out: std::sync::Mutex<Vec<Option<T>>> = std::sync::Mutex::new((0..n).map(|_| None).collect());
    std::thread::scope(|sc| {
        for _ in 0..threads {
            sc.spawn(|| loop {
                let k = next.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                if k >= n {
                    break;
                }
                let v = f(k);
                out.lock().unwrap()[k] = Some(v);
            });
        }
    });
    out.into_inner().unwrap().into_iter().map(|x| x.unwrap()).collect()
}

pub fn check(args: &[String]) {
    let years: u64 = arg(args, "--years", 50);
    let cells: usize = arg(args, "--cells", 128);
    let par: usize = arg(args, "--jobs", 4);
    let t0 = std::time::Instant::now();
    // every world with hunters to `years`, and without hunters to 30
    let jobs: Vec<(u64, Option<f32>, u64)> = SEEDS.iter().map(|&s| (s, None, years)).chain(SEEDS.iter().map(|&s| (s, Some(0.0), years.min(30)))).collect();
    let runs = pool(jobs.len(), par, |k| {
        let (s, h, y) = jobs[k];
        let r = one(s, h, y, cells);
        eprintln!("done: seed {} hunters {} ({:.0}s)", s, r.hunters0, t0.elapsed().as_secs_f32());
        r
    });
    let (with, without) = runs.split_at(SEEDS.len());
    let mut mism = 0;
    let mut say = |label: &str, ok: bool, detail: String| {
        if !ok {
            mism += 1;
        }
        println!("{} {} ({})", if ok { "PASS    " } else { "MISMATCH" }, label, detail);
    };

    println!("## Yearly counts (plant-eaters/hunters), {} cells wide, {} years\n", cells, years);
    for r in with.iter().chain(without.iter()) {
        let v: Vec<String> = r.counts.iter().map(|c| format!("{}/{}", c.0, c.1)).collect();
        println!("seed {:>2} hunters at start {:>2}: {}", r.seed, r.hunters0, v.join(" "));
    }
    println!("\n## Deaths by cause over the run (hunger thirst cold heat killed age wounds)\n");
    for r in with.iter() {
        println!("seed {:>2}: plant-eaters {:?} hunters {:?}", r.seed, r.deaths[0], r.deaths[1]);
    }
    println!();
    // a
    let alive: Vec<bool> = with.iter().map(|r| r.counts.last().map_or(false, |c| c.0 > 0 && c.1 > 0)).collect();
    let na = alive.iter().filter(|a| **a).count();
    say("a. both stocks alive at the last year in at least 6 of 10 worlds", na >= 6, format!("{} of 10", na));
    // b
    let mut bdet = Vec::new();
    let mut bok = !alive.iter().all(|a| !a);
    for (r, a) in with.iter().zip(alive.iter()) {
        if !*a {
            continue;
        }
        let tail: Vec<usize> = r.counts.iter().skip(11).map(|c| c.0).collect();
        let (hi, lo) = (*tail.iter().max().unwrap_or(&0) as f32, *tail.iter().min().unwrap_or(&0) as f32);
        let ratio = hi / lo.max(1.0);
        bok &= (1.5..=20.0).contains(&ratio);
        bdet.push(format!("seed {} {:.1}", r.seed, ratio));
    }
    say("b. surviving worlds: highest over lowest yearly plant-eater count after year 10 between 1.5 and 20", bok && !bdet.is_empty(), if bdet.is_empty() { "no surviving world".into() } else { bdet.join(", ") });
    // c
    let mut cdet = Vec::new();
    let (mut c1, mut c2) = (0, 0);
    for (a, b) in with.iter().zip(without.iter()) {
        let (pa, pb) = (a.counts.get(30).map_or(0, |c| c.0), b.counts.get(30).map_or(0, |c| c.0));
        let ok1 = pb as f32 >= 1.3 * pa as f32;
        let ok2 = b.near_water_mass < a.near_water_mass;
        c1 += ok1 as u32;
        c2 += ok2 as u32;
        cdet.push(format!("seed {}: {} vs {} plant-eaters, {:.3} vs {:.3} kg/m2", a.seed, pb, pa, b.near_water_mass, a.near_water_mass));
    }
    println!("c. year 30, without hunters vs with: {}", cdet.join("; "));
    say("c1. without hunters plant-eaters at year 30 at least 30% higher", c1 as usize * 2 > SEEDS.len(), format!("{} of 10 worlds", c1));
    say("c2. without hunters plant mass within 5 km of fresh water lower", c2 as usize * 2 > SEEDS.len(), format!("{} of 10 worlds", c2));
    // d
    let mut dn = 0;
    let mut ddet = Vec::new();
    for r in with.iter() {
        let q = &r.quarter;
        let (dry, wet) = ((0..4).min_by(|&a, &b| q[a].2.partial_cmp(&q[b].2).unwrap()).unwrap(), (0..4).max_by(|&a, &b| q[a].2.partial_cmp(&q[b].2).unwrap()).unwrap());
        let m = |k: usize| q[k].0 / q[k].1.max(1.0);
        let ok = q[dry].1 > 0.0 && m(dry) < m(wet);
        dn += ok as u32;
        ddet.push(format!("seed {} dry q{} {:.0} m vs wet q{} {:.0} m", r.seed, dry + 1, m(dry), wet + 1, m(wet)));
    }
    say("d. plant-eaters nearer fresh water in the driest quarter than the wettest", dn as usize * 2 > SEEDS.len(), format!("{} of 10: {}", dn, ddet.join("; ")));
    // e
    let (rest, all) = with.iter().fold((0u64, 0u64), |a, r| (a.0 + r.night.0, a.1 + r.night.1));
    say("e. at least 70% of day-active creatures resting at 02:00", rest as f64 >= 0.7 * all as f64, format!("{:.1}% of {}", 100.0 * rest as f64 / all.max(1) as f64, all));
    // f
    for r in with.iter().filter(|r| r.seed == 21 || r.seed == 3) {
        for s in 0..2 {
            println!("f. seed {} {} gene means at years 0/25/50:", r.seed, chronicle::stock_word(s));
            for k in 0..NG {
                let v: Vec<String> = r.genes.iter().map(|g| format!("{:.3}", g[s][k])).collect();
                println!("     {:<34} {}", GENES[k].name, v.join(" / "));
            }
        }
    }
    let cold = with.iter().min_by(|a, b| a.land_heat.partial_cmp(&b.land_heat).unwrap()).unwrap();
    let coat = |r: &Run, k: usize| r.genes.get(k).map_or(f32::NAN, |g| g[0][G_COAT]);
    let last = cold.genes.len() - 1;
    say("f. coldest world: plant-eaters' mean coat thickness does not fall", coat(cold, last) >= coat(cold, 0), format!("seed {} (land {:.1} C): {:.3} -> {:.3}", cold.seed, cold.land_heat, coat(cold, 0), coat(cold, last)));
    // g
    let worst = runs.iter().fold(0.0f64, |a, r| a.max(r.books));
    say("g. books: every stock balances every year within 0.01%", worst < 1e-4, format!("worst {:.2e}", worst));
    let hash = |threads: f32| {
        let mut set = fickle_core::settings::Settings::default();
        set.threads = threads;
        let mut wd = new_world(Options { seed: 21, set, ..Options::default() }.sized(cells));
        wd.run(5 * wd.steps_per_year());
        (creature_hash(&wd), wd.animals.list.len())
    };
    let (a, b, c) = (hash(4.0), hash(4.0), hash(1.0));
    say("g. same world code twice gives the same creatures at year 5", a == b, format!("{:016x} vs {:016x}, {} creatures", a.0, b.0, a.1));
    say("g. one thread and four agree", a == c, format!("{:016x} vs {:016x}", a.0, c.0));
    // h
    let mut hdet = Vec::new();
    let mut at1000 = 0.0;
    for n in [200.0f32, 1000.0, 5000.0] {
        let mut set = fickle_core::settings::Settings::default();
        set.plant_eaters = n;
        set.flesh_eaters = (n * 0.06).round();
        set.threads = 1.0;
        let mut wd = new_world(Options { seed: 21, set, ..Options::default() }.sized(cells));
        let n0 = wd.animals.nanos;
        let alive0 = wd.animals.list.len();
        wd.run(30);
        let ms = (wd.animals.nanos - n0) as f64 / 1e6 / 30.0;
        if n == 1000.0 {
            at1000 = ms;
        }
        hdet.push(format!("{} placed ({} after 30 days): {:.2} ms a day", alive0, wd.animals.list.len(), ms));
    }
    let load = std::fs::read_to_string("/proc/loadavg").unwrap_or_default();
    say("h. animal part at most 2 ms a simulated day with 1000 creatures", at1000 <= 2.0, format!("{}; machine load {}", hdet.join("; "), load.trim()));
    println!("\nanimal part during the runs: {}", with.iter().map(|r| format!("seed {} {:.2} ms/day", r.seed, r.ms_day)).collect::<Vec<_>>().join(", "));
    println!("\n{} MISMATCH lines, {:.0} s", mism, t0.elapsed().as_secs_f32());
}
