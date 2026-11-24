//! `fickle plants-check`: the expectations written for plant bodies (stage 1, plants in real units),
//! measured on unattended worlds. The regions are rules on the climate a cell had over the last
//! years before the reading, never on the plants that grow there.

use fickle_core::gen::{new_world, Options};
use fickle_core::observe::WET_CELL;
use fickle_core::telemetry::{body, tallest, genes_text, Body};
use fickle_core::World;

/// Climate of each cell over the years before a reading: mean temperature (C), rain (m a year),
/// and how far down the water table stood (m), sampled every 10 days.
pub struct Clim {
    pub heat: Vec<f32>,
    pub rain: Vec<f32>,
    pub table: Vec<f32>,
    /// Land more than 200 km from the nearest sea cell (counted in steps of one cell, corners too).
    pub inland: Vec<bool>,
    /// Mean rain on that land, m a year, for each year run (sampled every 10 days).
    pub inland_rain: Vec<f32>,
    /// The last year at spring, summer, autumn and winter (days 0, 90, 180, 270): soil fullness, kind.
    pub quarters: Vec<(Vec<f32>, Vec<u16>)>,
}

/// Run a world to `years`, noting the climate over the last `span` years. Calls `at` with the
/// world every `every` years (and at year 0) if `every` > 0.
pub fn grow(o: Options, years: u64, span: u64, every: u64, mut at: impl FnMut(&World, u64)) -> (World, Clim) {
    let mut wd = new_world(o);
    let n = wd.w * wd.h;
    let spy = wd.steps_per_year();
    let step = wd.steps_for_days(10.0);
    let from = years.saturating_sub(span) * spy;
    // Distance from the sea in cells, by steps to any of the eight neighbours.
    let mut dist = vec![u32::MAX; n];
    let mut queue: std::collections::VecDeque<usize> = (0..n).filter(|&i| wd.is_sea(i)).collect();
    for &i in &queue {
        dist[i] = 0;
    }
    while let Some(i) = queue.pop_front() {
        let (x, y) = ((i % wd.w) as isize, (i / wd.w) as isize);
        for dy in -1..=1isize {
            for dx in -1..=1isize {
                let (nx, ny) = (x + dx, y + dy);
                if nx < 0 || ny < 0 || nx >= wd.w as isize || ny >= wd.h as isize {
                    continue;
                }
                let j = ny as usize * wd.w + nx as usize;
                if dist[j] == u32::MAX {
                    dist[j] = dist[i] + 1;
                    queue.push_back(j);
                }
            }
        }
    }
    let inland: Vec<bool> = (0..n).map(|i| dist[i] != u32::MAX && dist[i] as f32 * wd.cell_m > 200_000.0).collect();
    let ninland = inland.iter().filter(|b| **b).count().max(1) as f32;
    let mut c = Clim { heat: vec![0.0; n], rain: vec![0.0; n], table: vec![0.0; n], inland, inland_rain: vec![0.0; years as usize], quarters: Vec::new() };
    let mut k = 0.0f32;
    if every > 0 {
        at(&wd, 0);
    }
    let last = years.saturating_sub(1) * spy;
    let end = years * spy;
    while wd.tick < end {
        let mut next = (wd.tick + step).min(end);
        if every > 0 {
            let ny = (wd.tick / spy / every + 1) * every * spy;
            next = next.min(ny);
        }
        wd.run(next - wd.tick);
        if wd.tick % step == 0 && wd.tick > 0 {
            let y = ((wd.tick - 1) / spy) as usize;
            if y < c.inland_rain.len() {
                let r: f32 = (0..n).filter(|&i| c.inland[i]).map(|i| wd.rain[i]).sum::<f32>() / ninland;
                c.inland_rain[y] += r * 360.0 / (spy / step) as f32;
            }
        }
        if wd.tick >= last && wd.tick < end && (wd.tick - last) % (spy / 4) == 0 && c.quarters.len() < 4 {
            c.quarters.push((wd.moist.clone(), wd.plant.clone()));
        }
        if wd.tick >= from && wd.tick % step == 0 {
            for i in 0..n {
                c.heat[i] += wd.heat[i];
                c.rain[i] += wd.rain[i];
                c.table[i] += wd.height[i] - wd.table(i);
            }
            k += 1.0;
        }
        if every > 0 && wd.tick % (every * spy) == 0 {
            at(&wd, wd.tick / spy);
        }
    }
    let k = k.max(1.0);
    for i in 0..n {
        c.heat[i] /= k;
        c.rain[i] *= 360.0 / k;
        c.table[i] /= k;
    }
    (wd, c)
}

