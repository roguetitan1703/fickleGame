//! Generated-world runs: the tracker that measures outcomes over time, the dial sweep (Part C) and
//! the discovery run (Part D).

use crate::detect::{self, Anomaly, Watch};
use crate::sim::{Settings, Sim, FREEZE};
use crate::util::{corr, g, mean, median, percentile, sd, slope, write_png, LabRng};

pub const MAP_W: usize = 256;
pub const MAP_H: usize = 160;

/// The 12 outcomes.
pub const OUTCOMES: [&str; 12] = ["rain on land", "fresh water", "ice", "dry share", "planted share", "tall share", "plant mass", "fires per decade", "kinds", "soil nutrients", "land temperature", "books error"];

/// One season's sample of a generated world.
#[derive(Clone, Debug, Default)]
pub struct Sample {
    pub fresh: f64,
    pub ice: f64,
    pub dry: f64,
    pub planted: f64,
    pub tall: f64,
    pub mass: f64,
    pub kinds: f64,
    pub nutr: f64,
    pub land_temp: f64,
    pub books: f64,
    pub land: f64,
}

pub struct Tracker {
    pub samples: Vec<Sample>,
    /// Per year: rain per land cell, cells lit, fire outbreaks (days when burning went from none to some).
    pub rain_year: Vec<f64>,
    pub lit_year: Vec<f64>,
    pub outbreaks_year: Vec<f64>,
    rain_acc: f64,
    lit0: u64,
    outbreaks: f64,
    was_burning: bool,
    land_cells: f64,
    /// Per year, share of each plant form on land (for extinction).
    pub forms_year: Vec<Vec<f64>>,
}

pub const FORMS: [&str; 8] = ["moss", "grass", "herb", "shrub", "tree", "cane", "reed", "waterweed"];

pub fn sample(sim: &Sim) -> Sample {
    let (h, wat, heat, moist, plant, tall, bio, nutr) = (sim.read("height"), sim.read("water"), sim.read("heat"), sim.read("moist"), sim.read("plant"), sim.read("tall"), sim.read("bio"), sim.read("nutr"));
    let sea = sim.sea_level();
    let mut s = Sample::default();
    let (mut land, mut tsum, mut tn) = (0.0f64, 0.0f64, 0.0f64);
    let mut kinds = std::collections::HashSet::new();
    for i in 0..h.len() {
        let w = wat[i];
        if w > 0.08 {
            if heat[i] < FREEZE {
                s.ice += 1.0;
            } else if h[i] + w > sea + 30.0 {
                s.fresh += 1.0;
            }
        }
        if h[i] >= sea - 12.0 {
            tsum += heat[i];
            tn += 1.0;
        }
        if w < 0.12 {
            land += 1.0;
            if moist[i] < 0.15 {
                s.dry += 1.0;
            }
            if plant[i] > 0.0 {
                s.planted += 1.0;
            }
            s.tall += tall[i];
            s.nutr += nutr[i];
        }
        s.mass += bio[i];
        if plant[i] > 0.0 {
            kinds.insert(plant[i] as u64);
        }
    }
    let l = f64::max(land, 1.0);
    s.dry /= l;
    s.planted /= l;
    s.tall /= l;
    s.nutr /= l;
    s.land = land;
    s.kinds = kinds.len() as f64;
    s.land_temp = tsum / tn.max(1.0);
    let t = sim.totals();
    s.books = t.books_water.abs().max(t.books_nutr.abs());
    s
}

impl Tracker {
    pub fn new(sim: &Sim) -> Tracker {
        let h = sim.read("height");
        let sea = sim.sea_level();
        let land = h.iter().filter(|x| **x >= sea - 12.0).count() as f64;
        Tracker { samples: Vec::new(), rain_year: Vec::new(), lit_year: Vec::new(), outbreaks_year: Vec::new(), rain_acc: 0.0, lit0: sim.burnt_ever(), outbreaks: 0.0, was_burning: false, land_cells: land, forms_year: Vec::new() }
    }
    /// Call before each day's step.
    pub fn before(&mut self, sim: &Sim) {
        if sim.day() % 90 == 0 {
            self.samples.push(sample(sim));
        }
    }
    /// Call after each day's step.
    pub fn after(&mut self, sim: &Sim) {
        if sim.rain_today > 0.0 {
            let r = sim.read("rain_today");
            let h = sim.read("height");
            let sea = sim.sea_level();
            for i in 0..r.len() {
                if h[i] >= sea - 12.0 {
                    self.rain_acc += r[i];
                }
            }
        }
        let b = sim.burning() > 0;
        if b && !self.was_burning {
            self.outbreaks += 1.0;
        }
        self.was_burning = b;
        if sim.day() % 360 == 0 {
            self.rain_year.push(self.rain_acc / self.land_cells.max(1.0));
            self.rain_acc = 0.0;
            let lit = sim.burnt_ever();
            self.lit_year.push((lit - self.lit0) as f64);
            self.lit0 = lit;
            self.outbreaks_year.push(self.outbreaks);
            self.outbreaks = 0.0;
            self.forms_year.push(form_shares(sim));
        }
    }
    pub fn years(&self) -> usize {
        self.rain_year.len()
    }
    /// Yearly mean of a sample quantity.
    pub fn yearly(&self, f: impl Fn(&Sample) -> f64) -> Vec<f64> {
        let y = self.samples.len() / 4;
        (0..y).map(|k| self.samples[k * 4..k * 4 + 4].iter().map(&f).sum::<f64>() / 4.0).collect()
    }
    /// The 12 outcomes averaged over the last `n` years.
    pub fn outcomes(&self, n: usize) -> Vec<f64> {
        let y = self.years().min(self.samples.len() / 4);
        let n = n.min(y).max(1);
        let last = |v: Vec<f64>| mean(&v[v.len().saturating_sub(n)..]);
        vec![
            last(self.rain_year.clone()),
            last(self.yearly(|s| s.fresh)),
            last(self.yearly(|s| s.ice)),
            last(self.yearly(|s| s.dry)),
            last(self.yearly(|s| s.planted)),
            last(self.yearly(|s| s.tall)),
            last(self.yearly(|s| s.mass)),
            last(self.outbreaks_year.clone()) * 10.0,
            last(self.yearly(|s| s.kinds)),
            last(self.yearly(|s| s.nutr)),
            last(self.yearly(|s| s.land_temp)),
            self.samples.iter().map(|s| s.books).fold(0.0, f64::max),
        ]
    }
}

