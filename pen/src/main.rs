//! fickle-pen: one small pen, step 2. Commands: run, trace, twice, batch, remove, meetings.

mod admit;
mod animals;
mod body;
mod boundary;
mod brains;
mod breed;
mod c1;
mod c2;
mod c3;
mod c3b;
mod c3c;
mod c3d;
mod c7;
mod dealt;
mod decisions;
mod e29;
mod diary;
mod evolve;
mod finder;
mod habits;
mod hand;
mod handin;
mod imitate;
mod judge;
mod kit;
mod knower;
mod knower_books;
mod ledger;
mod life;
mod materials;
mod measures;
mod meet;
mod mind;
mod n1;
mod n2;
mod net;
mod replay;
mod report;
mod rng;
mod scripted;
mod season;
mod situations;
mod supply;
mod table;
mod table_fit;
mod things;
mod world;

use std::time::Instant;
use world::*;

struct Args {
    seed: u64,
    days: i64,
    table_b: bool,
    out: String,
    seeds: (u64, u64),
    creature: usize,
    day: i64,
    from_day: i64,
    from: i64,
    to: i64,
    at: i64,
    kind: String,
    years: i64,
    creatures_set: bool,
    settings: Settings,
    /// --minds NAME or a:6,b:6 (docs/BOUNDARY.md); none: every creature has the table mind
    minds: Option<String>,
    /// --acts FILE: keep the act log and write it there
    acts: Option<String>,
}

fn parse(args: &[String]) -> Args {
    let mut a = Args { seed: 1, days: 10, table_b: false, out: "pen/out".into(), seeds: (1, 1), creature: 1, day: 1, from_day: 1, from: 0, to: 1440, at: 20, kind: "rarest".into(), years: 2, creatures_set: false, settings: Settings::default(), minds: None, acts: None };
    let mut i = 0;
    while i < args.len() {
        let v = args.get(i + 1).cloned().unwrap_or_default();
        match args[i].as_str() {
            "--seed" => a.seed = v.parse().unwrap(),
            "--days" => a.days = v.parse().unwrap(),
            "--table" => a.table_b = v == "B",
            "--out" => a.out = v,
            "--seeds" => {
                let (lo, hi) = v.split_once("..").expect("--seeds A..B");
                a.seeds = (lo.parse().unwrap(), hi.parse().unwrap());
            }
            "--creature" => a.creature = v.parse().unwrap(),
            "--day" => a.day = v.parse().unwrap(),
            "--from-day" => a.from_day = v.parse().unwrap(),
            "--from" => a.from = hm(&v),
            "--to" => a.to = hm(&v),
            "--hurt-share" => a.settings.hurt_share = v.parse().unwrap(),
            "--curiosity" => a.settings.curiosity = v.parse().unwrap(),
            "--bushes" => a.settings.bushes = v.parse().unwrap(),
            "--effort" => a.settings.effort = v.parse().unwrap(),
            "--watch-trust" => a.settings.watch_trust = v.parse().unwrap(),
            "--creatures" => {
                a.settings.creatures = v.parse().unwrap();
                a.creatures_set = true;
            }
            "--world" => {
                a.settings.big = v == "big" || v == "a";
                // world A (docs/LOG.md E10): the big pen with the 160-day calendar from year day 0
                if v == "a" {
                    a.settings.cal = world::CAL_A;
                    a.settings.year_start = situations::A_START;
                }
            }
            "--decay" => a.settings.decay = if v == "on" { world::DECAY_A } else { world::DECAY_OLD },
            "--food" => a.settings.food = if v == "rate" { world::FOOD_RATE } else { world::FOOD_OLD },
            // docs/LOG.md E13: the body's reach, and the knower's passing over food another animal is nearer to
            "--reach" => a.settings.reach = if v == "on" { world::REACH_A } else { world::REACH_OLD },
            "--yield" => a.settings.yields = v == "on",
            // docs/LOG.md E15: the finder's look limit, plain readings, tiredness's cost, looks dealt per world
            "--look-limit" => a.settings.look_limit = v.parse().unwrap(),
            "--readings" => a.settings.readings = if v == "plain" { world::READINGS_PLAIN } else { world::READINGS_OLD },
            "--tired" => a.settings.tired = if v == "cost" { world::TIRED_COST } else { world::TIRED_OLD },
            "--looks" => a.settings.looks_dealt = v == "dealt",
            // docs/LOG.md E16: the dead leave their bodies; a change of the world on a day; the run's first year day
            "--dead" => a.settings.dead_body = v == "body",
            "--fat-limit" => a.settings.fat_cap = v.parse().unwrap(),
            "--sizes" => a.settings.sizes_dealt = v == "dealt",
            "--ground" => a.settings.ground_dealt = v == "dealt",
            "--change" => {
                a.settings.change.kind = world::change_kind(&v).unwrap_or_else(|| {
                    eprintln!("--change {}: one of {:?}", v, world::CHANGE_NAMES);
                    std::process::exit(2);
                })
            }
            "--change-at" => a.settings.change.at = v.parse().unwrap(),
            "--start-day" => a.settings.year_start = v.parse().unwrap(),
            "--lazy-rest" => a.settings.lazy_rest = v == "on" || v == "1" || v == "true",
            "--search" => a.settings.search = v.parse().unwrap(),
            // the day of the year the run starts on: 0 the first day of spring, 15 of summer (the default), 22 midsummer
            "--year-start" => a.settings.year_start = v.parse().unwrap(),
            "--years" => a.years = v.parse().unwrap(),
            "--at" => a.at = v.parse().unwrap(),
            "--kind" => a.kind = v,
            "--minds" => a.minds = Some(v),
            "--acts" => a.acts = Some(v),
            _ => {
                eprintln!("unknown flag {}", args[i]);
                std::process::exit(2);
            }
        }
        i += 2;
    }
    // the big pen has 12 creatures unless told otherwise
    if a.settings.big && !a.creatures_set {
        a.settings.creatures = 12;
    }
    a
}