/// The regions, as rules on climate. Every one also needs land: not sea, standing water under
/// `WET_CELL` at the reading.
pub const REGIONS: [(&str, &str); 6] = [
    ("warm wet lowland", "mean temperature 12 C or more, rain 0.6 m a year or more, under 500 m above sea"),
    ("dry", "rain under 0.25 m a year"),
    ("deep water, low rain", "water table 5 to 20 m down, rain under 0.5 m a year"),
    ("wet", "rain 0.6 m a year or more"),
    ("cold", "mean temperature under 5 C"),
    ("warm wet", "mean temperature 12 C or more, rain 0.6 m a year or more"),
];

pub fn in_region(wd: &World, c: &Clim, r: usize, i: usize) -> bool {
    if wd.is_sea(i) || wd.water[i] >= WET_CELL || wd.is_edge(i) {
        return false;
    }
    let above = wd.height[i] - wd.dials.sea;
    match r {
        0 => c.heat[i] >= 12.0 && c.rain[i] >= 0.6 && above < 500.0,
        1 => c.rain[i] < 0.25,
        2 => c.table[i] >= 5.0 && c.table[i] <= 20.0 && c.rain[i] < 0.5,
        3 => c.rain[i] >= 0.6,
        4 => c.heat[i] < 5.0,
        _ => c.heat[i] >= 12.0 && c.rain[i] >= 0.6,
    }
}

pub fn region_body(wd: &World, c: &Clim, r: usize) -> Body {
    body(wd, |i| in_region(wd, c, r, i))
}

fn row(name: &str, b: &Body) -> String {
    format!(
        "| {} | {} | {} | {:.0} | {:.2} | {:.2} | {:.2} | {:.2} | {:.2e} | {:.2} | {:.2} | {:.3} | {} |",
        name, b.cells, b.planted, b.mass, b.height, b.height_p90, b.roots, b.thick, b.seed, b.wood, b.leaf, b.store, b.kinds
    )
}

const HEAD: &str = "| region | cells | planted | mass (kg/m2 x cells) | height m | p90 height m | roots m | leaf mm | seed kg | wood | leaf area | store kg/m2 | kinds |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|";

fn base(args: &[String], seed: u64, extra: &[(&str, f32)]) -> Options {
    let mut o = Options { seed, ..crate::base(args) };
    if !args.iter().any(|a| a == "--cells") {
        o = o.sized(128);
    }
    for (k, v) in extra {
        o.set.set(k, *v);
        match *k {
            "oxygen" => o.dials.oxygen = *v,
            _ => {}
        }
    }
    o
}

