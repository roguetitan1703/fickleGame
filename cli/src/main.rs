//! Command-line runner: grow worlds with nobody watching, save pictures, and score them against the bars.

use fickle_core::brush::{self, Tool};
use fickle_core::gen::{new_world, Options};
use fickle_core::observe::{self, Stats};
use fickle_core::render::{self, Lens};
use fickle_core::telemetry::{self, Recorder, NAMES, SEASONS};
use fickle_core::settings::{self, Settings};
use fickle_core::world::YEAR_DAYS as YEAR;
use fickle_core::{Dials, World};
use std::io::Write;

mod books;
mod plantcheck;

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

/// Settings from `--set name=value` (repeatable) and `--threads N`.
fn settings_of(args: &[String]) -> Settings {
    let mut st = Settings::default();
    let mut pairs = Vec::new();
    for (k, a) in args.iter().enumerate() {
        if a == "--set" {
            if let Some(v) = args.get(k + 1) {
                pairs.push(v.clone());
            }
        }
    }
    if let Some(t) = args.iter().position(|a| a == "--threads").and_then(|i| args.get(i + 1)) {
        pairs.push(format!("threads={}", t));
    }
    if let Err(e) = st.apply(&pairs) {
        eprintln!("{}", e);
        std::process::exit(2);
    }
    st
}

/// The world options every command shares: `--cells W` (map width in cells at the reference
/// extent; height follows), `--dt DAYS`, `--set`, `--threads` and the dial flags.
fn base(args: &[String]) -> Options {
    let set = settings_of(args);
    let o = Options { dials: dials(args, &set), set, ..Options::default() };
    let o = match args.iter().position(|a| a == "--cells").and_then(|i| args.get(i + 1)).and_then(|v| v.parse::<usize>().ok()) {
        Some(w) => o.sized(w),
        None => o,
    };
    Options { dt_days: arg(args, "--dt", 1.0f32), ..o }
}

fn dials(args: &[String], set: &Settings) -> Dials {
    let d = Dials::from_settings(set);
    Dials { sun: arg(args, "--sun", d.sun), radiation: arg(args, "--radiation", d.radiation), oxygen: arg(args, "--oxygen", d.oxygen), sea: arg(args, "--sea", d.sea), tilt: arg(args, "--tilt", d.tilt) }
}

