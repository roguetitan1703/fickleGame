//! `fickle budget` and `fickle verify`: what the engine's books say, and the five checks on the base.

use fickle_core::engine::{self, Group, Role, FLOWS, NA, NF, NS, STOCKS};
use fickle_core::gen::{new_world, Options};
use fickle_core::observe;
use fickle_core::World;

fn group_of(args: &[String]) -> Group {
    match crate::arg(args, "--stock", String::from("water")).as_str() {
        "nutrients" | "nutrient" => Group::Nutrients,
        "heat" => Group::Heat,
        _ => Group::Water,
    }
}

/// Unit, divisor and per-area unit for a group's amounts.
fn units(g: Group) -> (&'static str, f64, &'static str, f64) {
    match g {
        // km3, and mm over the whole map
        Group::Water => ("km3", 1e9, "mm over map", 1e3),
        // kilotonnes, and g/m2 over the whole map
        Group::Nutrients => ("kt", 1e6, "g/m2 over map", 1e3),
        Group::Heat => ("C*km2", 1e6, "C over map", 1.0),
    }
}

/// Print the yearly budget per block of years: holdings and each flow's yearly total.
pub fn budget(args: &[String]) {
    let seed: u64 = crate::arg(args, "--seed", 21);
    let years: u64 = crate::arg(args, "--years", 120);
    let block: usize = crate::arg(args, "--block", 20);
    let g = group_of(args);
    let area: Option<usize> = crate::arg(args, "--area", String::new()).split_once(',').and_then(|(x, y)| Some(y.parse::<usize>().ok()? * engine::AX + x.parse::<usize>().ok()?));
    let mut wd = new_world(Options { seed, ..crate::base(args) });
    let t0 = std::time::Instant::now();
    wd.run(years * wd.steps_per_year());
    eprintln!("{} years in {:.1}s", years, t0.elapsed().as_secs_f32());
    print!("{}", budget_text(&wd, g, block, area));
}

pub fn budget_text(wd: &World, g: Group, block: usize, area: Option<usize>) -> String {
    let (u, div, pu, pmul) = units(g);
    let map_m2 = wd.book.cell_area * (wd.w * wd.h) as f64;
    let ys = &wd.book.years;
    let mut out = format!(
        "Budget for {:?}, seed {}, {} by {} cells of {} m, step {} days{}\nAmounts in {} (and {}). Holdings are at year end, averaged over the block; flows are yearly totals, averaged.\n",
        g,
        wd.seed,
        wd.w,
        wd.h,
        wd.cell_m,
        wd.dt_days,
        match area {
            Some(a) => format!(", area ({},{}) only", a % engine::AX, a / engine::AX),
            None => String::new(),
        },
        u,
        pu
    );
    let pick = |v: &Vec<f64>, k: usize| -> f64 {
        match area {
            Some(a) => v[k * NA + a],
            None => v[k * NA..(k + 1) * NA].iter().sum(),
        }
    };
    let per = |x: f64| x / map_m2 * pmul;
    let mut b0 = 0;
    while b0 < ys.len() {
        let b1 = (b0 + block).min(ys.len());
        let n = (b1 - b0) as f64;
        out.push_str(&format!("\n== years {}-{} ==\n  stock                              held {:>12}   change/yr   worst book error\n", b0 + 1, b1, u));
        for s in 0..NS {
            if STOCKS[s].group != g {
                continue;
            }
            if area.is_some() && STOCKS[s].place == engine::Place::Pool {
                continue;
            }
            let held: f64 = ys[b0..b1].iter().map(|y| pick(&y.held, s)).sum::<f64>() / n;
            let first = if b0 == 0 { None } else { Some(pick(&ys[b0 - 1].held, s)) };
            let last = pick(&ys[b1 - 1].held, s);
            let change = first.map(|f| (last - f) / n);
            let err = ys[b0..b1].iter().map(|y| y.err[s].abs()).fold(0.0f64, f64::max);
            let kind = if STOCKS[s].role == Role::Boundary { " (outside)" } else { "" };
            out.push_str(&format!(
                "  {:<34} {:>16.3} {:>11} {:>10.2e}\n",
                format!("{}{}", STOCKS[s].name, kind),
                held / div,
                change.map(|c| format!("{:+.3}", c / div)).unwrap_or_else(|| "-".into()),
                err
            ));
        }
        out.push_str(&format!("  flow (from -> to)                                                               per year {:>8}   {}\n", u, pu));
        for f in 0..NF {
            let fd = FLOWS[f];
            if STOCKS[fd.from].group != g {
                continue;
            }
            let internal = fd.from == fd.to;
            if internal && area.is_none() {
                continue;
            }
            let v: f64 = ys[b0..b1].iter().map(|y| pick(&y.flows, f)).sum::<f64>() / n;
            if v == 0.0 && !internal {
                continue;
            }
            let label = if internal { format!("{} (net into area)", fd.name) } else { format!("{} ({} -> {})", fd.name, STOCKS[fd.from].name, STOCKS[fd.to].name) };
            out.push_str(&format!("  {:<72} {:>+14.4} {:>12.3}\n", label, v / div, per(v)));
        }
        b0 = b1;
    }
    out
}

