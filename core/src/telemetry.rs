//! The observatory. Samples a world four times a year, whole map and by area, notes events, and
//! points out loops, drifts and odd patterns. Read-only: nothing here changes the simulation.

use crate::observe::{self, Stats, SNOW_SEEN, WATER_CELL, WET_CELL};
use crate::world::World;

/// Days between samples (the recorder converts to steps). Samples fall on day 0, 90, 180 and 270 of each year (spring, summer, autumn, winter);
/// day 90 is the warmest and day 270 the coldest. The sample is taken before that day's step.
pub const SAMPLE_EVERY: u64 = 90;
pub const SAMPLE_AT: u64 = 0;
pub const AX: usize = 8;
pub const AY: usize = 5;
pub const SEASONS: [&str; 4] = ["spring", "summer", "autumn", "winter"];

pub const NAMES: [&str; 24] = [
    "land", "heat", "heat_min", "heat_max", "ice", "fresh", "sea", "moist", "nutr", "planted", "tall", "mass", "burning", "fires", "rain", "vapor", "land_ice_volume",
    "canopy_m", "canopy_p90_m", "roots_m", "leaf_mm", "seed_kg", "wood", "kinds",
];
pub const M_LAND: usize = 0;
pub const M_HEAT: usize = 1;
pub const M_ICE: usize = 4;
pub const M_FRESH: usize = 5;
pub const M_PLANTED: usize = 9;
pub const M_TALL: usize = 10;
pub const M_MASS: usize = 11;
pub const M_FIRES: usize = 13;

#[derive(Clone, Debug, Default)]
pub struct Metrics {
    pub land: f64,
    pub heat: f64,
    pub heat_min: f64,
    pub heat_max: f64,
    pub ice: f64,
    pub fresh: f64,
    pub sea: f64,
    pub moist: f64,
    pub nutr: f64,
    pub planted: f64,
    pub tall: f64,
    pub mass: f64,
    pub burning: f64,
    pub fires: f64,
    pub rain: f64,
    pub vapor: f64,
    /// Frozen standing water on cells that are not sea, km3.
    pub land_ice_volume: f64,
    /// Plant bodies, each weighted by plant mass (see `Body`).
    pub canopy_m: f64,
    pub canopy_p90_m: f64,
    pub roots_m: f64,
    pub leaf_mm: f64,
    pub seed_kg: f64,
    pub wood: f64,
    pub kinds: f64,
}

impl Metrics {
    pub fn all(&self) -> [f64; 24] {
        [
            self.land, self.heat, self.heat_min, self.heat_max, self.ice, self.fresh, self.sea, self.moist, self.nutr, self.planted, self.tall, self.mass,
            self.burning, self.fires, self.rain, self.vapor, self.land_ice_volume, self.canopy_m, self.canopy_p90_m, self.roots_m, self.leaf_mm, self.seed_kg,
            self.wood, self.kinds,
        ]
    }
}

/// The plant bodies standing on a set of cells, each cell weighted by its plant mass: mean and
/// 90th percentile height (m), mean root depth (m), leaf thickness (mm), seed size (kg), wood
/// share, leaf area and store, and the number of kinds present.
#[derive(Clone, Debug, Default)]
pub struct Body {
    /// Plant mass on the cells, kg/m2 summed over cells.
    pub mass: f64,
    pub cells: usize,
    pub planted: usize,
    pub height: f64,
    pub height_p90: f64,
    pub roots: f64,
    pub thick: f64,
    pub seed: f64,
    pub wood: f64,
    pub leaf: f64,
    pub store: f64,
    pub kinds: usize,
}

