//! Detectors that run on any simulation and turn what they see into ranked anomalies.
//!
//! 1 not-a-number, infinities, values outside a stated physical range
//! 2 conservation drift (water and nutrients)
//! 3 alternation in space (checkerboard) and in time (daily change flipping sign)
//! 4 stuck areas and runaway growth
//! 5 straight lines along a row or column (grid artefacts)
//! 6 cliffs in a swept response (in sweep.rs, it needs several runs)
//! 7 isolated extreme cells

use crate::sim::Sim;
use crate::util::{percentile, sd};

#[derive(Clone, Debug)]
pub struct Anomaly {
    pub detector: u8,
    pub field: String,
    pub run: String,
    pub x: i64,
    pub y: i64,
    pub day: u64,
    /// Bigger is worse. Only comparable within a detector; ranking also uses the detector's weight.
    pub score: f64,
    pub text: String,
    pub replay: String,
}

pub fn detector_name(d: u8) -> &'static str {
    match d {
        1 => "bad value",
        2 => "books drift",
        3 => "alternation",
        4 => "stuck / runaway",
        5 => "straight line",
        6 => "cliff in response",
        7 => "isolated extreme",
        _ => "?",
    }
}

/// How much each detector weighs in the ranking.
pub fn weight(a: &Anomaly) -> f64 {
    let base = match a.detector {
        1 => 1e6,
        2 => 1e5,
        3 => 1e4,
        4 => 1e3,
        6 => 1e3,
        5 => 1e2,
        _ => 1e1,
    };
    base * (1.0 + a.score.max(0.0).ln_1p())
}

/// Physical ranges (low, high). Below and above are both reported.
pub const RANGES: [(&str, f64, f64); 7] = [
    ("water", -1e-6, 6000.0),
    ("heat", -80.0, 1500.0),
    ("moist", -1e-6, 1.0001),
    ("nutr", -1e-6, 50.0),
    ("vapour", -1e-6, 4.0),
    ("bio", -1e-6, 2.01),
    ("rain", -1e-6, 1.0),
];

/// Fields watched in space and for stuck/runaway, with the smallest difference that counts.
pub const SPATIAL: [(&str, f64); 6] = [("water", 2e-5), ("moist", 1e-4), ("heat", 0.05), ("nutr", 1e-4), ("bio", 1e-3), ("vapour", 2e-5)];

/// Fields watched for alternation in time: (name, field read, smallest daily change that counts,
/// whether the field read is already the daily change). "water" is the net daily change of standing
/// water; "water_flow" is the change made by the flow rule alone that day (no rain, evaporation or
/// soaking), which separates bouncing in the flow from the two-day rhythm of the air step.
/// Map-edge cells and cells held as sea are skipped: the engine resets their water every day.
pub const TEMPORAL: [(&str, &str, f64, bool); 3] = [("water", "water", 2e-6, false), ("water_flow", "flow_change", 2e-6, true), ("moist", "moist", 1e-6, false)];

/// Fields searched for straight lines; `true` means the field is a yes/no map.
pub const LINE_FIELDS: [(&str, bool); 7] = [("water", false), ("moist", false), ("heat", false), ("nutr", false), ("bio", false), ("planted", true), ("tall", true)];

#[derive(Clone, Debug)]
pub struct Line {
    pub field: String,
    pub vertical: bool,
    pub pos: usize,
    pub start: usize,
    pub len: usize,
}

#[derive(Default, Clone)]
struct Worst {
    count: u64,
    score: f64,
    x: i64,
    y: i64,
    day: u64,
    value: f64,
    extra: String,
}
impl Worst {
    fn see(&mut self, score: f64, x: i64, y: i64, day: u64, value: f64, extra: String) {
        self.count += 1;
        if score > self.score || self.count == 1 {
            self.score = score;
            self.x = x;
            self.y = y;
            self.day = day;
            self.value = value;
            self.extra = extra;
        }
    }
}