pub fn form_shares(sim: &Sim) -> Vec<f64> {
    let wat = sim.read("water");
    let land = wat.iter().filter(|w| **w < 0.12).count().max(1) as f64;
    let mut v = vec![0.0; FORMS.len()];
    for k in sim.kinds() {
        if let Some(p) = FORMS.iter().position(|f| *f == k.form) {
            v[p] += k.cells as f64;
        }
    }
    v.iter().map(|x| x / land).collect()
}

/// Run a generated world for `years`, with an optional intervention, tracking everything.
pub struct WorldRun {
    pub sim: Sim,
    pub tracker: Tracker,
    pub watch: Watch,
}

#[derive(Clone, Debug)]
pub struct Event {
    pub kind: String,
    pub year: u64,
    pub x: f32,
    pub y: f32,
}

impl Event {
    pub fn flags(&self) -> String {
        format!("--event {} --event-year {} --event-x {} --event-y {}", self.kind, self.year, self.x, self.y)
    }
}

pub const EVENTS: [&str; 5] = ["mountains", "flood", "drought", "firestorm", "clear"];

fn apply_event(sim: &mut Sim, e: &Event, rng: &mut LabRng) {
    match e.kind.as_str() {
        "mountains" => {
            // A range 80 cells long through (x, y), running at a slant; raised about 360 m along its spine.
            for k in 0..27 {
                let t = k as f32 * 3.0 - 40.0;
                let (x, y) = (e.x + t * 0.8, e.y + t * 0.6);
                for _ in 0..10 {
                    sim.brush("raise", x, y, 6.0, 1.0);
                }
            }
        }
        "flood" => {
            for _ in 0..50 {
                sim.brush("water", e.x, e.y, 20.0, 1.0);
            }
        }
        "firestorm" => {
            let plant = sim.read("plant");
            let w = sim.w();
            let cand: Vec<usize> = (0..plant.len()).filter(|i| plant[*i] > 0.0).collect();
            for _ in 0..40 {
                if cand.is_empty() {
                    break;
                }
                let i = cand[rng.below(cand.len())];
                sim.brush("lightning", (i % w) as f32, (i / w) as f32, 1.0, 1.0);
            }
        }
        "clear" => sim.brush("clear", e.x, e.y, 25.0, 1.0),
        _ => {}
    }
}

pub fn run_world(seed: u64, s: &Settings, years: u64, event: Option<Event>, label: &str, replay: &str) -> WorldRun {
    let mut sim = Sim::generated(MAP_W, MAP_H, seed, s, false);
    let mut tracker = Tracker::new(&sim);
    let mut watch = Watch::new(&sim, label, replay, 90);
    let mut rng = LabRng::new(seed ^ 0xE7E7);
    for d in 0..years * 360 {
        if let Some(e) = &event {
            if d == e.year * 360 {
                if e.kind == "drought" {
                    sim.ctl.no_rain = true;
                } else {
                    apply_event(&mut sim, e, &mut rng);
                }
            }
            if e.kind == "drought" && d == (e.year + 10) * 360 {
                sim.ctl.no_rain = false;
            }
        }
        tracker.before(&sim);
        sim.step_day();
        watch.day(&sim);
        tracker.after(&sim);
    }
    tracker.samples.push(sample(&sim));
    watch.finish(&sim);
    WorldRun { sim, tracker, watch }
}

// ---------------- Part C: sweep ----------------

