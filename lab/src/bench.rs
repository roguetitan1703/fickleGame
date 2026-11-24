//! Bench experiments: small controlled worlds, one action, measurements over time, and an
//! expectation written in code before the run. Each experiment reports PASS or MISMATCH with numbers.
//!
//! To add one: write `fn name(c: &mut Ctx)`, build a world with `bench_world`, set controls,
//! `pour` or plant, `c.watch(..)`, step with `detect::run`, measure, then `c.expect(..)` and
//! `c.table(..)`; add it to `EXPERIMENTS`.

use crate::detect::{self, Anomaly, Watch};
use crate::sim::{Settings, Sim};
use crate::util::{field_png, g, pct, LabRng};

pub const W: usize = 48;
pub const H: usize = 32;
/// Sea dial for bench worlds (metres): the land generator's sea level. Bench ground lies 30 m above it
/// at its lowest (`LOW`), so the map edge drains but nothing is sea. Heights and depths are metres.
pub const BENCH_SEA: f32 = 0.0;
/// Bench ground: lowest, highest, and the walls that keep water in.
pub const LOW: f64 = 30.0;
pub const HIGH: f64 = 330.0;
pub const WALL: f64 = 2130.0;

pub struct Check {
    pub exp: String,
    pub what: String,
    pub pass: bool,
    pub nums: String,
}

pub struct Ctx {
    pub name: String,
    pub checks: Vec<Check>,
    pub md: String,
    pub anomalies: Vec<Anomaly>,
    pub out: String,
    /// Mean weather rain per land cell per day in a default generated world (measured once).
    pub typical_rain: f64,
}