/// One world, printed region by region: `fickle plants-probe --seed N --years Y`.
pub fn probe(args: &[String]) {
    let seed: u64 = crate::arg(args, "--seed", 9);
    let years: u64 = crate::arg(args, "--years", 100);
    let every: u64 = crate::arg(args, "--every", 25);
    let t0 = std::time::Instant::now();
    let (wd, c) = grow(base(args, seed, &[]), years, 20.min(years.max(1)), every, |w, y| {
        let b = body(w, |i| !w.is_sea(i) && w.water[i] < WET_CELL);
        let t = tallest(w).map(|(k, n)| format!("tallest {:.2} m ({} cells)", w.species[k].g[fickle_core::plants::HEIGHT], n)).unwrap_or_default();
        println!("year {:>5}: casts {} takes {} mutations {} (took a stand of their home kind {}, failed for unlike parents {}) land height {:.2} m, p90 {:.2} m, roots {:.2} m, leaf {:.2} mm, seed {:.1e} kg, wood {:.2}, mass {:.0}, planted {}/{}, kinds {}, {}", y, w.ledger.casts, w.ledger.takes, w.ledger.mutations, w.ledger.in_place, w.ledger.crop_fails, b.height, b.height_p90, b.roots, b.thick, b.seed, b.wood, b.mass, b.planted, b.cells, b.kinds, t);
    });
    println!("seed {}, {} years, {:.0}s, map {}x{}\n{}", seed, years, t0.elapsed().as_secs_f32(), wd.w, wd.h, HEAD);
    for r in 0..REGIONS.len() {
        println!("{}", row(REGIONS[r].0, &region_body(&wd, &c, r)));
    }
    for r in 0..REGIONS.len() {
        let cells: Vec<usize> = (0..wd.w * wd.h).filter(|&i| in_region(&wd, &c, r, i)).collect();
        let k = cells.len().max(1) as f32;
        let m: f32 = cells.iter().map(|&i| wd.moist[i]).sum::<f32>() / k;
        let d: f32 = cells.iter().map(|&i| wd.dry[i]).sum::<f32>() / k;
        let t: f32 = cells.iter().map(|&i| c.table[i]).sum::<f32>() / k;
        println!("{}: soil {:.2} full now, driest lately {:.2}, water table {:.1} m down", REGIONS[r].0, m, d, t);
    }
    let land: Vec<usize> = (0..wd.w * wd.h).filter(|&i| !wd.is_sea(i) && wd.water[i] < WET_CELL && !wd.is_edge(i)).collect();
    for (nm, f) in [("rain m/yr", &c.rain), ("heat C", &c.heat), ("table depth m", &c.table)] {
        let mut v: Vec<f32> = land.iter().map(|&i| f[i]).collect();
        v.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let q = |x: f32| v[((v.len() - 1) as f32 * x) as usize];
        println!("land {} quantiles 10/25/50/75/90: {:.2} {:.2} {:.2} {:.2} {:.2}", nm, q(0.1), q(0.25), q(0.5), q(0.75), q(0.9));
    }
    if let Some((k, n)) = tallest(&wd) {
        println!("tallest kind alive: #{} on {} cells: {}", k, n, genes_text(&wd.species[k]));
    }
    let tall = body(&wd, |i| wd.plant[i] != 0 && fickle_core::observe::is_tall(&wd.species[wd.plant[i] as usize]));
    println!("kinds 5 m or taller: {} cells, mass-weighted wood share {:.3}, burnt cells since year 0: {}", tall.planted, tall.wood, wd.ledger.burnt);
    clusters(&wd);
    extras(&wd, &c);
}