pub fn sweep_values(dial: &str) -> Vec<f32> {
    match dial {
        "sun" => vec![0.7, 0.85, 1.0, 1.15, 1.3, 1.45, 1.6],
        "radiation" => vec![0.0, 0.25, 0.5, 0.75, 1.0, 1.25, 1.5],
        "oxygen" => vec![0.10, 0.15, 0.20, 0.25, 0.30, 0.35, 0.40],
        "sea" => vec![-270.0, -180.0, -90.0, 0.0, 90.0, 180.0, 270.0],
        "tilt" => vec![0.0, 0.3, 0.6, 0.9, 1.2, 1.5, 1.8],
        other => crate::sim::table_sweep(other),
    }
}

pub struct SweepResult {
    pub md: String,
    pub anomalies: Vec<Anomaly>,
    pub cliffs: Vec<String>,
}

pub fn sweep(years: u64, seeds: &[u64], threads: usize) -> SweepResult {
    let dials = crate::sim::DIALS;
    let mut jobs = Vec::new();
    for d in dials {
        for (k, v) in sweep_values(d).iter().enumerate() {
            for s in seeds {
                jobs.push((d, k, *v, *s));
            }
        }
    }
    let total = jobs.len();
    let queue = std::sync::Mutex::new(jobs);
    let results = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|sc| {
        for _ in 0..threads.max(1) {
            sc.spawn(|| loop {
                let job = queue.lock().unwrap().pop();
                let Some((d, k, v, seed)) = job else { break };
                let mut st = Settings::default();
                st.set(d, v);
                let label = format!("sweep {}={} seed {}", d, v, seed);
                let replay = format!("fickle-lab replay --seed {} {} --years {}", seed, st.flags(), years);
                let r = run_world(seed, &st, years, None, &label, &replay);
                let o = r.tracker.outcomes(5);
                let mut res = results.lock().unwrap();
                res.push((d, k, v, seed, o, r.watch.anomalies.clone()));
                eprintln!("  sweep {}/{} {} = {} seed {}", res.len(), total, d, v, seed);
            });
        }
    });
    let res = results.into_inner().unwrap();
    let mut md = format!(
        "Each dial swept over 7 values on seeds {:?}, {} years each (256 by 160), other dials at their defaults. Outcomes are means over the last 5 years (fires per decade: outbreaks, counted as days when burning went from no cell to some cells, times 10; books error: the largest seen during the run).\n\nThe constants in the rules are written as literals inside the rule code (`{}` lists the 15 that matter most and where they live). Changing them from the lab would need a rule change, so only the dials are swept.\n\n",
        seeds,
        years,
        "Sim::key_constants"
    );
    md.push_str("| constant | value | where |\n|---|---|---|\n");
    for (a, b, c) in Sim::key_constants() {
        md.push_str(&format!("| {} | {} | {} |\n", a, b, c));
    }
    md.push('\n');
    let mut anomalies = Vec::new();
    let mut cliffs = Vec::new();
    for d in dials {
        let vals = sweep_values(d);
        md.push_str(&format!("#### Dial: {}\n\n| outcome | seed | {} |\n|---|---|{}\n", d, vals.iter().map(|v| format!("{}", v)).collect::<Vec<_>>().join(" | "), "---|".repeat(vals.len())));
        for (oi, on) in OUTCOMES.iter().enumerate() {
            for s in seeds {
                let mut row = Vec::new();
                for k in 0..vals.len() {
                    let r = res.iter().find(|r| r.0 == d && r.1 == k && r.3 == *s).unwrap();
                    row.push(r.4[oi]);
                }
                md.push_str(&format!("| {} | {} | {} |\n", on, s, row.iter().map(|v| g(*v)).collect::<Vec<_>>().join(" | ")));
                let (jumps, rev) = detect::cliffs(&row);
                for j in &jumps {
                    let txt = format!("{} vs {} seed {}: jump between {} and {}: {} -> {} (typical step {})", on, d, s, vals[*j], vals[j + 1], g(row[*j]), g(row[j + 1]), g(median(&row.windows(2).map(|p| (p[1] - p[0]).abs()).collect::<Vec<_>>())));
                    cliffs.push(format!("CLIFF {}", txt));
                    anomalies.push(Anomaly { detector: 6, field: on.to_string(), run: format!("sweep {} seed {}", d, s), x: -1, y: -1, day: years * 360, score: (row[j + 1] - row[*j]).abs() / (row.iter().map(|v| v.abs()).fold(0.0, f64::max) + 1e-12) * 10.0, text: format!("cliff: {}", txt), replay: format!("fickle-lab replay --seed {} --{} {} --years {}", s, d, vals[j + 1], years) });
                }
                for k in &rev {
                    let txt = format!("{} vs {} seed {}: reverses direction at {} ({} -> {} -> {})", on, d, s, vals[*k], g(row[k - 1]), g(row[*k]), g(row[k + 1]));
                    cliffs.push(format!("REVERSAL {}", txt));
                    anomalies.push(Anomaly { detector: 6, field: on.to_string(), run: format!("sweep {} seed {}", d, s), x: -1, y: -1, day: years * 360, score: 1.0, text: format!("reversal: {}", txt), replay: format!("fickle-lab replay --seed {} --{} {} --years {}", s, d, vals[*k], years) });
                }
            }
        }
        md.push('\n');
    }
    for r in &res {
        anomalies.extend(r.5.iter().cloned());
    }
    SweepResult { md, anomalies, cliffs }
}

