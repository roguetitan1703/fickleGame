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
}

const MEASURE_NAMES: [&str; 7] = [
    "rain on land (m/yr per m2 of land)",
    "evaporation from sea (m/yr per m2 of sea)",
    "standing fresh water (m3 per km2 of map)",
    "land ice (m3 per km2 of map)",
    "mean land temperature (C)",
    "share of land planted",
    "plant mass (kg per m2 of land)",
];

impl Measures {
    fn all(&self) -> [f64; 7] {
        [self.rain_land, self.evap_sea, self.fresh, self.land_ice, self.land_heat, self.planted, self.mass]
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
            let mut wd = made.clone();
            wd.set.threads = threads as f32;
            let n = years * wd.steps_per_year();
            let t0 = std::time::Instant::now();
            wd.run(n);
            let secs = t0.elapsed().as_secs_f64();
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
