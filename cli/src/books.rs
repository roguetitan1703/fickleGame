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
            let kind = match STOCKS[s].role {
                Role::Boundary => " (outside)",
                Role::Sink => " (sink)",
                Role::Store => "",
            };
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
            let worst = ys.iter().take(60).map(|y| if y.err[s].is_nan() { f64::INFINITY } else { y.err[s].abs() }).fold(0.0f64, f64::max);
            let worst_all = ys.iter().map(|y| if y.err[s].is_nan() { f64::INFINITY } else { y.err[s].abs() }).fold(0.0f64, f64::max);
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
                let outside = STOCKS[s].role != Role::Store;
                let ok = outside || d.abs() <= 0.05 || (m1 == 0.0 && m2 == 0.0);
                if !ok {
                    mism += 1;
                }
                let tag = match STOCKS[s].role {
                    Role::Boundary => " (outside the world: a running count, not judged)",
                    Role::Sink => " (a sink: laid down and kept, not judged)",
                    Role::Store => "",
                };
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
    if !skip.contains('h') {
        verify_h(&base, &mut mism);
    }
    if !skip.contains('i') {
        verify_i(&base, &mut mism);
    }
    if !skip.contains('j') {
        verify_j(&base, &mut mism);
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

/// Total water held on the map (standing, soil, air and groundwater) plus the ocean, m3. (Before
/// step 3 this left groundwater out; the huge ocean of a generated world hid that.)
fn water_all(wd: &World) -> f64 {
    observe::total_water(wd) + wd.gw.iter().map(|v| *v as f64).sum::<f64>() * wd.book.cell_area + wd.book.pool[engine::W_SEA]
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
    o.land = false;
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

/// A flat test world (cells of 4000 m), weather off unless asked, no plants, groundwater a tenth full.
fn flat(base: Options, w: usize, h: usize, mat: u8) -> World {
    let mut o = base;
    o.w = w;
    o.h = h;
    o.cell_m = 4000.0;
    o.dt_days = 1.0;
    o.bare = true;
    o.spin_up_days = 0;
    o.land = false;
    let mut wd = new_world(o);
    let sea = wd.dials.sea;
    for i in 0..w * h {
        wd.height[i] = sea + 300.0;
        wd.mat[i] = mat;
        wd.water[i] = 0.0;
        wd.moist[i] = 0.05;
        wd.vapor[i] = 0.0;
        wd.heat[i] = 15.0;
        wd.diss[i] = 0.0;
        wd.gdiss[i] = 0.0;
        wd.gw[i] = 0.0;
        wd.lat[i] = 0.6;
    }
    for i in 0..w * h {
        let b = wd.table(i);
        wd.gw[i] = 0.1 * (wd.height[i] - b) * fickle_core::gen::gw_room(&wd.set, mat);
    }
    wd
}

fn say(mism: &mut u32, ok: bool, text: String) {
    if !ok {
        *mism += 1;
    }
    println!("  {} {}", if ok { "PASS    " } else { "MISMATCH" }, text);
}

/// Part h: the faults the lab found in the old core, checked on this one.
pub fn verify_h(base: &dyn Fn() -> Options, mism: &mut u32) {
    println!("h. Lab faults of the old core");
    // 1a. A lake at rest in a bowl, weather off.
    {
        let mut wd = flat(base(), 33, 33, 2);
        wd.hooks.no_weather = true;
        // A watertight bowl: nothing soaks away, so only the surface flow is tested.
        wd.set.rock_cond = 0.0;
        let sea = wd.dials.sea;
        for y in 0..33 {
            for x in 0..33 {
                let (dx, dy) = (x as f32 - 16.0, y as f32 - 16.0);
                let i = y * 33 + x;
                wd.height[i] = sea + 300.0 + 0.5 * (dx * dx + dy * dy);
                // A lake already level at 10 m above the bowl's floor, then 0.5 m poured on its middle.
                wd.water[i] = (sea + 310.0 - wd.height[i]).max(0.0) + if dx == 0.0 && dy == 0.0 { 0.5 } else { 0.0 };
            }
        }
        // No groundwater and a full soil: the bowl's water can only move on the surface.
        for i in 0..33 * 33 {
            wd.gw[i] = 0.0;
            wd.moist[i] = 1.0;
        }
        engine::open_books(&mut wd);
        let vol: f64 = wd.water.iter().map(|v| *v as f64).sum();
        let mut prev = wd.water.clone();
        let (mut rest_day, mut stays) = (0u32, true);
        let mut last = 0.0;
        for day in 1..=120u32 {
            wd.run(1);
            let ch: f64 = wd.water.iter().zip(prev.iter()).map(|(a, b)| (a - b).abs() as f64).sum::<f64>() / vol;
            prev.copy_from_slice(&wd.water);
            if ch < 1e-6 {
                if rest_day == 0 || !stays {
                    stays = true;
                    rest_day = day;
                }
            } else if rest_day != 0 {
                stays = false;
            }
            last = ch;
        }
        say(mism, rest_day > 0 && rest_day <= 60 && stays, format!("1. lake in a bowl comes to rest: daily change below 1e-6 of its volume from day {} (want within 60) and stays: {}; day 120: {:.1e}", rest_day, stays, last));
    }
    // 1b. Sign flips on a generated world.
    {
        let mut wd = new_world(base());
        let spy = wd.steps_per_year();
        wd.run(2 * spy);
        let n = wd.w * wd.h;
        let mut prev = wd.water.clone();
        let mut last = vec![0i8; n];
        let mut run = vec![0u32; n];
        let mut worst = vec![0u32; n];
        let mut wet = vec![false; n];
        for _ in 0..90 {
            wd.run(1);
            for i in 0..n {
                let d = wd.water[i] - prev[i];
                let s: i8 = if d > 1e-6 { 1 } else if d < -1e-6 { -1 } else { 0 };
                if s != 0 && last[i] != 0 && s != last[i] {
                    run[i] += 1;
                    worst[i] = worst[i].max(run[i]);
                } else if s != 0 {
                    run[i] = 0;
                }
                if s != 0 {
                    last[i] = s;
                }
                if wd.water[i] > 1e-3 && !wd.is_sea(i) {
                    wet[i] = true;
                }
            }
            prev.copy_from_slice(&wd.water);
        }
        let nw = wet.iter().filter(|w| **w).count();
        let bad = (0..n).filter(|&i| wet[i] && worst[i] > 10).count();
        let share = bad as f64 / nw.max(1) as f64;
        say(mism, share < 0.01, format!("1. generated world, 90 days from year 2: {} of {} wet land cells ({:.2}%) flip the sign of their daily water change more than 10 days running (want under 1%)", bad, nw, share * 100.0));
    }
    // 2. Symmetric pour on a symmetric ridge.
    {
        let (w, h) = (33usize, 21usize);
        let mut wd = flat(base(), w, h, 0);
        wd.hooks.no_weather = true;
        let sea = wd.dials.sea;
        for y in 0..h {
            for x in 0..w {
                let d = (x as f32 - 16.0).abs();
                wd.height[y * w + x] = sea + 300.0 - 4.0 * d;
            }
        }
        for i in 0..w * h {
            let b = wd.height[i] - wd.set.soil_gw_depth;
            wd.gw[i] = 0.1 * wd.set.soil_gw_depth * wd.set.soil_gw_room;
            let _ = b;
        }
        engine::open_books(&mut wd);
        for y in 7..14 {
            wd.mv(engine::F_HAND_W_IN, y * w + 16, 2.0);
        }
        wd.run(30);
        let (mut l, mut r) = (0.0f64, 0.0f64);
        for y in 0..h {
            for x in 0..w {
                let i = y * w + x;
                let v = (wd.water[i] + wd.moist[i] * wd.hold(i) + wd.gw[i]) as f64;
                if x < 16 {
                    l += v;
                } else if x > 16 {
                    r += v;
                }
            }
        }
        let d = (l - r).abs() / (l + r).max(1e-30);
        say(mism, d < 1e-5, format!("2. symmetric pour on a symmetric ridge, 30 days: left {:.6} and right {:.6} (water, soil and groundwater, m summed over cells), relative difference {:.1e}", l, r, d));
    }
    // 3. Steady light rain on a flat plain for 60 days, by material, evaporation on at 15 C.
    {
        let mut shares = Vec::new();
        for (m, name) in [(1u8, "sand"), (0u8, "soil"), (3u8, "clay"), (2u8, "rock")] {
            let mut wd = flat(base(), 32, 20, m);
            wd.hooks.no_rain = true;
            wd.hooks.fixed_heat = Some(15.0);
            wd.hooks.hold_wind = true;
            engine::open_books(&mut wd);
            let mut added = 0.0f64;
            let s0 = wd.flow_total(engine::F_SOAK);
            for _ in 0..60 {
                for y in 2..18 {
                    for x in 2..30 {
                        wd.mv(engine::F_HAND_W_IN, y * 32 + x, 0.003);
                        added += 0.003 * wd.book.cell_area;
                    }
                }
                wd.run(1);
            }
            let soaked = (wd.flow_total(engine::F_SOAK) - s0) / added;
            shares.push((name, soaked));
        }
        let ordered = shares.windows(2).all(|p| p[0].1 >= p[1].1);
        let txt: Vec<String> = shares.iter().map(|(n, s)| format!("{} {:.0}%", n, s * 100.0)).collect();
        say(mism, ordered && shares[0].1 >= 0.5 && shares[1].1 >= 0.5, format!("3. share of 3 mm a day of rain that soaks in over 60 days: {} (want sand > soil > clay > rock, sand and soil at least 50%)", txt.join(", ")));
    }
    // 4. Checkerboards on a generated world.
    {
        let mut wd = new_world(base());
        let spy = wd.steps_per_year();
        wd.run(5 * spy);
        let (w, h) = (wd.w, wd.h);
        let mut persist: Vec<Vec<bool>> = vec![vec![true; w * h]; 4];
        for _ in 0..5 {
            wd.run(wd.steps_for_days(30.0));
            let fields: [&Vec<f32>; 4] = [&wd.nutr, &wd.bio, &wd.moist, &wd.water];
            for (k, f) in fields.iter().enumerate() {
                let (mn, mx) = f.iter().fold((f32::MAX, f32::MIN), |a, v| (a.0.min(*v), a.1.max(*v)));
                let tol = 1e-3 * (mx - mn).max(1e-12);
                let res: Vec<f32> = (0..w * h)
                    .map(|i| {
                        let (x, y) = (i % w, i / w);
                        if x == 0 || y == 0 || x == w - 1 || y == h - 1 {
                            return 0.0;
                        }
                        f[i] - 0.25 * (f[i - 1] + f[i + 1] + f[i - w] + f[i + w])
                    })
                    .collect();
                for i in 0..w * h {
                    let (x, y) = (i % w, i / w);
                    let alt = x > 0 && y > 0 && x < w - 1 && y < h - 1 && res[i].abs() > tol && [i - 1, i + 1, i - w, i + w].iter().all(|&j| res[i] * res[j] < 0.0 && res[j].abs() > tol);
                    persist[k][i] &= alt;
                }
            }
        }
        // Patches of 12 or more such cells (4-connected through cells that share the pattern).
        let names = ["nutrients", "plant mass", "soil moisture", "standing water"];
        let mut lines = Vec::new();
        let mut any = false;
        for k in 0..4 {
            let mut seen = vec![false; w * h];
            let mut big = 0usize;
            for s in 0..w * h {
                if !persist[k][s] || seen[s] {
                    continue;
                }
                let mut stack = vec![s];
                seen[s] = true;
                let mut size = 0;
                while let Some(i) = stack.pop() {
                    size += 1;
                    let (x, y) = (i % w, i / w);
                    // Side neighbours only: in a checkerboard every cell's four sides share the pattern;
                    // a ragged edge of sparse stands joins only through corners.
                    for (dx, dy) in [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)] {
                        let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                        if nx < 0 || ny < 0 || nx >= w as i32 || ny >= h as i32 {
                            continue;
                        }
                        let j = ny as usize * w + nx as usize;
                        if persist[k][j] && !seen[j] {
                            seen[j] = true;
                            stack.push(j);
                        }
                    }
                }
                if size > big && std::env::var("FICKLE_DEBUG").is_ok() {
                    let (x, y) = (s % w, s / w);
                    for yy in y.saturating_sub(3)..(y + 4).min(h) {
                        let row: Vec<String> = (x.saturating_sub(5)..(x + 6).min(w)).map(|xx| format!("{:>2}:{:>5.2}", wd.plant[yy * w + xx], wd.bio[yy * w + xx])).collect();
                        eprintln!("    {}", row.join(" "));
                    }
                    eprintln!("patch {} size {} at ({},{}): water {:.3} bio {:?} plant {:?} nutr {:?} sea {} height-sea {:.1}", names[k], size, x, y, wd.water[s], &wd.bio[s..s + 4], &wd.plant[s..s + 4], &wd.nutr[s..s + 4], wd.is_sea(s), wd.height[s] - wd.dials.sea);
                }
                big = big.max(size);
            }
            if big >= 12 {
                any = true;
            }
            lines.push(format!("{} {}", names[k], big));
        }
        say(mism, !any, format!("4. checkerboards (each cell off its 4 neighbours' mean with the opposite sign to all of them, in all 5 monthly samples from year 5): largest patch {} (want under 12)", lines.join(", ")));
    }
    // 5. Drought kills in order of thirst, and soil can dry right out.
    {
        let mut wd = flat(base(), 40, 24, 0);
        wd.hooks.no_rain = true;
        wd.hooks.fixed_heat = Some(18.0);
        wd.hooks.hold_wind = true;
        let nk = wd.species.len();
        let land: Vec<usize> = (0..40 * 24).filter(|&i| !wd.is_edge(i)).collect();
        for (k, &i) in land.iter().enumerate() {
            let p = 1 + (k % (nk - 1));
            if wd.species[p].g[fickle_core::plants::WATER] > 0.3 {
                continue;
            }
            wd.plant[i] = p as u16;
            let b = 0.5 * wd.species[p].max_bio();
            wd.bio[i] = b;
            wd.moist[i] = 0.7;
        }
        engine::open_books(&mut wd);
        let mut died = vec![0u32; nk];
        let mut min_moist = 1.0f32;
        for day in 1..=5 * 360u32 {
            wd.run(1);
            let mut alive = vec![0u32; nk];
            for &i in &land {
                // Count a stand under its founder line (copying errors make new kinds).
                let mut p = wd.plant[i] as usize;
                for _ in 0..64 {
                    if p < nk || wd.species[p].parent == 0 {
                        break;
                    }
                    p = wd.species[p].parent as usize;
                }
                if p < nk {
                    alive[p] += 1;
                }
                min_moist = min_moist.min(wd.moist[i]);
            }
            for p in 1..nk {
                if died[p] == 0 && alive[p] == 0 {
                    died[p] = day;
                }
            }
        }
        let mut pts: Vec<(f32, f32)> = Vec::new();
        for p in 1..nk {
            if wd.species[p].founder && wd.species[p].g[fickle_core::plants::WATER] <= 0.3 {
                pts.push((wd.species[p].g[fickle_core::plants::M_OPT], if died[p] == 0 { 5.0 * 360.0 + 1.0 } else { died[p] as f32 }));
            }
        }
        let rank = |v: Vec<f32>| -> Vec<f32> {
            let mut idx: Vec<usize> = (0..v.len()).collect();
            idx.sort_by(|a, b| v[*a].partial_cmp(&v[*b]).unwrap());
            let mut r = vec![0.0; v.len()];
            let mut k = 0;
            while k < idx.len() {
                let mut j = k;
                while j + 1 < idx.len() && v[idx[j + 1]] == v[idx[k]] {
                    j += 1;
                }
                for m in k..=j {
                    r[idx[m]] = (k + j) as f32 / 2.0;
                }
                k = j + 1;
            }
            r
        };
        let ra = rank(pts.iter().map(|p| p.0).collect());
        let rb = rank(pts.iter().map(|p| p.1).collect());
        let n = ra.len() as f32;
        let (ma, mb) = (ra.iter().sum::<f32>() / n, rb.iter().sum::<f32>() / n);
        let (mut sab, mut saa, mut sbb) = (0.0, 0.0, 0.0);
        for k in 0..ra.len() {
            sab += (ra[k] - ma) * (rb[k] - mb);
            saa += (ra[k] - ma) * (ra[k] - ma);
            sbb += (rb[k] - mb) * (rb[k] - mb);
        }
        let rho = sab / (saa * sbb).sqrt().max(1e-12);
        let txt: Vec<String> = pts.iter().map(|p| format!("wants {:.2}: {}", p.0, if p.1 > 1800.0 { "alive".to_string() } else { format!("day {}", p.1) })).collect();
        say(mism, rho < -0.5, format!("5. five rainless years on a planted plain at 18 C: rank correlation of wanted wetness with day of dying out {:.2} (want below -0.5); {}", rho, txt.join(", ")));
        say(mism, min_moist < 0.02, format!("5. soil can dry right out: lowest soil fullness {:.4} (want below 0.02)", min_moist));
    }
    // 6. Fire's idea of rain on the same scale as rain.
    {
        let mut wd = new_world(base());
        let spy = wd.steps_per_year();
        wd.run(5 * spy);
        let n = wd.w * wd.h;
        let mut v: Vec<f32> = (0..n).filter(|&i| !wd.is_sea(i) && wd.rain[i] > 1e-6).map(|i| wd.rain[i]).collect();
        v.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let med = if v.is_empty() { 0.0 } else { v[v.len() / 2] };
        let share = v.iter().filter(|r| **r >= wd.set.fire_rain).count() as f64 / v.len().max(1) as f64;
        say(mism, med >= 0.3 * wd.set.fire_rain && share > 0.05 && share < 0.95, format!("6. recent rain on land (m/day, slowly forgetting): median {:.5} against the no-lighting line {:.5} ({:.0}% of land is above it)", med, wd.set.fire_rain, share * 100.0));
    }
}

/// A river cell of the simulation: land, not frozen, standing water at least `RIVER_DEPTH` deep
/// and leaving at `RIVER_SPEED` or faster.
pub const RIVER_DEPTH: f32 = 0.05;
pub const RIVER_SPEED: f32 = 200.0;

#[allow(dead_code)]
pub fn is_river(wd: &World, i: usize) -> bool {
    !wd.is_sea(i) && wd.height[i] > wd.dials.sea && wd.heat[i] >= wd.set.freeze && wd.water[i] >= RIVER_DEPTH && wd.water_speed(i) >= RIVER_SPEED
}

/// Part i: the simulation's rivers against the land generator's drainage, after three years
/// (two of spin-up and one more).
pub fn verify_i(base: &dyn Fn() -> Options, mism: &mut u32) {
    let mut wd = new_world(base());
    let spy = wd.steps_per_year();
    wd.run(spy);
    let hint = fickle_core::gen::river_hints(&wd);
    let (w, h) = (wd.w, wd.h);
    let near = |i: usize| {
        let (x, y) = ((i % w) as isize, (i / w) as isize);
        for dy in -1..=1 {
            for dx in -1..=1 {
                let (nx, ny) = (x + dx, y + dy);
                if nx >= 0 && ny >= 0 && nx < w as isize && ny < h as isize && hint[ny as usize * w + nx as usize] {
                    return true;
                }
            }
        }
        false
    };
    let land_ok = |i: usize| !wd.is_sea(i) && wd.height[i] > wd.dials.sea;
    println!("i. Rivers against the land's drainage, day {} (river cell: land, unfrozen, standing water at least {} m deep leaving at {} m a day or more)", 3 * 360, RIVER_DEPTH, RIVER_SPEED);
    for (d, v) in [(0.02f32, 100.0f32), (0.05, 200.0), (0.1, 500.0), (0.05, 0.0)] {
        let rv: Vec<usize> = (0..w * h).filter(|&i| land_ok(i) && wd.heat[i] >= wd.set.freeze && wd.water[i] >= d && wd.water_speed(i) >= v).collect();
        let on = rv.iter().filter(|&&i| hint[i]).count();
        let nb = rv.iter().filter(|&&i| near(i)).count();
        let share = nb as f64 / rv.len().max(1) as f64;
        let main = d == RIVER_DEPTH && v == RIVER_SPEED;
        let ok = share >= 0.75;
        if main && !ok {
            *mism += 1;
        }
        println!(
            "  {} depth >= {} m, speed >= {} m/day: {} cells, {:.0}% on a hint cell, {:.0}% on or next to one (want at least 75%)",
            if !main { "        " } else if ok { "PASS    " } else { "MISMATCH" },
            d,
            v,
            rv.len(),
            100.0 * on as f64 / rv.len().max(1) as f64,
            share * 100.0
        );
    }
    let land = (0..w * h).filter(|&i| land_ok(i)).count();
    let hinted = (0..w * h).filter(|&i| hint[i] && land_ok(i)).count();
    let near_land = (0..w * h).filter(|&i| land_ok(i) && near(i)).count();
    println!("  for scale: {} land cells, {} carry a river hint ({:.0}%), {:.0}% of land is on or next to one", land, hinted, 100.0 * hinted as f64 / land.max(1) as f64, 100.0 * near_land as f64 / land.max(1) as f64);
}

/// Fresh water: share of land cells under unfrozen standing water deeper than
/// `observe::WATER_CELL`, the count of such patches (8-connected) of one and of two cells, and
/// the number of land cells.
pub fn ponds(wd: &World) -> (f64, usize, usize, usize) {
    let (w, h) = (wd.w, wd.h);
    let n = w * h;
    let land = |i: usize| !wd.is_sea(i) && wd.height[i] > wd.dials.sea;
    let wet = |i: usize| land(i) && wd.water[i] > observe::WATER_CELL && wd.heat[i] >= wd.set.freeze;
    let nl = (0..n).filter(|&i| land(i)).count();
    let nw = (0..n).filter(|&i| wet(i)).count();
    let mut seen = vec![false; n];
    let (mut one, mut two) = (0usize, 0usize);
    let mut stack = Vec::new();
    for s0 in 0..n {
        if seen[s0] || !wet(s0) {
            continue;
        }
        seen[s0] = true;
        stack.push(s0);
        let mut size = 0;
        while let Some(i) = stack.pop() {
            size += 1;
            let (x, y) = ((i % w) as isize, (i / w) as isize);
            for dy in -1..=1 {
                for dx in -1..=1 {
                    let (xx, yy) = (x + dx, y + dy);
                    if xx < 0 || yy < 0 || xx >= w as isize || yy >= h as isize {
                        continue;
                    }
                    let j = yy as usize * w + xx as usize;
                    if !seen[j] && wet(j) {
                        seen[j] = true;
                        stack.push(j);
                    }
                }
            }
        }
        if size == 1 {
            one += 1;
        } else if size == 2 {
            two += 1;
        }
    }
    (nw as f64 / nl.max(1) as f64, one, two, nl)
}

/// Part j: the map keeps the land's drainage.
pub fn verify_j(base: &dyn Fn() -> Options, mism: &mut u32) {
    use fickle_core::gen::{drain_heights, footprint, land_for, pit_share, shape_of, REF_WIDTH_M};
    let args: Vec<String> = std::env::args().collect();
    let seeds: Vec<u64> = crate::arg(&args, "--j-seeds", "3,9,14,21".to_string()).split(',').map(|v| v.parse().unwrap()).collect();
    let b = base();
    let s = &b.set;
    let sea = b.dials.sea;
    println!("j. Drainage of the map (seeds 3, 9, 14, 21)");
    println!("  pits: land cells with no lower neighbour among 8, not on a lake hint (want under 1%); mean land height change from plain averaging (want under 3%)");
    for wcells in [128usize, 256, 512] {
        let hcells = wcells * 5 / 8;
        let cell_m = REF_WIDTH_M / wcells as f32;
        for &seed in &seeds {
            let t = land_for(seed, &shape_of(s));
            let f = footprint(&t, wcells, hcells);
            let z = drain_heights(&f, wcells, hcells, sea, s.drain_slope * cell_m, s.lake_keep);
            let (p0, l0) = pit_share(&f.height, &f, wcells, hcells, sea, s.lake_keep);
            let (p1, l1) = pit_share(&z, &f, wcells, hcells, sea, s.lake_keep);
            let (mut m0, mut m1, mut k) = (0.0f64, 0.0f64, 0.0f64);
            for i in 0..wcells * hcells {
                if f.height[i] > sea {
                    m0 += (f.height[i] - sea) as f64;
                    m1 += (z[i] - sea).max(0.0) as f64;
                    k += 1.0;
                }
            }
            let dm = (m1 - m0) / m0.max(1e-9);
            let pit = p1 as f64 / l1.max(1) as f64;
            let ok = pit < 0.01 && dm.abs() < 0.03;
            if !ok {
                *mism += 1;
            }
            println!(
                "  {} {}x{} seed {:>2}: pits {:.2}% -> {:.2}% of land ({} -> {}), mean land height {:.1} -> {:.1} m ({:+.2}%)",
                if ok { "PASS    " } else { "MISMATCH" },
                wcells,
                hcells,
                seed,
                100.0 * p0 as f64 / l0.max(1) as f64,
                pit * 100.0,
                p0,
                p1,
                m0 / k.max(1.0),
                m1 / k.max(1.0),
                dm * 100.0
            );
        }
    }
    if std::env::args().any(|a| a == "--j-static") {
        return;
    }
    println!("  year 40, mid-summer, 256x160: land under standing fresh water (want 2% to 8%); ponds of 1 and 2 cells per 1000 land cells, plain means against kept drainage (want a fall of at least 3 times)");
    for &seed in &seeds {
        let mut res = Vec::new();
        for fit in [if args.iter().any(|a| a == "--j-after") { 1.0f32 } else { 0.0 }, 1.0] {
            let mut o = base().sized(256);
            o.seed = seed;
            o.set.drain_fit = fit;
            let mut wd = new_world(o);
            wd.run(40 * wd.steps_per_year());
            wd.run(wd.steps_for_days(90.0));
            res.push(ponds(&wd));
        }
        let small = |r: &(f64, usize, usize, usize)| (r.1 + r.2) as f64 * 1000.0 / r.3.max(1) as f64;
        let (a, b2) = (small(&res[0]), small(&res[1]));
        let fresh = res[1].0;
        let ok = fresh >= 0.02 && fresh <= 0.08 && (a >= 3.0 * b2);
        if !ok {
            *mism += 1;
        }
        println!(
            "  {} seed {:>2}: fresh water {:.1}% -> {:.1}% of land; ponds per 1000 land cells {:.1} (1-cell {}, 2-cell {}) -> {:.1} (1-cell {}, 2-cell {}), fall {:.1} times",
            if ok { "PASS    " } else { "MISMATCH" },
            seed,
            res[0].0 * 100.0,
            fresh * 100.0,
            a,
            res[0].1,
            res[0].2,
            b2,
            res[1].1,
            res[1].2,
            a / b2.max(1e-9)
        );
    }
}

/// A fingerprint of every per-cell field, the books' pools, the wind, the ocean and the plant table:
/// any change to a result shows here. Used to prove a speed change leaves the world bit for bit alone.
pub fn fingerprint_all(wd: &World) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    let mut eat = |v: u64| {
        h ^= v;
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    };
    for v in [&wd.height, &wd.water, &wd.heat, &wd.moist, &wd.nutr, &wd.diss, &wd.gw, &wd.gdiss, &wd.bed, &wd.vapor, &wd.rain, &wd.lat, &wd.bio, &wd.burn, &wd.char] {
        for x in v.iter() {
            eat(x.to_bits() as u64);
        }
    }
    for x in wd.plant.iter() {
        eat(*x as u64);
    }
    for x in wd.mat.iter() {
        eat(*x as u64);
    }
    for x in wd.fires.iter() {
        eat(*x as u64);
    }
    for p in wd.book.pool.iter() {
        eat(p.to_bits());
    }
    eat(wd.species.len() as u64);
    eat(wd.tick);
    eat(wd.sea_t.to_bits() as u64);
    eat(wd.wind.0.to_bits() as u64);
    eat(wd.wind.1.to_bits() as u64);
    eat(wd.ledger.burnt);
    eat(wd.ledger.mutations);
    h
}