pub struct Watch {
    pub run: String,
    pub replay: String,
    w: usize,
    h: usize,
    pub ax: usize,
    pub ay: usize,
    pub sample_every: u64,
    day0: u64,
    sea: f64,
    // Time alternation.
    prev_val: Vec<Vec<f64>>,
    skip: Vec<bool>,
    prev_d: Vec<Vec<f32>>,
    run_len: Vec<Vec<u16>>,
    run_start: Vec<Vec<u64>>,
    alt: Vec<Worst>,
    alt_cells: Vec<Vec<bool>>,
    /// Sum over cells of |change in water| for each day.
    pub abs_change_water: Vec<f64>,
    /// Count of cells whose water changed sign of change from yesterday, each day.
    pub flips_water: Vec<u32>,
    // Ranges.
    range: Vec<Worst>,
    nan: Vec<Worst>,
    // Books.
    pub books: Vec<(u64, f64, f64)>,
    // Area series: [field][area][sample], and the day of each sample.
    area: Vec<Vec<Vec<f64>>>,
    whole: Vec<Vec<f64>>,
    pub sample_days: Vec<u64>,
    checker: Vec<Worst>,
    extreme: Vec<Worst>,
    init_lines: Vec<Line>,
    pub lines: Vec<Line>,
    pub anomalies: Vec<Anomaly>,
    pub checker_cells_max: Vec<usize>,
}

impl Watch {
    pub fn new(sim: &Sim, run: &str, replay: &str, sample_every: u64) -> Watch {
        let (w, h) = (sim.w(), sim.h());
        let (ax, ay) = if w >= 128 { (8, 5) } else { (4, 4) };
        let n = w * h;
        let mut wt = Watch {
            run: run.into(),
            replay: replay.into(),
            w,
            h,
            ax,
            ay,
            sample_every,
            day0: sim.day(),
            sea: sim.sea_level(),
            prev_val: TEMPORAL.iter().map(|t| sim.read(t.1)).collect(),
            skip: skip_cells(sim),
            prev_d: vec![vec![0.0; n]; TEMPORAL.len()],
            run_len: vec![vec![0; n]; TEMPORAL.len()],
            run_start: vec![vec![0; n]; TEMPORAL.len()],
            alt: vec![Worst::default(); TEMPORAL.len()],
            alt_cells: vec![vec![false; n]; TEMPORAL.len()],
            abs_change_water: Vec::new(),
            flips_water: Vec::new(),
            range: vec![Worst::default(); RANGES.len()],
            nan: vec![Worst::default(); RANGES.len()],
            books: Vec::new(),
            area: vec![vec![Vec::new(); ax * ay]; SPATIAL.len()],
            whole: vec![Vec::new(); SPATIAL.len()],
            sample_days: Vec::new(),
            checker: vec![Worst::default(); SPATIAL.len()],
            extreme: vec![Worst::default(); SPATIAL.len()],
            init_lines: Vec::new(),
            lines: Vec::new(),
            anomalies: Vec::new(),
            checker_cells_max: vec![0; SPATIAL.len()],
        };
        wt.init_lines = find_lines(sim);
        wt.ranges(sim);
        wt.sample(sim);
        wt
    }

    /// Call after every day.
    pub fn day(&mut self, sim: &Sim) {
        let day = sim.day();
        let n = self.w * self.h;
        for (k, (_, f, floor, is_delta)) in TEMPORAL.iter().enumerate() {
            let v = sim.read(f);
            let mut abs = 0.0;
            let mut flips = 0u32;
            for i in 0..n {
                if self.skip[i] {
                    continue;
                }
                let d = if *is_delta { v[i] } else { v[i] - self.prev_val[k][i] };
                abs += d.abs();
                let pd = self.prev_d[k][i] as f64;
                if d.abs() > *floor && pd.abs() > *floor && d * pd < 0.0 {
                    flips += 1;
                    if self.run_len[k][i] == 0 {
                        self.run_start[k][i] = day - 1;
                        self.run_len[k][i] = 2;
                    } else {
                        self.run_len[k][i] = self.run_len[k][i].saturating_add(1);
                    }
                } else {
                    self.end_run(k, i, day);
                }
                self.prev_d[k][i] = if d.abs() > *floor { d as f32 } else { 0.0 };
            }
            self.prev_val[k] = v;
            if k == 0 {
                self.abs_change_water.push(abs);
                self.flips_water.push(flips);
            }
        }
        let every = if n <= 5000 { 1 } else { 5 };
        if (day - self.day0) % every == 0 {
            self.ranges(sim);
            let t = sim.totals();
            self.books.push((day, t.books_water, t.books_nutr));
        }
        if (day - self.day0) % self.sample_every == 0 {
            self.sample(sim);
        }
    }