/// The fix pass's extra readings: cold high ground, soil under tall stands by quarter, inland rain.
pub fn extras(wd: &World, c: &Clim) {
    let n = wd.w * wd.h;
    let land = |i: usize| !wd.is_sea(i) && wd.water[i] < WET_CELL && !wd.is_edge(i);
    let nland = (0..n).filter(|&i| land(i)).count().max(1);
    let planted = (0..n).filter(|&i| land(i) && wd.plant[i] != 0).count();
    println!("planted share of all land at the end: {:.3} ({} of {})", planted as f32 / nland as f32, planted, nland);
    // Cold high ground: over 1500 m above sea, mean temperature under 0 C over the last 20 years.
    let cold: Vec<usize> = (0..n).filter(|&i| land(i) && wd.height[i] - wd.dials.sea > 1500.0 && c.heat[i] < 0.0).collect();
    if c.quarters.len() == 4 {
        let winter = &c.quarters[3].1;
        let pw = cold.iter().filter(|&&i| winter[i] != 0).count();
        println!("cold high ground (over 1500 m, mean under 0 C): {} cells, planted in mid-winter of the last year {} ({:.3})", cold.len(), pw, pw as f32 / cold.len().max(1) as f32);
        let names = ["spring", "summer", "autumn", "winter"];
        let dry_land = |i: usize| land(i) && c.rain[i] < 0.25;
        let mut best = (f32::MAX, 0usize);
        for (q, (moist, plant)) in c.quarters.iter().enumerate() {
            let mean_land: f32 = (0..n).filter(|&i| land(i)).map(|i| moist[i]).sum::<f32>() / nland as f32;
            let tall_all: Vec<usize> = (0..n).filter(|&i| land(i) && plant[i] != 0 && wd.species[plant[i] as usize].g[fickle_core::plants::HEIGHT] >= 5.0).collect();
            let tall_dry: Vec<usize> = tall_all.iter().cloned().filter(|&i| dry_land(i)).collect();
            let m = |v: &Vec<usize>| v.iter().map(|&i| moist[i]).sum::<f32>() / v.len().max(1) as f32;
            println!("  {} of the last year: land soil {:.3} full; under stands 5 m or taller {:.3} ({} cells), of those on dry land {:.3} ({} cells)", names[q], mean_land, m(&tall_all), tall_all.len(), m(&tall_dry), tall_dry.len());
            if mean_land < best.0 {
                best = (mean_land, q);
            }
        }
        println!("  driest quarter by land soil: {}", names[best.1]);
    }
    let cb = body(wd, |i| cold.contains(&i));
    println!("cold high ground at the end: p90 height {:.2} m, mean {:.2} m, {} planted of {}", cb.height_p90, cb.height, cb.planted, cb.cells);
    let ni = c.inland.iter().filter(|b| **b).count();
    let r = &c.inland_rain;
    if r.len() >= 5 {
        println!("rain on land more than 200 km from the sea ({} cells): year 5 {:.3} m, year {} {:.3} m", ni, r[4], r.len(), r[r.len() - 1]);
    }
}

/// Kinds alive grouped greedily (largest first): a kind joins the first group whose founding kind is
/// within 10% on every size gene and within one `gene_step` on every share gene.
pub fn clusters(wd: &World) {
    let mut cells = vec![0u32; wd.species.len()];
    for &p in &wd.plant {
        cells[p as usize] += 1;
    }
    let mut alive: Vec<usize> = (1..wd.species.len()).filter(|&k| cells[k] > 0).collect();
    alive.sort_by(|a, b| cells[*b].cmp(&cells[*a]).then(a.cmp(b)));
    let step = wd.set.gene_step;
    let mut heads: Vec<(usize, u32)> = Vec::new();
    for &k in &alive {
        let g = &wd.species[k].g;
        let mut found = false;
        for h in heads.iter_mut() {
            let q = &wd.species[h.0].g;
            let _ = (g, q, step);
            let near = fickle_core::plants::alike(&wd.set, &wd.species[k], &wd.species[h.0], 1.0);
            if near {
                h.1 += cells[k];
                found = true;
                break;
            }
        }
        if !found {
            heads.push((k, cells[k]));
        }
    }
    let total: u32 = alive.iter().map(|&k| cells[k]).sum();
    let big = heads.iter().filter(|h| h.1 as f32 >= 0.01 * total as f32).count();
    let mut sorted: Vec<u32> = heads.iter().map(|h| h.1).collect();
    sorted.sort_unstable_by(|a, b| b.cmp(a));
    let top: u32 = sorted.iter().take(20).sum();
    println!("clusters: {} kinds alive form {} clusters; {} clusters hold at least 1% of planted cells each; the largest 20 hold {:.1}% of planted cells; largest sizes {:?}", alive.len(), heads.len(), big, 100.0 * top as f32 / total.max(1) as f32, &sorted[..sorted.len().min(10)]);
}