/// Measure the plant bodies on the cells `pick` says yes to.
pub fn body(wd: &World, pick: impl Fn(usize) -> bool) -> Body {
    use crate::plants::{HEIGHT, LEAF, ROOT, SEED, STORE, THICK, WOOD};
    let mut b = Body::default();
    let mut hs: Vec<(f32, f32)> = Vec::new();
    let mut seen: Vec<u16> = Vec::new();
    for i in 0..wd.w * wd.h {
        if !pick(i) {
            continue;
        }
        b.cells += 1;
        let p = wd.plant[i] as usize;
        if p == 0 {
            continue;
        }
        b.planted += 1;
        seen.push(p as u16);
        let m = wd.bio[i] as f64;
        let g = &wd.species[p].g;
        b.mass += m;
        b.height += m * g[HEIGHT] as f64;
        b.roots += m * g[ROOT] as f64;
        b.thick += m * g[THICK] as f64;
        b.seed += m * g[SEED] as f64;
        b.wood += m * g[WOOD] as f64;
        b.leaf += m * g[LEAF] as f64;
        b.store += m * g[STORE] as f64;
        hs.push((g[HEIGHT], wd.bio[i]));
    }
    if b.mass > 0.0 {
        for v in [&mut b.height, &mut b.roots, &mut b.thick, &mut b.seed, &mut b.wood, &mut b.leaf, &mut b.store] {
            *v /= b.mass;
        }
        hs.sort_by(|a, c| a.0.partial_cmp(&c.0).unwrap());
        let want = 0.9 * b.mass;
        let mut run = 0.0f64;
        for (h, m) in &hs {
            run += *m as f64;
            if run >= want {
                b.height_p90 = *h as f64;
                break;
            }
        }
    }
    seen.sort_unstable();
    seen.dedup();
    b.kinds = seen.len();
    b
}

/// The tallest kind alive: its id and the cells it holds.
pub fn tallest(wd: &World) -> Option<(usize, u32)> {
    let mut cells = vec![0u32; wd.species.len()];
    for &p in &wd.plant {
        cells[p as usize] += 1;
    }
    let mut best: Option<(usize, u32)> = None;
    for k in 1..wd.species.len() {
        if cells[k] > 0 && best.map_or(true, |b| wd.species[k].g[crate::plants::HEIGHT] > wd.species[b.0].g[crate::plants::HEIGHT]) {
            best = Some((k, cells[k]));
        }
    }
    best
}

/// A kind's genes in words and units, for reports.
pub fn genes_text(sp: &crate::plants::Species) -> String {
    use crate::plants::*;
    let g = &sp.g;
    format!(
        "height {:.2} m, wood {:.2}, leaf area {:.2}, leaf {:.2} mm, roots {:.2} m, store {:.3} kg/m2, seed {:.2e} kg, best {:.1} C, width {:.1} C, wants wet {:.2}, defence {:.2}, water {:.2}, vigour {:.2}",
        g[HEIGHT], g[WOOD], g[LEAF], g[THICK], g[ROOT], g[STORE], g[SEED], sp.topt, sp.twid, g[M_OPT], g[DEFENCE], g[WATER], sp.vigour
    )
}

#[derive(Clone, Debug)]
pub struct Sample {
    pub tick: u64,
    /// 0-based year and season index (0 spring .. 3 winter).
    pub year: usize,
    pub season: usize,
    pub whole: Metrics,
    pub areas: Vec<Metrics>,
}

#[derive(Clone, Debug)]
pub struct Event {
    pub kind: String,
    /// 1-based year.
    pub year: usize,
    pub season: usize,
    pub area: Option<usize>,
    pub text: String,
    pub a: f64,
    pub b: f64,
}

#[derive(Clone, Debug)]
pub struct Finding {
    pub kind: String,
    pub place: String,
    pub text: String,
    pub nums: Vec<(String, f64)>,
}

/// A copy of the cell fields needed for the edge-versus-interior study.
#[derive(Clone, Debug)]
pub struct Snapshot {
    pub year: usize,
    pub w: usize,
    pub h: usize,
    pub heat: Vec<f32>,
    pub water: Vec<f32>,
}

struct OpenFire {
    year: usize,
    season: usize,
    cells: f64,
    spans: usize,
    per_area: Vec<f64>,
}

pub struct Recorder {
    pub w: usize,
    pub h: usize,
    pub samples: Vec<Sample>,
    pub events: Vec<Event>,
    pub last_winter: Option<Snapshot>,
    pub last_summer: Option<Snapshot>,
    pub final_stats: Option<Stats>,
    /// Once a year (summer sample): year, the tallest kind alive, the cells it holds, its genes.
    pub tallest: Vec<(usize, usize, u32, String)>,
    /// Count of non-finite values found in the world at the end.
    pub nonfinite: usize,
    prev_fires: Vec<u64>,
    open_fire: Option<OpenFire>,
    groups: Option<Vec<String>>,
}

