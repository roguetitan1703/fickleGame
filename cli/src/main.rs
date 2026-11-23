//! Command-line runner: grow worlds with nobody watching, save pictures, and score them against the bars.

use fickle_core::brush::{self, Tool};
use fickle_core::gen::{new_world, Options};
use fickle_core::observe::{self, Stats};
use fickle_core::render::{self, Lens};
use fickle_core::world::YEAR;
use fickle_core::{Dials, World};
use std::io::Write;

fn arg<T: std::str::FromStr>(args: &[String], key: &str, default: T) -> T {
    args.iter().position(|a| a == key).and_then(|i| args.get(i + 1)).and_then(|v| v.parse().ok()).unwrap_or(default)
}

fn save(wd: &mut World, lens: Lens, path: &str) {
    const SCALE: usize = 3;
    render::draw_scaled(wd, lens, SCALE);
    let mut out = Vec::with_capacity(wd.w * wd.h * 3 * SCALE * SCALE + 32);
    write!(out, "P6\n{} {}\n255\n", wd.w * SCALE, wd.h * SCALE).unwrap();
    for px in wd.pixels.chunks(4) {
        out.extend_from_slice(&px[..3]);
    }
    std::fs::write(path, out).unwrap();
}

fn line(s: &Stats) -> String {
    let regions: Vec<String> = s.regions.iter().map(|(n, f)| format!("{} {:.0}%", n, f * 100.0)).collect();
    format!(
        "yr {:>5.0} | land {:>2.0}% fresh {:>4} ice {:>4} | dry {:>2.0}% wet {:>2.0}% | planted {:>3.0}% kinds {:>4} (new {:>4}) | burnt {:>6} | books: water {:+.4}% nutrients {:+.4}%\n         regions: {}",
        s.year, s.land * 100.0, s.fresh, s.ice, s.dry * 100.0, s.wet * 100.0, s.planted * 100.0, s.kinds, s.new_kinds, s.burnt, s.water_err * 100.0, s.nutr_err * 100.0, regions.join(", ")
    )
}

fn dials(args: &[String]) -> Dials {
    let d = Dials::default();
    Dials { sun: arg(args, "--sun", d.sun), radiation: arg(args, "--radiation", d.radiation), oxygen: arg(args, "--oxygen", d.oxygen), sea: arg(args, "--sea", d.sea), tilt: arg(args, "--tilt", d.tilt) }
}

fn run(args: &[String]) {
    let seed: u64 = arg(args, "--seed", 1);
    let years: u64 = arg(args, "--years", 50);
    let every: u64 = arg(args, "--every", 10);
    let out: String = arg(args, "--out", String::new());
    let t0 = std::time::Instant::now();
    let mut wd = new_world(Options { seed, dials: dials(args), bare: args.iter().any(|a| a == "--bare"), ..Options::default() });
    println!("seed {} made in {:.2}s", seed, t0.elapsed().as_secs_f32());
    println!("{}", line(&observe::stats(&mut wd)));
    let t1 = std::time::Instant::now();
    for y in 1..=years {
        wd.run(YEAR);
        if y % every == 0 || y == years {
            println!("{}", line(&observe::stats(&mut wd)));
        }
    }
    let secs = t1.elapsed().as_secs_f32();
    println!("{} years in {:.2}s ({:.0} days per second), fingerprint {:016x}", years, secs, (years * YEAR) as f32 / secs, observe::fingerprint(&wd));
    if !out.is_empty() {
        std::fs::create_dir_all(&out).unwrap();
        for (lens, nm) in [(Lens::Natural, "natural"), (Lens::Heat, "heat"), (Lens::Moisture, "moisture"), (Lens::Nutrients, "nutrients"), (Lens::Air, "air"), (Lens::PlantHeight, "height"), (Lens::Kinds, "kinds")] {
            save(&mut wd, lens, &format!("{}/{}-{}.ppm", out, seed, nm));
        }
    }
}

fn score(bars: &mut [Bar], b: usize, ok: bool) {
    bars[b].total += 1;
    if ok {
        bars[b].pass += 1;
    }
}

struct Bar {
    name: &'static str,
    pass: u32,
    total: u32,
    note: String,
}