/// `fickle fp [--days N] [--threads N]`: for seeds 3 and 21 at 128 and 256 cells across, the land's
/// fingerprint, the world's after it is made, and after N more days (default 720), with timings.
pub fn fp(args: &[String]) {
    use fickle_core::world::{PROF, PROF_NAMES};
    use std::sync::atomic::Ordering::Relaxed;
    let days: u64 = crate::arg(args, "--days", 720);
    let seeds: Vec<u64> = crate::arg(args, "--seeds", String::from("3,21")).split(',').filter_map(|s| s.parse().ok()).collect();
    let cells: Vec<usize> = crate::arg(args, "--sizes", String::from("128,256")).split(',').filter_map(|s| s.parse().ok()).collect();
    for &seed in &seeds {
        let o = Options { seed, ..crate::base(args) };
        use fickle_core::terrain::{LAND_PROF, LAND_PROF_NAMES};
        for p in LAND_PROF.iter() {
            p.store(0, Relaxed);
        }
        let t0 = std::time::Instant::now();
        let land = fickle_core::gen::land_for(seed, &fickle_core::gen::shape_of(&o.set));
        let land_s = t0.elapsed().as_secs_f64();
        let parts: Vec<String> = (0..7).map(|k| format!("{} {:.2}", LAND_PROF_NAMES[k], LAND_PROF[k].load(Relaxed) as f64 / 1e9)).collect();
        println!("seed {:>3} land {:016x} built in {:.2}s ({})", seed, land.fingerprint(), land_s, parts.join(", "));
        for &c in &cells {
            let o = Options { seed, ..crate::base(args).sized(c) };
            let t0 = std::time::Instant::now();
            let mut wd = new_world(o);
            let make_s = t0.elapsed().as_secs_f64();
            let made = fingerprint_all(&wd);
            for k in 0..16 {
                PROF[k].store(0, Relaxed);
            }
            let t0 = std::time::Instant::now();
            wd.run(days * wd.steps_per_year() / 360);
            let secs = t0.elapsed().as_secs_f64();
            let parts: Vec<String> = (0..16)
                .filter(|&k| !PROF_NAMES[k].is_empty())
                .map(|k| format!("{} {:.3}", PROF_NAMES[k], PROF[k].swap(0, Relaxed) as f64 / 1e6 / days as f64))
                .collect();
            println!(
                "seed {:>3} {:>4}x{:<4} made {:016x} ({:.2}s warm-up and set-up)  +{}d {:016x}  {:.3} ms/day",
                seed, wd.w, wd.h, made, make_s, days, fingerprint_all(&wd), secs * 1e3 / days as f64
            );
            println!("    ms/day by phase: {}", parts.join(", "));
        }
    }
}