struct Res {
    year0_tallest: f32,
    bodies: Vec<Body>,
    tall_wood: f64,
    tall_cells: usize,
}

fn measure(o: Options, years: u64) -> Res {
    let mut y0 = 0.0f32;
    let (wd, c) = grow(o, years, 20, years, |w, y| {
        if y == 0 {
            y0 = tallest(w).map(|(k, _)| w.species[k].g[fickle_core::plants::HEIGHT]).unwrap_or(0.0);
        }
    });
    let bodies = (0..REGIONS.len()).map(|r| region_body(&wd, &c, r)).collect();
    // Wood share of the surviving tall kinds (5 m or more), weighted by mass, over all land.
    let tall = body(&wd, |i| wd.plant[i] != 0 && fickle_core::observe::is_tall(&wd.species[wd.plant[i] as usize]));
    Res { year0_tallest: y0, bodies, tall_wood: tall.wood, tall_cells: tall.planted }
}

/// Run the cases side by side on four threads.
fn run_all(jobs: Vec<(String, Options)>, years: u64) -> Vec<(String, Res)> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let out: std::sync::Mutex<Vec<Option<Res>>> = std::sync::Mutex::new((0..jobs.len()).map(|_| None).collect());
    std::thread::scope(|sc| {
        for _ in 0..4 {
            sc.spawn(|| loop {
                let k = next.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                if k >= jobs.len() {
                    break;
                }
                let mut o = jobs[k].1.clone();
                o.set.threads = 1.0;
                let r = measure(o, years);
                eprintln!("done: {}", jobs[k].0);
                out.lock().unwrap()[k] = Some(r);
            });
        }
    });
    jobs.into_iter().map(|j| j.0).zip(out.into_inner().unwrap().into_iter().map(|r| r.unwrap())).collect()
}

