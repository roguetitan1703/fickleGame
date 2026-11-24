//! The discovery recorder: runs one world, gathers its generic inputs (yearly series of every
//! telemetry column, every stock and every flow, whole world and per area; per-cell fields every
//! year; plant kinds as vectors of numbers with their mass; an event stream, empty until animals),
//! runs the detectors of `fickle_core::discover` on them and turns hits into findings with a plain
//! sentence. Reads the world only (`&World`); telemetry samples are taken as `telemetry::Recorder` takes them (`telemetry::measure_area`).

use crate::archive::Finding;
use fickle_core::discover as d;
use fickle_core::engine::{Place, Role, FLOWS, NA, STOCKS};
use fickle_core::gen::{new_world, Options};
use fickle_core::plants::GENES;
use fickle_core::settings::{Settings as CS, TABLE};
use fickle_core::telemetry::{self, Metrics, AX, AY, NAMES, SAMPLE_AT, SAMPLE_EVERY};
use fickle_core::{Dials, World};
use std::time::Instant;

/// A world to run: its code, the settings that differ from default, years and map width.
#[derive(Clone, Debug)]
pub struct Spec {
    pub code: u64,
    pub set: Vec<(String, f32)>,
    pub years: usize,
    pub w: usize,
}

impl Spec {
    pub fn flags(&self) -> String {
        let mut s = format!("--world {} --years {} --w {}", self.code, self.years, self.w);
        for (k, v) in &self.set {
            s.push_str(&format!(" --set {}={}", k, v));
        }
        s
    }
    pub fn settings(&self) -> CS {
        let mut set = CS::default();
        for (k, v) in &self.set {
            assert!(set.set(k, *v), "no setting {}", k);
        }
        // The lab runs several worlds side by side; one thread each. Never changes the result.
        set.threads = 1.0;
        set
    }
    pub fn make(&self) -> World {
        let set = self.settings();
        let o = Options { seed: self.code, dials: Dials::from_settings(&set), set, ..Options::default() }.sized(self.w);
        new_world(o)
    }
}

/// Settings the search may change: every row of the table except the machine and the periods.
pub fn searchable() -> Vec<&'static fickle_core::settings::Meta> {
    TABLE.iter().filter(|(g, _)| *g != "machine" && *g != "periods").map(|(_, m)| m).collect()
}

/// The telemetry samples (whole map and each area, four times a year), taken exactly as
/// `telemetry::Recorder` takes them but without its event list, which clones the world every summer.
struct Sampler {
    samples: Vec<(Metrics, Vec<Metrics>)>,
    prev_fires: Vec<u64>,
    cpu: f64,
}

impl Sampler {
    fn new() -> Sampler {
        Sampler { samples: Vec::new(), prev_fires: vec![0; AX * AY + 1], cpu: 0.0 }
    }
    fn advance(&mut self, wd: &mut World, ticks: u64) {
        let every = wd.steps_for_days(SAMPLE_EVERY as f64);
        let mut left = ticks;
        while left > 0 {
            if wd.tick % every == SAMPLE_AT {
                let c = thread_cpu();
                self.sample(wd);
                self.cpu += thread_cpu() - c;
            }
            let k = (every - wd.tick % every).min(left);
            wd.run(k);
            left -= k;
        }
    }
    fn sample(&mut self, wd: &World) {
        let (mut whole, fs) = telemetry::measure_area(wd, AX * AY);
        whole.fires = (fs - self.prev_fires[AX * AY]) as f64;
        self.prev_fires[AX * AY] = fs;
        let mut areas = Vec::with_capacity(AX * AY);
        for a in 0..AX * AY {
            let (mut m, fs) = telemetry::measure_area(wd, a);
            m.fires = (fs - self.prev_fires[a]) as f64;
            self.prev_fires[a] = fs;
            areas.push(m);
        }
        self.samples.push((whole, areas));
    }
    fn years(&self) -> usize {
        self.samples.len() / 4
    }
}

pub struct Ser {
    pub key: String,
    pub label: String,
    pub region: Option<usize>,
    pub v: Vec<f64>,
}

pub struct FieldTrack {
    pub key: String,
    pub label: String,
    pub stats: Vec<[f64; 6]>,
    /// Every year's field at half resolution, for pictures.
    pub small: Vec<Vec<f32>>,
    prev: Option<Vec<f64>>,
    prev2: Option<Vec<f64>>,
}