fn area_rect(w: usize, h: usize, a: usize) -> (usize, usize, usize, usize) {
    let (ax, ay) = (a % AX, a / AX);
    (ax * w / AX, (ax + 1) * w / AX, ay * h / AY, (ay + 1) * h / AY)
}

/// Measure a rectangle of the map. Also returns the sum of the fire counter.
fn measure(wd: &World, r: (usize, usize, usize, usize)) -> (Metrics, u64) {
    let (x0, x1, y0, y1) = r;
    let sea = wd.dials.sea;
    let mut m = Metrics { heat_min: f64::MAX, heat_max: f64::MIN, ..Metrics::default() };
    let (mut n, mut land) = (0.0f64, 0.0f64);
    let (mut heat, mut moist, mut nutr, mut planted, mut tall) = (0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64);
    let mut fsum = 0u64;
    // Cubic kilometres per metre of water on one cell; megatonnes per kg/m2 on one cell.
    let km3 = wd.book.cell_area / 1e9;
    let mt = wd.book.cell_area / 1e9;
    for y in y0..y1 {
        for x in x0..x1 {
            let i = y * wd.w + x;
            n += 1.0;
            let t = wd.heat[i] as f64;
            heat += t;
            m.heat_min = m.heat_min.min(t);
            m.heat_max = m.heat_max.max(t);
            let wat = wd.water[i];
            let frozen = wd.heat[i] < wd.set.freeze;
            let sea_cell = wd.is_sea(i);
            if wat > SNOW_SEEN && frozen {
                m.ice += 1.0;
            }
            if wat > 0.0 && frozen && !sea_cell {
                m.land_ice_volume += wat as f64 * km3;
            }
            if wat > WATER_CELL && !frozen && !sea_cell && wd.height[i] > sea {
                m.fresh += 1.0;
            }
            if sea_cell {
                m.sea += 1.0;
            }
            if wat < WET_CELL {
                land += 1.0;
                moist += wd.moist[i] as f64;
                nutr += wd.nutr[i] as f64;
                let p = wd.plant[i] as usize;
                if p != 0 {
                    planted += 1.0;
                    if observe::is_tall(&wd.species[p]) {
                        tall += 1.0;
                    }
                }
            }
            m.mass += wd.bio[i] as f64 * mt;
            if wd.burn[i] > 0.0 {
                m.burning += 1.0;
            }
            fsum += wd.fires[i] as u64;
            m.rain += wd.rain[i] as f64;
            m.vapor += wd.vapor[i] as f64;
        }
    }
    m.land = land;
    m.heat = heat / n;
    m.moist = if land > 0.0 { moist / land } else { 0.0 };
    m.nutr = if land > 0.0 { nutr / land } else { 0.0 };
    m.planted = if land > 0.0 { planted / land } else { 0.0 };
    m.tall = if land > 0.0 { tall / land } else { 0.0 };
    m.vapor /= n;
    let b = body(wd, |i| {
        let (x, y) = (i % wd.w, i / wd.w);
        x >= x0 && x < x1 && y >= y0 && y < y1
    });
    m.canopy_m = b.height;
    m.canopy_p90_m = b.height_p90;
    m.roots_m = b.roots;
    m.leaf_mm = b.thick;
    m.seed_kg = b.seed;
    m.wood = b.wood;
    m.kinds = b.kinds as f64;
    (m, fsum)
}

impl Recorder {
    pub fn new(wd: &World) -> Recorder {
        Recorder {
            w: wd.w,
            h: wd.h,
            samples: Vec::new(),
            events: Vec::new(),
            last_winter: None,
            last_summer: None,
            final_stats: None,
            tallest: Vec::new(),
            nonfinite: 0,
            prev_fires: vec![0; AX * AY + 1],
            open_fire: None,
            groups: None,
        }
    }

    /// Run the world forward, sampling on the way.
    pub fn advance(&mut self, wd: &mut World, ticks: u64) {
        let every = wd.steps_for_days(SAMPLE_EVERY as f64);
        let mut left = ticks;
        while left > 0 {
            if wd.tick % every == SAMPLE_AT {
                self.sample(wd);
            }
            let k = (every - wd.tick % every).min(left);
            wd.run(k);
            left -= k;
        }
    }