/// The written expectations. `--parts abcde` picks parts, `--years` the reading year (300).
pub fn check(args: &[String]) {
    let years: u64 = crate::arg(args, "--years", 300);
    let parts: String = crate::arg(args, "--parts", "abcde".to_string());
    let seeds: Vec<u64> = crate::arg(args, "--seeds", "3,9,14,21".to_string()).split(',').filter_map(|v| v.parse().ok()).collect();
    let curve_seed: u64 = crate::arg(args, "--curve-seed", 9);
    let curve_years: u64 = crate::arg(args, "--curve-years", 1000);
    // Fire case: richer air and ten times the lightning.
    let fire_oxygen: f32 = crate::arg(args, "--fire-oxygen", 0.30);
    let fire_lightning: f32 = crate::arg(args, "--fire-lightning", 1.5e-7);
    println!("Regions (land only, climate over the 20 years before the reading):");
    for (n, d) in REGIONS {
        println!("  {}: {}", n, d);
    }
    let mut mism = 0;
    let mut say = |ok: bool, t: String| {
        if !ok {
            mism += 1;
        }
        println!("{} {}", if ok { "PASS    " } else { "MISMATCH" }, t);
    };
    let mut jobs: Vec<(String, Options)> = Vec::new();
    for &s in &seeds {
        jobs.push((format!("base {}", s), base(args, s, &[])));
        if parts.contains('b') {
            jobs.push((format!("gravity 19.6 {}", s), base(args, s, &[("gravity", 19.6)])));
            jobs.push((format!("gravity 4.9 {}", s), base(args, s, &[("gravity", 4.9)])));
        }
        if parts.contains('d') {
            jobs.push((format!("fire {}", s), base(args, s, &[("oxygen", fire_oxygen), ("lightning", fire_lightning)])));
        }
    }
    let t0 = std::time::Instant::now();
    let res = run_all(jobs, years);
    eprintln!("cases ran in {:.0}s", t0.elapsed().as_secs_f32());
    let get = |name: &str| res.iter().find(|r| r.0 == name).map(|r| &r.1);
    for &s in &seeds {
        let b = get(&format!("base {}", s)).unwrap();
        println!("\nSeed {}, year {}:\n{}", s, years, HEAD);
        for r in 0..REGIONS.len() {
            println!("{}", row(REGIONS[r].0, &b.bodies[r]));
        }
        for case in ["gravity 19.6", "gravity 4.9", "fire"] {
            if let Some(x) = get(&format!("{} {}", case, s)) {
                println!("{}", row(&format!("{}: warm wet lowland", case), &x.bodies[0]));
                println!("{}", row(&format!("{}: dry", case), &x.bodies[1]));
            }
        }
    }
    println!();
    for &s in &seeds {
        let b = get(&format!("base {}", s)).unwrap();
        if parts.contains('a') {
            say(b.year0_tallest < 1.0, format!("a seed {}: tallest plant at year 0 under 1 m: {:.2} m", s, b.year0_tallest));
            let wl = &b.bodies[0];
            say(wl.height_p90 >= 15.0, format!("a seed {}: warm wet lowland p90 height at year {} at least 15 m: {:.2} m ({} cells, {} planted)", s, years, wl.height_p90, wl.cells, wl.planted));
            let d = &b.bodies[1];
            say(d.height_p90 < 3.0 && d.height < 3.0, format!("a seed {}: dry land height under 3 m: mean {:.2} m, p90 {:.2} m ({} cells, {} planted)", s, d.height, d.height_p90, d.cells, d.planted));
        }
        if parts.contains('b') {
            let base_h = b.bodies[0].height_p90;
            if let Some(x) = get(&format!("gravity 19.6 {}", s)) {
                let h = x.bodies[0].height_p90;
                say(h <= 0.7 * base_h, format!("b seed {}: gravity 19.6 wet-lowland p90 at least 30% lower: {:.2} m against {:.2} m ({:+.0}%)", s, h, base_h, (h / base_h.max(1e-9) - 1.0) * 100.0));
            }
            if let Some(x) = get(&format!("gravity 4.9 {}", s)) {
                let h = x.bodies[0].height_p90;
                say(h >= 1.3 * base_h, format!("b seed {}: gravity 4.9 wet-lowland p90 at least 30% higher: {:.2} m against {:.2} m ({:+.0}%)", s, h, base_h, (h / base_h.max(1e-9) - 1.0) * 100.0));
            }
        }
        if parts.contains('c') {
            let (deep, wet) = (&b.bodies[2], &b.bodies[3]);
            say(deep.roots >= 2.0 * wet.roots && deep.planted > 0, format!("c seed {}: roots where the table is 5-20 m down and rain low at least twice those on wet land: {:.2} m ({} planted) against {:.2} m ({} planted)", s, deep.roots, deep.planted, wet.roots, wet.planted));
        }
        if parts.contains('d') {
            if let Some(x) = get(&format!("fire {}", s)) {
                let ok = x.tall_cells == 0 || x.tall_wood > b.tall_wood;
                let which = if x.tall_cells == 0 { "tall kinds absent with frequent fire".to_string() } else { format!("wood share of tall kinds {:.3} with frequent fire ({} cells) against {:.3} without ({} cells)", x.tall_wood, x.tall_cells, b.tall_wood, b.tall_cells) };
                say(ok, format!("d seed {}: {}", s, which));
            }
        }
        if parts.contains('e') {
            let (dry, cold, ww) = (&b.bodies[1], &b.bodies[4], &b.bodies[5]);
            say(dry.thick > ww.thick || cold.thick > ww.thick, format!("e seed {}: leaf thickness dry {:.3} mm ({} planted), cold {:.3} mm ({} planted), warm wet {:.3} mm ({} planted)", s, dry.thick, dry.planted, cold.thick, cold.planted, ww.thick, ww.planted));
        }
    }
    if parts.contains('a') && curve_years > 0 {
        println!("\nHeight curve, seed {}, every 25 years: warm wet lowland and all land (mass-weighted), climate of the 20 years before each reading", curve_seed);
        println!("| year | lowland p90 m | lowland mean m | land p90 m | land mean m | roots m | leaf mm | seed kg | wood | kinds | tallest m | planted share of land | cells burnt since last row |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|");
        let o = base(args, curve_seed, &[]);
        let mut rows: Vec<(u64, f64)> = Vec::new();
        // The region needs the climate of the years before each reading, so run in 25-year legs.
        let mut wd = new_world(o);
        let spy = wd.steps_per_year();
        let n = wd.w * wd.h;
        let step = wd.steps_for_days(10.0);
        let mut y = 0u64;
        let mut burnt0 = 0u64;
        loop {
            // Climate over the last 20 years of this 25-year leg.
            let mut c = Clim { heat: vec![0.0; n], rain: vec![0.0; n], table: vec![0.0; n], inland: vec![false; n], inland_rain: Vec::new(), quarters: Vec::new() };
            let mut k = 0.0f32;
            if y > 0 {
                let leg_end = y * spy;
                let from = (y - 20) * spy;
                while wd.tick < leg_end {
                    let nx = (wd.tick + step).min(leg_end);
                    wd.run(nx - wd.tick);
                    if wd.tick > from && wd.tick % step == 0 {
                        for i in 0..n {
                            c.heat[i] += wd.heat[i];
                            c.rain[i] += wd.rain[i];
                            c.table[i] += wd.height[i] - wd.table(i);
                        }
                        k += 1.0;
                    }
                }
            } else {
                // Year 0: the climate as the world was made.
                for i in 0..n {
                    c.heat[i] = wd.heat[i];
                    c.rain[i] = wd.rain[i];
                    c.table[i] = wd.height[i] - wd.table(i);
                }
                k = 1.0;
            }
            for i in 0..n {
                c.heat[i] /= k;
                c.rain[i] *= 360.0 / k;
                c.table[i] /= k;
            }
            let wl = region_body(&wd, &c, 0);
            let land = body(&wd, |i| !wd.is_sea(i) && wd.water[i] < WET_CELL);
            let t = tallest(&wd).map(|(k, _)| wd.species[k].g[fickle_core::plants::HEIGHT]).unwrap_or(0.0);
            println!("| {} | {:.2} | {:.2} | {:.2} | {:.2} | {:.2} | {:.2} | {:.1e} | {:.2} | {} | {:.2} | {:.3} | {} |", y, wl.height_p90, wl.height, land.height_p90, land.height, land.roots, land.thick, land.seed, land.wood, land.kinds, t, land.planted as f32 / land.cells.max(1) as f32, wd.ledger.burnt - burnt0);
            burnt0 = wd.ledger.burnt;
            rows.push((y, wl.height_p90));
            if y >= curve_years {
                break;
            }
            y += 25;
        }
        if let Some((k, c)) = tallest(&wd) {
            println!("tallest kind alive at year {}: #{} on {} cells: {}", y, k, c, genes_text(&wd.species[k]));
        }
        let at = |yr: u64| rows.iter().find(|r| r.0 == yr).map(|r| r.1);
        if let (Some(a), Some(b), Some(first)) = (at(curve_years - 200), at(curve_years), at(100)) {
            say((b - a).abs() <= 0.1 * a.max(1e-9), format!("a curve: lowland p90 changes under 10% over the last 200 years: {:.2} m at year {} -> {:.2} m at year {} ({:+.1}%)", a, curve_years - 200, b, curve_years, (b / a.max(1e-9) - 1.0) * 100.0));
            say(b > rows[0].1 * 2.0 && b > first, format!("a curve: rises from the start: {:.2} m at year 0, {:.2} m at year 100, {:.2} m at year {}", rows[0].1, first, b, curve_years));
        }
    }
    println!("\n{} MISMATCH lines", mism);
}