    fn end_run(&mut self, k: usize, i: usize, day: u64) {
        let len = self.run_len[k][i];
        if len > 10 {
            let (x, y) = ((i % self.w) as i64, (i / self.w) as i64);
            self.alt[k].see(len as f64, x, y, self.run_start[k][i], len as f64, format!("ended day {}", day));
            self.alt_cells[k][i] = true;
        }
        self.run_len[k][i] = 0;
    }

    fn ranges(&mut self, sim: &Sim) {
        let day = sim.day();
        for (k, (f, lo, hi)) in RANGES.iter().enumerate() {
            let v = sim.read(f);
            for (i, x) in v.iter().enumerate() {
                let (cx, cy) = ((i % self.w) as i64, (i / self.w) as i64);
                if !x.is_finite() {
                    self.nan[k].see(1.0, cx, cy, day, *x, String::new());
                } else if *x < *lo || *x > *hi {
                    let over = if *x < *lo { lo - x } else { x - hi };
                    self.range[k].see(over / (hi - lo).abs().max(1e-9), cx, cy, day, *x, String::new());
                }
            }
        }
    }

    fn sample(&mut self, sim: &Sim) {
        let day = sim.day();
        self.skip = skip_cells(sim);
        self.sample_days.push(day);
        let (w, h) = (self.w, self.h);
        for (k, (f, floor)) in SPATIAL.iter().enumerate() {
            let v = sim.read(f);
            // Area means.
            for a in 0..self.ax * self.ay {
                let (x0, x1, y0, y1) = self.rect(a);
                let mut s = 0.0f64;
                let mut c = 0.0f64;
                for y in y0..y1 {
                    for x in x0..x1 {
                        s += v[y * w + x];
                        c += 1.0;
                    }
                }
                self.area[k][a].push(s / f64::max(c, 1.0));
            }
            self.whole[k].push(v.iter().sum::<f64>() / v.len() as f64);
            // Checkerboard: 4 by 4 windows, stride 2.
            let mut mask = vec![false; w * h];
            let mut first: Option<(usize, usize, f64)> = None;
            let mut y = 1;
            while y + 4 < h {
                let mut x = 1;
                while x + 4 < w {
                    let mut m = 0.0;
                    for dy in 0..4 {
                        for dx in 0..4 {
                            m += v[(y + dy) * w + x + dx];
                        }
                    }
                    m /= 16.0;
                    let (mut sp, mut sa) = (0.0, 0.0);
                    for dy in 0..4 {
                        for dx in 0..4 {
                            let d = v[(y + dy) * w + x + dx] - m;
                            let p = if (x + dx + y + dy) % 2 == 0 { 1.0 } else { -1.0 };
                            sp += p * d;
                            sa += d.abs();
                        }
                    }
                    if sa / 16.0 > *floor && sp.abs() / sa > 0.8 {
                        for dy in 0..4 {
                            for dx in 0..4 {
                                mask[(y + dy) * w + x + dx] = true;
                            }
                        }
                        if first.is_none() {
                            first = Some((x, y, sa / 16.0));
                        }
                    }
                    x += 2;
                }
                y += 2;
            }
            let cells = mask.iter().filter(|b| **b).count();
            if let Some((x, y, amp)) = first {
                self.checker[k].see(cells as f64, x as i64, y as i64, day, amp, format!("{} cells in alternating patches", cells));
                self.checker_cells_max[k] = self.checker_cells_max[k].max(cells);
            }
            // Isolated extremes: 5 by 5 neighbourhood without the cell itself.
            for y in 2..h.saturating_sub(2) {
                for x in 2..w.saturating_sub(2) {
                    let (mut s, mut s2) = (0.0, 0.0);
                    for dy in 0..5 {
                        for dx in 0..5 {
                            if dx == 2 && dy == 2 {
                                continue;
                            }
                            let q = v[(y + dy - 2) * w + x + dx - 2];
                            s += q;
                            s2 += q * q;
                        }
                    }
                    let m = s / 24.0;
                    let var = (s2 / 24.0 - m * m).max(0.0);
                    let here = v[y * w + x];
                    let dev = (here - m).abs();
                    if dev <= *floor * 10.0 {
                        continue;
                    }
                    let sdv = var.sqrt();
                    let z = if sdv > 1e-12 * (1.0 + m.abs()) { dev / sdv } else { f64::INFINITY };
                    if z > 8.0 {
                        let zs = if z.is_finite() { z } else { 1e6 };
                        self.extreme[k].see(zs, x as i64, y as i64, day, here, format!("neighbourhood mean {:.4e}, z {}", m, if z.is_finite() { format!("{:.1}", z) } else { "inf (flat neighbourhood)".into() }));
                    }
                }
            }
        }
    }