    fn sample(&mut self, wd: &World) {
        let idx = self.samples.len();
        let (year, season) = (idx / 4, idx % 4);
        let rect_all = (0, wd.w, 0, wd.h);
        let (mut whole, fs) = measure(wd, rect_all);
        whole.fires = (fs - self.prev_fires[AX * AY]) as f64;
        self.prev_fires[AX * AY] = fs;
        let mut areas = Vec::with_capacity(AX * AY);
        for a in 0..AX * AY {
            let (mut m, fs) = measure(wd, area_rect(wd.w, wd.h, a));
            m.fires = (fs - self.prev_fires[a]) as f64;
            self.prev_fires[a] = fs;
            areas.push(m);
        }
        if season == 1 {
            if let Some((k, c)) = tallest(wd) {
                self.tallest.push((year + 1, k, c, genes_text(&wd.species[k])));
            }
        }
        let s = Sample { tick: wd.tick, year, season, whole, areas };
        self.detect(&s, wd);
        if season == 3 || season == 1 {
            let snap = Snapshot { year, w: wd.w, h: wd.h, heat: wd.heat.clone(), water: wd.water.clone() };
            if season == 3 {
                self.last_winter = Some(snap);
            } else {
                self.last_summer = Some(snap);
            }
        }
        self.samples.push(s);
    }

    fn ev(&mut self, kind: &str, s: &Sample, area: Option<usize>, text: String, a: f64, b: f64) {
        self.events.push(Event { kind: kind.to_string(), year: s.year + 1, season: s.season, area, text, a, b });
    }

    fn detect(&mut self, s: &Sample, wd: &World) {
        let idx = self.samples.len();
        // Fire.
        let lit = s.whole.fires;
        if lit > 0.0 {
            let o = self.open_fire.get_or_insert(OpenFire { year: s.year + 1, season: s.season, cells: 0.0, spans: 0, per_area: vec![0.0; AX * AY] });
            o.cells += lit;
            o.spans += 1;
            for a in 0..AX * AY {
                o.per_area[a] += s.areas[a].fires;
            }
        } else if s.whole.burning == 0.0 {
            if let Some(o) = self.open_fire.take() {
                self.close_fire(o, s);
            }
        }
        // Die-off, flood, drying: against the same season one year earlier.
        if idx >= 4 {
            let old = self.samples[idx - 4].clone();
            for a in 0..AX * AY {
                let (n, o) = (&s.areas[a], &old.areas[a]);
                if o.planted - n.planted > 0.15 {
                    let t = format!("planted share fell from {:.0}% to {:.0}% in area ({},{})", o.planted * 100.0, n.planted * 100.0, a % AX, a / AX);
                    self.ev("die-off", s, Some(a), t, o.planted, n.planted);
                }
                let d = n.fresh - o.fresh;
                if d.abs() > 0.5 * o.fresh && d.abs() > 40.0 {
                    let (k, word) = if d > 0.0 { ("flood", "rose") } else { ("drying", "fell") };
                    let t = format!("fresh water cells {} from {:.0} to {:.0} in area ({},{})", word, o.fresh, n.fresh, a % AX, a / AX);
                    self.ev(k, s, Some(a), t, o.fresh, n.fresh);
                }
            }
        }
        // Plant groups crossing 2% of land, checked once a year in summer. The count is taken on a
        // copy so the real world's bookkeeping is untouched.
        if s.season == 1 {
            let mut c = wd.clone();
            let st = observe::stats(&mut c);
            let now: Vec<String> = st.regions.iter().map(|r| r.0.clone()).collect();
            if let Some(prev) = self.groups.clone() {
                for g in &now {
                    if !prev.contains(g) {
                        let share = st.regions.iter().find(|r| &r.0 == g).map(|r| r.1 as f64).unwrap_or(0.0);
                        self.ev("group gained", s, None, format!("{} rose above 2% of land ({:.1}%)", g, share * 100.0), 0.02, share);
                    }
                }
                for g in &prev {
                    if !now.contains(g) {
                        self.ev("group lost", s, None, format!("{} fell below 2% of land", g), 0.02, 0.0);
                    }
                }
            }
            self.groups = Some(now);
        }
    }