pub struct PopTrack {
    pub key: String,
    pub label: String,
    pub dims: Vec<String>,
    pub snaps: Vec<d::PopSnap>,
}

pub struct Collected {
    pub w: usize,
    pub h: usize,
    pub sw: usize,
    pub sh: usize,
    pub series: Vec<Ser>,
    pub fields: Vec<FieldTrack>,
    pub pops: Vec<PopTrack>,
    pub events: Vec<d::Event>,
    pub cluster_summary: Vec<(usize, usize, f64)>,
    /// The main whole-map series, untransformed and never dropped, for the world's descriptor.
    pub main: Vec<(String, Vec<f64>)>,
}

pub const GENE_WORDS: [&str; GENES] = ["preferred temperature", "temperature tolerance", "preferred wetness", "height", "wood", "seed size", "defence", "life under water"];

fn telemetry_label(k: &str) -> &'static str {
    match k {
        "land" => "land not under water",
        "heat" => "mean temperature",
        "heat_min" => "coldest temperature",
        "heat_max" => "hottest temperature",
        "ice" => "ice and snow cover",
        "fresh" => "fresh water cover",
        "sea" => "sea cover",
        "moist" => "soil wetness",
        "nutr" => "soil nutrients",
        "planted" => "plant cover",
        "tall" => "tall plant cover",
        "mass" => "plant mass",
        "burning" => "burning ground",
        "fires" => "ground catching fire",
        "rain" => "rain",
        "vapor" => "water in the air",
        "land_ice_volume" => "ice on land",
        _ => "an unnamed measure",
    }
}

pub fn region_name(a: usize) -> String {
    let (x, y) = (a % AX, a / AX);
    let ns = if y <= 1 { "north" } else if y == 2 { "" } else { "south" };
    let ew = if x <= 2 { "west" } else if x <= 4 { "" } else { "east" };
    let core = match (ns.is_empty(), ew.is_empty()) {
        (true, true) => "centre".to_string(),
        (true, false) => ew.to_string(),
        (false, true) => ns.to_string(),
        _ => format!("{}-{}", ns, ew),
    };
    format!("the {} (area {},{})", core, x, y)
}

fn fields_of(wd: &World) -> Vec<(&'static str, String, Vec<f64>)> {
    let n = wd.w * wd.h;
    let f = |v: &Vec<f32>| v.iter().map(|x| *x as f64).collect::<Vec<f64>>();
    let mut out = vec![
        ("water", "standing water".to_string(), f(&wd.water)),
        ("heat", "temperature".to_string(), f(&wd.heat)),
        ("moist", "soil wetness".to_string(), f(&wd.moist)),
        ("nutr", "soil nutrients".to_string(), f(&wd.nutr)),
        ("bio", "plant mass".to_string(), f(&wd.bio)),
        ("vapor", "water in the air".to_string(), f(&wd.vapor)),
        ("rain", "recent rain".to_string(), f(&wd.rain)),
        ("gw", "groundwater".to_string(), f(&wd.gw)),
        ("char", "burnt ground".to_string(), f(&wd.char)),
    ];
    // The numbers of whatever grows in each cell, one field per number.
    for j in 0..=GENES {
        let v: Vec<f64> = (0..n)
            .map(|i| {
                let p = wd.plant[i] as usize;
                if p == 0 {
                    0.0
                } else if j < GENES {
                    wd.species[p].g[j] as f64
                } else {
                    wd.species[p].vigour as f64
                }
            })
            .collect();
        let word = if j < GENES { GENE_WORDS[j] } else { "vigour" };
        out.push((["plant.g0", "plant.g1", "plant.g2", "plant.g3", "plant.g4", "plant.g5", "plant.g6", "plant.g7", "plant.vigour"][j], format!("{} of the plants growing there", word), v));
    }
    out
}

/// Plant kinds as a population: (members, kinds alive).
fn plants_of(wd: &World) -> Vec<d::Member> {
    let mut mass = vec![0.0f64; wd.species.len()];
    for i in 0..wd.w * wd.h {
        let p = wd.plant[i] as usize;
        if p != 0 {
            mass[p] += wd.bio[i] as f64;
        }
    }
    let mut out = Vec::new();
    for k in 1..wd.species.len() {
        if mass[k] > 0.0 {
            let s = &wd.species[k];
            let mut v: Vec<f64> = s.g.iter().map(|x| *x as f64).collect();
            v.push(s.vigour as f64);
            out.push(d::Member { v, w: mass[k] });
        }
    }
    out
}