// ---------------- Part D: discovery ----------------

pub const FEATURES: [&str; 34] = [
    "rain on land",
    "fresh water",
    "ice",
    "dry share",
    "planted share",
    "tall share",
    "plant mass",
    "fires per decade",
    "kinds",
    "soil nutrients",
    "land temperature",
    "books error",
    "spread of temperature across areas",
    "spread of soil wetness across areas",
    "spread of planted share across areas",
    "spread of tall share across areas",
    "lakes (5+ cells)",
    "largest lake (cells)",
    "longest fresh-water run (cells)",
    "plant regions (named groups >= 2% of land)",
    "moss share",
    "grass share",
    "herb share",
    "shrub share",
    "tree share",
    "cane share",
    "reed share",
    "waterweed share",
    "fire return time (years)",
    "seasonal swing of land temperature",
    "trend of planted share (per year, last 10)",
    "trend of soil nutrients (per year, last 10)",
    "trend of ice (per year, last 10)",
    "largest kind's share of land",
];

pub struct Explored {
    pub idx: usize,
    pub seed: u64,
    pub st: Settings,
    pub event: Option<Event>,
    pub feats: Vec<f64>,
    pub firsts: Vec<(&'static str, bool, String)>,
    pub series: Vec<(&'static str, Vec<f64>)>,
    pub anomalies: Vec<Anomaly>,
    pub replay: String,
    pub pic: String,
}

fn components(mask: &[bool], w: usize, h: usize) -> Vec<(usize, usize)> {
    // (size, span)
    let mut seen = vec![false; mask.len()];
    let mut out = Vec::new();
    for s in 0..mask.len() {
        if !mask[s] || seen[s] {
            continue;
        }
        let mut st = vec![s];
        seen[s] = true;
        let (mut n, mut x0, mut x1, mut y0, mut y1) = (0, w, 0, h, 0);
        while let Some(i) = st.pop() {
            n += 1;
            let (x, y) = (i % w, i / w);
            x0 = x0.min(x);
            x1 = x1.max(x);
            y0 = y0.min(y);
            y1 = y1.max(y);
            let mut go = |j: usize| {
                if mask[j] && !seen[j] {
                    seen[j] = true;
                    st.push(j);
                }
            };
            if x > 0 {
                go(i - 1);
            }
            if x + 1 < w {
                go(i + 1);
            }
            if y > 0 {
                go(i - w);
            }
            if y + 1 < h {
                go(i + w);
            }
        }
        out.push((n, (x1 - x0).max(y1 - y0) + 1));
    }
    out
}

pub fn describe(seed: u64, st: &Settings, event: Option<Event>, years: u64, idx: usize, out: &str) -> Explored {
    let replay = format!("fickle-lab replay --seed {} {} --years {}{}", seed, st.flags(), years, event.as_ref().map(|e| format!(" {}", e.flags())).unwrap_or_default());
    let label = format!("explore #{} seed {}", idx, seed);
    let mut r = run_world(seed, st, years, event.clone(), &label, &replay);
    let sim = &mut r.sim;
    let tr = &r.tracker;
    let (w, h) = (sim.w(), sim.h());
    let mut feats = tr.outcomes(5);
    // Regional spreads over the watch's areas (8 by 5), final state.
    let (hgt, wat, heat, moist, plant, tall) = (sim.read("height"), sim.read("water"), sim.read("heat"), sim.read("moist"), sim.read("plant"), sim.read("tall"));
    let sea = sim.sea_level();
    let mut ar: Vec<[f64; 5]> = vec![[0.0; 5]; 40];
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let a = (y * 5 / h) * 8 + x * 8 / w;
            if hgt[i] >= sea - 12.0 {
                ar[a][0] += heat[i];
                ar[a][4] += 1.0;
            }
            if wat[i] < 0.12 {
                ar[a][1] += moist[i];
                ar[a][2] += if plant[i] > 0.0 { 1.0 } else { 0.0 };
                ar[a][3] += tall[i];
            }
        }
    }
    let land_cells: Vec<f64> = (0..40)
        .map(|a| {
            let (x0, x1, y0, y1) = ((a % 8) * w / 8, (a % 8 + 1) * w / 8, (a / 8) * h / 5, (a / 8 + 1) * h / 5);
            let mut c = 0.0;
            for y in y0..y1 {
                for x in x0..x1 {
                    if wat[y * w + x] < 0.12 {
                        c += 1.0;
                    }
                }
            }
            c
        })
        .collect();
    for k in 0..4 {
        let v: Vec<f64> = (0..40)
            .filter(|a| if k == 0 { ar[*a][4] > 10.0 } else { land_cells[*a] > 10.0 })
            .map(|a| ar[a][k] / if k == 0 { ar[a][4] } else { land_cells[a] })
            .collect();
        feats.push(sd(&v));
    }
    let fresh: Vec<bool> = (0..w * h).map(|i| wat[i] > 0.08 && heat[i] >= FREEZE && hgt[i] + wat[i] > sea + 30.0).collect();
    let comps = components(&fresh, w, h);
    feats.push(comps.iter().filter(|c| c.0 >= 5).count() as f64);
    let largest = comps.iter().map(|c| c.0).max().unwrap_or(0) as f64;
    feats.push(largest);
    feats.push(comps.iter().map(|c| c.1).max().unwrap_or(0) as f64);
    let kinds = sim.kinds();
    let land = wat.iter().filter(|x| **x < 0.12).count().max(1) as f64;
    let mut groups: Vec<(String, f64)> = Vec::new();
    for k in &kinds {
        match groups.iter_mut().find(|g| g.0 == k.name) {
            Some(g) => g.1 += k.cells as f64,
            None => groups.push((k.name.clone(), k.cells as f64)),
        }
    }
    feats.push(groups.iter().filter(|g| g.1 / land >= 0.02).count() as f64);
    let fs = form_shares(sim);
    feats.extend(fs.iter().cloned());
    let lit: f64 = tr.lit_year.iter().sum();
    feats.push(if lit > 0.0 { land * years as f64 / lit } else { 1e4 });
    let n = tr.samples.len();
    let last_year = &tr.samples[n.saturating_sub(5)..n - 1];
    let swing = if last_year.len() == 4 { last_year[1].land_temp - last_year[3].land_temp } else { 0.0 };
    feats.push(swing);
    let planted_y = tr.yearly(|s| s.planted);
    let nutr_y = tr.yearly(|s| s.nutr);
    let ice_y = tr.yearly(|s| s.ice);
    let mass_y = tr.yearly(|s| s.mass);
    let l10 = |v: &Vec<f64>| v[v.len().saturating_sub(10)..].to_vec();
    feats.push(slope(&l10(&planted_y)));
    feats.push(slope(&l10(&nutr_y)));
    feats.push(slope(&l10(&ice_y)));
    let top = kinds.iter().map(|k| k.cells).max().unwrap_or(0) as f64 / land;
    feats.push(top);