/// Seven per-square-kilometre measures averaged over a run's years `from..to`.
#[derive(Clone, Copy, Debug, Default)]
struct Measures {
    rain_land: f64,
    evap_sea: f64,
    fresh: f64,
    land_ice: f64,
    land_heat: f64,
    planted: f64,
    mass: f64,
    burnt: f64,
}

const MEASURE_NAMES: [&str; 8] = [
    "rain on land (m/yr per m2 of land)",
    "evaporation from sea (m/yr per m2 of sea)",
    "standing fresh water (m3 per km2 of map)",
    "land ice (m3 per km2 of map)",
    "mean land temperature (C)",
    "share of land planted",
    "plant mass (kg per m2 of land)",
    "burnt area (share of land per year)",
];

impl Measures {
    fn all(&self) -> [f64; 8] {
        [self.rain_land, self.evap_sea, self.fresh, self.land_ice, self.land_heat, self.planted, self.mass, self.burnt]
    }
}

fn is_land(wd: &World, i: usize) -> bool {
    !wd.is_sea(i) && wd.height[i] >= wd.dials.sea
}

/// Run a world for `to` years, sampling every 30 days from year `from` on.
fn measure(o: Options, from: u64, to: u64) -> (Measures, World, f64) {
    let mut wd = new_world(o);
    let spy = wd.steps_per_year();
    let t0 = std::time::Instant::now();
    wd.run(from * spy);
    let burnt0 = wd.ledger.burnt;
    let every = wd.steps_for_days(30.0);
    let samples = (to - from) * spy / every;
    let ca = wd.book.cell_area;
    let n = wd.w * wd.h;
    let map_km2 = n as f64 * ca / 1e6;
    let mut m = Measures::default();
    for _ in 0..samples {
        wd.run(every);
        let (mut fresh, mut ice, mut heat, mut land, mut planted, mut mass) = (0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64);
        for i in 0..n {
            let sea = wd.is_sea(i);
            let frozen = wd.heat[i] < wd.set.freeze;
            if !sea && wd.water[i] > 0.0 {
                if frozen {
                    ice += wd.water[i] as f64;
                } else if wd.height[i] >= wd.dials.sea {
                    fresh += wd.water[i] as f64;
                }
            }
            if is_land(&wd, i) {
                land += 1.0;
                heat += wd.heat[i] as f64;
                if wd.plant[i] != 0 {
                    planted += 1.0;
                }
                mass += wd.bio[i] as f64;
            }
        }
        let k = samples as f64;
        m.fresh += fresh * ca / map_km2 / k;
        m.land_ice += ice * ca / map_km2 / k;
        m.land_heat += heat / land.max(1.0) / k;
        m.planted += planted / land.max(1.0) / k;
        m.mass += mass / land.max(1.0) / k;
    }
    let rest = to * spy - wd.tick;
    wd.run(rest);
    let secs = t0.elapsed().as_secs_f64();
    let (mut land, mut sea) = (0.0f64, 0.0f64);
    for i in 0..n {
        if is_land(&wd, i) {
            land += ca;
        }
        if wd.is_sea(i) {
            sea += ca;
        }
    }
    let ys = &wd.book.years[from as usize..to as usize];
    let k = ys.len() as f64;
    m.rain_land = ys.iter().map(|y| y.flow(engine::F_RAIN_LAND)).sum::<f64>() / k / land;
    m.burnt = (wd.ledger.burnt - burnt0) as f64 * ca / land / (to - from) as f64;
    m.evap_sea = ys.iter().map(|y| y.flow(engine::F_EVAP_SEA)).sum::<f64>() / k / sea;
    let days = (to * spy) as f64 * wd.dt_days as f64;
    (m, wd, days / secs)
}