struct Live {
    fields: Vec<FieldTrack>,
    pop_series: Vec<Vec<f64>>,
    pop_snaps: Vec<d::PopSnap>,
    mask: Vec<bool>,
    base: Vec<f64>,
    sw: usize,
    sh: usize,
}

fn shrink(v: &[f64], w: usize, h: usize) -> (Vec<f32>, usize, usize) {
    let (sw, sh) = ((w + 1) / 2, (h + 1) / 2);
    let mut out = vec![0.0f32; sw * sh];
    for y in 0..sh {
        for x in 0..sw {
            let (mut s, mut k) = (0.0, 0.0);
            for dy in 0..2 {
                for dx in 0..2 {
                    let (xx, yy) = (2 * x + dx, 2 * y + dy);
                    if xx < w && yy < h {
                        s += v[yy * w + xx];
                        k += 1.0;
                    }
                }
            }
            out[y * sw + x] = (s / k) as f32;
        }
    }
    (out, sw, sh)
}

impl Live {
    fn new(wd: &World) -> Live {
        let n = wd.w * wd.h;
        Live {
            fields: Vec::new(),
            pop_series: Vec::new(),
            pop_snaps: Vec::new(),
            mask: (0..n).map(|i| wd.is_sea(i)).collect(),
            base: wd.height.iter().map(|x| *x as f64).collect(),
            sw: 0,
            sh: 0,
        }
    }

    /// Read the world once a year (mid-summer).
    fn look(&mut self, wd: &World, year: usize, keep_pictures: bool) {
        let fl = fields_of(wd);
        if self.fields.is_empty() {
            for (k, l, _) in &fl {
                self.fields.push(FieldTrack { key: k.to_string(), label: l.clone(), stats: Vec::new(), small: Vec::new(), prev: None, prev2: None });
            }
        }
        for (ft, (_, _, v)) in self.fields.iter_mut().zip(fl.into_iter()) {
            let f = d::Field { w: wd.w, h: wd.h, v: &v, mask: Some(&self.mask), base: Some(&self.base) };
            let st = d::shape_stats(&f, ft.prev.as_deref(), ft.prev2.as_deref());
            ft.stats.push(st);
            let (sm, sw, sh) = shrink(&v, wd.w, wd.h);
            self.sw = sw;
            self.sh = sh;
            ft.small.push(if keep_pictures { sm } else { Vec::new() });
            ft.prev2 = ft.prev.take();
            ft.prev = Some(v);
        }
        let members = plants_of(wd);
        // Generic summaries of the population: count, effective count, weighted mean and spread
        // of each number.
        let tot: f64 = members.iter().map(|m| m.w).sum();
        let dims = GENES + 1;
        let mut row = vec![members.len() as f64, 0.0];
        if tot > 0.0 {
            row[1] = 1.0 / members.iter().map(|m| (m.w / tot) * (m.w / tot)).sum::<f64>();
        }
        for j in 0..dims {
            let m = if tot > 0.0 { members.iter().map(|x| x.v[j] * x.w).sum::<f64>() / tot } else { 0.0 };
            let s = if tot > 0.0 { (members.iter().map(|x| (x.v[j] - m) * (x.v[j] - m) * x.w).sum::<f64>() / tot).sqrt() } else { 0.0 };
            row.push(m);
            row.push(s);
        }
        self.pop_series.push(row);
        if year % 5 == 0 {
            self.pop_snaps.push(d::PopSnap { year, members });
        }
    }
}

/// Run a world with the recorder. Returns the world at the end, what was gathered and the time.
pub fn run_recorded(spec: &Spec, keep_pictures: bool) -> (World, Collected, f64) {
    let t0 = Instant::now();
    let cm = thread_cpu();
    let mut wd = spec.make();
    if prof() {
        eprintln!("profile CPU s: making the world {:.1}", thread_cpu() - cm);
    }
    let mut rec = Sampler::new();
    let mut live = Live::new(&wd);
    let spy = wd.steps_per_year();
    let q = wd.steps_for_days(90.0);
    let mut t_look = 0.0;
    let c_start = thread_cpu();
    let mut c_look = 0.0;
    for y in 0..spec.years {
        rec.advance(&mut wd, q);
        let tl = Instant::now();
        let cl = thread_cpu();
        live.look(&wd, y, keep_pictures);
        t_look += tl.elapsed().as_secs_f64();
        c_look += thread_cpu() - cl;
        rec.advance(&mut wd, spy - q);
    }
    let secs = t0.elapsed().as_secs_f64();
    if std::env::var("DISCOVER_PROFILE").is_ok() {
        eprintln!("profile: whole run {:.1}s, of which yearly look {:.1}s; CPU: run {:.1}s, look {:.1}s, telemetry samples {:.2}s", secs, t_look, thread_cpu() - c_start, c_look, rec.cpu);
    }
    let cg = thread_cpu();
    let col = gather(&wd, &rec, live, spec.years);
    if prof() {
        eprintln!("profile CPU s: gather {:.2}", thread_cpu() - cg);
    }
    (wd, col, secs)
}