    // Firsts.
    let band = |y0: usize, y1: usize| -> (f64, f64, f64, f64, f64) {
        // (cells, ice cells, tall on land, land cells, )
        let (mut c, mut ice, mut tl, mut ld, mut sea_ice) = (0.0, 0.0, 0.0, 0.0, 0.0);
        for y in y0..y1 {
            for x in 0..w {
                let i = y * w + x;
                c += 1.0;
                if wat[i] > 0.08 && heat[i] < FREEZE {
                    ice += 1.0;
                    if hgt[i] < sea - 12.0 {
                        sea_ice += 1.0;
                    }
                }
                if wat[i] < 0.12 {
                    ld += 1.0;
                    tl += tall[i];
                }
            }
        }
        (c, ice, tl, ld, sea_ice)
    };
    let pole = band(0, h * 15 / 100);
    let equator = band(h * 85 / 100, h);
    // Winter ice at the equator: from the last winter sample we only have totals, so test the end state
    // and the coldest sample's whole-map ice.
    let mut coast = 0.0f64;
    let mut coast_desert = 0.0;
    for y in 1..h - 1 {
        for x in 1..w - 1 {
            let i = y * w + x;
            if hgt[i] < sea - 12.0 || wat[i] >= 0.12 {
                continue;
            }
            let near_sea = [i - 1, i + 1, i - w, i + w].iter().any(|j| hgt[*j] < sea - 12.0);
            if near_sea {
                coast += 1.0;
                if moist[i] < 0.1 && plant[i] == 0.0 {
                    coast_desert += 1.0;
                }
            }
        }
    }
    let sea_cells = hgt.iter().filter(|x| **x < sea - 12.0).count().max(1) as f64;
    let ice_all: Vec<f64> = tr.samples.iter().map(|s| s.ice).collect();
    let burnt_max = tr.lit_year.iter().cloned().fold(0.0, f64::max) / land;
    let f0 = tr.forms_year.first().cloned().unwrap_or_default();
    let f1 = tr.forms_year.last().cloned().unwrap_or_default();
    let extinct: Vec<&str> = (0..FORMS.len()).filter(|k| f0.get(*k).cloned().unwrap_or(0.0) >= 0.01 && f1.get(*k).cloned().unwrap_or(0.0) == 0.0).map(|k| FORMS[k]).collect();
    let decades: Vec<f64> = (0..nutr_y.len() / 10).map(|d| mean(&nutr_y[d * 10..d * 10 + 10])).collect();
    let nutr_falling = decades.len() >= 3 && decades.windows(2).all(|p| p[1] < p[0]);
    let mass_halved = (10..mass_y.len()).any(|k| mass_y[k] < 0.5 * mass_y[k - 10]);
    let swing_abs = swing.abs();
    let o = &feats;
    let firsts: Vec<(&'static str, bool, String)> = vec![
        ("a lake above 1000 cells", largest > 1000.0, format!("largest {}", largest)),
        ("no ice at all, ever", ice_all.iter().all(|v| *v == 0.0), format!("max ice {}", ice_all.iter().cloned().fold(0.0, f64::max))),
        ("a year with more than 30% of land burnt", burnt_max > 0.3, format!("worst year {:.1}%", burnt_max * 100.0)),
        ("a plant form went extinct (>= 1% of land in year 1, none at the end)", !extinct.is_empty(), extinct.join(", ")),
        ("tall plants at the pole (> 20% of polar land)", pole.2 / pole.3.max(1.0) > 0.2, format!("{:.1}%", 100.0 * pole.2 / pole.3.max(1.0))),
        ("ice at the equator (> 5% of the equatorial band, end state)", equator.1 / equator.0 > 0.05, format!("{:.1}%", 100.0 * equator.1 / equator.0)),
        ("desert on the coast (> 30% of coastal land dry and bare)", coast > 0.0 && coast_desert / coast > 0.3, format!("{:.1}%", 100.0 * coast_desert / coast.max(1.0))),
        ("soil nutrients falling every decade of the run", nutr_falling, decades.iter().map(|d| format!("{:.3}", d)).collect::<Vec<_>>().join(" > ")),
        ("one kind covers 80% of land", top > 0.8, format!("{:.1}%", top * 100.0)),
        ("no fire at all", lit == 0.0, format!("{} cells lit", lit)),
        ("planted share below 10%", o[4] < 0.1, format!("{:.1}%", o[4] * 100.0)),
        ("more than 200 kinds alive", o[8] > 200.0, format!("{}", o[8])),
        ("frozen sea (> 50% of sea cells ice, end state)", (pole.4 + equator.4 + band(h * 15 / 100, h * 85 / 100).4) / sea_cells > 0.5, String::new()),
        ("no fresh water at the end", fresh.iter().all(|b| !*b), String::new()),
        ("seasonal swing of land temperature above 30 degrees", swing_abs > 30.0, format!("{:.1}", swing)),
        ("books off by more than 1%", o[11] > 0.01, format!("{:.4}%", o[11] * 100.0)),
        ("mean land temperature above 30", o[10] > 30.0, format!("{:.1}", o[10])),
        ("water plants (reed + waterweed) above 20% of land", fs[6] + fs[7] > 0.2, format!("{:.1}%", (fs[6] + fs[7]) * 100.0)),
        ("tall plants on more than 60% of land", o[5] > 0.6, format!("{:.1}%", o[5] * 100.0)),
        ("more than 80% of land dry", o[3] > 0.8, format!("{:.1}%", o[3] * 100.0)),
        ("fresh water on more than 15% of land", o[1] > 0.15 * land, format!("{} cells", o[1])),
        ("plant mass fell by more than half within a decade", mass_halved, String::new()),
    ];
    let series: Vec<(&'static str, Vec<f64>)> = vec![
        ("planted", planted_y.clone()),
        ("tall", tr.yearly(|s| s.tall)),
        ("mass", mass_y.clone()),
        ("ice", ice_y.clone()),
        ("fresh", tr.yearly(|s| s.fresh)),
        ("land temp", tr.yearly(|s| s.land_temp)),
        ("soil nutr", nutr_y.clone()),
        ("dry", tr.yearly(|s| s.dry)),
        ("rain", tr.rain_year.clone()),
        ("cells lit", tr.lit_year.clone()),
        ("kinds", tr.yearly(|s| s.kinds)),
    ];
    let pic = format!("{}/explore/world-{:02}-seed{}.png", out, idx, seed);
    let (pw, ph, rgb) = sim.picture("natural", 2);
    write_png(&pic, pw, ph, &rgb);
    Explored { idx, seed, st: st.clone(), event, feats, firsts, series, anomalies: r.watch.anomalies.clone(), replay, pic }
}