impl Ctx {
    pub fn expect(&mut self, what: &str, pass: bool, nums: String) {
        self.checks.push(Check { exp: self.name.clone(), what: what.into(), pass, nums });
    }
    pub fn say(&mut self, s: &str) {
        self.md.push_str(s);
        self.md.push_str("\n\n");
    }
    pub fn table(&mut self, head: &[&str], rows: &[Vec<String>]) {
        self.md.push_str(&format!("| {} |\n|{}\n", head.join(" | "), "---|".repeat(head.len())));
        for r in rows {
            self.md.push_str(&format!("| {} |\n", r.join(" | ")));
        }
        self.md.push('\n');
    }
    pub fn watch(&self, sim: &Sim, tag: &str) -> Watch {
        Watch::new(sim, &format!("bench {} [{}]", self.name, tag), &format!("fickle-lab bench --only {}", self.name), 30)
    }
    pub fn done(&mut self, w: &mut Watch, sim: &Sim) {
        w.finish(sim);
        self.anomalies.extend(w.anomalies.iter().cloned());
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Ground {
    Flat,
    Slope,
    Bowl,
    Ridge,
}

/// A 48 by 32 bench world of one material. Flat: every edge drains. Slope: falls from HIGH (330 m) at
/// the left to LOW (30 m) at the right; top, bottom and left edges are walls, the right edge drains.
/// Bowl: LOW in the middle rising to HIGH, walls all round. Ridge: HIGH along the middle column
/// falling to LOW at left and right, which drain; top and bottom are walls. Soil starts dry, latitude 0.6.
pub fn bench_world(ground: Ground, mat: &str) -> Sim {
    let s = Settings { sea: BENCH_SEA, ..Settings::default() };
    let mut sim = Sim::blank(W, H, 1, &s, LOW as f32);
    let m = Sim::material_index(mat) as f64;
    let mut hgt = vec![LOW; W * H];
    let (cx, cy) = ((W as f64 - 1.0) / 2.0, (H as f64 - 1.0) / 2.0);
    for y in 0..H {
        for x in 0..W {
            let i = y * W + x;
            let edge_x = x == 0 || x == W - 1;
            let edge_y = y == 0 || y == H - 1;
            hgt[i] = match ground {
                Ground::Flat => LOW,
                Ground::Slope => {
                    if edge_y || x == 0 {
                        WALL
                    } else {
                        HIGH - (HIGH - LOW) * x as f64 / (W - 1) as f64
                    }
                }
                Ground::Bowl => {
                    if edge_x || edge_y {
                        WALL
                    } else {
                        let r = (((x as f64 - cx).powi(2) + (y as f64 - cy).powi(2)).sqrt() / 15.0).min(1.0);
                        LOW + (HIGH - LOW) * r * r
                    }
                }
                Ground::Ridge => {
                    if edge_y {
                        WALL
                    } else {
                        HIGH - (HIGH - LOW) * (x as f64 - cx).abs() / cx
                    }
                }
            };
        }
    }
    sim.write("height", &hgt);
    sim.write("mat", &vec![m; W * H]);
    sim.write("moist", &vec![0.0; W * H]);
    sim.open_books();
    sim
}

/// Pour `vol` of water evenly over a disc. Returns the cells used.
pub fn pour(sim: &mut Sim, cx: f64, cy: f64, r: f64, vol: f64) -> Vec<usize> {
    let w = sim.w();
    let cells: Vec<usize> = (0..sim.w() * sim.h()).filter(|i| ((i % w) as f64 - cx).powi(2) + ((i / w) as f64 - cy).powi(2) <= r * r).collect();
    let water = sim.read("water");
    for &i in &cells {
        sim.set("water", i, water[i] + vol / cells.len() as f64);
    }
    cells
}

fn edge_total(sim: &Sim) -> f64 {
    sim.edge_out.iter().sum()
}

fn wet_radius(sim: &Sim) -> f64 {
    let n = sim.read("moist").iter().filter(|m| **m > 0.01).count();
    (n as f64 / std::f64::consts::PI).sqrt()
}

fn standing_cells(sim: &Sim, min: f64) -> usize {
    sim.read("water").iter().filter(|v| **v > min).count()
}

/// Mean x of standing water, weighted by depth.
fn centroid_x(sim: &Sim) -> f64 {
    let v = sim.read("water");
    let w = sim.w();
    let (mut s, mut m) = (0.0, 0.0);
    for (i, d) in v.iter().enumerate() {
        s += d;
        m += d * (i % w) as f64;
    }
    if s > 0.0 {
        m / s
    } else {
        f64::NAN
    }
}

pub type Exp = (&'static str, &'static str, fn(&mut Ctx));

pub const EXPERIMENTS: [Exp; 15] = [
    ("engine-match", "The adapter's step with no controls is the engine's step", engine_match),
    ("water-ground", "Water x ground: a pour on flat dry ground of each material", water_ground),
    ("water-slope", "Water x slope: a pour at the top of a uniform slope of each material", water_slope),
    ("water-saturated", "Water x saturated ground: a pour on a slope of already full soil", water_saturated),
    ("water-rest", "Water at rest: a tilted lake in a bowl, no rain, no evaporation, 360 days", water_rest),
    ("water-heat", "Water x heat and cold: a pond at fixed temperatures; frozen water on a slope", water_heat),
    ("rain-ground", "Rain x ground: steady light rain on a flat plain of each material", rain_ground),
    ("plants-water", "Plants x water: the slope pour on bare ground, grass and forest", plants_water),
    ("drought", "Drought: a planted, watered plain loses its rain for 5 years", drought),
    ("fire", "Fire x everything: each plant form, dry and wet soil, rain or not, three oxygen levels", fire),
    ("nutrients", "Nutrients: half of a planted plain is fed; 20 years", nutrients),
    ("ice", "Ice: snow on a slope at -10, then warmed to +10", ice),
    ("ridge", "Ridge: a pour on the crest of a symmetric ridge; does it split evenly", ridge),
    ("land-water", "Standing water in real worlds: the land water budget of generated worlds, 5 years, weather on", land_water),
    ("mirror", "Mirror test: a generated world and its mirror image, 5 years", mirror),
];

const POUR: f64 = 20.0;

fn engine_match(c: &mut Ctx) {
    let s = Settings::default();
    let mut a = Sim::generated(64, 40, 3, &s, false);
    let mut b = Sim::generated(64, 40, 3, &s, false);
    a.step(400);
    b.engine_step(400);
    let (fa, fb) = (a.fingerprint(), b.fingerprint());
    c.say("Two copies of generated world seed 3 (64 by 40), 400 days: one stepped through the lab adapter with no controls, one with the engine's own step.");
    c.expect("fingerprints equal", fa == fb, format!("{:016x} vs {:016x}", fa, fb));
}

fn water_ground(c: &mut Ctx) {
    c.say(&format!(
        "Flat 48x32 plain, edges drain. Pour {} (depth units summed over cells) evenly on a disc of radius 4 in the middle (49 cells, depth {:.4} each). Soil starts at 0 fullness. LAB: temperature fixed at -0.5 (liquid, and no evaporation because the engine evaporates only above 0); LAB: no rain (air water zeroed daily, wind held still). Shares are of the poured volume.",
        POUR,
        POUR / 49.0
    ));
    let mats = ["sand", "soil", "clay", "rock"];
    let mut rows = Vec::new();
    let mut soak10 = Vec::new();
    let mut stand60 = Vec::new();
    let mut books = Vec::new();
    for m in mats {
        let mut sim = bench_world(Ground::Flat, m);
        sim.ctl.no_rain = true;
        sim.ctl.fixed_temp = Some(-0.5);
        pour(&mut sim, 23.5, 15.5, 4.0, POUR);
        let mut w = c.watch(&sim, m);
        let soil0 = sim.totals().soil;
        let mut gone = None;
        let mut snap = Vec::new();
        for d in 1..=60u64 {
            detect::run(&mut sim, &mut w, 1, |_| {});
            let t = sim.totals();
            if gone.is_none() && t.standing_land < 0.01 * POUR {
                gone = Some(d);
            }
            if d == 1 || d == 10 || d == 60 {
                snap.push(((t.soil - soil0) / POUR, t.standing_land / POUR, edge_total(&sim) / POUR, wet_radius(&sim), standing_cells(&sim, 2e-3)));
            }
            if d == 10 {
                field_png(&format!("{}/bench/water-ground-{}-day10-soilwater.png", c.out, m), &sim.read("soilwater"), W, H, 6, 0.0, 0.52);
            }
        }
        let t = sim.totals();
        books.push(((t.soil - soil0) + t.standing_land + edge_total(&sim) - POUR).abs());
        soak10.push(snap[1].0);
        stand60.push(snap[2].1);
        rows.push(vec![
            m.to_string(),
            pct(snap[0].0),
            pct(snap[1].0),
            pct(snap[2].0),
            pct(snap[2].1),
            pct(snap[2].2),
            format!("{:.1} / {:.1} / {:.1}", snap[0].3, snap[1].3, snap[2].3),
            format!("{} / {} / {}", snap[0].4, snap[1].4, snap[2].4),
            gone.map(|d| d.to_string()).unwrap_or("not within 60".into()),
        ]);
        c.done(&mut w, &sim);
    }
    c.table(&["ground", "soaked day 1", "soaked day 10", "soaked day 60", "standing day 60", "left by map edge day 60", "wet patch radius d1/d10/d60 (cells)", "cells with standing water > 0.002 m d1/d10/d60", "day standing < 1%"], &rows);
    // Same on soil at +20 with evaporation.
    let mut sim = bench_world(Ground::Flat, "soil");
    sim.ctl.no_rain = true;
    sim.ctl.fixed_temp = Some(20.0);
    pour(&mut sim, 23.5, 15.5, 4.0, POUR);
    let mut w = c.watch(&sim, "soil +20");
    detect::run(&mut sim, &mut w, 60, |_| {});
    let t = sim.totals();
    c.say(&format!(
        "Same pour on soil at a fixed +20 (evaporation on) after 60 days: in soil {}, standing {}, left by edge {}, evaporated (removed from the air by the lab) {}.",
        pct(t.soil / POUR),
        pct(t.standing_land / POUR),
        pct(edge_total(&sim) / POUR),
        pct(sim.evaporated / POUR)
    ));
    c.done(&mut w, &sim);
    let (sand, soil, clay, rock) = (soak10[0], soak10[1], soak10[2], soak10[3]);
    c.expect("order soaked by day 10: sand > soil > clay > rock", sand > soil && soil > clay && clay > rock, format!("sand {} soil {} clay {} rock {}", pct(sand), pct(soil), pct(clay), pct(rock)));
    c.expect("on soil at least half soaked in within 10 days", soil >= 0.5, format!("soil {}", pct(soil)));
    c.expect("standing water on dry soil does not persist 60 days (< 1% of the pour)", stand60[1] < 0.01, format!("standing at day 60 {}", pct(stand60[1])));
    let worst = books.iter().cloned().fold(0.0, f64::max);
    c.expect("soaked + standing + left by edge = poured", worst < 2e-3, format!("worst gap {:.2e}", worst));
}

struct SlopeRun {
    reach: f64,
    up: f64,
    out: f64,
    soaked: f64,
    standing: f64,
    evap: f64,
    gone: Option<u64>,
    uphill: usize,
    alt: u64,
    alt_flow: u64,
    flips: u64,
}

/// The slope pour used by several experiments. `setup` can change the world before the pour.
fn slope_pour(c: &mut Ctx, tag: &str, mat: &str, temp: f32, days: u64, setup: &dyn Fn(&mut Sim)) -> SlopeRun {
    let mut sim = bench_world(Ground::Slope, mat);
    sim.ctl.no_rain = true;
    sim.ctl.fixed_temp = Some(temp);
    setup(&mut sim);
    sim.open_books();
    let cells = pour(&mut sim, 6.0, 15.5, 3.0, POUR);
    let hgt = sim.read("height");
    let wat = sim.read("water");
    let s0 = cells.iter().map(|i| hgt[*i] + wat[*i]).fold(f64::MIN, f64::max);
    let soil0 = sim.totals().soil;
    let mut w = c.watch(&sim, tag);
    let (mut reach, mut up) = (6.0f64, 6.0f64);
    let mut gone = None;
    let mut uphill = 0usize;
    for d in 1..=days {
        detect::run(&mut sim, &mut w, 1, |_| {});
        let v = sim.read("water");
        for (i, x) in v.iter().enumerate() {
            if *x > 1e-5 {
                let cx = (i % W) as f64;
                reach = reach.max(cx);
                up = up.min(cx);
            }
            if *x > 1e-9 && hgt[i] > s0 + 1e-6 {
                uphill += 1;
            }
        }
        if gone.is_none() && sim.totals().standing_land < 0.01 * POUR {
            gone = Some(d);
        }
    }
    let t = sim.totals();
    let flips: u64 = w.flips_water.iter().map(|f| *f as u64).sum();
    c.done(&mut w, &sim);
    SlopeRun {
        reach: reach - 6.0,
        up: 6.0 - up,
        out: sim.edge_out[1] / POUR,
        soaked: (t.soil - soil0) / POUR,
        standing: t.standing_land / POUR,
        evap: sim.evaporated / POUR,
        gone,
        uphill,
        alt: w.alt_count(0),
        alt_flow: w.alt_count(1),
        flips,
    }
}

fn slope_row(name: &str, r: &SlopeRun) -> Vec<String> {
    vec![
        name.into(),
        format!("{:.0}", r.reach),
        format!("{:.0}", r.up),
        pct(r.out),
        pct(r.soaked),
        pct(r.standing),
        pct(r.evap),
        r.gone.map(|d| d.to_string()).unwrap_or("not gone".into()),
        r.uphill.to_string(),
        r.alt.to_string(),
        r.alt_flow.to_string(),
        r.flips.to_string(),
    ]
}
const SLOPE_HEAD: [&str; 12] = [
    "case",
    "furthest downslope (cells)",
    "furthest upslope (cells)",
    "reached bottom edge",
    "soaked",
    "standing at end",
    "evaporated",
    "day standing < 1%",
    "cell-days wet above the start surface",
    "alternation episodes, net change (>10 days)",
    "alternation episodes, flow rule alone",
    "cell-days of sign flips",
];

fn water_slope(c: &mut Ctx) {
    c.say(&format!("Uniform slope 330 m to 30 m over 48 cells (drop 6.4 m per cell), dry ground. Pour {} m (depth summed over cells) on a disc of radius 3 at x = 6. Bottom (right) edge drains, other edges are walls. LAB: fixed -0.5, no rain. 120 days.", POUR));
    let mut rows = Vec::new();
    let mut res = Vec::new();
    for m in ["sand", "soil", "clay", "rock"] {
        let r = slope_pour(c, m, m, -0.5, 120, &|_| {});
        rows.push(slope_row(m, &r));
        res.push(r);
    }
    c.table(&SLOPE_HEAD, &rows);
    let (sand, clay, rock) = (&res[0], &res[2], &res[3]);
    let further = |a: &SlopeRun, b: &SlopeRun| a.reach > b.reach || (a.reach == b.reach && a.out > b.out);
    c.expect(
        "travels further on rock and on clay than on sand",
        further(rock, sand) && further(clay, sand),
        format!("reach rock {} clay {} sand {}; reached bottom rock {} clay {} sand {}", rock.reach, clay.reach, sand.reach, pct(rock.out), pct(clay.out), pct(sand.out)),
    );
    let up: usize = res.iter().map(|r| r.uphill).sum();
    c.expect("never flows uphill (no water on ground higher than the starting surface)", up == 0, format!("{} cell-days", up));
    let alt: u64 = res.iter().map(|r| r.alt).sum();
    let altf: u64 = res.iter().map(|r| r.alt_flow).sum();
    c.expect("never oscillates (no cell's daily change flips sign more than 10 days running)", alt == 0 && altf == 0, format!("{} episodes in the net change, {} in the flow rule's own change", alt, altf));
}

fn water_saturated(c: &mut Ctx) {
    c.say("The slope pour on soil whose fullness is set to 1 everywhere. LAB: fixed -0.5, no rain. 120 days.");
    let r = slope_pour(c, "saturated soil", "soil", -0.5, 120, &|s: &mut Sim| {
        let n = s.w() * s.h();
        s.write("moist", &vec![1.0; n]);
    });
    let d = slope_pour(c, "dry soil", "soil", -0.5, 120, &|_| {});
    c.table(&SLOPE_HEAD, &[slope_row("saturated soil", &r), slope_row("dry soil (for comparison)", &d)]);
    c.expect("nearly all runs off (>= 90% reaches the bottom edge)", r.out >= 0.9, format!("reached bottom {}, soaked {}, standing {}", pct(r.out), pct(r.soaked), pct(r.standing)));
}

fn water_rest(c: &mut Ctx) {
    c.say("Bowl 30 m to 330 m, walls all round, soil set full (so nothing soaks). A lake filled to 150 m with its surface tilted by +-30 m across the bowl. LAB: fixed -0.5 (no evaporation), no rain. 360 days as specified, then continued to 1800 days to see whether it ever stops. Movement is the daily sum over cells of |change in water depth|, divided by the lake volume.");
    let mut sim = bench_world(Ground::Bowl, "soil");
    sim.ctl.no_rain = true;
    sim.ctl.fixed_temp = Some(-0.5);
    let n = W * H;
    sim.write("moist", &vec![1.0; n]);
    let hgt = sim.read("height");
    let mut wat = vec![0.0; n];
    for i in 0..n {
        let x = (i % W) as f64;
        let level = 150.0 + 30.0 * (x - 23.5) / 15.0;
        wat[i] = (level - hgt[i]).max(0.0);
    }
    sim.write("water", &wat);
    sim.open_books();
    let vol: f64 = wat.iter().sum();
    let mut w = c.watch(&sim, "bowl");
    let spread = |s: &Sim| {
        let (h, v) = (s.read("height"), s.read("water"));
        let lv: Vec<f64> = (0..h.len()).filter(|i| v[*i] > 0.02).map(|i| h[i] + v[i]).collect();
        let lo = lv.iter().cloned().fold(f64::MAX, f64::min);
        let hi = lv.iter().cloned().fold(f64::MIN, f64::max);
        hi - lo
    };
    let mut spreads = vec![(0u64, spread(&sim))];
    let mut prev = sim.read("water");
    let mut last_change = vec![0.0; n];
    let mut fc_prev = vec![0.0; n];
    let (mut bounce_total, mut bounce_flip, mut bounce_cells, mut bounce_max) = (0.0f64, 0.0f64, 0usize, 0.0f64);
    for d in 1..=1800u64 {
        detect::run(&mut sim, &mut w, 1, |_| {});
        if [1, 10, 30, 90, 180, 360, 720, 1080, 1440, 1800].contains(&d) {
            spreads.push((d, spread(&sim)));
        }
        if d == 1800 {
            let now = sim.read("water");
            for i in 0..n {
                last_change[i] = ((now[i] - prev[i]).abs() + 1e-15).log10();
            }
        }
        if d == 1799 {
            prev = sim.read("water");
            fc_prev = sim.read("flow_change");
        }
        if d == 1800 {
            let fc = sim.read("flow_change");
            for i in 0..n {
                bounce_total += fc[i].abs();
                if fc[i] * fc_prev[i] < 0.0 {
                    bounce_flip += fc[i].abs();
                    bounce_cells += 1;
                    bounce_max = bounce_max.max(fc[i].abs());
                }
            }
        }
    }
    let mv: Vec<f64> = w.abs_change_water.iter().map(|a| a / vol).collect();
    let m360 = &mv[..360];
    let first = m360.iter().position(|v| *v < 1e-6).map(|k| k + 1);
    let stays = first.map(|f| m360[f - 1..].iter().all(|v| *v < 1e-6)).unwrap_or(false);
    let last_above = m360.iter().rposition(|v| *v >= 1e-6).map(|k| k + 1);
    let first_all = mv.iter().position(|v| *v < 1e-6).map(|k| k + 1);
    let stays_all = first_all.map(|f| mv[f - 1..].iter().all(|v| *v < 1e-6)).unwrap_or(false);
    let below_days = mv.iter().filter(|v| **v < 1e-6).count();
    let tail = &mv[mv.len() - 30..];
    let flips_tail: Vec<u32> = w.flips_water[w.flips_water.len() - 30..].to_vec();
    field_png(&format!("{}/bench/water-rest-day1800-log10-change.png", c.out), &last_change, W, H, 6, -15.0, -5.0);
    let rows: Vec<Vec<String>> = [1usize, 2, 5, 10, 30, 60, 90, 180, 270, 360, 540, 720, 1080, 1440, 1800].iter().map(|d| vec![d.to_string(), format!("{:.3e}", mv[d - 1]), w.flips_water[d - 1].to_string()]).collect();
    c.table(&["day", "movement / volume", "cells whose change flipped sign vs the day before"], &rows);
    c.say(&format!(
        "Lake volume {:.4}. Surface spread (highest minus lowest surface of cells deeper than 0.02 m) by day: {}. Last 30 days: movement/volume min {:.3e} max {:.3e}; flipping cells per day min {} max {}. Picture: out/lab/bench/water-rest-day1800-log10-change.png (log10 of |change| on day 1800; blue 1e-15, red 1e-5).",
        vol,
        spreads.iter().map(|(d, s)| format!("day {} {:.2e}", d, s)).collect::<Vec<_>>().join(", "),
        tail.iter().cloned().fold(f64::MAX, f64::min),
        tail.iter().cloned().fold(0.0, f64::max),
        flips_tail.iter().min().unwrap(),
        flips_tail.iter().max().unwrap()
    ));
    c.say(&format!(
        "On day 1800 the flow rule moved {:.3e} in total (sum of |change| over cells); {} cells reversed the direction of their change from day 1799, carrying {:.3e} of it ({:.0}%), largest single reversing change {:.3e}.",
        bounce_total,
        bounce_cells,
        bounce_flip,
        100.0 * bounce_flip / bounce_total.max(1e-30),
        bounce_max
    ));
    c.done(&mut w, &sim);
    c.expect(
        "movement falls below 1e-6 of the volume and stays there",
        stays,
        format!("first below on day {:?}, last day at or above {:?}; day 360 value {:.3e}", first, last_above, mv[359]),
    );
    c.expect(
        "by day 1800: movement below 1e-6 of the volume and staying there",
        stays_all,
        format!("first below on day {:?}; days below 1e-6 out of 1800: {}; day 1800 value {:.3e}", first_all, below_days, mv[1799]),
    );
    let s360 = spreads.iter().find(|s| s.0 == 360).unwrap().1;
    c.expect("surface becomes level (spread < 0.3 m by day 360)", s360 < 0.3, format!("day 360 {:.3e}, day 1800 {:.3e}", s360, spreads.last().unwrap().1));
    c.expect("no alternation in time (no cell flipping more than 10 days running)", w.alt_count(0) == 0 && w.alt_count(1) == 0, format!("net change: {} episodes, longest {} days; flow rule alone: {} episodes, longest {} days", w.alt_count(0), w.alt_longest(0), w.alt_count(1), w.alt_longest(1)));
    c.expect("no checkerboard in water", w.checker_count(0) == 0, format!("{} samples with a checkerboard", w.checker_count(0)));
}

fn water_heat(c: &mut Ctx) {
    c.say("(a) The bowl lake (level 150 m, flat surface) with full soil. LAB: no rain (air dried each day, which makes evaporation as fast as the engine allows), temperature fixed. 120 days.");
    let mut rows = Vec::new();
    let mut rate = Vec::new();
    for t in [30.0f32, 10.0, -0.5, -10.0] {
        let mut sim = bench_world(Ground::Bowl, "soil");
        sim.ctl.no_rain = true;
        sim.ctl.fixed_temp = Some(t);
        let n = W * H;
        sim.write("moist", &vec![1.0; n]);
        let hgt = sim.read("height");
        let wat: Vec<f64> = hgt.iter().map(|h| (150.0 - h).max(0.0)).collect();
        sim.write("water", &wat);
        sim.open_books();
        let v0 = sim.totals().standing_land;
        let lake = wat.iter().filter(|x| **x > 0.0).count();
        let mut w = c.watch(&sim, &format!("pond {}", t));
        detect::run(&mut sim, &mut w, 120, |_| {});
        let tt = sim.totals();
        let per_day = (v0 - tt.standing_land) / 120.0 / lake as f64;
        rate.push(per_day);
        rows.push(vec![format!("{}", t), format!("{:.4}", v0), pct(tt.standing_land / v0), format!("{:.3e}", per_day), format!("{:.1}", tt.ice_land / v0 * 100.0), pct(sim.evaporated / v0)]);
        c.done(&mut w, &sim);
    }
    c.table(&["temperature", "pond volume", "left after 120 days", "loss per lake cell per day (depth)", "% of what is left that is frozen", "evaporated"], &rows);
    c.say("(b) The slope pour on rock with full soil, at -10 (frozen) and at -0.5 (liquid), 60 days. LAB: fixed temperature, no rain.");
    let full = |s: &mut Sim| {
        let n = s.w() * s.h();
        s.write("moist", &vec![1.0; n]);
    };
    let frozen = slope_pour(c, "frozen", "rock", -10.0, 60, &full);
    let liquid = slope_pour(c, "liquid", "rock", -0.5, 60, &full);
    c.table(&SLOPE_HEAD, &[slope_row("-10", &frozen), slope_row("-0.5", &liquid)]);
    c.expect("at +30 the pond loses water", rate[0] > 0.0, format!("{:.3e} per cell per day", rate[0]));
    c.expect("frozen pond loses less than a fifth of the +30 rate", rate[3] < 0.2 * rate[0], format!("-10: {:.3e}, +30: {:.3e}", rate[3], rate[0]));
    c.expect("frozen water travels less than a tenth as far as liquid", frozen.reach < 0.1 * liquid.reach.max(1.0), format!("frozen {} cells, liquid {} cells", frozen.reach, liquid.reach));
}

/// Mean weather rain per land cell per day in generated world seed 1 (256 by 160), years 1 and 2.
pub fn measure_typical_rain() -> f64 {
    let mut sim = Sim::generated(256, 160, 1, &Settings::default(), false);
    let hgt = sim.read("height");
    let sea = sim.sea_level();
    let land: Vec<usize> = (0..hgt.len()).filter(|i| hgt[*i] >= sea).collect();
    let mut sum = 0.0;
    let days = 720;
    for _ in 0..days {
        sim.step_day();
        let r = sim.read("rain_today");
        for &i in &land {
            sum += r[i];
        }
    }
    sum / days as f64 / land.len() as f64
}

fn rain_ground(c: &mut Ctx) {
    let r = 0.5 * c.typical_rain;
    c.say(&format!(
        "Typical weather rain on land in generated world seed 1 (years 1-2) is {:.3e} per cell per day; light rain here is half that, {:.3e}, added by the LAB to every inner cell each day for 60 days ({:.4} in total per cell). Flat plain, dry soil, edges drain. LAB: fixed +15, weather rain off (air dried daily).",
        c.typical_rain,
        r,
        r * 60.0
    ));
    let mut rows = Vec::new();
    let mut soaked = Vec::new();
    let mut standing = Vec::new();
    for m in ["sand", "soil", "clay", "rock"] {
        let mut sim = bench_world(Ground::Flat, m);
        sim.ctl.no_rain = true;
        sim.ctl.fixed_temp = Some(15.0);
        sim.ctl.lab_rain = r as f32;
        let mut w = c.watch(&sim, m);
        detect::run(&mut sim, &mut w, 60, |_| {});
        let t = sim.totals();
        let total = r * 60.0 * ((W - 2) * (H - 2)) as f64;
        soaked.push(t.soil / total);
        standing.push(t.standing_land / total);
        rows.push(vec![m.into(), pct(t.soil / total), pct(edge_total(&sim) / total), pct(t.standing_land / total), pct(sim.evaporated / total), format!("{:.3}", crate::util::mean(&sim.read("moist")))]);
        c.done(&mut w, &sim);
    }
    c.table(&["ground", "in soil", "ran off the edge", "standing", "evaporated", "mean soil fullness"], &rows);
    c.expect("light rain soaks in on sand and soil (>= 50% in the soil)", soaked[0] >= 0.5 && soaked[1] >= 0.5, format!("sand {} soil {}", pct(soaked[0]), pct(soaked[1])));
    c.expect("order soaked: sand >= soil >= clay >= rock", soaked[0] >= soaked[1] && soaked[1] >= soaked[2] && soaked[2] >= soaked[3], soaked.iter().map(|s| pct(*s)).collect::<Vec<_>>().join(" / "));
    c.expect("light rain does not stand on soil (< 20% standing)", standing[1] < 0.2, pct(standing[1]));
}

fn plants_water(c: &mut Ctx) {
    c.say("The slope pour on dry soil at a fixed +15 (LAB, and no rain), 120 days, with: bare ground; every inner cell a stand of the short fast founder kind (grass) at 80% of full size; every inner cell the tall warm wet founder kind (tree) at 80%.");
    let cover = |k: usize| {
        move |s: &mut Sim| {
            if k == 0 {
                return;
            }
            for y in 1..H - 1 {
                for x in 1..W - 1 {
                    s.plant(y * W + x, k, 0.8);
                }
            }
        }
    };
    let bare = slope_pour(c, "bare", "soil", 15.0, 120, &cover(0));
    let grass = slope_pour(c, "grass", "soil", 15.0, 120, &cover(1));
    let forest = slope_pour(c, "forest", "soil", 15.0, 120, &cover(5));
    c.table(&SLOPE_HEAD, &[slope_row("bare", &bare), slope_row("grass", &grass), slope_row("forest", &forest)]);
    let d_out = (bare.out - forest.out).abs().max((bare.out - grass.out).abs());
    let d_soak = (bare.soaked - forest.soaked).abs().max((bare.soaked - grass.soaked).abs());
    let d_reach = (bare.reach - forest.reach).abs().max((bare.reach - grass.reach).abs());
    c.expect(
        "plant cover changes where the water goes (difference > 5% of the pour in runoff or soaking, or > 2 cells of reach)",
        d_out > 0.05 || d_soak > 0.05 || d_reach > 2.0,
        format!("largest difference: runoff {}, soaked {}, reach {} cells", pct(d_out), pct(d_soak), d_reach),
    );
}

fn drought(c: &mut Ctx) {
    let r = c.typical_rain;
    c.say(&format!(
        "Flat soil plain (latitude 0.6, real seasons, temperature not fixed). Every inner cell gets one of the eight land founder kinds at random (lab's own random stream), at half size; soil fullness 0.6. Year 1: LAB rain at the typical rate {:.3e} per day, weather rain off. Years 2-6: no rain at all. Counted every 30 days by founder line (mutants counted with their founder).",
        r
    ));
    let mut sim = bench_world(Ground::Flat, "soil");
    let n = W * H;
    sim.write("moist", &vec![0.6; n]);
    let founders = sim.founders();
    let land: Vec<(usize, &str, String)> = founders.iter().filter(|f| f.1 != "waterweed").cloned().collect();
    let mut rng = LabRng::new(11);
    for y in 1..H - 1 {
        for x in 1..W - 1 {
            let k = land[rng.below(land.len())].0;
            sim.plant(y * W + x, k, 0.5);
        }
    }
    sim.open_books();
    sim.ctl.no_rain = true;
    sim.ctl.lab_rain = r as f32;
    let mut w = c.watch(&sim, "plain");
    let count = |s: &Sim| {
        let mut v = vec![0u32; 64];
        for k in s.kinds() {
            if k.root < 64 {
                v[k.root] += k.cells;
            }
        }
        v
    };
    let mut series: Vec<(u64, Vec<u32>, f64)> = Vec::new();
    for d in 1..=6 * 360u64 {
        if d == 361 {
            sim.ctl.lab_rain = 0.0;
        }
        detect::run(&mut sim, &mut w, 1, |_| {});
        if d % 30 == 0 {
            series.push((d, count(&sim), crate::util::mean(&sim.read("moist"))));
        }
    }
    c.done(&mut w, &sim);
    let start = series.iter().find(|s| s.0 == 360).unwrap().1.clone();
    let mut rows = Vec::new();
    let mut pairs = Vec::new();
    for (k, form, name) in &land {
        let s0 = start[*k];
        let death = series.iter().filter(|s| s.0 > 360).find(|s| (s.1[*k] as f64) <= 0.01 * s0 as f64).map(|s| s.0 - 360);
        let half = series.iter().filter(|s| s.0 > 360).find(|s| (s.1[*k] as f64) <= 0.5 * s0 as f64).map(|s| s.0 - 360);
        let end = series.last().unwrap().1[*k];
        let ww = sim_kind_wet(&sim, *k);
        pairs.push((ww, death.map(|d| d as f64).unwrap_or(1e9)));
        rows.push(vec![format!("{} ({})", name, form), format!("{:.2}", ww), s0.to_string(), half.map(|d| d.to_string()).unwrap_or("-".into()), death.map(|d| d.to_string()).unwrap_or("survived".into()), end.to_string()]);
    }
    c.table(&["founder line", "wants wet (gene)", "cells when rain stops", "days to half", "days to < 1%", "cells after 5 dry years"], &rows);
    let m: Vec<String> = series.iter().filter(|s| s.0 % 180 == 0).map(|s| format!("day {}: {:.3}", s.0, s.2)).collect();
    c.say(&format!("Mean soil fullness every half year (rain stops at day 360): {}.", m.join(", ")));
    let rank = |v: &Vec<f64>| -> Vec<f64> {
        let mut idx: Vec<usize> = (0..v.len()).collect();
        idx.sort_by(|a, b| v[*a].partial_cmp(&v[*b]).unwrap());
        let mut r = vec![0.0; v.len()];
        for (p, i) in idx.iter().enumerate() {
            r[*i] = p as f64;
        }
        r
    };
    let a: Vec<f64> = pairs.iter().map(|p| p.0).collect();
    let b: Vec<f64> = pairs.iter().map(|p| p.1).collect();
    let rho = crate::util::corr(&rank(&a), &rank(&b));
    let m360 = series.iter().find(|s| s.0 == 360).unwrap().2;
    let mend = series.last().unwrap().2;
    c.expect("soil dries during the drought (mean fullness at the end < half of when rain stopped)", mend < 0.5 * m360, format!("{:.3} -> {:.3}", m360, mend));
    c.expect("kinds that want wetter soil die sooner (rank correlation of wants-wet with days to death < -0.3)", rho < -0.3, format!("rank correlation {:.2}", rho));
}

fn sim_kind_wet(sim: &Sim, k: usize) -> f64 {
    // The founder's own gene: read from a planted cell of that kind if any, else from the table via kinds().
    sim.kinds().iter().find(|x| x.id == k).map(|x| x.wants_wet as f64).unwrap_or_else(|| {
        // Not alive any more: plant it on a throwaway copy to read the gene.
        let mut s = bench_world(Ground::Flat, "soil");
        s.plant(W + 1, k, 0.5);
        s.kinds().iter().find(|x| x.id == k).map(|x| x.wants_wet as f64).unwrap_or(f64::NAN)
    })
}

fn fire(c: &mut Ctx) {
    let r = c.typical_rain;
    c.say(&format!(
        "Flat soil plain, every inner cell the same founder kind at 80% of full size, natural temperature (latitude 0.6, starting in spring). Soil fullness 0.05 (dry) or 0.8 (wet). Rain: LAB rain at the typical rate {:.3e} a day (recorded as rain, which the fire rule reads) or none (LAB: air dried daily). On day 5 a lightning brush strikes the centre cell. 90 days. Burnt = cells that caught fire / 1380 inner cells.",
        r
    ));
    let forms: [(usize, &str); 4] = [(2, "moss"), (1, "grass"), (8, "shrub"), (5, "tree")];
    let mut rows = Vec::new();
    let mut res: Vec<(usize, bool, bool, f64, f64, u64, bool)> = Vec::new();
    for (k, form) in forms {
        for wet in [false, true] {
            for rain in [false, true] {
                for o2 in [0.10f32, 0.21, 0.35] {
                    let mut sim = bench_world(Ground::Flat, "soil");
                    let mut st = Settings { sea: BENCH_SEA, ..Settings::default() };
                    st.oxygen = o2;
                    sim = rebuild_with(sim, &st);
                    let n = W * H;
                    sim.write("moist", &vec![if wet { 0.8 } else { 0.05 }; n]);
                    for y in 1..H - 1 {
                        for x in 1..W - 1 {
                            sim.plant(y * W + x, k, 0.8);
                        }
                    }
                    sim.open_books();
                    sim.ctl.no_rain = true;
                    if rain {
                        sim.ctl.lab_rain = r as f32;
                    }
                    let tag = format!("{} {} {} O2 {}", form, if wet { "wet" } else { "dry" }, if rain { "rain" } else { "no rain" }, o2);
                    let mut w = c.watch(&sim, &tag);
                    detect::run(&mut sim, &mut w, 5, |_| {});
                    sim.brush("lightning", 23.0, 15.0, 1.0, 1.0);
                    let mut last = 0u64;
                    let mut peak = 0usize;
                    for d in 6..=90u64 {
                        detect::run(&mut sim, &mut w, 1, |_| {});
                        let b = sim.totals().burning;
                        if b > 0 {
                            last = d;
                        }
                        peak = peak.max(b);
                    }
                    let burnt = sim.read("fires").iter().filter(|f| **f > 0.0).count() as f64 / ((W - 2) * (H - 2)) as f64;
                    let t = sim.totals();
                    let stopped = t.burning == 0;
                    let dur = if last > 0 { last - 5 } else { 0 };
                    res.push((k, wet, rain, o2 as f64, burnt, dur, stopped));
                    rows.push(vec![form.into(), if wet { "wet" } else { "dry" }.into(), if rain { "rain" } else { "none" }.into(), format!("{}", o2), pct(burnt), dur.to_string(), peak.to_string(), if stopped { "yes" } else { "no" }.into(), format!("{:.3}", crate::util::mean(&sim.read("moist")))]);
                    c.done(&mut w, &sim);
                }
            }
        }
    }
    c.table(&["form", "soil", "rain", "oxygen", "burnt", "days burning", "most cells burning at once", "out by day 90", "soil fullness at end"], &rows);
    let low: f64 = res.iter().filter(|r| r.3 < 0.15).map(|r| r.4).sum();
    c.expect("nothing burns at oxygen 0.10", low == 0.0, format!("burnt share summed over runs {}", g(low)));
    let rainy: f64 = res.iter().filter(|r| r.2).map(|r| r.4).sum();
    c.expect("nothing lights in the rain", rainy == 0.0, format!("burnt share summed over rainy runs {}", g(rainy)));
    let gd = res.iter().find(|r| r.0 == 1 && !r.1 && !r.2 && (r.3 - 0.21).abs() < 1e-3).unwrap().4;
    c.expect("dry grass at 0.21 without rain burns (more than 10 cells)", gd * 1380.0 > 10.0, pct(gd));
    let mut bad = Vec::new();
    for r in res.iter().filter(|r| r.1 && !r.2) {
        let dry = res.iter().find(|q| q.0 == r.0 && !q.1 && !q.2 && q.3 == r.3).unwrap();
        if r.4 > dry.4 {
            bad.push(format!("kind {} O2 {}: wet {} > dry {}", r.0, r.3, pct(r.4), pct(dry.4)));
        }
    }
    c.expect("wet soil never burns more than dry", bad.is_empty(), if bad.is_empty() { "ok".into() } else { bad.join("; ") });
    let mut bad2 = Vec::new();
    for r in res.iter().filter(|r| !r.1 && !r.2 && (r.3 - 0.35).abs() < 1e-3) {
        let mid = res.iter().find(|q| q.0 == r.0 && !q.1 && !q.2 && (q.3 - 0.21).abs() < 1e-3).unwrap();
        if r.4 < mid.4 {
            bad2.push(format!("kind {}: 0.35 {} < 0.21 {}", r.0, pct(r.4), pct(mid.4)));
        }
    }
    c.expect("more oxygen never burns less (dry, no rain)", bad2.is_empty(), if bad2.is_empty() { "ok".into() } else { bad2.join("; ") });
    let running: Vec<String> = res.iter().filter(|r| !r.6).map(|r| format!("kind {} {} O2 {}", r.0, if r.1 { "wet" } else { "dry" }, r.3)).collect();
    c.expect("every fire stops by itself within 90 days", running.is_empty(), if running.is_empty() { "all out".into() } else { running.join("; ") });
    let all: Vec<String> = res.iter().filter(|r| r.4 >= 0.999).map(|r| format!("kind {} {} O2 {}", r.0, if r.1 { "wet" } else { "dry" }, r.3)).collect();
    c.say(&format!("Runs where the whole stand burnt: {}.", if all.is_empty() { "none".into() } else { all.join("; ") }));
}

/// A bench world with other dials: same ground and fields, new settings.
fn rebuild_with(old: Sim, s: &Settings) -> Sim {
    let mut sim = Sim::blank(W, H, 1, s, LOW as f32);
    for f in ["height", "mat"] {
        sim.write(f, &old.read(f));
    }
    sim.write("moist", &old.read("moist"));
    sim.open_books();
    sim
}

fn nutrients(c: &mut Ctx) {
    c.say("Flat soil plain, weather on (no lab controls: rain is whatever the engine makes on this little plain), every inner cell the short fast founder kind (grass) at 30%. The left half (x < 24) gets +0.5 nutrients per cell (soil starts at 0.5). 20 years.");
    let mut sim = bench_world(Ground::Flat, "soil");
    let n = W * H;
    sim.write("moist", &vec![0.4; n]);
    for y in 1..H - 1 {
        for x in 1..W - 1 {
            sim.plant(y * W + x, 1, 0.3);
        }
    }
    let nu = sim.read("nutr");
    for y in 1..H - 1 {
        for x in 1..W / 2 {
            sim.set("nutr", y * W + x, nu[y * W + x] + 0.5);
        }
    }
    sim.open_books();
    let mut w = Watch::new(&sim, "bench nutrients [plain]", "fickle-lab bench --only nutrients", 90);
    let half = |s: &Sim, f: &str| {
        let v = s.read(f);
        let (mut l, mut r) = (0.0, 0.0);
        for y in 1..H - 1 {
            for x in 1..W - 1 {
                if x < W / 2 {
                    l += v[y * W + x];
                } else {
                    r += v[y * W + x];
                }
            }
        }
        let c = ((W / 2 - 1) * (H - 2)) as f64;
        (l / c, r / c)
    };
    let mut rows = Vec::new();
    let mut b2 = (0.0, 0.0);
    let mut last = (0.0, 0.0, 0.0, 0.0);
    let t0 = sim.totals();
    for y in 1..=20u64 {
        detect::run(&mut sim, &mut w, 360, |_| {});
        let (bl, br) = half(&sim, "bio");
        let (nl, nr) = half(&sim, "nutr");
        if y == 2 {
            b2 = (bl, br);
        }
        last = (nl, nr, bl, br);
        if [1, 2, 5, 10, 15, 20].contains(&y) {
            let t = sim.totals();
            rows.push(vec![y.to_string(), format!("{:.3} / {:.3}", bl, br), format!("{:.3} / {:.3}", nl, nr), format!("{:.3} / {:.3}", bl * 0.12, br * 0.12), format!("{:.2}", t.nutr_soil + t.nutr_living), format!("{:.3}", sim.rain_total / ((W - 2) * (H - 2)) as f64 / (y * 360) as f64)]);
        }
    }
    field_png(&format!("{}/bench/nutrients-year20-soil.png", c.out), &sim.read("nutr"), W, H, 6, 0.0, 0.0);
    c.table(&["year", "plant mass left / right", "soil nutrients left / right", "nutrients in plants left / right", "total nutrients", "weather rain per cell per day so far"], &rows);
    c.say(&format!("Total nutrients at the start {:.2}. Picture: out/lab/bench/nutrients-year20-soil.png.", t0.nutr_soil + t0.nutr_living));
    c.done(&mut w, &sim);
    c.expect("fed half grows more (plant mass left > right by 10% in year 2)", b2.0 > 1.1 * b2.1, format!("{:.3} vs {:.3}", b2.0, b2.1));
    let (nl, nr, bl, br) = last;
    c.expect("after 20 years the fed half still holds more nutrients (soil + plants)", nl + 0.12 * bl > nr + 0.12 * br, format!("left {:.3} right {:.3}", nl + 0.12 * bl, nr + 0.12 * br));
}

fn ice(c: &mut Ctx) {
    c.say("The slope, dry soil. LAB: no rain. Days 1-30 fixed at -10 with 0.6 m of snow (water depth) laid on every inner cell of the upper half (x 1..23). Days 31-210 fixed at +10.");
    let mut sim = bench_world(Ground::Slope, "soil");
    sim.ctl.no_rain = true;
    sim.ctl.fixed_temp = Some(-10.0);
    let wat = sim.read("water");
    for y in 1..H - 1 {
        for x in 1..24 {
            sim.set("water", y * W + x, wat[y * W + x] + 0.6);
        }
    }
    sim.open_books();
    let snow = sim.totals().standing_land;
    let mut w = c.watch(&sim, "snow slope");
    let mut rows = Vec::new();
    let mut cents = Vec::new();
    for d in 1..=210u64 {
        if d == 31 {
            sim.ctl.fixed_temp = Some(10.0);
        }
        detect::run(&mut sim, &mut w, 1, |_| {});
        if [1, 30, 31, 35, 45, 60, 90, 150, 210].contains(&d) {
            let t = sim.totals();
            let cx = centroid_x(&sim);
            cents.push((d, cx, t.standing_land / snow));
            rows.push(vec![d.to_string(), pct(t.standing_land / snow), pct(t.ice_land / snow), pct(t.soil / snow), pct(sim.edge_out[1] / snow), pct(sim.evaporated / snow), format!("{:.1}", cx)]);
        }
    }
    c.table(&["day", "standing", "of which frozen", "in soil", "left by the bottom edge", "evaporated", "centre of standing water (x)"], &rows);
    c.done(&mut w, &sim);
    let t = sim.totals();
    c.expect("by day 210 less than 10% stands on the slope", t.standing_land < 0.1 * snow, pct(t.standing_land / snow));
    let c30 = cents.iter().find(|c| c.0 == 30).unwrap().1;
    let c60 = cents.iter().find(|c| c.0 == 60).unwrap().1;
    c.expect("meltwater moves downslope (centre of standing water moves right between day 30 and 60)", c60 > c30 || !c60.is_finite(), format!("x {:.1} -> {:.1}", c30, c60));
}

fn ridge(c: &mut Ctx) {
    c.say("Symmetric ridge: 330 m along the middle falling to 30 m at the left and right edges, which both drain. Rock, dry. Pour 20 m (depth summed over cells) on a disc of radius 3 centred exactly on the crest (23.5, 15.5), a mirror-symmetric set of cells. LAB: fixed -0.5, no rain. 120 days.");
    let mut sim = bench_world(Ground::Ridge, "rock");
    sim.ctl.no_rain = true;
    sim.ctl.fixed_temp = Some(-0.5);
    pour(&mut sim, 23.5, 15.5, 3.0, POUR);
    let mut w = c.watch(&sim, "ridge");
    let mut rows = Vec::new();
    for d in 1..=120u64 {
        detect::run(&mut sim, &mut w, 1, |_| {});
        if [5, 10, 20, 40, 120].contains(&d) {
            let v = sim.read("water");
            let (mut l, mut r) = (0.0, 0.0);
            for (i, x) in v.iter().enumerate() {
                if (i % W) < W / 2 {
                    l += x;
                } else {
                    r += x;
                }
            }
            rows.push(vec![d.to_string(), pct(sim.edge_out[0] / POUR), pct(sim.edge_out[1] / POUR), format!("{:.3e}", l - r)]);
        }
    }
    c.table(&["day", "left by the left edge", "left by the right edge", "standing water left half minus right half"], &rows);
    c.done(&mut w, &sim);
    let d = (sim.edge_out[0] - sim.edge_out[1]).abs() / POUR;
    c.expect("splits evenly (left and right outflow within 5% of the pour)", d < 0.05, format!("left {} right {}", pct(sim.edge_out[0] / POUR), pct(sim.edge_out[1] / POUR)));
    c.expect("splits exactly (difference below 1e-6)", d < 1e-6, format!("difference {:.3e}", d));
}

fn land_water(c: &mut Ctx) {
    c.say("Generated worlds seed 1 and seed 7 (256 by 160, default dials, plants on), no lab controls. Land = cells not held as sea and not on the map edge. Per year: rain that fell on land; water that soaked into land soil (measured as the change in soil water made by the soil step, exact); water that left land ground and standing water for the air (evaporation and plants' breathing); water lost from the land to the sea, as the remainder of the land budget (rain minus evaporation minus the change in standing and soil water on land). At the end of each year: standing water on land, and where it stands.");
    let mut rows = Vec::new();
    let mut rows2 = Vec::new();
    let mut soak_share = Vec::new();
    let mut full_share = Vec::new();
    for seed in [1u64, 7] {
        let mut sim = Sim::generated(256, 160, seed, &Settings::default(), false);
        sim.ctl = Default::default();
        sim.trace_land = true;
        let mut w = Watch::new(&sim, &format!("bench land-water [seed {}]", seed), "fickle-lab bench --only land-water", 90);
        let hgt = sim.read("height");
        let sea = sim.sea_level();
        let (wd, hd) = (sim.w(), sim.h());
        let land: Vec<bool> = (0..wd * hd).map(|i| hgt[i] >= sea - 12.0 && i % wd != 0 && i / wd != 0 && i % wd != wd - 1 && i / wd != hd - 1).collect();
        let nland = land.iter().filter(|b| **b).count() as f64;
        for y in 1..=5u64 {
            let (r0, s0, e0) = (sim.rain_land, sim.soaked_land, sim.evaporated_land);
            let st0 = sim.ground_water_land();
            detect::run(&mut sim, &mut w, 360, |_| {});
            let (r, s, e) = (sim.rain_land - r0, sim.soaked_land - s0, sim.evaporated_land - e0);
            let o = r - e - (sim.ground_water_land() - st0);
            soak_share.push(s / r);
            let (wat, moist, heat, mat) = (sim.read("water"), sim.read("moist"), sim.read("heat"), sim.read("mat"));
            let mut by_mat = [0.0f64; 4];
            let mut standing = 0.0f64;
            let (mut wet_cells, mut on_full, mut on_unfull, mut unfull_fill, mut puddle) = (0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64);
            for i in 0..wd * hd {
                if !land[i] {
                    continue;
                }
                standing += wat[i];
                if wat[i] > 2e-3 && heat[i] >= crate::sim::FREEZE {
                    wet_cells += 1.0;
                    if wat[i] < 0.08 {
                        puddle += 1.0;
                    }
                    if moist[i] >= 0.99 {
                        on_full += 1.0;
                    } else {
                        on_unfull += 1.0;
                        by_mat[mat[i] as usize] += 1.0;
                        unfull_fill += moist[i];
                    }
                }
            }
            full_share.push(on_full / wet_cells.max(1.0));
            rows.push(vec![seed.to_string(), y.to_string(), format!("{:.3e}", r / nland / 360.0), pct(s / r), pct(e / r), pct(o / r), format!("{:.2}", standing), format!("{:.2}", sim.totals().soil)]);
            rows2.push(vec![seed.to_string(), y.to_string(), format!("{}", wet_cells), pct(wet_cells / nland), pct(puddle / wet_cells.max(1.0)), pct(on_full / wet_cells.max(1.0)), format!("{}", on_unfull), format!("{:.2}", unfull_fill / on_unfull.max(1.0)), Sim::materials().iter().map(|m| format!("{} {:.0}%", m.1, 100.0 * by_mat[m.0] / on_unfull.max(1.0))).collect::<Vec<_>>().join(", ")]);
        }
        c.done(&mut w, &sim);
    }
    c.table(&["seed", "year", "rain on land per cell per day", "soaked into soil (share of rain)", "evaporated from land (share of rain)", "lost to the sea (rain - evaporation - change in land storage, share of rain)", "standing water on land at year end (total depth)", "soil water, whole map"], &rows);
    c.say("Evaporation includes soil water and plants' breathing, so it can exceed what soaked in during the year when the soil was already wet. Where the standing water is at the end of each year (liquid, deeper than 0.002 m):");
    c.table(&["seed", "year", "land cells with standing water", "share of land", "of them shallower than 0.08 m", "of them on soil that is full (>= 0.99)", "cells with standing water on soil not yet full", "mean fullness under those", "ground under those"], &rows2);
    let ms = crate::util::mean(&soak_share);
    c.expect("land soaks up a real part of its rain (more than 25% of the rain on land enters the soil)", ms > 0.25, format!("mean over 10 world-years {}", pct(ms)));
    let mf = crate::util::mean(&full_share);
    c.expect("water that stands on land stands on full soil (> 90% of wet cells), as it would if soaking worked", mf > 0.9, format!("mean {}", pct(mf)));
}

fn mirror(c: &mut Ctx) {
    c.say("Generated world seed 7 (256 by 160, default dials). Its mirror is a copy with every field reversed left to right and the wind's east-west part negated. Both run 5 years; then each field of the mirror is reversed back and compared cell by cell. Three variants: A the full rules; B no plants and the wind held at the prevailing wind (LAB) every day; C as B and temperature fixed at +15 (LAB), which removes the heat of lightning strikes (the strike cell is drawn from the world's shared random stream).");
    let fields = ["water", "heat", "moist", "nutr", "vapour", "bio", "plant", "soilwater"];
    let mut rows = Vec::new();
    let mut worst_all = 0.0f64;
    for (tag, bare, hold, fix) in [("A full", false, false, false), ("B bare, wind held", true, true, false), ("C bare, wind held, +15", true, true, true)] {
        let mut a = Sim::generated(256, 160, 7, &Settings::default(), bare);
        a.ctl.hold_wind = hold;
        if fix {
            a.ctl.fixed_temp = Some(15.0);
        }
        let mut b = a.mirrored();
        let mut wa = Watch::new(&a, &format!("bench mirror [{}]", tag), "fickle-lab bench --only mirror", 90);
        let (w, h) = (a.w(), a.h());
        let mut days_done = 0;
        for until in [1u64, 30, 360, 1800] {
            let k = until - days_done;
            detect::run(&mut a, &mut wa, k, |_| {});
            b.step(k);
            days_done = until;
            for f in fields {
                let (va, vb) = (a.read(f), b.read(f));
                let (mut worst, mut wi, mut sum, mut cnt) = (0.0f64, 0usize, 0.0f64, 0usize);
                for y in 0..h {
                    for x in 0..w {
                        let d = (va[y * w + x] - vb[y * w + (w - 1 - x)]).abs();
                        sum += d;
                        if d > 1e-6 {
                            cnt += 1;
                        }
                        if d > worst {
                            worst = d;
                            wi = y * w + x;
                        }
                    }
                }
                if until == 1800 || worst > 0.0 && until <= 30 {
                    rows.push(vec![tag.into(), until.to_string(), f.into(), format!("{:.3e}", worst), format!("({},{})", wi % w, wi / w), format!("{:.3e}", sum / (w * h) as f64), pct(cnt as f64 / (w * h) as f64)]);
                }
                if until == 1800 {
                    worst_all = worst_all.max(worst);
                    if fix && f == "water" {
                        let dm: Vec<f64> = (0..w * h).map(|i| ((va[i] - vb[(i / w) * w + (w - 1 - i % w)]).abs() + 1e-12).log10()).collect();
                        field_png(&format!("{}/bench/mirror-C-water-log10-difference.png", c.out), &dm, w, h, 3, -12.0, -2.0);
                    }
                }
            }
        }
        wa.finish(&a);
        c.anomalies.extend(wa.anomalies.iter().cloned());
    }
    c.table(&["variant", "day", "field", "largest difference", "where (x,y) in the original", "mean |difference|", "cells differing by > 1e-6"], &rows);
    c.say("Rows for day 1 and 30 are shown only where a difference already exists then. Picture: out/lab/bench/mirror-C-water-log10-difference.png (log10 of the water difference after 5 years, blue 1e-12, red 1e-2).");
    let get = |tag: &str, f: &str| rows.iter().find(|r| r[0].starts_with(tag) && r[1] == "1800" && r[2] == f).map(|r| r[3].clone()).unwrap_or_default();
    c.expect("A: results are mirror images (every field equal within 1e-6)", rows.iter().filter(|r| r[0].starts_with('A') && r[1] == "1800").all(|r| r[3].parse::<f64>().unwrap() <= 1e-6), format!("water {}, heat {}, bio {}", get("A", "water"), get("A", "heat"), get("A", "bio")));
    c.expect("B: results are mirror images", rows.iter().filter(|r| r[0].starts_with('B') && r[1] == "1800").all(|r| r[3].parse::<f64>().unwrap() <= 1e-6), format!("water {}, heat {}, moist {}", get("B", "water"), get("B", "heat"), get("B", "moist")));
    c.expect("C: results are mirror images", rows.iter().filter(|r| r[0].starts_with('C') && r[1] == "1800").all(|r| r[3].parse::<f64>().unwrap() <= 1e-6), format!("water {}, moist {}, vapour {}", get("C", "water"), get("C", "moist"), get("C", "vapour")));
    let _ = worst_all;
}

/// Run the experiments (all, or one by name) on up to `threads` threads.
pub fn run_all(only: Option<String>, out: &str, threads: usize) -> Vec<Ctx> {
    let list: Vec<Exp> = EXPERIMENTS.iter().cloned().filter(|e| only.as_ref().map(|o| o == e.0).unwrap_or(true)).collect();
    let needs_rain = list.iter().any(|e| ["rain-ground", "drought", "fire"].contains(&e.0));
    let typical = if needs_rain { measure_typical_rain() } else { 0.0 };
    eprintln!("typical rain {:.4e}", typical);
    let queue = std::sync::Mutex::new(list.into_iter().enumerate().collect::<Vec<_>>());
    let results = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..threads.max(1) {
            s.spawn(|| loop {
                let job = queue.lock().unwrap().pop();
                let Some((k, (name, about, f))) = job else { break };
                let t0 = std::time::Instant::now();
                let mut c = Ctx { name: name.into(), checks: Vec::new(), md: format!("### {}: {}\n\n", name, about), anomalies: Vec::new(), out: out.into(), typical_rain: typical };
                f(&mut c);
                eprintln!("  bench {} done in {:.1}s", name, t0.elapsed().as_secs_f32());
                results.lock().unwrap().push((k, c));
            });
        }
    });
    let mut r = results.into_inner().unwrap();
    r.sort_by_key(|x| x.0);
    r.into_iter().map(|x| x.1).collect()
}