/// Run the same world with no recorder at all.
pub fn run_plain(spec: &Spec) -> (World, f64) {
    let t0 = Instant::now();
    let mut wd = spec.make();
    let spy = wd.steps_per_year();
    wd.run(spy * spec.years as u64);
    (wd, t0.elapsed().as_secs_f64())
}

fn gather(wd: &World, rec: &Sampler, live: Live, years: usize) -> Collected {
    let mut series = Vec::new();
    // Telemetry: every column, whole map and per area; yearly means (fires: yearly sums).
    for (k, name) in NAMES.iter().enumerate() {
        let sum = *name == "fires";
        let yv = |f: &dyn Fn(usize, usize) -> f64| -> Vec<f64> {
            (0..years.min(rec.years()))
                .map(|y| {
                    let s: f64 = (0..4).map(|q| f(y, q)).sum();
                    if sum {
                        s
                    } else {
                        s / 4.0
                    }
                })
                .collect()
        };
        let whole = yv(&|y, q| rec.samples[y * 4 + q].0.all()[k]);
        series.push(Ser { key: format!("telemetry:{}", name), label: telemetry_label(name).to_string(), region: None, v: whole });
        for a in 0..AX * AY {
            let v = yv(&|y, q| rec.samples[y * 4 + q].1[a].all()[k]);
            series.push(Ser { key: format!("telemetry:{}", name), label: telemetry_label(name).to_string(), region: Some(a), v });
        }
    }
    // The books: every flow, every stock held in the world (boundaries and sinks are only their
    // flows), whole and per area.
    let ys = &wd.book.years;
    let ny = ys.len().min(years);
    for (f, fd) in FLOWS.iter().enumerate() {
        let whole: Vec<f64> = (0..ny).map(|y| ys[y].flow(f)).collect();
        series.push(Ser { key: format!("flow:{}", fd.name), label: format!("yearly flow \"{}\"", fd.name), region: None, v: whole });
        for a in 0..NA {
            let v: Vec<f64> = (0..ny).map(|y| ys[y].flows[f * NA + a]).collect();
            series.push(Ser { key: format!("flow:{}", fd.name), label: format!("yearly flow \"{}\"", fd.name), region: Some(a), v });
        }
    }
    for (s, sd) in STOCKS.iter().enumerate() {
        if sd.role != Role::Store {
            continue;
        }
        let whole: Vec<f64> = (0..ny).map(|y| ys[y].held(s)).collect();
        series.push(Ser { key: format!("stock:{}", sd.name), label: sd.name.to_string(), region: None, v: whole });
        if sd.place == Place::Cells {
            for a in 0..NA {
                let v: Vec<f64> = (0..ny).map(|y| ys[y].held[s * NA + a]).collect();
                series.push(Ser { key: format!("stock:{}", sd.name), label: sd.name.to_string(), region: Some(a), v });
            }
        }
    }
    // Population summaries.
    let dims: Vec<String> = GENE_WORDS.iter().map(|s| s.to_string()).chain(std::iter::once("vigour".to_string())).collect();
    let mut plabels = vec!["number of plant kinds".to_string(), "effective number of plant kinds".to_string()];
    let mut pkeys = vec!["pop:plants:count".to_string(), "pop:plants:effective".to_string()];
    for dn in &dims {
        plabels.push(format!("mean {} of plants (by mass)", dn));
        plabels.push(format!("spread of {} among plants", dn));
        pkeys.push(format!("pop:plants:mean:{}", dn));
        pkeys.push(format!("pop:plants:spread:{}", dn));
    }
    for j in 0..pkeys.len() {
        let v: Vec<f64> = live.pop_series.iter().map(|r| r[j]).collect();
        series.push(Ser { key: pkeys[j].clone(), label: plabels[j].clone(), region: None, v });
    }
    let main: Vec<(String, Vec<f64>)> = series
        .iter()
        .filter(|s| s.region.is_none() && !s.key.starts_with("flow:") && !s.key.starts_with("pop:plants:spread"))
        .map(|s| (s.key.clone(), s.v.iter().map(|x| if x.is_finite() { *x } else { 0.0 }).collect()))
        .collect();
    // Drop series that never move or hold non-finite numbers. A series that mostly sits at one
    // value (no fire here this year) is judged by how often it leaves it.
    series.retain(|s| s.v.iter().all(|x| x.is_finite()) && d::sd(&s.v) > 0.0);
    for s in series.iter_mut() {
        if let Some(o) = d::intermittent(&s.v) {
            s.v = o;
            s.key = format!("often:{}", s.key);
            s.label = format!("how often {} happens (share of the last {} years)", s.label, d::OFTEN_W);
        }
    }
    series.retain(|s| d::sd(&s.v) > 0.0);
    let (_, summary) = d::kinds(&live.pop_snaps);
    Collected {
        w: wd.w,
        h: wd.h,
        sw: live.sw,
        sh: live.sh,
        series,
        fields: live.fields,
        pops: vec![PopTrack { key: "pop:plants".into(), label: "plant kinds".into(), dims, snaps: live.pop_snaps }],
        events: Vec::new(),
        cluster_summary: summary,
        main,
    }
}