pub fn random_world(k: usize, rng: &mut LabRng, years: u64) -> (u64, Settings, Option<Event>) {
    let seed = rng.u() % 1_000_000;
    let st = Settings {
        sun: rng.range(0.75, 1.35) as f32,
        radiation: rng.range(0.0, 1.5) as f32,
        oxygen: rng.range(0.12, 0.35) as f32,
        sea: rng.range(-240.0, 240.0) as f32,
        tilt: rng.range(0.0, 1.8) as f32,
        ..Settings::default()
    };
    let round = |v: f32| (v * 1000.0).round() / 1000.0;
    let st = Settings { sun: round(st.sun), radiation: round(st.radiation), oxygen: round(st.oxygen), sea: round(st.sea), tilt: round(st.tilt), ..Settings::default() };
    let ev = if k % 2 == 1 {
        let kind = EVENTS[rng.below(EVENTS.len())].to_string();
        let year = 5 + rng.below((years as usize).saturating_sub(10).max(1)) as u64;
        let year = year.min(years.saturating_sub(10).max(1));
        Some(Event { kind, year, x: rng.range(40.0, (MAP_W - 40) as f64) as f32, y: rng.range(30.0, (MAP_H - 30) as f64) as f32 })
    } else {
        None
    };
    (seed, st, ev)
}