    fn close_fire(&mut self, o: OpenFire, s: &Sample) {
        let (mut best, mut bv) = (0usize, -1.0f64);
        for (a, v) in o.per_area.iter().enumerate() {
            if *v > bv {
                bv = *v;
                best = a;
            }
        }
        let text = format!(
            "fire from year {} {} to year {} {}: {:.0} cells lit, most in area ({},{}) with {:.0}",
            o.year, SEASONS[o.season], s.year + 1, SEASONS[s.season], o.cells, best % AX, best / AX, bv
        );
        self.events.push(Event { kind: "fire".into(), year: o.year, season: o.season, area: Some(best), text, a: o.cells, b: o.spans as f64 });
    }

    /// Close anything still open and take the end-of-run readings (on a copy of the world).
    pub fn finish(&mut self, wd: &World) {
        if let Some(o) = self.open_fire.take() {
            if let Some(s) = self.samples.last().cloned() {
                self.close_fire(o, &s);
                if let Some(e) = self.events.last_mut() {
                    e.text.push_str(" (still going at the end of the run)");
                }
            }
        }
        let mut c = wd.clone();
        self.final_stats = Some(observe::stats(&mut c));
        let mut bad = 0;
        for v in [&wd.heat, &wd.water, &wd.moist, &wd.nutr, &wd.vapor, &wd.bio] {
            bad += v.iter().filter(|x| !x.is_finite()).count();
        }
        self.nonfinite = bad;
    }

    pub fn years(&self) -> usize {
        self.samples.len() / 4
    }

    /// Whole-map metric `k`, mean of the four samples of each complete year.
    pub fn yearly_mean(&self, k: usize) -> Vec<f64> {
        (0..self.years()).map(|y| (0..4).map(|s| self.samples[y * 4 + s].whole.all()[k]).sum::<f64>() / 4.0).collect()
    }
    pub fn yearly_sum(&self, k: usize) -> Vec<f64> {
        (0..self.years()).map(|y| (0..4).map(|s| self.samples[y * 4 + s].whole.all()[k]).sum::<f64>()).collect()
    }
    pub fn last_season(&self, season: usize) -> Option<&Sample> {
        self.samples.iter().rev().find(|s| s.season == season)
    }
    /// Mean over years of (max - min) within the year for whole-map metric `k`.
    pub fn swing(&self, k: usize) -> f64 {
        swing_of(self.years(), |y, s| self.samples[y * 4 + s].whole.all()[k])
    }
}

fn swing_of(years: usize, f: impl Fn(usize, usize) -> f64) -> f64 {
    if years == 0 {
        return 0.0;
    }
    let mut t = 0.0;
    for y in 0..years {
        let v: Vec<f64> = (0..4).map(|s| f(y, s)).collect();
        let mx = v.iter().cloned().fold(f64::MIN, f64::max);
        let mn = v.iter().cloned().fold(f64::MAX, f64::min);
        t += mx - mn;
    }
    t / years as f64
}