/// `fickle land2km [--seeds 3,21]`: build the land on the 1 km grid and on a 2 km grid over the
/// same extent (one thread each, timed), and compare the maps they give at 96, 128 and 256 cells
/// across: share of cells whose land or sea differs, mean height difference, materials.
pub fn land2km(args: &[String]) {
    use fickle_core::gen::{footprint, shape_of};
    use fickle_core::terrain::{TerrainBuild, GRID_NX, GRID_NY};
    let seeds: Vec<u64> = crate::arg(args, "--seeds", String::from("3,21")).split(',').filter_map(|s| s.parse().ok()).collect();
    let sh = shape_of(&crate::settings_of(args));
    for &seed in &seeds {
        let mut lands = Vec::new();
        for k in [1usize, 2] {
            let t0 = std::time::Instant::now();
            let mut b = TerrainBuild::sized(seed, &sh, GRID_NX / k, GRID_NY / k);
            b.step(f32::INFINITY);
            let t = b.take().unwrap();
            println!("seed {:>3} {} km grid ({}x{}): built in {:.2}s on one thread", seed, k, GRID_NX / k, GRID_NY / k, t0.elapsed().as_secs_f64());
            lands.push(t);
        }
        for w in [96usize, 128, 256] {
            let h = w * 5 / 8;
            let (a, b) = (footprint(&lands[0], w, h), footprint(&lands[1], w, h));
            let n = w * h;
            let (mut flip, mut dh, mut dh_land, mut nland, mut mat, mut lake) = (0usize, 0.0f64, 0.0f64, 0usize, 0usize, 0.0f64);
            let (mut land_a, mut land_b) = (0usize, 0usize);
            for i in 0..n {
                let (la, lb) = (a.height[i] > 0.0, b.height[i] > 0.0);
                land_a += la as usize;
                land_b += lb as usize;
                if la != lb {
                    flip += 1;
                }
                let d = (a.height[i] - b.height[i]).abs() as f64;
                dh += d;
                if la || lb {
                    dh_land += d;
                    nland += 1;
                    if a.mat[i] != b.mat[i] {
                        mat += 1;
                    }
                }
                lake += (a.lake[i] - b.lake[i]) as f64;
            }
            println!(
                "  {}x{}: land/sea differs {:.2}% of cells (land {:.1}% vs {:.1}%); mean |height diff| {:.1} m over all cells, {:.1} m over land; material differs on {:.1}% of land; mean lake depth diff {:+.3} m",
                w, h, 100.0 * flip as f64 / n as f64, 100.0 * land_a as f64 / n as f64, 100.0 * land_b as f64 / n as f64, dh / n as f64, dh_land / nland.max(1) as f64, 100.0 * mat as f64 / nland.max(1) as f64, lake / n as f64
            );
        }
    }
}