fn compare(label: &str, a: &Measures, b: &Measures, tol: f64, an: &str, bn: &str, mism: &mut u32) {
    println!("  {} ({} vs {}, tolerance {:.0}%):", label, an, bn, tol * 100.0);
    for (k, (x, y)) in a.all().iter().zip(b.all().iter()).enumerate() {
        let d = if y.abs() > 1e-12 { (x - y) / y.abs() } else if x.abs() > 1e-12 { 1.0 } else { 0.0 };
        let ok = d.abs() <= tol;
        if !ok {
            *mism += 1;
        }
        println!("    {} {:<44} {:>14.5} {:>14.5}  {:+.1}%", if ok { "PASS    " } else { "MISMATCH" }, MEASURE_NAMES[k], x, y, d * 100.0);
    }
}

/// Days simulated per second at 256x160 and 512x320, on one thread and on all.
pub fn speed(args: &[String]) {
    let seed: u64 = crate::arg(args, "--seed", 21);
    let years: u64 = crate::arg(args, "--years", 3);
    let cores = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    println!("This machine reports {} cores.", cores);
    for cells in [256usize, 512] {
        let made = new_world(Options { seed, ..crate::base(args).sized(cells) });
        for threads in [1usize, cores] {
            for k in 0..16 {
                fickle_core::world::PROF[k].store(0, std::sync::atomic::Ordering::Relaxed);
            }
            let mut wd = made.clone();
            wd.set.threads = threads as f32;
            let n = years * wd.steps_per_year();
            let t0 = std::time::Instant::now();
            wd.run(n);
            let secs = t0.elapsed().as_secs_f64();
            if threads == 1 {
                let parts: Vec<String> = (0..16)
                    .filter(|&k| !fickle_core::world::PROF_NAMES[k].is_empty())
                    .map(|k| format!("{} {:.0}%", fickle_core::world::PROF_NAMES[k], fickle_core::world::PROF[k].swap(0, std::sync::atomic::Ordering::Relaxed) as f64 / 1e9 / secs * 100.0))
                    .collect();
                println!("    time by phase: {}", parts.join(", "));
            }
            for k in 0..16 {
                fickle_core::world::PROF[k].store(0, std::sync::atomic::Ordering::Relaxed);
            }
            println!("  {}x{} on {} thread(s): {:.0} days per second (fingerprint {:016x})", wd.w, wd.h, threads, n as f64 * wd.dt_days as f64 / secs, observe::fingerprint(&wd));
        }
    }
}