// ---------------------------------------------------------------- findings

fn fmt(x: f64) -> String {
    let a = x.abs();
    if a == 0.0 {
        "0".into()
    } else if a >= 1e5 || a < 1e-3 {
        format!("{:.3e}", x)
    } else if a >= 100.0 {
        format!("{:.0}", x)
    } else if a >= 1.0 {
        format!("{:.2}", x)
    } else {
        format!("{:.3}", x)
    }
}

fn excerpt(v: &[f64], year: usize) -> (usize, Vec<f64>) {
    if v.len() <= 300 {
        (0, v.to_vec())
    } else {
        let a = year.saturating_sub(120);
        let b = (year + 80).min(v.len());
        (a, v[a..b].to_vec())
    }
}

fn where_of(r: Option<usize>) -> String {
    match r {
        Some(a) => format!(" in {}", region_name(a)),
        None => " over the whole map".to_string(),
    }
}

pub const SCORE_CAP: f64 = 20.0;

/// CPU seconds used by the calling thread (Linux), for profiling under a shared machine.
pub fn thread_cpu() -> f64 {
    let t = std::fs::read_to_string("/proc/thread-self/stat").unwrap_or_default();
    let rest = t.rsplit_once(')').map(|x| x.1).unwrap_or("");
    let f: Vec<&str> = rest.split_whitespace().collect();
    if f.len() > 13 {
        (f[11].parse::<f64>().unwrap_or(0.0) + f[12].parse::<f64>().unwrap_or(0.0)) / 100.0
    } else {
        0.0
    }
}
fn prof() -> bool {
    std::env::var("DISCOVER_PROFILE").is_ok()
}

fn base_finding(spec: &Spec, h: &d::Hit) -> Finding {
    Finding {
        world: spec.code,
        settings: spec.set.clone(),
        years: spec.years,
        w: spec.w,
        detector: h.detector.to_string(),
        sub: h.sub.to_string(),
        year: h.year,
        region: None,
        place: h.place,
        quantities: Vec::new(),
        labels: Vec::new(),
        // Scores are capped: a first fire in an area can be a million times its quiet past, and
        // that should not drown everything else when sorting.
        score: h.score.min(SCORE_CAP),
        dir: h.dir,
        size: h.size,
        timescale: h.timescale,
        nums: h.nums.iter().map(|(k, v)| (k.to_string(), *v)).collect(),
        excerpt: Vec::new(),
        picture: None,
        sentence: String::new(),
        signature: String::new(),
        also: Vec::new(),
    }
}