/// `fickle periods [--years N] [--cells W] [--seed S]`: the same world with water, air and life on
/// different periods. For each, ms per day (one thread, by phase) and the yearly totals of the
/// main flows and stocks over the last ten years, against the first configuration.
pub fn periods(args: &[String]) {
    use engine::*;
    use fickle_core::world::{PROF, PROF_NAMES};
    use std::sync::atomic::Ordering::Relaxed;
    let seed: u64 = crate::arg(args, "--seed", 21);
    let years: u64 = crate::arg(args, "--years", 30);
    let configs: Vec<(u32, u32, u32)> = crate::arg(args, "--configs", String::from("1/1/4,1/1/7,1/1/8,2/1/4,1/2/4,2/2/8"))
        .split(',')
        .filter_map(|c| {
            let v: Vec<u32> = c.split('/').filter_map(|x| x.parse().ok()).collect();
            if v.len() == 3 { Some((v[0], v[1], v[2])) } else { None }
        })
        .collect();
    let flows = [F_RAIN_LAND, F_EVAP_SEA, F_EVAP_FRESH, F_EVAP_SOIL, F_SOAK, F_SEA_DRAIN, F_DRAIN, F_BASEFLOW, F_SPRING, F_UPTAKE, F_DECAY, F_WEATHER, F_LEACH, F_TO_FLOOR, F_ASH];
    let stocks = [W_STANDING, W_SOIL, W_GROUND, N_SOIL, N_LIVING];
    let mut first: Option<Vec<f64>> = None;
    for &(pw, pa, pl) in &configs {
        let mut o = Options { seed, ..crate::base(args) };
        o.set.period_water = pw as f32;
        o.set.period_air = pa as f32;
        o.set.period_life = pl as f32;
        o.set.threads = 1.0;
        let mut wd = new_world(o);
        for p in PROF.iter() {
            p.store(0, Relaxed);
        }
        let t0 = std::time::Instant::now();
        wd.run(years * wd.steps_per_year());
        let days = (years * 360) as f64;
        let ms = t0.elapsed().as_secs_f64() * 1e3 / days;
        let ph: Vec<String> = (0..16).filter(|&k| !PROF_NAMES[k].is_empty()).map(|k| format!("{} {:.3}", PROF_NAMES[k], PROF[k].load(Relaxed) as f64 / 1e6 / days)).collect();
        let ys = &wd.book.years;
        let last = &ys[ys.len().saturating_sub(10)..];
        let mut vals = Vec::new();
        for &f in &flows {
            vals.push(last.iter().map(|y| y.flow(f)).sum::<f64>() / last.len() as f64);
        }
        for &s in &stocks {
            vals.push(last.iter().map(|y| y.held(s)).sum::<f64>() / last.len() as f64);
        }
        let st = observe::stats(&mut wd);
        vals.push(st.planted as f64);
        vals.push(st.fresh as f64);
        vals.push(wd.ledger.burnt as f64);
        let names: Vec<&str> = flows.iter().map(|&f| FLOWS[f].name).chain(stocks.iter().map(|&s| STOCKS[s].name)).chain(["share of land planted (end)", "fresh water cells (end)", "cells burnt"]).collect();
        println!("periods water {} air {} life {}: {:.3} ms/day on one thread ({})", pw, pa, pl, ms, ph.join(", "));
        let base = first.get_or_insert_with(|| vals.clone()).clone();
        for (k, n) in names.iter().enumerate() {
            let d = if base[k] != 0.0 { (vals[k] - base[k]) / base[k].abs() * 100.0 } else { 0.0 };
            println!("    {:<40} {:>14.6e}  {:+7.2}%", n, vals[k], d);
        }
    }
}