/// The five checks on the engine.
pub fn verify(args: &[String]) {
    let seed: u64 = crate::arg(args, "--seed", 21);
    let skip: String = crate::arg(args, "--skip", String::new());
    let mut mism = 0u32;
    let base = || Options { seed, ..crate::base(args) };

    // e and a: one long run.
    if !skip.contains('a') || !skip.contains('e') {
        let long: u64 = crate::arg(args, "--still-years", 300);
        let mut wd = new_world(base());
        let t0 = std::time::Instant::now();
        wd.run(long * wd.steps_per_year());
        eprintln!("long run: {} years in {:.1}s", long, t0.elapsed().as_secs_f32());
        let ys = &wd.book.years;
        println!("a. Books: every conserved stock balances each year to 1e-4 of the stock, years 1-60");
        for s in 0..NS {
            if STOCKS[s].group == Group::Heat {
                continue;
            }
            let worst = ys.iter().take(60).map(|y| y.err[s].abs()).fold(0.0f64, f64::max);
            let worst_all = ys.iter().map(|y| y.err[s].abs()).fold(0.0f64, f64::max);
            let ok = worst <= 1e-4;
            if !ok {
                mism += 1;
            }
            println!("  {} {:<28} worst {:.2e} (all {} years: {:.2e})", if ok { "PASS    " } else { "MISMATCH" }, STOCKS[s].name, worst, ys.len(), worst_all);
        }
        println!("e. Stillness: mean of years 251-300 within 5% of years 151-200, for each stock held in the world");
        if ys.len() >= 300 {
            for s in 0..NS {
                if STOCKS[s].group == Group::Heat {
                    continue;
                }
                let mean = |a: usize, b: usize| ys[a..b].iter().map(|y| y.held(s)).sum::<f64>() / (b - a) as f64;
                let (m1, m2) = (mean(150, 200), mean(250, 300));
                let d = if m1.abs() > 0.0 { (m2 - m1) / m1.abs() } else { 0.0 };
                let outside = STOCKS[s].role == Role::Boundary;
                let ok = outside || d.abs() <= 0.05 || (m1 == 0.0 && m2 == 0.0);
                if !ok {
                    mism += 1;
                }
                let tag = if outside { " (outside the world: a running count, not judged)" } else { "" };
                let mark = if outside { "n/a     " } else if ok { "PASS    " } else { "MISMATCH" };
                println!("  {} {:<28} {:>16.6e} -> {:>16.6e}  {:+.2}%{}", mark, STOCKS[s].name, m1, m2, d * 100.0, tag);
            }
            // Plant mass is not a conserved stock but the lead asked for every stock.
            println!("  (nutrients in plants is plant mass times {} kg/kg)", wd.set.nutr_content);
        } else {
            println!("  skipped: only {} years", ys.len());
        }
    }

    // b and c.
    let (from, to) = (20u64, 30u64);
    let mut speeds = Vec::new();
    if !skip.contains('b') || !skip.contains('c') {
        let (m256, w256, sp) = measure(Options { ..base().sized(256) }, from, to);
        speeds.push(("256x160 dt 1", sp));
        if !skip.contains('b') {
            let (m128, _, sp128) = measure(base().sized(128), from, to);
            let (m512, _, sp512) = measure(base().sized(512), from, to);
            speeds.push(("128x80 dt 1", sp128));
            speeds.push(("512x320 dt 1", sp512));
            println!("b. Resolution, years {}-{}", from + 1, to);
            compare("512 against 256", &m512, &m256, 0.10, "512x320", "256x160", &mut mism);
            compare("128 against 256", &m128, &m256, 0.20, "128x80", "256x160", &mut mism);
        }
        if !skip.contains('c') {
            let mut ho = Options { dt_days: 0.5, ..base().sized(256) };
            let hs: Vec<String> = args.windows(2).filter(|w| w[0] == "--half-set").map(|w| w[1].clone()).collect();
            ho.set.apply(&hs).expect("--half-set");
            let (mh, _, sph) = measure(ho, from, to);
            speeds.push(("256x160 dt 0.5", sph));
            println!("c. Step length, years {}-{}", from + 1, to);
            compare("half-day steps against one-day steps", &mh, &m256, 0.05, "dt 0.5", "dt 1", &mut mism);
        }
        drop(w256);
    }

    if !skip.contains('f') {
        verify_f(&base, &mut mism);
    }
    if !skip.contains('g') {
        verify_g(&base, &mut mism);
    }
    if !skip.contains('d') {
        let mut one = Options { ..base() };
        one.set.threads = 1.0;
        let mut a = new_world(one);
        let mut all = Options { ..base() };
        all.set.threads = 0.0;
        let mut b = new_world(all);
        let n = 10 * a.steps_per_year();
        a.run(n);
        b.run(n);
        let (fa, fb) = (observe::fingerprint(&a), observe::fingerprint(&b));
        let ok = fa == fb;
        if !ok {
            mism += 1;
        }
        let cores = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
        println!("d. Threads: 1 thread against {} threads, 10 years\n  {} fingerprints {:016x} and {:016x}", cores, if ok { "PASS    " } else { "MISMATCH" }, fa, fb);
    }
    for (k, v) in speeds {
        println!("  speed while measuring, {}: {:.0} days per second", k, v);
    }
    println!("\n{} MISMATCH lines", mism);
}