fn mean(v: &[f64]) -> f64 {
    if v.is_empty() { 0.0 } else { v.iter().sum::<f64>() / v.len() as f64 }
}
fn std(v: &[f64]) -> f64 {
    let m = mean(v);
    (v.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / v.len().max(1) as f64).sqrt()
}
fn median(v: &[f64]) -> f64 {
    let mut s = v.to_vec();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap());
    if s.is_empty() { 0.0 } else if s.len() % 2 == 1 { s[s.len() / 2] } else { 0.5 * (s[s.len() / 2 - 1] + s[s.len() / 2]) }
}
/// Least-squares line through (0..n, v): returns (slope, intercept).
fn linfit(v: &[f64]) -> (f64, f64) {
    let n = v.len() as f64;
    let xm = (n - 1.0) / 2.0;
    let ym = mean(v);
    let (mut sxy, mut sxx) = (0.0, 0.0);
    for (i, y) in v.iter().enumerate() {
        let dx = i as f64 - xm;
        sxy += dx * (y - ym);
        sxx += dx * dx;
    }
    let slope = if sxx > 0.0 { sxy / sxx } else { 0.0 };
    (slope, ym - slope * xm)
}
fn detrend(v: &[f64]) -> Vec<f64> {
    let (s, c) = linfit(v);
    v.iter().enumerate().map(|(i, y)| y - (c + s * i as f64)).collect()
}
fn pearson(a: &[f64], b: &[f64]) -> Option<f64> {
    if a.len() < 5 || a.len() != b.len() {
        return None;
    }
    let (ma, mb) = (mean(a), mean(b));
    let (mut sab, mut saa, mut sbb) = (0.0, 0.0, 0.0);
    for i in 0..a.len() {
        sab += (a[i] - ma) * (b[i] - mb);
        saa += (a[i] - ma) * (a[i] - ma);
        sbb += (b[i] - mb) * (b[i] - mb);
    }
    if saa <= 1e-18 || sbb <= 1e-18 { None } else { Some(sab / (saa * sbb).sqrt()) }
}
fn autocorr(x: &[f64], lag: usize) -> Option<f64> {
    let den: f64 = x.iter().map(|v| v * v).sum();
    if den <= 1e-18 || lag >= x.len() {
        return None;
    }
    let num: f64 = (0..x.len() - lag).map(|i| x[i] * x[i + lag]).sum();
    Some(num / den)
}

fn f(kind: &str, place: &str, text: String, nums: Vec<(&str, f64)>) -> Finding {
    Finding { kind: kind.into(), place: place.into(), text, nums: nums.into_iter().map(|(k, v)| (k.to_string(), v)).collect() }
}
fn area_name(a: usize) -> String {
    format!("area ({},{})", a % AX, a / AX)
}
fn is_outer(a: usize) -> bool {
    let (x, y) = (a % AX, a / AX);
    x == 0 || y == 0 || x == AX - 1 || y == AY - 1
}