    /// Episodes of alternation in time found so far for `TEMPORAL[k]` (call after `finish`).
    pub fn alt_count(&self, k: usize) -> u64 {
        self.alt[k].count
    }
    pub fn alt_longest(&self, k: usize) -> f64 {
        self.alt[k].value
    }
    /// Samples with a checkerboard in `SPATIAL[k]`.
    pub fn checker_count(&self, k: usize) -> u64 {
        self.checker[k].count
    }

    fn rect(&self, a: usize) -> (usize, usize, usize, usize) {
        let (ax, ay) = (a % self.ax, a / self.ax);
        (ax * self.w / self.ax, (ax + 1) * self.w / self.ax, ay * self.h / self.ay, (ay + 1) * self.h / self.ay)
    }

    fn push(&mut self, detector: u8, field: &str, x: i64, y: i64, day: u64, score: f64, text: String) {
        let replay = self.replay.clone();
        self.anomalies.push(Anomaly { detector, field: field.into(), run: self.run.clone(), x, y, day, score, text, replay });
    }

    /// Close everything and produce anomalies.
    pub fn finish(&mut self, sim: &Sim) {
        let day = sim.day();
        let n = self.w * self.h;
        for k in 0..TEMPORAL.len() {
            for i in 0..n {
                self.end_run(k, i, day);
            }
        }
        // 1.
        for (k, (f, lo, hi)) in RANGES.iter().enumerate() {
            let b = self.nan[k].clone();
            if b.count > 0 {
                self.push(1, f, b.x, b.y, b.day, 1e3 + b.count as f64, format!("{} non-finite readings of {} (first worst at day {})", b.count, f, b.day));
            }
            let r = self.range[k].clone();
            if r.count > 0 {
                self.push(1, f, r.x, r.y, r.day, r.score, format!("{} readings of {} outside [{}, {}]; worst {:.6e} at day {}", r.count, f, lo, hi, r.value, r.day));
            }
        }
        // 2.
        for (j, nm) in ["water", "nutrients"].iter().enumerate() {
            let vals: Vec<(u64, f64)> = self.books.iter().map(|b| (b.0, if j == 0 { b.1 } else { b.2 })).collect();
            if let Some((d, worst)) = vals.iter().cloned().max_by(|a, b| a.1.abs().partial_cmp(&b.1.abs()).unwrap_or(std::cmp::Ordering::Equal)) {
                let last = vals.last().map(|v| v.1).unwrap_or(0.0);
                if worst.abs() > 1e-4 {
                    self.push(2, nm, -1, -1, d, worst.abs() * 1e4, format!("books error for {} reached {:+.4}% (day {}); at the end {:+.4}%", nm, worst * 100.0, d, last * 100.0));
                }
            }
        }
        // 3.
        for (k, (f, _, floor, _)) in TEMPORAL.iter().enumerate() {
            let a = self.alt[k].clone();
            if a.count > 0 {
                let cells = self.alt_cells[k].iter().filter(|b| **b).count();
                self.push(
                    3,
                    f,
                    a.x,
                    a.y,
                    a.day,
                    a.value + cells as f64,
                    format!(
                        "in time: {} episodes of daily change in {} flipping sign for more than 10 days running (change > {:e}), {} cells; longest {} days from day {} at ({},{})",
                        a.count, f, floor, cells, a.value, a.day, a.x, a.y
                    ),
                );
            }
        }
        for (k, (f, _)) in SPATIAL.iter().enumerate() {
            let c = self.checker[k].clone();
            if c.count > 0 {
                self.push(3, f, c.x, c.y, c.day, c.score, format!("in space: checkerboard in {} seen in {} samples; largest {} cells (day {}), first window at ({},{}) mean deviation {:.3e}", f, c.count, self.checker_cells_max[k], c.day, c.x, c.y, c.value));
            }
        }
        // 4. Stuck.
        let hgt = sim.read("height");
        let sea = self.sea;
        let per_year = (360 / self.sample_every).max(1) as usize;
        let ns = self.sample_days.len();
        let win = (2 * per_year).max(6);
        for (k, (f, _)) in SPATIAL.iter().enumerate() {
            if ns < win + 1 {
                break;
            }
            let rng = |s: &[f64]| {
                let lo = s.iter().cloned().fold(f64::MAX, f64::min);
                let hi = s.iter().cloned().fold(f64::MIN, f64::max);
                (hi - lo, s.iter().map(|v| v.abs()).sum::<f64>() / s.len() as f64)
            };
            for a in 0..self.ax * self.ay {
                let s = &self.area[k][a][ns - win..];
                let (r, m) = rng(s);
                if r > 1e-12 * (1.0 + m) {
                    continue;
                }
                let (ax, ay) = (a % self.ax, a / self.ax);
                let mut vary = 0;
                for (dx, dy) in [(-1i64, 0i64), (1, 0), (0, -1), (0, 1)] {
                    let (nx, ny) = (ax as i64 + dx, ay as i64 + dy);
                    if nx < 0 || ny < 0 || nx >= self.ax as i64 || ny >= self.ay as i64 {
                        continue;
                    }
                    let b = ny as usize * self.ax + nx as usize;
                    let (r2, m2) = rng(&self.area[k][b][ns - win..]);
                    if r2 > 1e-6 * (1.0 + m2) {
                        vary += 1;
                    }
                }
                if vary >= 2 {
                    let (x0, x1, y0, y1) = self.rect(a);
                    let mut seac = 0;
                    for y in y0..y1 {
                        for x in x0..x1 {
                            if hgt[y * self.w + x] < sea - 12.0 {
                                seac += 1;
                            }
                        }
                    }
                    let share = seac as f64 / ((x1 - x0) * (y1 - y0)) as f64;
                    let txt = format!(
                        "stuck: area ({},{}) mean {} = {:.6e} did not change over the last {} samples while {} neighbouring areas varied; {:.0}% of the area is held as sea",
                        ax, ay, f, m, win, vary, share * 100.0
                    );
                    self.push(4, f, ((x0 + x1) / 2) as i64, ((y0 + y1) / 2) as i64, day, if share > 0.95 { 1.0 } else { 10.0 }, txt);
                }
            }
        }
        // 4. Runaway: yearly means, last 10 years.
        let years = ns / per_year;
        if years >= 10 {
            for (k, (f, _)) in SPATIAL.iter().enumerate() {
                let mut series: Vec<(String, i64, i64, Vec<f64>)> = Vec::new();
                let yearly = |s: &Vec<f64>| -> Vec<f64> { (0..years).map(|y| s[y * per_year..(y + 1) * per_year].iter().sum::<f64>() / per_year as f64).collect() };
                series.push(("whole map".into(), -1, -1, yearly(&self.whole[k])));
                for a in 0..self.ax * self.ay {
                    let (x0, x1, y0, y1) = self.rect(a);
                    series.push((format!("area ({},{})", a % self.ax, a / self.ax), ((x0 + x1) / 2) as i64, ((y0 + y1) / 2) as i64, yearly(&self.area[k][a])));
                }
                let mut hits = 0;
                let mut best: Option<(String, i64, i64, f64, f64, f64)> = None;
                for (nm, x, y, v) in &series {
                    let v = &v[years - 10..];
                    let steps: Vec<f64> = v.windows(2).map(|p| p[1] - p[0]).collect();
                    let sign = steps[0].signum();
                    if !steps.iter().all(|s| s.signum() == sign && s.abs() > 1e-12) {
                        continue;
                    }
                    let m = v.iter().map(|a| a.abs()).sum::<f64>() / 10.0;
                    let change = (v[9] - v[0]).abs();
                    if change < 0.02 * m.max(1e-9) {
                        continue;
                    }
                    let first: f64 = steps[..3].iter().map(|s| s.abs()).sum::<f64>() / 3.0;
                    let last: f64 = steps[6..].iter().map(|s| s.abs()).sum::<f64>() / 3.0;
                    if last < 0.5 * first {
                        continue;
                    }
                    hits += 1;
                    let rel = change / m.max(1e-9);
                    if best.as_ref().map(|b| rel > b.5).unwrap_or(true) {
                        best = Some((nm.clone(), *x, *y, v[0], v[9], rel));
                    }
                }
                if let Some((nm, x, y, a, b, rel)) = best {
                    self.push(4, f, x, y, day, rel * 10.0, format!("runaway: {} {} went {:.4e} -> {:.4e} ({:+.1}%) over the last 10 years, every year the same direction, not levelling; {} series like this", nm, f, a, b, (b - a) / a.abs().max(1e-12) * 100.0, hits));
                }
            }
        }
        // 5.
        let now = find_lines(sim);
        let mut fresh: Vec<Line> = Vec::new();
        for l in now {
            let old = self.init_lines.iter().any(|o| o.field == l.field && o.vertical == l.vertical && o.pos == l.pos && o.start < l.start + l.len && l.start < o.start + o.len);
            if !old {
                fresh.push(l);
            }
        }
        let mut by_field: Vec<(String, Vec<Line>)> = Vec::new();
        for l in fresh {
            match by_field.iter_mut().find(|b| b.0 == l.field) {
                Some(b) => b.1.push(l),
                None => by_field.push((l.field.clone(), vec![l])),
            }
        }
        for (f, ls) in by_field {
            let best = ls.iter().max_by_key(|l| l.len).unwrap().clone();
            let (x, y) = if best.vertical { (best.pos as i64, best.start as i64) } else { (best.start as i64, best.pos as i64) };
            let txt = format!(
                "{} straight boundaries in {} longer than 20 cells; longest {} cells along {} {} from {} {}",
                ls.len(),
                f,
                best.len,
                if best.vertical { "the column boundary x =" } else { "the row boundary y =" },
                best.pos,
                if best.vertical { "y =" } else { "x =" },
                best.start
            );
            self.push(5, &f, x, y, day, best.len as f64, txt);
            self.lines.extend(ls);
        }
        // 7.
        for (k, (f, _)) in SPATIAL.iter().enumerate() {
            let e = self.extreme[k].clone();
            if e.count > 0 {
                self.push(7, f, e.x, e.y, e.day, e.count as f64, format!("{} cell-samples of {} more than 8 sd from their 5x5 neighbourhood; worst value {:.4e} at ({},{}) day {}: {}", e.count, f, e.value, e.x, e.y, e.day, e.extra));
            }
        }
    }
}