/// Grow many worlds unattended and score each against the bars for this stage.
fn check(args: &[String]) {
    let worlds: u64 = arg(args, "--worlds", 12);
    let years: u64 = arg(args, "--years", 60);
    let mut bars = vec![
        Bar { name: "Rivers and lakes form with no painting", pass: 0, total: 0, note: String::new() },
        Bar { name: "Both dry and wet land exist", pass: 0, total: 0, note: String::new() },
        Bar { name: "At least three named plant regions", pass: 0, total: 0, note: String::new() },
        Bar { name: "Plants cover the land without dying out or freezing in place", pass: 0, total: 0, note: String::new() },
        Bar { name: "New kinds arise and hold ground", pass: 0, total: 0, note: String::new() },
        Bar { name: "Fires start by themselves and go out again", pass: 0, total: 0, note: String::new() },
        Bar { name: "Burnt ground regrows short first, tall later", pass: 0, total: 0, note: String::new() },
        Bar { name: "The books balance (water and nutrients)", pass: 0, total: 0, note: String::new() },
        Bar { name: "The same code replays to the same world", pass: 0, total: 0, note: String::new() },
        Bar { name: "No fire without oxygen", pass: 0, total: 0, note: String::new() },
    ];
    let mut tops: Vec<String> = Vec::new();
    for k in 0..worlds {
        let seed = 1000 + k * 7919;
        let mut wd = new_world(Options { seed, ..Options::default() });
        let start = observe::stats(&mut wd);
        wd.run(years * YEAR);
        let s = observe::stats(&mut wd);
        score(&mut bars, 0, s.fresh >= 60);
        score(&mut bars, 1, s.dry > 0.04 && s.wet > 0.04);
        score(&mut bars, 2, s.regions.len() >= 3);
        score(&mut bars, 3, s.planted > 0.45 && (s.planted - start.planted).abs() < 0.5);
        score(&mut bars, 4, s.new_kinds >= 5);
        score(&mut bars, 5, s.burnt > 20 && (s.burning as f32) < 0.02 * (wd.w * wd.h) as f32);
        score(&mut bars, 7, s.water_err.abs() < 0.005 && s.nutr_err.abs() < 0.005);
        tops.push(s.regions.iter().take(3).map(|r| r.0.clone()).collect::<Vec<_>>().join(" / "));

        // Replay.
        if k < 3 {
            let mut a = new_world(Options { seed, ..Options::default() });
            let mut b = new_world(Options { seed, ..Options::default() });
            a.run(3 * YEAR);
            b.run(3 * YEAR);
            score(&mut bars, 8, observe::fingerprint(&a) == observe::fingerprint(&b));
        }
        // Burn a patch and watch what comes back.
        if k < 4 {
            let (short, tall) = regrowth(&mut wd);
            bars[6].note = format!("last world: {} years to half short cover, {} to half tall", short, tall);
            score(&mut bars, 6, short > 0 && (tall == 0 || tall > short));
        }
        // The same world with thin air.
        if k < 3 {
            let mut thin = new_world(Options { seed, dials: Dials { oxygen: 0.12, ..Dials::default() }, ..Options::default() });
            thin.run(20 * YEAR);
            score(&mut bars, 9, thin.ledger.burnt == 0);
        }
        eprint!(".");
    }
    eprintln!();
    println!("Report card: {} worlds, {} years each\n", worlds, years);
    for b in &bars {
        let mark = if b.pass == b.total { "PASS" } else if b.pass * 2 >= b.total { "MOST" } else { "FAIL" };
        println!("  [{}] {:<62} {}/{} {}", mark, b.name, b.pass, b.total, b.note);
    }
    let mut distinct = tops.clone();
    distinct.sort();
    distinct.dedup();
    println!("\nHow different the worlds are: {} distinct leading mixes across {} worlds", distinct.len(), worlds);
    for t in distinct.iter().take(8) {
        println!("    {}", t);
    }
}

/// Burn the most planted patch and report how many years until short plants, then tall plants,
/// cover half of it. Zero means it did not happen within the watch.
fn regrowth(wd: &mut World) -> (u32, u32) {
    let (w, h) = (wd.w, wd.h);
    let r = 9usize;
    let mut best = (0usize, 0usize);
    let mut best_tall = 0u32;
    for cy in (r + 2..h - r - 2).step_by(6) {
        for cx in (r + 2..w - r - 2).step_by(6) {
            let mut tall = 0;
            for y in cy - r..=cy + r {
                for x in cx - r..=cx + r {
                    let p = wd.plant[y * w + x] as usize;
                    if p != 0 && wd.species[p].g[3] > 0.6 {
                        tall += 1;
                    }
                }
            }
            if tall > best_tall {
                best_tall = tall;
                best = (cx, cy);
            }
        }
    }
    if best_tall < 80 {
        return (0, 0);
    }
    let (cx, cy) = best;
    brush::apply(wd, Tool::Clear, cx as f32, cy as f32, r as f32, 1.0);
    let cells = ((2 * r + 1) * (2 * r + 1)) as f32;
    let (mut short_at, mut tall_at) = (0u32, 0u32);
    for year in 1..=120u32 {
        wd.run(YEAR);
        let (mut any, mut tall) = (0f32, 0f32);
        for y in cy - r..=cy + r {
            for x in cx - r..=cx + r {
                let p = wd.plant[y * w + x] as usize;
                if p != 0 {
                    any += 1.0;
                    if wd.species[p].g[3] > 0.6 {
                        tall += 1.0;
                    }
                }
            }
        }
        if short_at == 0 && any / cells > 0.5 {
            short_at = year;
        }
        if tall_at == 0 && tall / cells > 0.5 * (best_tall as f32 / cells) {
            tall_at = year;
            break;
        }
    }
    (short_at, tall_at)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(|s| s.as_str()) {
        Some("run") => run(&args),
        Some("check") => check(&args),
        _ => println!("usage:\n  fickle run   [--seed N] [--years N] [--every N] [--out DIR] [--bare] [--sun F] [--radiation F] [--oxygen F] [--sea F] [--tilt F]\n  fickle check [--worlds N] [--years N]"),
    }
}