pub fn diagnose(rec: &Recorder) -> Vec<Finding> {
    let mut out = Vec::new();
    let years = rec.years();
    if years < 2 {
        out.push(f("note", "whole map", "Fewer than two full years were recorded, so nothing could be diagnosed.".into(), vec![]));
        return out;
    }
    let ns = AX * AY;

    // Seasonal swing.
    for &k in &[M_HEAT, M_ICE, M_FRESH, M_PLANTED, M_MASS] {
        let whole = rec.swing(k);
        out.push(f(
            "seasonal swing",
            "whole map",
            format!("{} swings by about {:.3} between its highest and lowest season in a typical year.", NAMES[k], whole),
            vec![("swing", whole)],
        ));
        let sw: Vec<f64> = (0..ns).map(|a| swing_of(years, |y, s| rec.samples[y * 4 + s].areas[a].all()[k])).collect();
        let med = median(&sw);
        if med > 0.0 {
            for a in 0..ns {
                if sw[a] > 3.0 * med {
                    out.push(f(
                        "seasonal swing",
                        &area_name(a),
                        format!("{} swings {:.3} here, {:.1} times the median area ({:.3}).", NAMES[k], sw[a], sw[a] / med, med),
                        vec![("swing", sw[a]), ("median", med)],
                    ));
                }
            }
        }
    }

    // Trend.
    let mut any_trend = false;
    for k in 0..NAMES.len() {
        let ym = rec.yearly_mean(k);
        let m = mean(&ym);
        if m.abs() < 1e-12 {
            continue;
        }
        let (slope, _) = linfit(&ym);
        let pct = slope * 100.0 / m.abs() * 100.0;
        if pct.abs() > 20.0 {
            any_trend = true;
            out.push(f(
                "trend",
                "whole map",
                format!("{} drifts {:+.1}% per century (run mean {:.4}, slope {:+.5} per year).", NAMES[k], pct, m, slope),
                vec![("percent_per_century", pct), ("mean", m), ("slope", slope)],
            ));
        }
    }
    if !any_trend {
        out.push(f("trend", "whole map", "No whole-map metric drifts by more than 20% per century.".into(), vec![]));
    }

    // Cycles.
    if years >= 6 {
        let mut any = false;
        for &(k, sum) in &[(M_PLANTED, false), (M_TALL, false), (M_MASS, false), (M_FIRES, true), (M_FRESH, false)] {
            let ser = if sum { rec.yearly_sum(k) } else { rec.yearly_mean(k) };
            let x = detrend(&ser);
            let mut best: Option<(usize, f64)> = None;
            for lag in 2..=(years / 2) {
                if let Some(c) = autocorr(&x, lag) {
                    if best.map_or(true, |b| c > b.1) {
                        best = Some((lag, c));
                    }
                }
            }
            if let Some((lag, c)) = best {
                if c > 0.5 {
                    any = true;
                    out.push(f("cycle", "whole map", format!("{} repeats about every {} years (autocorrelation {:.2}).", NAMES[k], lag, c), vec![("lag_years", lag as f64), ("autocorrelation", c)]));
                }
            }
        }
        if !any {
            out.push(f("cycle", "whole map", "No cycle found in planted, tall, plant mass, fires or fresh water (best autocorrelation never above 0.5).".into(), vec![]));
        }
    }

    // Fire then regrowth.
    {
        let fires = rec.yearly_sum(M_FIRES);
        let mass = rec.yearly_mean(M_MASS);
        let dm: Vec<f64> = (1..years).map(|t| mass[t] - mass[t - 1]).collect();
        // fires[t] against dm index t-1+lag, i.e. change in year t+lag.
        let (mut neg, mut pos): (Option<(usize, f64)>, Option<(usize, f64)>) = (None, None);
        for lag in 0..=10usize {
            let mut a = Vec::new();
            let mut b = Vec::new();
            for t in 1..years {
                if t + lag < years {
                    a.push(fires[t]);
                    b.push(dm[t + lag - 1]);
                }
            }
            if let Some(c) = pearson(&a, &b) {
                if neg.map_or(true, |n| c < n.1) {
                    neg = Some((lag, c));
                }
                if pos.map_or(true, |p| c > p.1) {
                    pos = Some((lag, c));
                }
            }
        }
        match (neg, pos) {
            (Some(n), Some(p)) => out.push(f(
                "fire then regrowth",
                "whole map",
                format!(
                    "Fires started against the yearly change in plant mass: strongest negative at lag {} years ({:.2}), strongest positive at lag {} years ({:.2}).",
                    n.0, n.1, p.0, p.1
                ),
                vec![("neg_lag", n.0 as f64), ("neg_corr", n.1), ("pos_lag", p.0 as f64), ("pos_corr", p.1)],
            )),
            _ => out.push(f("fire then regrowth", "whole map", "Could not be computed (no variation in fires or in plant mass).".into(), vec![])),
        }
    }

    // Edge versus interior, by area.
    {
        let mut lines = Vec::new();
        let mut nums = Vec::new();
        for k in 0..NAMES.len() {
            let (mut o, mut i) = (Vec::new(), Vec::new());
            for s in &rec.samples {
                for a in 0..ns {
                    if is_outer(a) { o.push(s.areas[a].all()[k]) } else { i.push(s.areas[a].all()[k]) }
                }
            }
            let (mo, mi) = (mean(&o), mean(&i));
            if mi.abs() > 1e-12 {
                lines.push(format!("{}: outer {:.4} inner {:.4} ratio {:.2}", NAMES[k], mo, mi, mo / mi));
                nums.push((format!("ratio_{}", NAMES[k]), mo / mi));
            } else {
                lines.push(format!("{}: outer {:.4} inner {:.4} ratio n/a", NAMES[k], mo, mi));
            }
        }
        out.push(Finding {
            kind: "edge vs interior".into(),
            place: "whole map".into(),
            text: format!("Outer ring of 28 areas against the inner 12 (per-area averages over all samples):\n{}", lines.join("\n")),
            nums,
        });
    }
    // Edge versus interior, by cell.
    for (label, snap) in [("winter", &rec.last_winter), ("summer", &rec.last_summer)] {
        if let Some(sn) = snap {
            out.push(bands(label, sn));
        }
    }

    // Stuck.
    let mut stuck = Vec::new();
    for k in 0..NAMES.len() {
        let ym = rec.yearly_mean(k);
        let m = mean(&ym);
        if m.abs() < 1e-12 {
            continue;
        }
        let sd = std(&ym);
        if sd < 0.005 * m.abs() {
            stuck.push(format!("{} (sd {:.5}, mean {:.4})", NAMES[k], sd, m));
        }
    }
    out.push(f(
        "stuck",
        "whole map",
        if stuck.is_empty() { "No whole-map metric is stuck (all vary more than 0.5% of their mean from year to year).".into() } else { format!("Barely moves from year to year: {}.", stuck.join("; ")) },
        vec![("count", stuck.len() as f64)],
    ));

    // Books.
    if let Some(st) = &rec.final_stats {
        out.push(f(
            "books",
            "whole map",
            format!("Water books are off by {:+.4}% and nutrient books by {:+.4}%.", st.water_err * 100.0, st.nutr_err * 100.0),
            vec![("water_err_pct", st.water_err * 100.0), ("nutr_err_pct", st.nutr_err * 100.0)],
        ));
    }
    if rec.nonfinite > 0 {
        out.push(f("non-finite", "whole map", format!("{} NaN or infinite values found in the world at the end.", rec.nonfinite), vec![("count", rec.nonfinite as f64)]));
    }
    out
}