fn hm(s: &str) -> i64 {
    let mut it = s.split(':');
    let h: i64 = it.next().unwrap().parse().unwrap();
    let m: i64 = it.next().map_or(0, |x| x.parse().unwrap());
    h * 60 + m
}

/// A new world with the minds asked for by --minds and the act log if --acts is given.
fn make_world(a: &Args, table_b: bool) -> World {
    let minds = match &a.minds {
        Some(spec) => boundary::parse_minds(spec, a.settings.creatures as usize).unwrap_or_else(|e| {
            eprintln!("{}", e);
            std::process::exit(2);
        }),
        None => vec![],
    };
    let mut w = World::new_with(a.seed, table_b, a.settings, &minds);
    if a.acts.is_some() {
        w.act_log = Some(vec![]);
    }
    w
}

/// Write the act log if --acts was given.
fn write_acts(a: &Args, w: &World) {
    if let (Some(path), Some(rows)) = (&a.acts, &w.act_log) {
        write(path, &boundary::log_text(rows));
    }
}

fn simulate(a: &Args, table_b: bool, trace: Option<TraceCfg>) -> (World, f64) {
    let mut w = make_world(a, table_b);
    w.trace = trace;
    let t0 = Instant::now();
    for _ in 0..(a.days * DAY) {
        w.tick();
    }
    w.finish();
    let el = t0.elapsed().as_secs_f64();
    write_acts(a, &w);
    (w, el)
}

/// Per kind of mind: creatures, alive at the end, decisions, mean minutes per act, mean meter and nanoseconds
/// per decision (boundary minds only).
fn minds_text(w: &World) -> String {
    let mut kinds: std::collections::BTreeMap<&str, (usize, usize, u64, i64, u64, u128)> = std::collections::BTreeMap::new();
    for c in w.creatures.iter() {
        let name = boundary::mind_name(c);
        let lived = match c.death {
            Some((t, _)) => t + 1,
            None => w.tick,
        };
        let e = kinds.entry(name).or_insert((0, 0, 0, 0, 0, 0));
        e.0 += 1;
        e.1 += c.alive as usize;
        e.3 += lived;
        if let Some(b) = c.brain.as_ref() {
            e.2 += b.decisions;
            e.4 += b.meter;
            e.5 += b.ns;
        }
    }
    let mut s = String::new();
    for (name, e) in kinds.iter() {
        if boundary::in_world(name) {
            s.push_str(&format!("mind {}: creatures {}, alive {}\n", name, e.0, e.1));
        } else {
            let d = e.2.max(1) as f64;
            s.push_str(&format!(
                "mind {}: creatures {}, alive {}, decisions {}, mean minutes per act {:.3}, meter per decision {:.2}, ns per decision {:.0}\n",
                name, e.0, e.1, e.2, e.3 as f64 / d, e.4 as f64 / d, e.5 as f64 / d
            ));
        }
    }
    s
}

fn write(path: &str, text: &str) {
    std::fs::write(path, text.as_bytes()).expect("write");
}

// ---------- the body bench (docs/BODY.md section 9) ----------

/// The reference animal: 5.4 kg lean, 6 kg whole, founder set-points.
fn ref_body() -> body::Body {
    body::Body::new(5.4)
}

fn at_rest(temp: f64) -> body::MinuteIn {
    body::MinuteIn { temp, k: 1.0, held: 0.0, wet: false, huddle: 0, effort: 1.0 }
}

/// One minute of the reference animal (a fresh one each time): (kJ a day spent, ml a day lost to heat).
fn one_minute(coat: f64, i: body::MinuteIn) -> (f64, f64) {
    let mut b = ref_body();
    b.coat = coat;
    let o = b.minute(&i);
    (o.spent * 1440.0, o.panted * 1440.0 * 1000.0)
}

struct BenchRow {
    n: u32,
    expect: &'static str,
    got: String,
    pass: bool,
}

fn within(v: f64, lo: f64, hi: f64) -> bool {
    v >= lo && v <= hi
}