/// Total water held on the map plus the ocean, m3.
fn water_all(wd: &World) -> f64 {
    observe::total_water(wd) + wd.book.pool[engine::W_SEA]
}

/// Part f: pour 0.5 m of water on flat dry ground of one material with the weather off.
/// Returns (day half soaked in or 0, share soaked by day 30, conservation error, longest run of
/// day-to-day sign flips in any cell's standing water).
fn pour(base: Options, mat: u8) -> (u32, f64, f64, u32, Vec<f64>) {
    let mut o = base;
    o.w = 48;
    o.h = 32;
    o.cell_m = 4000.0;
    o.dt_days = 1.0;
    o.bare = true;
    o.spin_up_days = 0;
    let mut wd = new_world(o);
    wd.hooks.no_weather = true;
    let n = wd.w * wd.h;
    let sea = wd.dials.sea;
    for i in 0..n {
        wd.height[i] = sea + 300.0;
        wd.mat[i] = mat;
        wd.water[i] = 0.0;
        wd.moist[i] = 0.05;
        wd.vapor[i] = 0.0;
        wd.heat[i] = 15.0;
        wd.plant[i] = 0;
        wd.bio[i] = 0.0;
        wd.diss[i] = 0.0;
        wd.gdiss[i] = 0.0;
        wd.gw[i] = 0.0;
        let room = wd.table(i) - wd.height[i];
        let _ = room;
    }
    // Groundwater a tenth full.
    for i in 0..n {
        let base = wd.table(i);
        let depth = wd.height[i] - base;
        let r = fickle_core::gen::gw_room(&wd.set, mat);
        wd.gw[i] = 0.1 * depth * r;
    }
    engine::open_books(&mut wd);
    let ground = |wd: &World| -> f64 {
        let mut t = 0.0f64;
        // The border is sea; its ground is held at sea level, so leave it out.
        for i in 0..wd.w * wd.h {
            if !wd.is_edge(i) {
                t += (wd.moist[i] * wd.hold(i)) as f64 + wd.gw[i] as f64;
            }
        }
        t * wd.book.cell_area
    };
    let g0 = ground(&wd);
    let (cx, cy, r) = (24.0f32, 16.0f32, 6.0f32);
    let mut poured = 0.0f64;
    for y in 0..wd.h {
        for x in 0..wd.w {
            let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
            if dx * dx + dy * dy <= r * r {
                let i = y * wd.w + x;
                wd.mv(engine::F_HAND_W_IN, i, 0.5);
                poured += 0.5 * wd.book.cell_area;
            }
        }
    }
    wd.book.settle_pools();
    let total0 = water_all(&wd);
    let mut half = 0u32;
    let mut prev = wd.water.clone();
    let mut last_sign = vec![0i8; n];
    let mut run = vec![0u32; n];
    let mut worst = 0u32;
    let mut series = Vec::new();
    for day in 1..=30u32 {
        wd.run(1);
        let soaked = (ground(&wd) - g0) / poured;
        series.push(soaked);
        if half == 0 && soaked >= 0.5 {
            half = day;
        }
        for i in 0..n {
            let d = wd.water[i] - prev[i];
            let sgn: i8 = if d > 1e-6 { 1 } else if d < -1e-6 { -1 } else { 0 };
            if sgn != 0 && last_sign[i] != 0 && sgn != last_sign[i] {
                run[i] += 1;
                worst = worst.max(run[i]);
            } else if sgn != 0 {
                run[i] = 0;
            }
            if sgn != 0 {
                last_sign[i] = sgn;
            }
        }
        prev.copy_from_slice(&wd.water);
    }
    wd.book.settle_pools();
    let err = (water_all(&wd) - total0) / total0;
    let share = (ground(&wd) - g0) / poured;
    (half, share, err, worst, series)
}