fn series_sentence(spec: &Spec, s: &Ser, h: &d::Hit) -> String {
    let lead = format!("In world {}, around year {}, {}{}", spec.code, h.year + 1, s.label, where_of(s.region));
    let num = |k: &str| h.nums.iter().find(|p| p.0 == k).map(|p| p.1).unwrap_or(f64::NAN);
    match (h.detector, h.sub) {
        ("out of range", "high") => format!("{} rose above anything seen since year {}: {} against a previous high of {} (past spread {}).", lead, d::SETTLE + 1, fmt(num("value")), fmt(num("previous high")), fmt(num("past spread"))),
        ("out of range", _) => format!("{} fell below anything seen since year {}: {} against a previous low of {} (past spread {}).", lead, d::SETTLE + 1, fmt(num("value")), fmt(num("previous low")), fmt(num("past spread"))),
        ("change of regime", "level") => format!("{} stepped {} by {} and stayed there for at least {} years ({:.1} times what its year-to-year noise allows).", lead, if h.dir > 0 { "up" } else { "down" }, fmt(num("step").abs()), d::REGIME_W, num("z")),
        ("change of regime", "trend") => format!("{} changed course: its trend went from {} to {} a year, and held for at least {} years.", lead, fmt(num("trend before per year")), fmt(num("trend after per year")), d::REGIME_W),
        ("change of regime", _) => format!("{} became {} from year to year: its spread went from {} to {}.", lead, if h.dir > 0 { "more jumpy" } else { "steadier" }, fmt(num("spread before")), fmt(num("spread after"))),
        ("new rhythm", "onset") => format!("{} began rising and falling every {} years; before that it was steady (cycle strength {:.2}, before {:.2}).", lead, h.timescale, num("cycle strength"), num("strength before")),
        ("new rhythm", _) => format!("{} changed the length of its cycle from {} to {} years.", lead, num("period before"), num("period after")),
        ("broken forecast", _) => format!("{} stopped following its own history: over the next {} years it missed what its past predicted by {:.1} times its usual error.", lead, d::FORECAST_BLOCK, num("error over fit error (squared)").sqrt()),
        _ => format!("{}: {} {}.", lead, h.detector, h.sub),
    }
}