pub struct ExploreResult {
    pub md: String,
    pub anomalies: Vec<Anomaly>,
    pub summary: String,
}

pub fn explore(n: usize, years: u64, threads: usize, out: &str) -> ExploreResult {
    let mut rng = LabRng::new(2026_11_24);
    let jobs: Vec<(usize, u64, Settings, Option<Event>)> = (0..n)
        .map(|k| {
            let (s, st, e) = random_world(k, &mut rng, years);
            (k, s, st, e)
        })
        .collect();
    let queue = std::sync::Mutex::new(jobs);
    let results = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|sc| {
        for _ in 0..threads.max(1) {
            sc.spawn(|| loop {
                let job = queue.lock().unwrap().pop();
                let Some((k, seed, st, ev)) = job else { break };
                let e = describe(seed, &st, ev, years, k, out);
                let mut r = results.lock().unwrap();
                r.push(e);
                eprintln!("  explore {}/{} (world {} seed {})", r.len(), n, k, seed);
            });
        }
    });
    let mut res = results.into_inner().unwrap();
    res.sort_by_key(|e| e.idx);
    let nf = FEATURES.len();
    // Standardise.
    let mut z = vec![vec![0.0; nf]; res.len()];
    let mut med = vec![0.0; nf];
    for f in 0..nf {
        let col: Vec<f64> = res.iter().map(|e| e.feats[f]).collect();
        let (m, s) = (mean(&col), sd(&col));
        med[f] = median(&col);
        for (k, e) in res.iter().enumerate() {
            z[k][f] = if s > 1e-12 { (e.feats[f] - m) / s } else { 0.0 };
        }
    }
    let dist = |a: &Vec<f64>, b: &Vec<f64>| a.iter().zip(b).map(|(x, y)| (x - y) * (x - y)).sum::<f64>().sqrt();
    let mut lone: Vec<(usize, f64)> = (0..res.len())
        .map(|k| {
            let mut d: Vec<f64> = (0..res.len()).filter(|j| *j != k).map(|j| dist(&z[k], &z[j])).collect();
            d.sort_by(|a, b| a.partial_cmp(b).unwrap());
            (k, mean(&d[..d.len().min(5)]))
        })
        .collect();
    lone.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    let mut md = format!(
        "{} worlds, {} years each (256 by 160). Settings drawn at random: sun 0.75-1.35, radiation 0-1.5, oxygen 0.12-0.35, sea -240 to 240 m, tilt 0-1.8. Every second world gets one intervention at a random year between 5 and {}: mountains (a slanted range 80 cells long raised about 360 m), flood (water brush radius 20, 50 times: about 0.2 deep), drought (LAB: no rain for 10 years), firestorm (40 lightning strikes on planted cells), clear (all plants removed in radius 25). Each end state is described by {} features, standardised; distance to a world's 5 nearest neighbours measures how unusual it is.\n\n",
        n,
        years,
        years.saturating_sub(10),
        nf
    );
    md.push_str("#### (i) The 10 worlds furthest from all others\n\n");
    let mut summary = String::new();
    for (rank, (k, d)) in lone.iter().take(10).enumerate() {
        let e = &res[*k];
        let mut tops: Vec<(usize, f64)> = (0..nf).map(|f| (f, z[*k][f])).collect();
        tops.sort_by(|a, b| b.1.abs().partial_cmp(&a.1.abs()).unwrap());
        let words: Vec<String> = tops.iter().take(4).map(|(f, zz)| format!("{} {} ({} vs median {}, z {:+.1})", if *zz > 0.0 { "high" } else { "low" }, FEATURES[*f], g(e.feats[*f]), g(med[*f]), zz)).collect();
        let fl: Vec<&str> = e.firsts.iter().filter(|f| f.1).map(|f| f.0).collect();
        let line = format!(
            "{}. world {} (seed {}), distance {:.2}. Settings: sun {} radiation {} oxygen {} sea {} tilt {}; intervention: {}. Unusual: {}.{} Replay: `{}`. Picture: {}",
            rank + 1,
            e.idx,
            e.seed,
            d,
            e.st.sun,
            e.st.radiation,
            e.st.oxygen,
            e.st.sea,
            e.st.tilt,
            e.event.as_ref().map(|v| format!("{} in year {} at ({:.0},{:.0})", v.kind, v.year, v.x, v.y)).unwrap_or("none".into()),
            words.join("; "),
            if fl.is_empty() { String::new() } else { format!(" Patterns: {}.", fl.join("; ")) },
            e.replay,
            e.pic.trim_start_matches("out/lab/")
        );
        md.push_str(&line);
        md.push_str("\n\n");
        summary.push_str(&line);
        summary.push('\n');
    }
    md.push_str("#### (ii) Firsts: patterns seen in fewer than 3% of worlds\n\n| pattern | worlds (of N) | which (world: measurement) |\n|---|---|---|\n");
    let npat = res[0].firsts.len();
    let mut rare = Vec::new();
    for p in 0..npat {
        let hits: Vec<String> = res.iter().filter(|e| e.firsts[p].1).map(|e| format!("{}: {}", e.idx, e.firsts[p].2)).collect();
        let share = hits.len() as f64 / res.len() as f64;
        md.push_str(&format!("| {} | {} | {} |\n", res[0].firsts[p].0, hits.len(), if hits.len() <= 6 { hits.join("; ") } else { format!("{} ...", hits[..6].join("; ")) }));
        if !hits.is_empty() && share < 0.03 {
            rare.push(format!("{}: {} of {} worlds ({})", res[0].firsts[p].0, hits.len(), res.len(), hits.join("; ")));
        }
    }
    md.push_str(&format!("\nRare (seen, but in fewer than 3% of worlds): {}\n\n", if rare.is_empty() { "none".into() } else { rare.join(" | ") }));
    summary.push_str(&format!("FIRSTS: {}\n", if rare.is_empty() { "none".into() } else { rare.join(" | ") }));
    // (iii) Pairs.
    md.push_str("#### (iii) Pairs of quantities whose year-to-year relationship changes sign between worlds\n\nFor each world, the correlation over its years of each pair of yearly series. Counted: worlds with correlation above +0.3 and below -0.3. Listed: pairs with at least 3 worlds on each side.\n\n| pair | worlds positive | worlds negative | median correlation |\n|---|---|---|---|\n");
    let ns = res[0].series.len();
    let mut pairs = Vec::new();
    for a in 0..ns {
        for b in a + 1..ns {
            let cs: Vec<f64> = res.iter().map(|e| corr(&e.series[a].1, &e.series[b].1)).collect();
            let pos = cs.iter().filter(|c| **c > 0.3).count();
            let neg = cs.iter().filter(|c| **c < -0.3).count();
            pairs.push((format!("{} / {}", res[0].series[a].0, res[0].series[b].0), pos, neg, median(&cs)));
        }
    }
    pairs.sort_by(|a, b| b.1.min(b.2).cmp(&a.1.min(a.2)));
    let mut mixed = Vec::new();
    for p in &pairs {
        if p.1 >= 3 && p.2 >= 3 {
            md.push_str(&format!("| {} | {} | {} | {:.2} |\n", p.0, p.1, p.2, p.3));
            mixed.push(format!("{} (+{} / -{})", p.0, p.1, p.2));
        }
    }
    summary.push_str(&format!("MIXED PAIRS: {}\n", mixed.join("; ")));
    md.push_str("\n#### All worlds\n\n| world | seed | sun | rad | O2 | sea | tilt | event | planted | tall | ice | fresh | dry | land temp | kinds | fires/decade |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|\n");
    for e in &res {
        md.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |\n",
            e.idx,
            e.seed,
            e.st.sun,
            e.st.radiation,
            e.st.oxygen,
            e.st.sea,
            e.st.tilt,
            e.event.as_ref().map(|v| format!("{} y{}", v.kind, v.year)).unwrap_or("-".into()),
            g(e.feats[4]),
            g(e.feats[5]),
            g(e.feats[2]),
            g(e.feats[1]),
            g(e.feats[3]),
            g(e.feats[10]),
            g(e.feats[8]),
            g(e.feats[7])
        ));
    }
    let _ = percentile(&[0.0], 0.5);
    let anomalies = res.iter().flat_map(|e| e.anomalies.iter().cloned()).collect();
    ExploreResult { md, anomalies, summary }
}