pub fn verify_f(base: &dyn Fn() -> Options, mism: &mut u32) {
    println!("f. Pour test: 0.5 m over a 6-cell radius on flat dry ground, weather off, 30 days");
    let mut say = |ok: bool, text: String| {
        if !ok {
            *mism += 1;
        }
        println!("  {} {}", if ok { "PASS    " } else { "MISMATCH" }, text);
    };
    for (m, name) in [(1u8, "sand"), (0u8, "soil"), (3u8, "clay"), (2u8, "rock")] {
        let (half, share, err, flips, series) = pour(base(), m);
        let days: Vec<String> = [1usize, 3, 10, 30].iter().map(|&d| format!("day {} {:.0}%", d, series[d - 1] * 100.0)).collect();
        let hs = if half == 0 { "not within 30 days".to_string() } else { format!("day {}", half) };
        match m {
            1 => say(half >= 1 && half <= 1, format!("sand: half soaked in by {} (want within 1 day); {}", hs, days.join(", "))),
            0 => say(half >= 1 && half <= 3, format!("soil: half soaked in by {} (want within 3 days); {}", hs, days.join(", "))),
            3 => say(half == 0, format!("clay: half soaked in by {} (want more than 30 days); {}", hs, days.join(", "))),
            _ => say(share <= 0.2, format!("rock: {:.0}% soaked in by day 30 (want at most 20%); {}", share * 100.0, days.join(", "))),
        }
        say(err.abs() < 1e-5, format!("{}: water conserved (map plus ocean), error {:.2e}", name, err));
        say(flips <= 3, format!("{}: longest run of day-to-day sign flips in any cell's standing water: {} (want at most 3)", name, flips));
    }
}

/// Part g: no rain for 90 days from the start of summer of year 30.
pub fn verify_g(base: &dyn Fn() -> Options, mism: &mut u32) {
    let mut wd = new_world(base());
    let spy = wd.steps_per_year();
    let spd = wd.steps_for_days(1.0);
    wd.run(29 * spy + 90 * spd);
    let n = wd.w * wd.h;
    let sea = wd.dials.sea;
    let freeze = wd.set.freeze;
    let river = |wd: &World, i: usize| !wd.is_sea(i) && wd.height[i] > sea && wd.heat[i] >= freeze && wd.water[i] > observe::WATER_CELL && wd.water[i] < 1.0;
    let rivers: Vec<usize> = (0..n).filter(|&i| river(&wd, i)).collect();
    let wet_share = |wd: &World| {
        let (mut land, mut wet) = (0.0f64, 0.0f64);
        for i in 0..n {
            if !wd.is_sea(i) && wd.height[i] > sea && wd.water[i] < observe::WET_CELL {
                land += 1.0;
                if wd.moist[i] > 0.6 {
                    wet += 1.0;
                }
            }
        }
        wet / land.max(1.0)
    };
    wd.hooks.no_rain = true;
    let mut wet = vec![wet_share(&wd)];
    let mut kept60 = 0.0;
    for day in 1..=90 {
        wd.run(spd);
        wet.push(wet_share(&wd));
        if day == 60 {
            kept60 = rivers.iter().filter(|&&i| wd.water[i] > observe::WATER_CELL).count() as f64 / rivers.len().max(1) as f64;
        }
    }
    let total = wet[0] - wet[90];
    let mut big = 0.0f64;
    for d in 1..=90 {
        big = f64::max(big, wet[d - 1] - wet[d]);
    }
    println!("g. Dry season: no rain for 90 days from the start of summer, year 30");
    let ok = kept60 >= 0.3;
    if !ok {
        *mism += 1;
    }
    println!("  {} river cells (standing fresh water 0.08-1 m) still carrying water on day 60: {:.0}% of {} (want at least 30%)", if ok { "PASS    " } else { "MISMATCH" }, kept60 * 100.0, rivers.len());
    let ok = total <= 0.0 || big <= 0.25 * total;
    if !ok {
        *mism += 1;
    }
    let pts: Vec<String> = [0usize, 10, 20, 30, 45, 60, 75, 90].iter().map(|&d| format!("d{} {:.1}%", d, wet[d] * 100.0)).collect();
    println!("  {} share of land with wet soil falls smoothly: largest one-day fall {:.2} points of a total {:.2} (want at most a quarter); {}", if ok { "PASS    " } else { "MISMATCH" }, big * 100.0, total * 100.0, pts.join(", "));
}