/// Run a script of minutes. `plan(minute_of_run) -> (k, air, water_given, food)` is called each minute.
struct Run {
    b: body::Body,
    spent: f64,
    day_spent: Vec<f64>,
    fat_line_day: Option<i64>,
    dead: Option<(i64, &'static str)>,
    start_mass: f64,
}

impl Run {
    fn new(b: body::Body) -> Run {
        let m = b.mass();
        Run { b, spent: 0.0, day_spent: vec![], fat_line_day: None, dead: None, start_mass: m }
    }
    /// Run `days` days; `plan(minute of the day) -> (k, air)`; water is given when `water` is true.
    fn go(&mut self, days: i64, water: bool, d_len: f64, plan: &dyn Fn(i64) -> (f64, f64)) {
        for day in 0..days {
            self.b.new_day(d_len, false);
            let mut today = 0.0;
            for m in 0..1440 {
                let (k, air) = plan(m);
                let o = self.b.minute(&body::MinuteIn { temp: air, k, held: 0.0, wet: false, huddle: 0, effort: 1.0 });
                today += o.spent;
                if water {
                    self.b.dw = 0.0;
                }
                if self.fat_line_day.is_none() && self.b.fat <= self.b.fat_line() {
                    self.fat_line_day = Some(day + 1);
                }
                if self.dead.is_none() {
                    if let Some(c) = o.dead {
                        self.dead = Some((day + 1, c));
                    }
                }
                if self.dead.is_some() {
                    self.day_spent.push(today);
                    self.spent += today;
                    return;
                }
            }
            self.day_spent.push(today);
            self.spent += today;
        }
    }
}

/// The gut kept full of one food for a day (by weight); kJ digested in the day.
fn gut_day(kj_dry: f64, water: f64, hours: f64) -> f64 {
    let mut b = ref_body();
    let mut digested = 0.0;
    for _ in 0..1440 {
        let missing = (b.room() - b.g) * (1.0 - 1e-9);
        if missing > 0.0 {
            // dry matter in kg; its water in L is dm x water / (1 - water)
            b.eat(missing, missing * 1000.0 * kj_dry, missing * water / (1.0 - water), hours * 60.0);
        }
        let o = b.minute(&at_rest(15.0));
        digested += o.digested;
    }
    digested
}

fn bench(out: &str) {
    let mut rows: Vec<BenchRow> = vec![];
    let mut detail = String::new();
    // 1 and 2: rest, dry, no cover, air -20 to 35
    for (n, coat) in [(1u32, 1.0f64), (2, 0.68)] {
        let mut cells = vec![];
        let mut vals: Vec<(i32, f64, f64)> = vec![];
        let mut air = -20;
        while air <= 35 {
            let (kj, ml) = one_minute(coat, at_rest(air as f64));
            vals.push((air, kj, ml));
            cells.push(format!("{}:{:.0} kJ/{:.1} ml", air, kj, ml));
            air += 5;
        }
        detail.push_str(&format!("row {} (coat {}): {}\n", n, coat, cells.join(", ")));
        let v = |a: i32| vals.iter().find(|x| x.0 == a).unwrap();
        if n == 1 {
            let flat = (5..=25).step_by(5).all(|a| (v(a).1 - 1123.0).abs() < 2.0);
            let cold = (v(-20).1 - 1879.0).abs() < 3.0 && (v(-10).1 - 1555.0).abs() < 3.0;
            let water = v(30).2 < 10.0 && v(35).2 > v(30).2;
            rows.push(BenchRow {
                n,
                expect: "1,123 from 5 to 25; 1,879 at -20, 1,555 at -10; heat water under 10 ml at 30, more at 35",
                got: format!("5..25: {:.1}..{:.1}; -20: {:.0}; -10: {:.0}; 30: {:.1} ml; 35: {:.1} ml", v(5).1, v(25).1, v(-20).1, v(-10).1, v(30).2, v(35).2),
                pass: flat && cold && water,
            });
        } else {
            let flat = (-10..=25).step_by(5).all(|a| (v(a).1 - 1123.0).abs() < 2.0);
            let cold = (v(-20).1 - 1278.0).abs() < 3.0;
            let above = v(-15).1 > 1123.0 && (v(-15).1 - 1168.0).abs() < 3.0;
            rows.push(BenchRow { n, expect: "flat down to -13; 1,168 at -15 (above basal); 1,278 at -20", got: format!("-10: {:.1}; -15: {:.0}; -20: {:.0}", v(-10).1, v(-15).1, v(-20).1), pass: flat && cold && above });
        }
    }
    // 3: moving all day, summer coat, air 28
    {
        let mut b = ref_body();
        let mut ml = 0.0;
        for _ in 0..1440 {
            let o = b.minute(&body::MinuteIn { temp: 28.0, k: 3.0, held: 0.0, wet: false, huddle: 0, effort: 1.0 });
            ml += o.panted * 1000.0;
        }
        rows.push(BenchRow { n: 3, expect: "water lost to heat 0.50 to 0.56 L a day", got: format!("{:.3} L", ml / 1000.0), pass: within(ml / 1000.0, 0.50, 0.56) });
    }
    // 4: fast at rest, 15 degrees, water given
    {
        let mut r = Run::new(ref_body());
        r.go(60, true, 960.0, &|_| (1.0, 15.0));
        let (dd, cause) = r.dead.unwrap_or((0, "alive"));
        let lost = (r.start_mass - r.b.mass()) / r.start_mass;
        let fl = r.fat_line_day.unwrap_or(0);
        rows.push(BenchRow {
            n: 4,
            expect: "fat at the line on day 13 to 15; death by starving on day 23 to 29; 40 to 50% of mass lost",
            got: format!("line day {}; death day {} ({}); lost {:.1}% of {:.3} kg", fl, dd, cause, lost * 100.0, r.start_mass),
            pass: within(fl as f64, 13.0, 15.0) && within(dd as f64, 23.0, 29.0) && cause == "hunger" && within(lost, 0.40, 0.50),
        });
    }
    // 5: no water, at rest, 15 degrees, no food
    {
        let mut r = Run::new(ref_body());
        r.go(20, false, 960.0, &|_| (1.0, 15.0));
        let (dd, cause) = r.dead.unwrap_or((0, "alive"));
        rows.push(BenchRow { n: 5, expect: "death by thirst on day 4 to 5", got: format!("day {} ({})", dd, cause), pass: within(dd as f64, 4.0, 5.0) && cause == "thirst" });
    }
    // 6: no water, moving 12 h a day (06:00 to 18:00), 15 degrees
    {
        let mut r = Run::new(ref_body());
        r.go(20, false, 960.0, &|m| (if (360..1080).contains(&m) { 3.0 } else { 1.0 }, 15.0));
        let (dd, cause) = r.dead.unwrap_or((0, "alive"));
        rows.push(BenchRow { n: 6, expect: "death on day 2 to 3", got: format!("day {} ({})", dd, cause), pass: within(dd as f64, 2.0, 3.0) && cause == "thirst" });
    }
    // 7: gut kept full for a day
    {
        let (l, f, k) = (gut_day(11.5, 0.67, 15.0), gut_day(6.6, 0.73, 4.0), gut_day(16.9, 0.10, 8.0));
        rows.push(BenchRow {
            n: 7,
            expect: "leaves 2,750 to 3,050; fruit 5,900 to 6,500; kernels 7,500 to 8,300 kJ digested",
            got: format!("leaves {:.0}; fruit {:.0}; kernels {:.0}", l, f, k),
            pass: within(l, 2750.0, 3050.0) && within(f, 5900.0, 6500.0) && within(k, 7500.0, 8300.0),
        });
    }
    // 8: sizes
    {
        let mut cells = vec![];
        let mut pass = true;
        for (m, bb, cold) in [(0.01f64, 9.3f64, 31.0f64), (6.0, 1123.0, 3.0), (100.0, 9266.0, -32.0)] {
            let b = body::Body::new(0.9 * m);
            // the air at which the body starts to make heat: the warmest air where the heat needed exceeds the activity
            let mut t = 40.0;
            let mut onset = f64::NAN;
            while t > -60.0 {
                let (a, h, _) = b.rates(&at_rest(t));
                if h > a {
                    onset = t;
                    break;
                }
                t -= 0.01;
            }
            cells.push(format!("M_ref {}: basal {:.1}, cold begins {:.1}", m, b.b, onset));
            pass &= (b.b - bb).abs() / bb < 0.01 && (onset - cold).abs() <= 0.5;
        }
        rows.push(BenchRow { n: 8, expect: "basal 9.3, 1,123, 9,266; cold begins near 31, 3, -32", got: cells.join("; "), pass });
    }
    // 9 and 10: winter with no food, 15 days, air 2 swinging 6, winter coat, 6 h moving a day (09:00 to 15:00)
    for (n, share) in [(9u32, 0.25f64), (10, 0.10)] {
        let mut b = ref_body();
        b.coat = 0.68;
        // fat as a share of whole mass: fat kg = share / (1 - share) x lean
        b.fat = share / (1.0 - share) * b.lean * body::FAT_KJ_PER_KG;
        let mut r = Run::new(b);
        r.go(15, true, 480.0, &|m| (if (540..900).contains(&m) { 3.0 } else { 1.0 }, body::air_shape(2.0, 6.0, m as f64)));
        let mean = r.spent / r.day_spent.len().max(1) as f64;
        let alive = r.dead.is_none();
        let fs = r.b.fat_mass_share();
        let ls = r.b.lean_share();
        if n == 9 {
            rows.push(BenchRow {
                n,
                expect: "mean spending 1,700 to 1,850 a day; alive at the end with 14 to 18% fat",
                got: format!("mean {:.0} a day; {} ({}); fat {:.1}% of mass", mean, if alive { "alive" } else { "dead" }, r.dead.map_or("-".to_string(), |d| format!("day {} {}", d.0, d.1)), fs * 100.0),
                pass: within(mean, 1700.0, 1850.0) && alive && within(fs, 0.14, 0.18),
            });
        } else {
            let fl = r.fat_line_day.unwrap_or(0);
            rows.push(BenchRow {
                n,
                expect: "fat under the line by day 9 to 11; alive on day 15, lean 0.65 to 0.80 of full",
                got: format!("line day {}; {} ({}); lean {:.3} of full", fl, if alive { "alive" } else { "dead" }, r.dead.map_or("-".to_string(), |d| format!("day {} {}", d.0, d.1)), ls),
                pass: within(fl as f64, 9.0, 11.0) && alive && within(ls, 0.65, 0.80),
            });
        }
    }
    // 11: the clock over a year, fed to hunger (only the clock runs)
    {
        let mut b = ref_body();
        let mut f_series = vec![];
        let mut i_series = vec![];
        let mut cells = vec![];
        for day in 0..60i64 {
            let (d, shortening) = world::day_length_of(true, day);
            b.new_day(d, shortening);
            f_series.push(b.f_now);
            i_series.push(b.coat);
            let u = ((day + world::YEAR_START) % world::YEAR + 8) % world::YEAR;
            cells.push(format!("d{} u{} D{:.0} f{:.4} I{:.3}", day + 1, u, d, b.f_now, b.coat));
        }
        detail.push_str(&format!("row 11 by day (u = days since midwinter):\n  {}\n", cells.join("\n  ")));
        let u_of = |day: i64| ((day + world::YEAR_START) % world::YEAR + 8) % world::YEAR;
        // quiet days: u from 5 to 45 (after the fall back, before the rise)
        let quiet = (0..60i64).filter(|&d| (5..=45).contains(&u_of(d))).all(|d| (f_series[d as usize] - body::F_LO).abs() < 1e-9);
        let day_of_u = |u: i64| (0..60i64).find(|&d| u_of(d) == u).unwrap();
        let peak = f_series[day_of_u(0) as usize];
        // straight line: equal steps on the rise from u = 46 to u = 60 (= 0 of the next winter)
        let rise: Vec<f64> = (46..60).map(|u| f_series[day_of_u(u) as usize]).chain(std::iter::once(peak)).collect();
        let steps: Vec<f64> = rise.windows(2).map(|w| w[1] - w[0]).collect();
        let straight = steps.iter().all(|s| (s - steps[0]).abs() < 1e-9) && steps[0] > 0.0;
        let back = f_series[day_of_u(5) as usize];
        let (i_mid_summer, i_mid_winter) = (i_series[day_of_u(30) as usize], i_series[day_of_u(0) as usize]);
        rows.push(BenchRow {
            n: 11,
            expect: "f_now 0.11 in spring and summer, straight rise to 0.33 at midwinter, 0.11 within 5 days after; I 1.0 at midsummer, 0.68 at midwinter",
            got: format!("quiet days at 0.11: {}; rise step {:.5} a day, straight {}; peak {:.4}; 5 days after {:.4}; I midsummer {:.3}, midwinter {:.3}", quiet, steps[0], straight, peak, back, i_mid_summer, i_mid_winter),
            pass: quiet && straight && (peak - 0.33).abs() < 0.005 && (back - 0.11).abs() < 1e-9 && (i_mid_summer - 1.0).abs() < 1e-9 && (i_mid_winter - 0.68).abs() < 0.005,
        });
    }
    let mut s = String::from("body bench (docs/BODY.md section 9)\n\n| # | expected | got | result |\n|---|---|---|---|\n");
    for r in rows.iter() {
        s.push_str(&format!("| {} | {} | {} | {} |\n", r.n, r.expect, r.got, if r.pass { "pass" } else { "MISS" }));
    }
    s.push_str(&format!("\n{} of {} pass\n\ndetail:\n{}", rows.iter().filter(|r| r.pass).count(), rows.len(), detail));
    std::fs::create_dir_all(out).expect("out dir");
    write(&format!("{}/bench.txt", out), &s);
    println!("{}", s);
}

fn main() {
    let argv: Vec<String> = std::env::args().collect();
    let cmd = argv.get(1).cloned().unwrap_or_default();
    let mut rest: Vec<String> = argv.iter().skip(2).cloned().collect();
    let mut genome_path: Option<String> = None;
    // --genome FILE (any command): the weights every fresh n1 of this run gets (docs/CANDIDATES.md 23.2); one number
    // per line, as `evolve` writes its gen-NNN.txt
    if let Some(i) = rest.iter().position(|s| s == "--genome") {
        let path = rest.get(i + 1).cloned().unwrap_or_default();
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| {
            eprintln!("--genome {}: {}", path, e);
            std::process::exit(2);
        });
        // the genome belongs to the mind named by --mind / --minds (c3c, n2, else n1)
        let named = rest.iter().position(|s| s == "--mind" || s == "--minds").and_then(|j| rest.get(j + 1)).cloned().unwrap_or_default();
        let w = breed::from_text(&text).and_then(|w| match named.as_str() {
            "c3c" => c3c::set_genome(w),
            "c3d" => c3d::set_genome(w),
            "table" => mind::set_genome(w),
            "net" => net::set_genome(w),
            "n2" => n2::set_genome(w),
            _ => n1::set_genome(w),
        });
        if let Err(e) = w {
            eprintln!("--genome {}: {}", path, e);
            std::process::exit(2);
        }
        rest.drain(i..(i + 2).min(rest.len()));
        genome_path = Some(path);
    }
    // commands that make their own worlds do not honour --minds or --acts: say so instead of ignoring them
    if matches!(cmd.as_str(), "remove" | "replay" | "season-report" | "meetings") && rest.iter().any(|s| s == "--minds" || s == "--acts") {
        eprintln!("the {} command does not honour --minds or --acts", cmd);
        std::process::exit(2);
    }
    match cmd.as_str() {
        "run" => {
            let a = parse(&rest);
            let (w, el) = simulate(&a, a.table_b, None);
            let other = if a.table_b { Some(simulate(&a, false, None).0) } else { None };
            let tests = meet::fixed_tests();
            std::fs::create_dir_all(&a.out).expect("out dir");
            let summary = report::summary_text(&w, a.days, el, other.as_ref(), &tests);
            write(&format!("{}/summary.txt", a.out), &summary);
            write(&format!("{}/diary.txt", a.out), &(w.diary.lines.join("\n") + "\n" + &report::holders_text(&w)));
            write(&format!("{}/budget.txt", a.out), &report::budget_text(&w, a.days));
            write(&format!("{}/settings.txt", a.out), &report::settings_text(&w, a.days));
            println!("{}", summary);
        }
        "trace" => {
            let a = parse(&rest);
            let cfg = TraceCfg { ci: a.creature - 1, day: a.day - 1, from: a.from, to: a.to };
            let (w, _) = simulate(&Args { days: a.day, ..parse(&rest) }, a.table_b, Some(cfg));
            for l in w.trace_lines.iter() {
                println!("{}", l);
            }
        }
        "twice" => {
            let a = parse(&rest);
            let (w1, _) = simulate(&a, a.table_b, None);
            let (w2, _) = simulate(&a, a.table_b, None);
            let (h1, h2) = (w1.state_hash(), w2.state_hash());
            println!("hash 1 {:016x}\nhash 2 {:016x}\nequal {}", h1, h2, h1 == h2);
        }
        "hash" => {
            // one run: the state hash at the end of --days and the wall time of the tick loop
            let a = parse(&rest);
            let (w, el) = simulate(&a, a.table_b, None);
            println!("seed {} days {} hash {:016x} wall {:.3}", a.seed, a.days, w.state_hash(), el);
            if a.minds.is_some() {
                print!("{}", minds_text(&w));
            }
            if w.act_log.is_some() {
                let (rows, dec, worst) = boundary::log_check(&w);
                println!("act log: rows {}; boundary rows {}, boundary decisions {}, largest needs mismatch between rows {:.3e}", w.act_log.as_ref().unwrap().len(), rows, dec, worst);
            }
        }
        "saveload" => {
            // check 6: save every boundary mind at day --at, load it back, run on; against the unbroken run
            let a = parse(&rest);
            let (w1, _) = simulate(&a, a.table_b, None);
            let mut w = make_world(&a, a.table_b);
            for _ in 0..(a.at * DAY) {
                w.tick();
            }
            let mut n = 0;
            let mut bytes = 0;
            let mut living = 0;
            for c in w.creatures.iter_mut() {
                if let Some(b) = c.brain.as_mut() {
                    living += c.alive as usize;
                    let saved = b.mind.save();
                    bytes += saved.len();
                    b.mind = boundary::load_named(b.mind.name(), &saved).expect("load");
                    n += 1;
                }
                // the net mind: weights, store and error means (its inborn entries are the world's, never changed)
                if let Some(m) = c.net.as_mut() {
                    living += c.alive as usize;
                    let saved = m.save();
                    bytes += saved.len();
                    *m = Box::new(net::Net::load(&saved));
                    n += 1;
                }
            }
            for _ in 0..((a.days - a.at) * DAY) {
                w.tick();
            }
            w.finish();
            let (h1, h2) = (w1.state_hash(), w.state_hash());
            println!("seed {} days {}: unbroken {:016x}; saved and loaded {} minds ({} alive, {} bytes) at day {}: {:016x}; equal {}", a.seed, a.days, h1, n, living, bytes, a.at, h2, h1 == h2);
        }
        "body" => {
            let a = parse(&rest);
            bench(&a.out);
        }
        "bench" => {
            // the test situations (docs/TESTS.md section 6)
            situations::bench_command(&situations::parse_args(&rest));
        }
        "t2-alive" => situations::t2_alive_command(&rest),
        "judge" => {
            // judge --mind NAME [--genome FILE] --seeds A..B [--threads N] --out FILE [--lives-out DIR] [--sealed]
            if let Err(e) = judge::judge_command(&rest, genome_path.as_deref()) {
                eprintln!("judge: {}", e);
                std::process::exit(2);
            }
        }
        "supply" => {
            // supply [--seed N] [--days D] [--decay on|off] [--food rate|old] --out FILE: world A with no animals, what grows
            if let Err(e) = supply::supply_command(&rest) {
                eprintln!("supply: {}", e);
                std::process::exit(2);
            }
        }
        "knower-books" => {
            // knower-books [--seed N] [--animals N] [--days D] --out FILE: world A (decay on, food by rate) with knowers,
            // per animal and block of 20 days, and the pen's food books per season
            if let Err(e) = knower_books::command(&rest) {
                eprintln!("knower-books: {}", e);
                std::process::exit(2);
            }
        }
        "dealt" => {
            // dealt --seeds A..B --out FILE: world A's kind factors and ponds per world (docs/LOG.md E19, E20)
            if let Err(e) = dealt::command(&rest) {
                eprintln!("dealt: {}", e);
                std::process::exit(2);
            }
        }
        "admit" => {
            // admit --seeds A..B --animals N --out FILE (review five B7), or admit --tool NAME ...: the scale per world
            if let Err(e) = admit::command(&rest) {
                eprintln!("admit: {}", e);
                std::process::exit(2);
            }
        }
        "table-fit" => {
            // table-fit --seeds A..B --out FILE (docs/LOG.md E27): the table animal's inborn list, set mechanically
            if let Err(e) = table_fit::command(&rest) {
                eprintln!("table-fit: {}", e);
                std::process::exit(2);
            }
        }
        "water-probe" => {
            // water-probe --seeds A..B --inborn FILE --out FILE (docs/LOG.md E29): how far water is and who perceives it
            if let Err(e) = e29::command(&rest) {
                eprintln!("water-probe: {}", e);
                std::process::exit(2);
            }
        }
        "handin-check" => {
            // handin-check --base REV (the re-checks of review six): what a hand-in changed; FAIL lines and a failing exit for
            // what the contract refuses
            if let Err(e) = handin::command(&rest) {
                eprintln!("handin-check: {}", e);
                std::process::exit(2);
            }
        }
        "learn-check" => {
            // learn-check --unchanged FILE --changed FILE (docs/LOG.md third re-check): item 2, version 3, per world
            if let Err(e) = judge::learn_check_command(&rest) {
                eprintln!("learn-check: {}", e);
                std::process::exit(2);
            }
        }
        "bench-check" => situations::selfcheck(),
        "kit-check" => print!("{}", kit::selfcheck()),
        "tuber-dups" => {
            // tuber-dups --seed N --start a|b|c --days D: review finding H1, the table mind in the judged pen; new
            // tufts grown while the old one still exists, and the tubers inside those old tufts
            let (mut seed, mut v, mut days) = (61u64, 0usize, 60i64);
            let mut i = 0;
            while i + 1 < rest.len() {
                match rest[i].as_str() {
                    "--seed" => seed = rest[i + 1].parse().expect("--seed"),
                    "--start" => v = ["a", "b", "c"].iter().position(|s| *s == rest[i + 1]).expect("--start a|b|c"),
                    "--days" => days = rest[i + 1].parse().expect("--days"),
                    f => {
                        eprintln!("unknown flag {}", f);
                        std::process::exit(2);
                    }
                }
                i += 2;
            }
            let r = situations::tuber_dups(v, seed, days);
            println!("seed {} start {} days {}: new tufts grown {}; grown while the old tuft still existed {} (old one on the ground elsewhere {}, held {}, inside something {}); tubers inside those old tufts {}; tubers grown in tufts in all {}; patches whose tuft is off the patch at the end {}; tubers taken in {}; alive at the end {}", seed, ["a", "b", "c"][v], days, r.regrown, r.old_alive.iter().sum::<u64>(), r.old_alive[0], r.old_alive[1], r.old_alive[2], r.tubers_dup, r.tubers_grown, r.off_patch_end, r.tubers_eaten, r.alive_end);
        }
        "life-report" => {
            // life-report --mind NAME [--genome FILE] --seed N --variant a|b|c --out FILE
            if let Err(e) = life::life_report(&rest) {
                eprintln!("life-report: {}", e);
                std::process::exit(2);
            }
        }
        "evolve" => {
            // breed a mind's settings (docs/CANDIDATES.md 23.2)
            let a = evolve::parse_args(&rest);
            if let Err(e) = evolve::evolve(&a) {
                eprintln!("evolve: {}", e);
                std::process::exit(1);
            }
        }
        "imitate" => {
            // copy a teacher into n2's weights (docs/CANDIDATES.md 28.1)
            let a = imitate::parse_args(&rest);
            if let Err(e) = imitate::imitate(&a) {
                eprintln!("imitate: {}", e);
                std::process::exit(1);
            }
        }
        "evolve-check" => {
            // evolve-check [--out DIR] [--threads N]: DIR is made for the check's runs and removed when all pass
            let mut dir = "pen/out/evo/check".to_string();
            let mut threads = 6;
            let mut i = 0;
            while i + 1 < rest.len() {
                match rest[i].as_str() {
                    "--out" => dir = rest[i + 1].clone(),
                    "--threads" => threads = rest[i + 1].parse::<usize>().unwrap().max(1),
                    f => {
                        eprintln!("unknown flag {}", f);
                        std::process::exit(2);
                    }
                }
                i += 2;
            }
            let (text, ok) = evolve::selfcheck(&dir, threads);
            print!("{}", text);
            if !ok {
                std::process::exit(1);
            }
        }
        "evolve-yardstick" => {
            // evolve-yardstick --from DIR --gen G --mind a,b [--threads N] [--genome FILE]: the life scores of named
            // minds over the training lives of generation G of a run (seeds read from DIR/history.txt)
            let (mut dir, mut g, mut minds, mut threads) = (String::new(), 1usize, vec![], 6usize);
            let mut i = 0;
            while i + 1 < rest.len() {
                let v = rest[i + 1].clone();
                match rest[i].as_str() {
                    "--from" => dir = v,
                    "--gen" => g = v.parse().unwrap(),
                    "--mind" => minds = v.split(',').map(|s| s.to_string()).collect(),
                    "--threads" => threads = v.parse::<usize>().unwrap().max(1),
                    f => {
                        eprintln!("unknown flag {}", f);
                        std::process::exit(2);
                    }
                }
                i += 2;
            }
            match evolve::yardstick(&dir, g, &minds, threads) {
                Ok(rows) => {
                    for (m, mean, scores) in rows {
                        let s: Vec<String> = scores.iter().map(|x| format!("{:.4}", x)).collect();
                        println!("{} generation {} lives: mean score {:.6}; lives {}", m, g, mean, s.join(" "));
                    }
                }
                Err(e) => {
                    eprintln!("evolve-yardstick: {}", e);
                    std::process::exit(1);
                }
            }
        }
        "season-report" => {
            let a = parse(&rest);
            season::season_report(&a);
        }
        "replay" => {
            let a = parse(&rest);
            replay::replay(a.seed, a.table_b, a.settings, a.from_day, a.days, &a.out);
        }
        "replay-t2" => {
            // replay-t2 --mind NAME --seed N --start a|b|c [--days D] [--every M] --out FILE: one judged life for the replay page
            if let Err(e) = replay::replay_t2_command(&rest) {
                eprintln!("replay-t2: {}", e);
                std::process::exit(2);
            }
        }
        "batch" => {
            let a = parse(&rest);
            std::fs::create_dir_all(&a.out).expect("out dir");
            let mut lines = String::new();
            let mut alive_tot = 0usize;
            let mut all_tot = 0usize;
            let n_items = diary::ITEMS.len();
            let mut item_seeds = vec![0usize; n_items];
            let mut surprise_seeds: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
            // step 2 totals
            struct Agg {
                seeds: usize,
                holders: usize,
                spans: Vec<i64>,
            }
            let mut groups: std::collections::BTreeMap<String, Agg> = std::collections::BTreeMap::new();
            let (mut caps_ever, mut caps_sum, mut caps_ok, mut caps_creatures, mut caps_seeds_ok) = (0usize, 0usize, 0usize, 0usize, 0usize);
            let (mut early_tot, mut early_creatures) = (0usize, 0usize);
            let (mut kpc_all, mut kpc_np, mut nseeds, mut wall) = (0.0f64, 0.0f64, 0usize, 0.0f64);
            let mut early_list: Vec<String> = vec![];
            let mut cost_sum = 0.0;
            for seed in a.seeds.0..=a.seeds.1 {
                let sa = Args { seed, ..parse(&rest) };
                let (w, el) = simulate(&sa, sa.table_b, None);
                nseeds += 1;
                wall += el;
                let alive = w.creatures.iter().filter(|c| c.death.is_none()).count();
                alive_tot += alive;
                all_tot += w.creatures.len();
                let mut causes: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
                for c in &w.creatures {
                    if let Some((_, cause)) = c.death {
                        *causes.entry(cause).or_default() += 1;
                    }
                }
                let deaths: Vec<String> = causes.iter().map(|(k, v)| format!("{} {}", k, v)).collect();
                let e1 = report::mean_day_cost(&w, sa.days);
                cost_sum += e1;
                let (_, _, ratio) = report::learn_figures(&w, sa.days);
                let ks = report::kinds_of(&w);
                let found = report::found_items(&w);
                let mut names = vec![];
                for i in 0..n_items {
                    if found[i] {
                        item_seeds[i] += 1;
                        names.push(format!("{}", i + 1));
                    }
                }
                for (t, _, _) in ks.surprise.iter() {
                    *surprise_seeds.entry(t.clone()).or_default() += 1;
                }
                // lines 13 to 15
                for (name, g) in report::habit_groups(&w) {
                    let mut ticks: Vec<i64> = g.values().cloned().collect();
                    ticks.sort();
                    let h = g.keys().filter(|&&c| w.creatures[c as usize].alive).count();
                    let e = groups.entry(name).or_insert(Agg { seeds: 0, holders: 0, spans: vec![] });
                    e.seeds += 1;
                    e.holders += h;
                    if ticks.len() >= 3 {
                        e.spans.push(ticks[2] / DAY - ticks[0] / DAY);
                    }
                }
                let cs = report::caps_stats(&w);
                let n = w.creatures.len();
                let ever = cs.iter().filter(|c| c.0 > 0).count();
                let ok = cs.iter().filter(|c| c.1 <= 2).count();
                caps_ever += ever;
                caps_sum += cs.iter().map(|c| c.0).sum::<usize>();
                caps_ok += ok;
                caps_creatures += n;
                if ok * 6 >= 5 * n {
                    caps_seeds_ok += 1;
                }
                let early = report::early_deaths(&w);
                early_tot += early;
                early_creatures += n;
                early_list.push(format!("{}", early));
                let (ka, kn) = report::kinds_per_creature(&w);
                kpc_all += ka;
                kpc_np += kn;
                lines.push_str(&format!(
                    "seed {}: alive {} of {}, deaths [{}], exp1 mean day cost {:.1} kJ, exp3 ratio {:.3}, kinds of habit {}, surprise score {}, expected-list items found [{}], caps {} (creatures with any {}), deaths in first 5 days {}, kinds per creature {:.2} (not plain eating {:.2}), wall {:.1} s\n",
                    seed,
                    alive,
                    w.creatures.len(),
                    if deaths.is_empty() { "none".to_string() } else { deaths.join(", ") },
                    e1,
                    ratio,
                    ks.total,
                    ks.surprise.len(),
                    names.join(" "),
                    cs.iter().map(|c| c.0).sum::<usize>(),
                    ever,
                    early,
                    ka,
                    kn,
                    el
                ));
                eprintln!("seed {} done", seed);
            }
            lines.push_str(&format!("totals: creatures alive {} of {}\n", alive_tot, all_tot));
            lines.push_str(&format!("settings: watch_trust {} creatures {} days {} seeds {}..{}\n", a.settings.watch_trust, a.settings.creatures, a.days, a.seeds.0, a.seeds.1));
            lines.push_str(&format!("1 mean day cost over seeds {:.1} kJ; wall time per seed {:.2} s\n", cost_sum / nseeds.max(1) as f64, wall / nseeds.max(1) as f64));
            lines.push_str("expected-list item, seeds where found:\n");
            for i in 0..n_items {
                if diary::undetected(i) {
                    lines.push_str(&format!("    {} {}: not detected by the program\n", i + 1, diary::ITEMS[i]));
                } else {
                    lines.push_str(&format!("    {} {}: {}\n", i + 1, diary::ITEMS[i], item_seeds[i]));
                }
            }
            lines.push_str("surprise kinds, seeds in which it appeared (most common first):\n");
            let mut sv: Vec<(String, usize)> = surprise_seeds.into_iter().collect();
            sv.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
            for (t, n) in sv {
                lines.push_str(&format!("    {}: {}\n", t, n));
            }
            lines.push_str("13 habits that are not plain eating, over seeds (holders alive at the end, summed; median days from first to third holder over the seeds with 3 or more holders):\n");
            let mut gv: Vec<(String, Agg)> = groups.into_iter().collect();
            gv.sort_by(|x, y| y.1.holders.cmp(&x.1.holders).then(x.0.cmp(&y.0)));
            let mut shown = 0;
            for (name, g) in gv.iter() {
                let listed = diary::ITEMS.contains(&name.as_str());
                if shown >= 20 && !listed {
                    continue;
                }
                shown += 1;
                let mut sp = g.spans.clone();
                sp.sort();
                let med = if sp.is_empty() {
                    "none".to_string()
                } else if sp.len() % 2 == 1 {
                    format!("{}", sp[sp.len() / 2])
                } else {
                    format!("{:.1}", (sp[sp.len() / 2 - 1] + sp[sp.len() / 2]) as f64 / 2.0)
                };
                lines.push_str(&format!("    {}: seeds {}, holders {}, seeds with 3+ holders {}, median days first to third {}\n", name, g.seeds, g.holders, sp.len(), med));
            }
            if gv.len() > shown {
                lines.push_str(&format!("    ({} further kinds not shown)\n", gv.len() - shown));
            }
            lines.push_str(&format!(
                "14 caps: creatures that ever took one {} of {}; caps taken in {}; creatures with at most 2 caps after their first {} of {}; seeds where at least 5 of 6 creatures (scaled) did {} of {}\n",
                caps_ever, caps_creatures, caps_sum, caps_ok, caps_creatures, caps_seeds_ok, nseeds
            ));
            lines.push_str(&format!("15 deaths in the first 5 days: {} of {} creatures; per seed [{}]\n", early_tot, early_creatures, early_list.join(" ")));
            lines.push_str(&format!("kinds of habit per creature (alive at end, mean over seeds): {:.3}; not plain eating {:.3}\n", kpc_all / nseeds.max(1) as f64, kpc_np / nseeds.max(1) as f64));
            write(&format!("{}/batch.txt", a.out), &lines);
            println!("{}", lines);
        }
        "remove" => {
            let a = parse(&rest);
            let mut w = World::new(a.seed, a.table_b, a.settings);
            for _ in 0..(a.at * DAY) {
                w.tick();
            }
            // kinds of habit that are not plain eating, with at least one holder alive now
            let mut pick: Option<(diary::Kind, Vec<u8>)> = None;
            for (kind, r) in w.diary.kinds.iter() {
                if kind.act == mind::act::TAKEIN {
                    continue;
                }
                let hs: Vec<u8> = r.creatures.keys().cloned().filter(|&c| w.creatures[c as usize].alive).collect();
                if hs.is_empty() {
                    continue;
                }
                if pick.as_ref().map_or(true, |p| hs.len() < p.1.len()) {
                    pick = Some((*kind, hs));
                }
            }
            let (kind, holders) = match pick {
                Some(p) => p,
                None => {
                    println!("seed {}: no kind of habit with a holder at day {}", a.seed, a.at);
                    return;
                }
            };
            let text = w.diary.kinds[&kind].text.clone();
            let victims: Vec<usize> = if a.kind == "none" {
                (0..w.creatures.len()).filter(|&c| w.creatures[c].alive && !holders.contains(&(c as u8))).take(holders.len()).collect()
            } else {
                holders.iter().map(|&c| c as usize).collect()
            };
            for &v in &victims {
                w.die(v, "removed");
            }
            let t_remove = w.tick;
            for _ in 0..((a.days - a.at) * DAY) {
                w.tick();
            }
            w.finish();
            let r = &w.diary.kinds[&kind];
            let alive_h = r.creatures.keys().filter(|&&c| w.creatures[c as usize].alive).count();
            let mut later: Vec<i64> = r.creatures.values().cloned().filter(|&t| t > t_remove).collect();
            later.sort();
            println!(
                "seed {} kind [{}] had {} holders at day {}; removed {} ({}) {:?}; at day {}: holders alive {}, took it up after removal {}, first of those day {}; back {}",
                a.seed,
                text,
                holders.len(),
                a.at,
                victims.len(),
                if a.kind == "none" { "non-holders" } else { "holders" },
                victims.iter().map(|v| v + 1).collect::<Vec<_>>(),
                a.days,
                alive_h,
                later.len(),
                later.first().map_or("none".to_string(), |t| (t / DAY + 1).to_string()),
                if alive_h > 0 { "yes" } else { "no" }
            );
        }
        "meetings" => {
            for t in meet::fixed_tests() {
                println!("{}: {} -> {}", t.name, t.text, if t.pass { "pass" } else { "mismatch" });
            }
            let w = meet::fixed_tests();
            let _ = w;
            let tb = materials::table(false);
            let b = body::seed_body(&tb);
            for pt in [&b[1], &b[2], &b[4], &b[6]] {
                println!("strike energy {}: {:.2} J", pt.name, pt.strike_energy(0.0));
            }
        }
        _ => {
            eprintln!("commands: run --seed S --days N --table A|B --out DIR | trace --seed S --creature C --day D [--from HH:MM --to HH:MM] | twice --seed S --days N | meetings");
            std::process::exit(2);
        }
    }
}