/// Ice and mean heat by distance from the border, and by row band, from raw cells.
fn bands(label: &str, sn: &Snapshot) -> Finding {
    let (w, h) = (sn.w, sn.h);
    let dist_bands: [(usize, usize); 4] = [(0, 3), (4, 10), (11, 25), (26, usize::MAX)];
    let mut d_ice = [0.0f64; 4];
    let mut d_heat = [0.0f64; 4];
    let mut d_n = [0.0f64; 4];
    let nrows = (h + 19) / 20;
    let mut r_ice = vec![0.0f64; nrows];
    let mut r_heat = vec![0.0f64; nrows];
    let mut r_n = vec![0.0f64; nrows];
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let d = x.min(y).min(w - 1 - x).min(h - 1 - y);
            let b = dist_bands.iter().position(|r| d >= r.0 && d <= r.1).unwrap();
            let ice = if sn.water[i] > SNOW_SEEN && sn.heat[i] < crate::flows::FREEZE { 1.0 } else { 0.0 };
            d_ice[b] += ice;
            d_heat[b] += sn.heat[i] as f64;
            d_n[b] += 1.0;
            let r = y / 20;
            r_ice[r] += ice;
            r_heat[r] += sn.heat[i] as f64;
            r_n[r] += 1.0;
        }
    }
    let mut t = format!("Cell readings at the last {} sample (year {}).\n\n| distance from border | cells | ice cells | ice share | mean heat |\n|---|---|---|---|---|\n", label, sn.year + 1);
    let mut nums = Vec::new();
    for (b, r) in dist_bands.iter().enumerate() {
        let nm = if r.1 == usize::MAX { format!("{}+", r.0) } else { format!("{}-{}", r.0, r.1) };
        t.push_str(&format!("| {} | {:.0} | {:.0} | {:.3} | {:.2} |\n", nm, d_n[b], d_ice[b], d_ice[b] / d_n[b].max(1.0), d_heat[b] / d_n[b].max(1.0)));
        nums.push((format!("{}_border_{}_ice_share", label, nm), d_ice[b] / d_n[b].max(1.0)));
        nums.push((format!("{}_border_{}_heat", label, nm), d_heat[b] / d_n[b].max(1.0)));
    }
    t.push_str("\n| rows | cells | ice cells | ice share | mean heat |\n|---|---|---|---|---|\n");
    for r in 0..nrows {
        let nm = format!("{}-{}", r * 20, ((r + 1) * 20).min(h) - 1);
        t.push_str(&format!("| {} | {:.0} | {:.0} | {:.3} | {:.2} |\n", nm, r_n[r], r_ice[r], r_ice[r] / r_n[r].max(1.0), r_heat[r] / r_n[r].max(1.0)));
        nums.push((format!("{}_rows_{}_ice_share", label, nm), r_ice[r] / r_n[r].max(1.0)));
        nums.push((format!("{}_rows_{}_heat", label, nm), r_heat[r] / r_n[r].max(1.0)));
    }
    Finding { kind: format!("edge vs interior ({} cells)", label), place: "whole map".into(), text: t, nums }
}