/// Re-run one world from its settings and save pictures; prints the features.
pub fn replay(args: &[String], out: &str) {
    use crate::util::arg;
    let seed: u64 = arg(args, "--seed", 1);
    let years: u64 = arg(args, "--years", 40);
    let d = Settings::default();
    let st = Settings { sun: arg(args, "--sun", d.sun), radiation: arg(args, "--radiation", d.radiation), oxygen: arg(args, "--oxygen", d.oxygen), sea: arg(args, "--sea", d.sea), tilt: arg(args, "--tilt", d.tilt), ..Settings::default() };
    let ev = args.iter().position(|a| a == "--event").map(|_| Event { kind: arg(args, "--event", String::new()), year: arg(args, "--event-year", 10), x: arg(args, "--event-x", 128.0), y: arg(args, "--event-y", 80.0) });
    let e = describe(seed, &st, ev, years, 999, out);
    for (f, v) in FEATURES.iter().zip(&e.feats) {
        println!("{:<48} {}", f, g(*v));
    }
    for f in &e.firsts {
        if f.1 {
            println!("pattern: {} {}", f.0, f.2);
        }
    }
    for a in &e.anomalies {
        println!("anomaly [{}] {}: {}", a.detector, a.field, a.text);
    }
    println!("picture {}", e.pic);
}