/// Run every detector on what was gathered and write the findings.
pub fn detect(spec: &Spec, c: &Collected) -> Vec<Finding> {
    let mut out = Vec::new();
    let mut pc = [0.0f64; 8];
    // Series detectors.
    for s in &c.series {
        let c0 = thread_cpu();
        let mut hits = d::out_of_range(&s.v);
        let c1 = thread_cpu();
        hits.extend(d::regime(&s.v));
        let c2 = thread_cpu();
        hits.extend(d::rhythm(&s.v));
        let c3 = thread_cpu();
        hits.extend(d::forecast(&s.v));
        let c4 = thread_cpu();
        pc[0] += c1 - c0;
        pc[1] += c2 - c1;
        pc[2] += c3 - c2;
        pc[3] += c4 - c3;
        for h in hits {
            let mut f = base_finding(spec, &h);
            f.region = s.region;
            f.quantities = vec![s.key.clone()];
            f.labels = vec![s.label.clone()];
            f.excerpt = vec![{
                let (a, v) = excerpt(&s.v, h.year);
                (s.label.clone(), a, v)
            }];
            f.sentence = series_sentence(spec, s, &h);
            out.push(f);
        }
    }
    let c5 = thread_cpu();
    // Links: whole-map series with each other, and within each area the telemetry columns.
    let mut groups: Vec<Vec<usize>> = vec![c.series.iter().enumerate().filter(|(_, s)| s.region.is_none()).map(|(i, _)| i).collect()];
    for a in 0..AX * AY {
        groups.push(c.series.iter().enumerate().filter(|(_, s)| s.region == Some(a) && s.key.starts_with("telemetry:")).map(|(i, _)| i).collect());
    }
    for g in &groups {
        for x in 0..g.len() {
            for y in x + 1..g.len() {
                let (a, b) = (&c.series[g[x]], &c.series[g[y]]);
                for h in d::link(&a.v, &b.v) {
                    let lag = h.nums[1].1;
                    let (lead, follow) = if lag >= 0.0 { (a, b) } else { (b, a) };
                    let mut f = base_finding(spec, &h);
                    f.region = a.region;
                    f.quantities = vec![a.key.clone(), b.key.clone()];
                    f.labels = vec![a.label.clone(), b.label.clone()];
                    f.excerpt = vec![{
                        let (s0, v) = excerpt(&a.v, h.year);
                        (a.label.clone(), s0, v)
                    }, {
                        let (s0, v) = excerpt(&b.v, h.year);
                        (b.label.clone(), s0, v)
                    }];
                    let lagtxt = if lag == 0.0 { "in the same year".to_string() } else { format!("{} follows {} by {} year{}", follow.label, lead.label, lag.abs(), if lag.abs() == 1.0 { "" } else { "s" }) };
                    f.sentence = format!(
                        "In world {}, around year {}, {} and {}{} began moving {} (correlation of yearly changes {:.2}; before, never above {:.2}): {}.",
                        spec.code,
                        h.year + 1,
                        a.label,
                        b.label,
                        where_of(a.region),
                        if h.dir > 0 { "together" } else { "in opposite directions" },
                        h.nums[0].1,
                        h.nums[2].1,
                        lagtxt
                    );
                    out.push(f);
                }
            }
        }
    }
    pc[4] = thread_cpu() - c5;
    let c6 = thread_cpu();
    // Shapes on the map.
    for ft in &c.fields {
        for (k, stat) in d::SHAPE_STATS.iter().enumerate() {
            let v: Vec<f64> = ft.stats.iter().map(|s| s[k]).collect();
            for h in d::new_shape(&v) {
                let mut f = base_finding(spec, &h);
                f.sub = format!("{} {}", stat, h.sub);
                f.quantities = vec![format!("field:{}:{}", ft.key, stat)];
                f.labels = vec![format!("{} in {}", stat, ft.label)];
                let y = h.year;
                if y >= 1 && !ft.small[y].is_empty() {
                    let a: Vec<f64> = ft.small[y].iter().map(|x| *x as f64).collect();
                    let b: Vec<f64> = ft.small[y - 1].iter().map(|x| *x as f64).collect();
                    let (px, py) = d::change_centre(c.sw, c.sh, &a, &b, None);
                    f.place = Some((px * 2.0, py * 2.0));
                    f.region = Some(((py * 2.0) as usize * AY / c.h).min(AY - 1) * AX + ((px * 2.0) as usize * AX / c.w).min(AX - 1));
                    f.picture = Some((c.sw, c.sh, ft.small[y].clone(), ft.small[y - 1].clone()));
                }
                f.excerpt = vec![{
                    let (s0, e) = excerpt(&v, y);
                    (f.labels[0].clone(), s0, e)
                }];
                let word = match *stat {
                    "bands" => "stripes running one way (how much more it changes across than along)",
                    "sharp edges" => "sharp edges not explained by height",
                    "patches" => "separate patches of its highest values",
                    "isolated patches" => "small isolated patches of its highest values",
                    "rings" => "rings (patches of high values with a hole)",
                    _ => "a moving front (this year's change is last year's, moved over)",
                };
                f.sentence = format!(
                    "In world {}, around year {}, {} on the map showed {} beyond anything seen before: {} = {} against a past {} of {}{}.",
                    spec.code,
                    y + 1,
                    ft.label,
                    word,
                    stat,
                    fmt(h.nums[0].1),
                    if h.dir > 0 { "high" } else { "low" },
                    fmt(if h.dir > 0 { h.nums[1].1 } else { h.nums[2].1 }),
                    f.region.map(|a| format!(", changing most in {}", region_name(a))).unwrap_or_default()
                );
                out.push(f);
            }
        }
    }
    pc[5] = thread_cpu() - c6;
    let c7 = thread_cpu();
    // Populations.
    for p in &c.pops {
        let (hits, _) = d::kinds(&p.snaps);
        let numbers = |v: &[f64]| -> String { p.dims.iter().zip(v.iter()).map(|(n, x)| format!("{} {:.2}", n, x)).collect::<Vec<_>>().join(", ") };
        for h in hits {
            let mut f = base_finding(spec, &h);
            f.quantities = vec![p.key.clone()];
            f.labels = vec![p.label.clone()];
            let num = |k: &str| h.nums.iter().find(|q| q.0 == k).map(|q| q.1).unwrap_or(f64::NAN);
            let lead = format!("In world {}, around year {}", spec.code, h.year + 1);
            f.sentence = match h.sub {
                "far" => format!("{}, a new group of {} appeared, further from every group seen before than any had been (distance {:.2}), holding {:.1}% of the mass; its numbers: {}.", lead, p.label, num("distance to nearest kind ever seen"), 100.0 * num("share"), numbers(&h.vec)),
                "split" => format!("{}, a group of {} split in two and the two stayed apart (distance {:.2} at the split, {:.2} later); the new branch: {}.", lead, p.label, num("distance at split"), num("distance now"), numbers(&h.vec)),
                "extinction" => format!("{}, a group of {} that had lasted {} years died out (largest share {:.1}%); its numbers: {}.", lead, p.label, num("years lived"), 100.0 * num("largest share"), numbers(&h.vec)),
                _ => format!("{}, a group of {} grew from {:.1}% to {:.1}% of the mass in {} years; its numbers: {}.", lead, p.label, 100.0 * num("share before"), 100.0 * num("share now"), h.timescale, numbers(&h.vec)),
            };
            out.push(f);
        }
        for h in d::extremes(&p.snaps) {
            let j = h.other.unwrap_or(0);
            let mut f = base_finding(spec, &h);
            f.quantities = vec![format!("{}:{}", p.key, p.dims[j])];
            f.labels = vec![format!("{} of {}", p.dims[j], p.label)];
            f.sentence = format!(
                "In world {}, around year {}, {} reached a {} {} of {:.3}, past the old record of {:.3} (range seen so far {:.3}).",
                spec.code,
                h.year + 1,
                p.label,
                if h.dir > 0 { "highest" } else { "lowest" },
                p.dims[j],
                h.nums[0].1,
                h.nums[1].1,
                h.nums[2].1
            );
            out.push(f);
        }
    }
    pc[6] = thread_cpu() - c7;
    if prof() {
        eprintln!("profile CPU s: out of range {:.2}, regime {:.2}, rhythm {:.2}, forecast {:.2}, links {:.2}, shapes {:.2}, populations {:.2}; {} series", pc[0], pc[1], pc[2], pc[3], pc[4], pc[5], pc[6], c.series.len());
    }
    // Events (empty until animals).
    for h in d::interactions(&c.events).into_iter().chain(d::habits(&c.events)) {
        let mut f = base_finding(spec, &h);
        f.quantities = vec!["events".into()];
        f.labels = vec!["events".into()];
        f.sentence = format!("In world {}, around year {}, {} ({}): {:?}.", spec.code, h.year + 1, h.detector, h.sub, h.nums);
        out.push(f);
    }
    for f in out.iter_mut() {
        f.signature = crate::archive::signature(f);
    }
    crate::archive::group(out)
}