fn run(args: &[String]) {
    let seed: u64 = arg(args, "--seed", 1);
    let years: u64 = arg(args, "--years", 50);
    let every: u64 = arg(args, "--every", 10);
    let out: String = arg(args, "--out", String::new());
    let t0 = std::time::Instant::now();
    let mut wd = new_world(Options { seed, bare: args.iter().any(|a| a == "--bare"), ..base(args) });
    println!("seed {} made in {:.2}s", seed, t0.elapsed().as_secs_f32());
    println!("{}", line(&observe::stats(&mut wd)));
    // `--snap 0,100,300` saves the natural view and the plant height view at those years into --out.
    let snaps: Vec<u64> = arg(args, "--snap", String::new()).split(',').filter_map(|v| v.parse().ok()).collect();
    let snap = |wd: &mut World, y: u64| {
        if snaps.contains(&y) && !out.is_empty() {
            std::fs::create_dir_all(&out).unwrap();
            for (lens, nm) in [(Lens::Natural, "natural"), (Lens::PlantHeight, "height")] {
                save(wd, lens, &format!("{}/{}-y{}-{}.ppm", out, seed, y, nm));
            }
        }
    };
    snap(&mut wd, 0);
    let t1 = std::time::Instant::now();
    for y in 1..=years {
        wd.run(wd.steps_per_year());
        snap(&mut wd, y);
        if y % every == 0 || y == years {
            println!("{}", line(&observe::stats(&mut wd)));
        }
    }
    let secs = t1.elapsed().as_secs_f32();
    println!("{} years in {:.2}s ({:.0} days per second), fingerprint {:016x}", years, secs, (years * YEAR) as f32 / secs, observe::fingerprint(&wd));
    if !out.is_empty() {
        std::fs::create_dir_all(&out).unwrap();
        let lenses = [(Lens::Natural, "natural"), (Lens::Heat, "heat"), (Lens::Moisture, "moisture"), (Lens::Nutrients, "nutrients"), (Lens::Air, "air"), (Lens::PlantHeight, "height"), (Lens::Kinds, "kinds")];
        if args.iter().any(|a| a == "--seasons") {
            // Mid-summer is day 90 of a year and mid-winter day 270 (a year starts in spring).
            for (days, tag) in [(90.0, "summer"), (180.0, "winter")] {
                let n = wd.steps_for_days(days);
                wd.run(n);
                for (lens, nm) in lenses {
                    save(&mut wd, lens, &format!("{}/{}-{}-{}.ppm", out, seed, tag, nm));
                }
            }
        } else {
            for (lens, nm) in lenses {
                save(&mut wd, lens, &format!("{}/{}-{}.ppm", out, seed, nm));
            }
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
        let mut wd = new_world(Options { seed, ..base(args) });
        let start = observe::stats(&mut wd);
        wd.run(years * wd.steps_per_year());
        let s = observe::stats(&mut wd);
        score(&mut bars, 0, s.fresh >= 60);
        score(&mut bars, 1, s.dry > 0.04 && s.wet > 0.04);
        score(&mut bars, 2, s.regions.len() >= 3);
        score(&mut bars, 3, s.planted > 0.45 && (s.planted - start.planted).abs() < 0.5);
        score(&mut bars, 4, s.new_kinds >= 5);
        score(&mut bars, 5, s.burnt > 20 && (s.burning as f32) < 0.02 * (wd.w * wd.h) as f32);
        score(&mut bars, 7, s.water_err.abs() < 1e-4 && s.nutr_err.abs() < 1e-4);
        tops.push(s.regions.iter().take(3).map(|r| r.0.clone()).collect::<Vec<_>>().join(" / "));

        // Replay.
        if k < 3 {
            let mut a = new_world(Options { seed, ..base(args) });
            let mut b = new_world(Options { seed, ..base(args) });
            let n = 3 * a.steps_per_year();
            a.run(n);
            b.run(n);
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
            let b = base(args);
            let mut thin = new_world(Options { seed, dials: Dials { oxygen: 0.12, ..b.dials.clone() }, ..b });
            let n = 20 * thin.steps_per_year();
            thin.run(n);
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
                    if p != 0 && observe::is_tall(&wd.species[p]) {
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
        wd.run(wd.steps_per_year());
        let (mut any, mut tall) = (0f32, 0f32);
        for y in cy - r..=cy + r {
            for x in cx - r..=cx + r {
                let p = wd.plant[y * w + x] as usize;
                if p != 0 {
                    any += 1.0;
                    if observe::is_tall(&wd.species[p]) {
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


fn csv_num(v: f64) -> String {
    format!("{:.6}", v)
}

/// Watch one world for a long time and write what happened, in numbers and pictures.
fn observe_cmd(args: &[String]) {
    let seed: u64 = arg(args, "--seed", 1);
    let years: u64 = arg(args, "--years", 50);
    let out: String = arg(args, "--out", format!("out/obs-{}", seed));
    std::fs::create_dir_all(&out).unwrap();
    let mut wd = new_world(Options { seed, bare: args.iter().any(|a| a == "--bare"), ..base(args) });
    let spy = wd.steps_per_year();
    let mut rec = Recorder::new(&wd);
    let t0 = std::time::Instant::now();
    let last = years.saturating_sub(1) * spy;
    rec.advance(&mut wd, last);
    let mut pics = Vec::new();
    for (si, nm) in SEASONS.iter().enumerate() {
        let want = last + telemetry::SAMPLE_AT + si as u64 * spy / 4;
        let now = wd.tick;
        rec.advance(&mut wd, want - now);
        for (lens, ln) in [(Lens::Natural, "natural"), (Lens::Heat, "heat")] {
            let p = format!("{}/{}-y{}-{}-{}", out, seed, years, nm, ln);
            save(&mut wd, lens, &format!("{}.ppm", p));
            pics.push(p);
        }
    }
    let rest = years * spy - wd.tick;
    rec.advance(&mut wd, rest);
    rec.finish(&wd);
    // Convert pictures to png at twice the saved size.
    let script = "import sys\nfrom PIL import Image\nimport os\nfor p in sys.argv[1:]:\n    im=Image.open(p+'.ppm')\n    im=im.resize((im.width*2,im.height*2),Image.NEAREST)\n    im.save(p+'.png')\n    os.remove(p+'.ppm')\n";
    let st = std::process::Command::new("python3").arg("-c").arg(script).args(&pics).status();
    if !matches!(st, Ok(s) if s.success()) {
        eprintln!("picture conversion failed");
    }
    let findings = telemetry::diagnose(&rec);

    // Files.
    let mut series = String::from("year,season,tick");
    for n in NAMES {
        series.push_str(&format!(",{}", n));
    }
    series.push('\n');
    let mut areas = String::from("year,season,ax,ay");
    for n in NAMES {
        areas.push_str(&format!(",{}", n));
    }
    areas.push('\n');
    for s in &rec.samples {
        series.push_str(&format!("{},{},{}", s.year + 1, SEASONS[s.season], s.tick));
        for v in s.whole.all() {
            series.push_str(&format!(",{}", csv_num(v)));
        }
        series.push('\n');
        for (a, m) in s.areas.iter().enumerate() {
            areas.push_str(&format!("{},{},{},{}", s.year + 1, SEASONS[s.season], a % telemetry::AX, a / telemetry::AX));
            for v in m.all() {
                areas.push_str(&format!(",{}", csv_num(v)));
            }
            areas.push('\n');
        }
    }
    let mut events = String::from("kind,year,season,area_x,area_y,a,b,text\n");
    for e in &rec.events {
        let (ax, ay) = e.area.map(|a| ((a % telemetry::AX).to_string(), (a / telemetry::AX).to_string())).unwrap_or_default();
        events.push_str(&format!("{},{},{},{},{},{},{},\"{}\"\n", e.kind, e.year, SEASONS[e.season], ax, ay, csv_num(e.a), csv_num(e.b), e.text));
    }
    std::fs::write(format!("{}/series.csv", out), series).unwrap();
    std::fs::write(format!("{}/areas.csv", out), areas).unwrap();
    std::fs::write(format!("{}/events.csv", out), events).unwrap();
    let mut tall = String::from("year,kind,cells,genes\n");
    for (y, k, c, g) in &rec.tallest {
        tall.push_str(&format!("{},{},{},\"{}\"\n", y, k, c, g));
    }
    std::fs::write(format!("{}/tallest.csv", out), tall).unwrap();

    let mut r = format!("# Observatory: seed {}, {} years\n\n## Findings\n\n", seed, years);
    for fd in &findings {
        let nums: Vec<String> = fd.nums.iter().filter(|n| !n.0.contains("_border_") && !n.0.contains("_rows_") && !n.0.starts_with("ratio_")).map(|n| format!("{}={:.4}", n.0, n.1)).collect();
        if fd.text.contains('\n') {
            r.push_str(&format!("- **{}** ({}):\n\n{}\n\n", fd.kind, fd.place, fd.text));
        } else {
            r.push_str(&format!("- **{}** ({}): {} [{}]\n", fd.kind, fd.place, fd.text, nums.join(", ")));
        }
    }
    r.push_str(&format!("\n## Events ({})\n\n", rec.events.len()));
    for e in &rec.events {
        r.push_str(&format!("- year {} {}: {} - {}\n", e.year, SEASONS[e.season], e.kind, e.text));
    }
    r.push_str("\n## Year by year (summer sample)\n\n| year |");
    for n in NAMES {
        r.push_str(&format!(" {} |", n));
    }
    r.push_str("\n|---|");
    for _ in NAMES {
        r.push_str("---|");
    }
    r.push('\n');
    for s in rec.samples.iter().filter(|s| s.season == 1) {
        r.push_str(&format!("| {} |", s.year + 1));
        for v in s.whole.all() {
            r.push_str(&format!(" {:.4} |", v));
        }
        r.push('\n');
    }
    r.push_str("\n## Tallest kind alive (summer sample)\n\n| year | kind | cells | genes |\n|---|---|---|---|\n");
    for (y, k, c, g) in &rec.tallest {
        r.push_str(&format!("| {} | {} | {} | {} |\n", y, k, c, g));
    }
    std::fs::write(format!("{}/report.md", out), &r).unwrap();
    println!("seed {} observed for {} years in {:.1}s into {} ({} findings, {} events, fingerprint {:016x})", seed, years, t0.elapsed().as_secs_f32(), out, findings.len(), rec.events.len(), observe::fingerprint(&wd));
}

struct Case {
    name: String,
    d: Dials,
}

struct CaseResult {
    land: f64,
    heat: f64,
    swing: f64,
    w_ice: f64,
    s_ice: f64,
    fresh: f64,
    dry: f64,
    wet: f64,
    planted: f64,
    tall: f64,
    mass: f64,
    fires_total: f64,
    fires_decade: f64,
    kinds: u32,
    new_kinds: u32,
    books: f64,
    nonfinite: usize,
}

fn run_case(seed: u64, years: u64, d: Dials, args: &[String]) -> CaseResult {
    // Four cases run side by side, so each world gets one thread.
    let mut o = Options { seed, dials: d, ..base(args) };
    o.set.threads = 1.0;
    let mut wd = new_world(o);
    let mut rec = Recorder::new(&wd);
    let n = years * wd.steps_per_year();
    rec.advance(&mut wd, n);
    rec.finish(&wd);
    let st = rec.final_stats.clone().unwrap();
    let ly = |k: usize| *rec.yearly_mean(k).last().unwrap_or(&0.0);
    let fires_total: f64 = rec.yearly_sum(telemetry::M_FIRES).iter().sum();
    CaseResult {
        land: st.land as f64,
        heat: ly(telemetry::M_HEAT),
        swing: rec.swing(telemetry::M_HEAT),
        w_ice: rec.last_season(3).map(|s| s.whole.ice).unwrap_or(0.0),
        s_ice: rec.last_season(1).map(|s| s.whole.ice).unwrap_or(0.0),
        fresh: ly(telemetry::M_FRESH),
        dry: st.dry as f64,
        wet: st.wet as f64,
        planted: ly(telemetry::M_PLANTED),
        tall: ly(telemetry::M_TALL),
        mass: ly(telemetry::M_MASS),
        fires_total,
        fires_decade: fires_total / (years as f64 / 10.0),
        kinds: st.kinds,
        new_kinds: st.new_kinds,
        books: st.water_err.abs().max(st.nutr_err.abs()),
        nonfinite: rec.nonfinite,
    }
}

/// Run each dial extreme from world creation and compare with what was written down beforehand.
fn dials_cmd(args: &[String]) {
    let seed: u64 = arg(args, "--seed", 21);
    let years: u64 = arg(args, "--years", 40);
    let b = base(args).dials;
    let mk = |sun: Option<f32>, rad: Option<f32>, oxy: Option<f32>, sea: Option<f32>, tilt: Option<f32>| Dials {
        sun: sun.unwrap_or(b.sun),
        radiation: rad.unwrap_or(b.radiation),
        oxygen: oxy.unwrap_or(b.oxygen),
        sea: sea.unwrap_or(b.sea),
        tilt: tilt.unwrap_or(b.tilt),
    };
    let n = None;
    let cases: Vec<Case> = vec![
        ("baseline", mk(n, n, n, n, n)),
        ("1 sun 0.5", mk(Some(0.5), n, n, n, n)),
        ("2 sun 1.6", mk(Some(1.6), n, n, n, n)),
        ("3 radiation 2.0", mk(n, Some(2.0), n, n, n)),
        ("4 oxygen 0.0", mk(n, n, Some(0.0), n, n)),
        ("5 oxygen 0.40", mk(n, n, Some(0.40), n, n)),
        ("6 sea -450 m", mk(n, n, n, Some(-450.0), n)),
        ("7 sea +600 m", mk(n, n, n, Some(600.0), n)),
        ("8 tilt 0", mk(n, n, n, n, Some(0.0))),
        ("9 tilt 2", mk(n, n, n, n, Some(2.0))),
        ("10 sun 1.6 oxy 0.40", mk(Some(1.6), n, Some(0.40), n, n)),
        ("11 sun 0.5 tilt 2", mk(Some(0.5), n, n, n, Some(2.0))),
        ("12 sun 1.6 sea +600 m", mk(Some(1.6), n, n, Some(600.0), n)),
        ("13 rad 2.0 sun 1.6", mk(Some(1.6), Some(2.0), n, n, n)),
        ("14 oxy 0.0 sun 1.6", mk(Some(1.6), n, Some(0.0), n, n)),
        ("15 sea -450 m sun 0.5", mk(Some(0.5), n, n, Some(-450.0), n)),
    ]
    .into_iter()
    .map(|(nm, d)| Case { name: nm.to_string(), d })
    .collect();

    let next = std::sync::atomic::AtomicUsize::new(0);
    let results: std::sync::Mutex<Vec<Option<CaseResult>>> = std::sync::Mutex::new((0..cases.len()).map(|_| None).collect());
    std::thread::scope(|sc| {
        for _ in 0..4 {
            sc.spawn(|| loop {
                let k = next.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                if k >= cases.len() {
                    break;
                }
                let r = run_case(seed, years, cases[k].d.clone(), args);
                eprintln!("done: {}", cases[k].name);
                results.lock().unwrap()[k] = Some(r);
            });
        }
    });
    let r: Vec<CaseResult> = results.into_inner().unwrap().into_iter().map(|x| x.unwrap()).collect();

    println!("Dial extremes, seed {}, {} years each from world creation\n", seed, years);
    println!("| case | land % | heat | swing | w.ice | s.ice | fresh | dry % | wet % | planted % | tall % | mass | fires/decade | kinds | new | books % | nonfinite |");
    println!("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|");
    for (c, x) in cases.iter().zip(r.iter()) {
        println!(
            "| {} | {:.1} | {:.2} | {:.2} | {:.0} | {:.0} | {:.1} | {:.1} | {:.1} | {:.1} | {:.2} | {:.0} | {:.1} | {} | {} | {:.4} | {} |",
            c.name, x.land * 100.0, x.heat, x.swing, x.w_ice, x.s_ice, x.fresh, x.dry * 100.0, x.wet * 100.0, x.planted * 100.0, x.tall * 100.0, x.mass, x.fires_decade, x.kinds, x.new_kinds, x.books * 100.0, x.nonfinite
        );
    }
    println!();
    let mut mism = 0;
    let mut say = |label: &str, ok: bool, detail: String| {
        if !ok {
            mism += 1;
        }
        println!("{} {} ({})", if ok { "PASS    " } else { "MISMATCH" }, label, detail);
    };
    let b0 = &r[0];
    let diff = |x: &CaseResult| x.w_ice - x.s_ice;
    // 1
    let c = &r[1];
    say("1 sun 0.5: heat mean lower by at least 10", c.heat <= b0.heat - 10.0, format!("{:.2} vs baseline {:.2}", c.heat, b0.heat));
    say("1 sun 0.5: winter ice at least 3x", c.w_ice >= 3.0 * b0.w_ice, format!("{:.0} vs baseline {:.0}", c.w_ice, b0.w_ice));
    say("1 sun 0.5: planted share lower", c.planted < b0.planted, format!("{:.3} vs {:.3}", c.planted, b0.planted));
    say("1 sun 0.5: tall share lower", c.tall < b0.tall, format!("{:.3} vs {:.3}", c.tall, b0.tall));
    say("1 sun 0.5: fires per decade lower", c.fires_decade < b0.fires_decade, format!("{:.1} vs {:.1}", c.fires_decade, b0.fires_decade));
    // 2
    let c = &r[2];
    say("2 sun 1.6: heat mean higher by at least 10", c.heat >= b0.heat + 10.0, format!("{:.2} vs baseline {:.2}", c.heat, b0.heat));
    say("2 sun 1.6: summer ice under 50 cells", c.s_ice < 50.0, format!("{:.0} vs 50", c.s_ice));
    say("2 sun 1.6: dry share higher", c.dry > b0.dry, format!("{:.3} vs {:.3}", c.dry, b0.dry));
    say("2 sun 1.6: fresh lower", c.fresh < b0.fresh, format!("{:.1} vs {:.1}", c.fresh, b0.fresh));
    say("2 sun 1.6: fires per decade higher", c.fires_decade > b0.fires_decade, format!("{:.1} vs {:.1}", c.fires_decade, b0.fires_decade));
    // 3
    let c = &r[3];
    say("3 radiation 2.0: new kinds at least 5x", c.new_kinds as f64 >= 5.0 * b0.new_kinds as f64, format!("{} vs baseline {}", c.new_kinds, b0.new_kinds));
    say("3 radiation 2.0: plant mass lower by at least 30%", c.mass <= 0.7 * b0.mass, format!("{:.0} vs baseline {:.0}", c.mass, b0.mass));
    // 4
    say("4 oxygen 0.0: fires started exactly 0", r[4].fires_total == 0.0, format!("{:.0} vs 0", r[4].fires_total));
    // 5
    let c = &r[5];
    say("5 oxygen 0.40: fires per decade at least 2x", c.fires_decade >= 2.0 * b0.fires_decade, format!("{:.1} vs baseline {:.1}", c.fires_decade, b0.fires_decade));
    say("5 oxygen 0.40: tall share lower", c.tall < b0.tall, format!("{:.3} vs {:.3}", c.tall, b0.tall));
    // 6
    let c = &r[6];
    say("6 sea -450 m: land share higher by at least 15 points", c.land >= b0.land + 0.15, format!("{:.3} vs baseline {:.3}", c.land, b0.land));
    say("6 sea -450 m: dry share higher", c.dry > b0.dry, format!("{:.3} vs {:.3}", c.dry, b0.dry));
    // 7
    let c = &r[7];
    say("7 sea +600 m: land share lower by at least 15 points", c.land <= b0.land - 0.15, format!("{:.3} vs baseline {:.3}", c.land, b0.land));
    say("7 sea +600 m: wet share higher", c.wet > b0.wet, format!("{:.3} vs {:.3}", c.wet, b0.wet));
    // 8
    let c = &r[8];
    say("8 tilt 0: yearly heat swing under 1 degree", c.swing < 1.0, format!("{:.2} vs 1", c.swing));
    say("8 tilt 0: (winter ice - summer ice) under 10% of baseline's", diff(c) < 0.1 * diff(b0), format!("{:.0} vs 10% of {:.0}", diff(c), diff(b0)));
    // 9
    let c = &r[9];
    say("9 tilt 2: heat swing between 1.6x and 2.4x baseline", c.swing >= 1.6 * b0.swing && c.swing <= 2.4 * b0.swing, format!("{:.2} vs baseline {:.2} (ratio {:.2})", c.swing, b0.swing, c.swing / b0.swing.max(1e-9)));
    say("9 tilt 2: (winter ice - summer ice) higher", diff(c) > diff(b0), format!("{:.0} vs {:.0}", diff(c), diff(b0)));
    // 10
    let c = &r[10];
    say("10 sun 1.6 + oxy 0.40: fires per decade higher than case 2", c.fires_decade > r[2].fires_decade, format!("{:.1} vs {:.1}", c.fires_decade, r[2].fires_decade));
    say("10 sun 1.6 + oxy 0.40: fires per decade higher than case 5", c.fires_decade > r[5].fires_decade, format!("{:.1} vs {:.1}", c.fires_decade, r[5].fires_decade));
    let (mi, mv) = r.iter().enumerate().fold((0, f64::MAX), |a, (i, x)| if x.tall < a.1 { (i, x.tall) } else { a });
    say("10 sun 1.6 + oxy 0.40: tall share the lowest of all cases", mi == 10, format!("{:.3} vs lowest overall {:.3} ({})", c.tall, mv, cases[mi].name));
    // 11
    let c = &r[11];
    let (mi, mv) = r.iter().enumerate().fold((0, -1.0f64), |a, (i, x)| if x.w_ice > a.1 { (i, x.w_ice) } else { a });
    say("11 sun 0.5 + tilt 2: winter ice the highest of all cases", mi == 11, format!("{:.0} vs highest overall {:.0} ({})", c.w_ice, mv, cases[mi].name));
    say("11 sun 0.5 + tilt 2: planted share lower than case 1", c.planted < r[1].planted, format!("{:.3} vs {:.3}", c.planted, r[1].planted));
    // 12
    say("12 sun 1.6 + sea +600 m: dry share lower than case 2", r[12].dry < r[2].dry, format!("{:.3} vs {:.3}", r[12].dry, r[2].dry));
    // 13
    let c = &r[13];
    say("13 rad 2.0 + sun 1.6: new kinds at least 5x baseline", c.new_kinds as f64 >= 5.0 * b0.new_kinds as f64, format!("{} vs baseline {}", c.new_kinds, b0.new_kinds));
    say("13 rad 2.0 + sun 1.6: plant mass lower than case 2", c.mass < r[2].mass, format!("{:.0} vs {:.0}", c.mass, r[2].mass));
    say("13 rad 2.0 + sun 1.6: plant mass lower than case 3", c.mass < r[3].mass, format!("{:.0} vs {:.0}", c.mass, r[3].mass));
    // 14
    say("14 oxy 0.0 + sun 1.6: fires exactly 0", r[14].fires_total == 0.0, format!("{:.0} vs 0", r[14].fires_total));
    say("14 oxy 0.0 + sun 1.6: tall share higher than case 2", r[14].tall > r[2].tall, format!("{:.3} vs {:.3}", r[14].tall, r[2].tall));
    // 15
    say("15 sea -450 m + sun 0.5: winter ice higher than case 1", r[15].w_ice > r[1].w_ice, format!("{:.0} vs {:.0}", r[15].w_ice, r[1].w_ice));
    say("15 sea -450 m + sun 0.5: dry share higher than case 1", r[15].dry > r[1].dry, format!("{:.3} vs {:.3}", r[15].dry, r[1].dry));
    // Every case.
    for (c, x) in cases.iter().zip(r.iter()) {
        say(&format!("{}: no NaN or infinite value", c.name), x.nonfinite == 0, format!("{} found", x.nonfinite));
        say(&format!("{}: books error under 0.01%", c.name), x.books < 1e-4, format!("{:.4}%", x.books * 100.0));
    }
    println!("\n{} MISMATCH lines", mism);
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(|s| s.as_str()) {
        Some("run") => run(&args),
        Some("check") => check(&args),
        Some("observe") => observe_cmd(&args),
        Some("dials") => dials_cmd(&args),
        Some("settings") => print!("{}", settings::table_text()),
        Some("budget") => books::budget(&args),
        Some("verify") => books::verify(&args),
        Some("speed") => books::speed(&args),
        Some("plants-check") => plantcheck::check(&args),
        Some("plants-probe") => plantcheck::probe(&args),
        _ => println!("usage (common flags: --seed N, --cells W (map width, same extent), --dt DAYS, --set name=value (repeatable), --threads N, --sun F --radiation F --oxygen F --sea METRES --tilt F):\n  fickle run   [--years N] [--every N] [--out DIR [--seasons] [--snap Y1,Y2,..]] [--bare]\n  fickle check [--worlds N] [--years N]\n  fickle observe [--years N] [--out DIR]\n  fickle dials [--years N]\n  fickle settings\n  fickle budget [--years N] [--stock water|nutrients|heat] [--block N] [--area X,Y]\n  fickle verify [--skip abcde] [--still-years N]\n  fickle speed\n  fickle plants-check [--years N] [--parts abcde] [--seeds 3,9,14,21] [--curve-seed N] [--curve-years N] [--fire-oxygen F] [--fire-lightning F]\n  fickle plants-probe [--years N] [--every N]"),
    }
}