/// Map-edge cells and cells the engine holds as sea.
fn skip_cells(sim: &Sim) -> Vec<bool> {
    let (w, h) = (sim.w(), sim.h());
    let sea = sim.sea_level();
    let hg = sim.read("height");
    (0..w * h).map(|i| i % w == 0 || i / w == 0 || i % w == w - 1 || i / w == h - 1 || hg[i] < sea - 12.0).collect()
}

/// Straight boundaries of more than 20 cells along a row or column, away from the map edge.
pub fn find_lines(sim: &Sim) -> Vec<Line> {
    let (w, h) = (sim.w(), sim.h());
    let mut out = Vec::new();
    for (f, binary) in LINE_FIELDS.iter() {
        let v: Vec<f64> = match *f {
            "planted" => sim.read("plant").iter().map(|p| if *p > 0.0 { 1.0 } else { 0.0 }).collect(),
            other => sim.read(other),
        };
        let jump = if *binary {
            0.5
        } else {
            let spread = percentile(&v, 0.95) - percentile(&v, 0.05);
            let floor = match *f {
                "water" => 0.02,
                "heat" => 1.0,
                _ => 1e-3,
            };
            if spread < floor {
                continue;
            }
            (0.3 * spread).max(floor)
        };
        // Vertical boundaries between x and x+1.
        for x in 1..w.saturating_sub(2) {
            if x + 1 > w - 2 {
                continue;
            }
            let mut run = 0;
            for y in 1..h - 1 {
                let b = (v[y * w + x] - v[y * w + x + 1]).abs() > jump;
                if b {
                    run += 1;
                }
                if !b || y == h - 2 {
                    if run > 20 {
                        let end = if b { y + 1 } else { y };
                        out.push(Line { field: f.to_string(), vertical: true, pos: x, start: end - run, len: run });
                    }
                    if !b {
                        run = 0;
                    }
                }
            }
        }
        for y in 1..h.saturating_sub(2) {
            if y + 1 > h - 2 {
                continue;
            }
            let mut run = 0;
            for x in 1..w - 1 {
                let b = (v[y * w + x] - v[(y + 1) * w + x]).abs() > jump;
                if b {
                    run += 1;
                }
                if !b || x == w - 2 {
                    if run > 20 {
                        let end = if b { x + 1 } else { x };
                        out.push(Line { field: f.to_string(), vertical: false, pos: y, start: end - run, len: run });
                    }
                    if !b {
                        run = 0;
                    }
                }
            }
        }
    }
    out
}