/// Short description of a finished world for the novelty search: for each main series (whole-map
/// telemetry, stocks and population summaries) its final level, trend and variability; the
/// number and spread of plant clusters; and the count of findings by detector.
pub fn descriptor(c: &Collected, findings: &[Finding]) -> (Vec<String>, Vec<f64>) {
    let mut names = Vec::new();
    let mut v = Vec::new();
    for (key, sv) in &c.main {
        let n = sv.len().max(1);
        let tail = &sv[n.saturating_sub(10)..];
        let half = &sv[n / 2..];
        let lvl = d::mean(tail);
        let scale = d::mean(&sv.iter().map(|x| x.abs()).collect::<Vec<_>>()) + 1e-12;
        let (sl, _) = d::linfit(half);
        let dv: Vec<f64> = (1..sv.len()).map(|i| sv[i] - sv[i - 1]).collect();
        names.push(format!("{} level", key));
        v.push(lvl);
        names.push(format!("{} trend", key));
        v.push(sl * 100.0 / scale);
        names.push(format!("{} variability", key));
        v.push(d::sd(&dv) / scale);
    }
    let last = c.cluster_summary.last().cloned().unwrap_or((0, 0, 0.0));
    names.push("plant clusters".into());
    v.push(last.1 as f64);
    names.push("plant cluster spread".into());
    v.push(last.2);
    for det in crate::archive::DETECTORS {
        names.push(format!("findings: {}", det));
        v.push(findings.iter().filter(|f| f.detector == det).count() as f64);
    }
    (names, v)
}

/// One world, recorded and judged.
pub struct WorldResult {
    pub spec: Spec,
    pub findings: Vec<Finding>,
    pub desc_names: Vec<String>,
    pub desc: Vec<f64>,
    pub fingerprint: u64,
    pub secs_run: f64,
    pub secs_detect: f64,
}

pub fn discover_world(spec: &Spec, keep_pictures: bool) -> WorldResult {
    let (wd, col, secs_run) = run_recorded(spec, keep_pictures);
    let t = Instant::now();
    let cd = thread_cpu();
    let findings = detect(spec, &col);
    let (desc_names, desc) = descriptor(&col, &findings);
    if prof() {
        eprintln!("profile CPU s: detect + descriptor {:.2}", thread_cpu() - cd);
    }
    WorldResult { spec: spec.clone(), findings, desc_names, desc, fingerprint: fickle_core::observe::fingerprint(&wd), secs_run, secs_detect: t.elapsed().as_secs_f64() }
}