/// Detector 6: given values of an outcome at increasing settings, find jumps more than 5 times the
/// typical step, and reversals of direction.
pub fn cliffs(vals: &[f64]) -> (Vec<usize>, Vec<usize>) {
    let steps: Vec<f64> = vals.windows(2).map(|p| p[1] - p[0]).collect();
    let abs: Vec<f64> = steps.iter().map(|s| s.abs()).collect();
    let typical = crate::util::median(&abs);
    let scale = vals.iter().map(|v| v.abs()).fold(0.0, f64::max);
    let tiny = 1e-3 * scale.max(1e-12);
    let mut jumps = Vec::new();
    for (k, s) in abs.iter().enumerate() {
        if *s > 5.0 * typical.max(tiny) && *s > tiny {
            jumps.push(k);
        }
    }
    let mut rev = Vec::new();
    let mut last = 0.0f64;
    for (k, s) in steps.iter().enumerate() {
        if s.abs() <= tiny.max(0.02 * sd(vals)) {
            continue;
        }
        if last != 0.0 && s.signum() != last {
            rev.push(k);
        }
        last = s.signum();
    }
    (jumps, rev)
}

/// Run a simulation for `days`, feeding the watch each day and calling `each` after every day.
pub fn run(sim: &mut Sim, watch: &mut Watch, days: u64, mut each: impl FnMut(&mut Sim)) {
    for _ in 0..days {
        sim.step_day();
        watch.day(sim);
        each(sim);
    }
}
