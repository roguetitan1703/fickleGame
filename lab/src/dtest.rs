//! Synthetic tests of the discovery detectors (`fickle_core::discover`): each detector must find a
//! planted example of its pattern and stay silent on steady noise and on a pure seasonal series.
//! `fickle-lab dtest [--trials 200]` prints the table; `cargo test -p fickle-lab` runs a short
//! version with assertions.

use crate::util::LabRng;
use fickle_core::discover as d;

pub struct G(LabRng);
impl G {
    pub fn new(s: u64) -> G {
        G(LabRng::new(s))
    }
    pub fn f(&mut self) -> f64 {
        self.0.f()
    }
    pub fn range(&mut self, a: f64, b: f64) -> f64 {
        self.0.range(a, b)
    }
    pub fn below(&mut self, n: usize) -> usize {
        self.0.below(n)
    }
    /// Standard normal (Box-Muller; the lab is not the simulation and may use std maths).
    pub fn n(&mut self) -> f64 {
        let u = self.f().max(1e-300);
        let v = self.f();
        (-2.0 * u.ln()).sqrt() * (std::f64::consts::TAU * v).cos()
    }
}

const N: usize = 150;

fn noise(g: &mut G, phi: f64) -> Vec<f64> {
    let mut v = Vec::with_capacity(N);
    let mut x = 0.0;
    let s = (1.0 - phi * phi).sqrt();
    for _ in 0..N {
        x = phi * x + s * g.n();
        v.push(x);
    }
    v
}

/// The null series: (label, series).
fn nulls(g: &mut G) -> Vec<(&'static str, Vec<f64>)> {
    let iid = noise(g, 0.0);
    let red = noise(g, 0.6);
    let p = 3 + g.below(8);
    let a = g.range(1.5, 3.0);
    let ph = g.range(0.0, 6.28);
    let n = noise(g, 0.0);
    let seas: Vec<f64> = (0..N).map(|t| a * (std::f64::consts::TAU * t as f64 / p as f64 + ph).sin() + n[t]).collect();
    // A plain level offset and scale, so nothing depends on the series living near zero.
    let sc = g.range(0.01, 100.0);
    let off = sc * g.range(-5.0, 5.0);
    vec![("steady noise", iid.iter().map(|x| off + sc * x).collect()), ("red noise (lag-1 0.6)", red.iter().map(|x| off + sc * x).collect()), ("pure seasonal", seas.iter().map(|x| off + sc * x).collect())]
}

#[derive(Default, Clone)]
pub struct Row {
    pub what: String,
    pub found: usize,
    pub trials: usize,
    pub false_alarms: Vec<(String, usize, usize)>,
    pub note: String,
}

fn near(hits: &[d::Hit], t0: usize, tol: usize, f: impl Fn(&d::Hit) -> bool) -> bool {
    hits.iter().any(|h| f(h) && (h.year as i64 - t0 as i64).unsigned_abs() as usize <= tol)
}

fn series_row(what: &str, trials: usize, seed: u64, plant: impl Fn(&mut G) -> (Vec<f64>, usize), det: impl Fn(&[f64]) -> Vec<d::Hit>, tol: usize, ok: impl Fn(&d::Hit) -> bool) -> Row {
    let mut g = G::new(seed);
    let mut found = 0;
    let mut fa: Vec<(String, usize, usize)> = Vec::new();
    for _ in 0..trials {
        let (v, t0) = plant(&mut g);
        if near(&det(&v), t0, tol, &ok) {
            found += 1;
        }
        for (lab, nv) in nulls(&mut g) {
            let hs = det(&nv);
            if std::env::var("DTEST_SHOW").is_ok() && !hs.is_empty() {
                eprintln!("{} on {}: {:?}", what, lab, hs.iter().map(|h| (h.sub, h.year, h.score, h.timescale)).collect::<Vec<_>>());
            }
            let hit = !hs.is_empty();
            match fa.iter_mut().find(|x| x.0 == lab) {
                Some(x) => {
                    x.1 += hit as usize;
                    x.2 += 1;
                }
                None => fa.push((lab.to_string(), hit as usize, 1)),
            }
        }
    }
    Row { what: what.into(), found, trials, false_alarms: fa, note: String::new() }
}

pub fn step_series(g: &mut G) -> (Vec<f64>, usize) {
    let mut v = noise(g, 0.0);
    let t0 = 60 + g.below(51);
    let s = g.range(4.0, 6.0) * if g.f() < 0.5 { 1.0 } else { -1.0 };
    for t in t0..N {
        v[t] += s;
    }
    (v, t0)
}
pub fn big_step(g: &mut G) -> (Vec<f64>, usize) {
    let mut v = noise(g, 0.0);
    let t0 = 60 + g.below(51);
    let s = g.range(6.0, 8.0) * if g.f() < 0.5 { 1.0 } else { -1.0 };
    for t in t0..N {
        v[t] += s;
    }
    (v, t0)
}
fn trend_series(g: &mut G) -> (Vec<f64>, usize) {
    let mut v = noise(g, 0.0);
    let t0 = 60 + g.below(41);
    let s = g.range(0.4, 0.6) * if g.f() < 0.5 { 1.0 } else { -1.0 };
    for t in t0..N {
        v[t] += s * (t - t0) as f64;
    }
    (v, t0)
}
fn cycle_series(g: &mut G) -> (Vec<f64>, usize) {
    let mut v = noise(g, 0.0);
    let t0 = 60 + g.below(31);
    let p = 3 + g.below(8);
    let a = g.range(2.0, 3.0);
    let ph = g.range(0.0, 6.28);
    for t in t0..N {
        v[t] += a * (std::f64::consts::TAU * (t - t0) as f64 / p as f64 + ph).sin();
    }
    (v, t0)
}
fn red_to_cycle(g: &mut G) -> (Vec<f64>, usize) {
    let mut v = noise(g, 0.5);
    let t0 = 70 + g.below(51);
    let p = 3 + g.below(8);
    let a = g.range(3.0, 4.0);
    for t in t0..N {
        v[t] += a * (std::f64::consts::TAU * (t - t0) as f64 / p as f64).sin();
    }
    (v, t0)
}

fn link_pair(g: &mut G, planted: bool) -> (Vec<f64>, Vec<f64>, usize, i64) {
    let t0 = 70 + g.below(31);
    let lag = g.below(5) as i64;
    let c = g.range(1.5, 3.0) * if g.f() < 0.5 { 1.0 } else { -1.0 };
    let dx: Vec<f64> = (0..N).map(|_| g.n()).collect();
    let mut dy: Vec<f64> = (0..N).map(|_| g.n()).collect();
    if planted {
        for t in t0..N {
            if t as i64 - lag >= 0 {
                dy[t] = g.n() * 0.5 + c * dx[(t as i64 - lag) as usize];
            }
        }
    }
    let mut x = vec![0.0; N];
    let mut y = vec![0.0; N];
    for t in 1..N {
        x[t] = x[t - 1] + dx[t];
        y[t] = y[t - 1] + dy[t];
    }
    (x, y, t0, lag)
}

// ---- populations

fn pop_world(g: &mut G, split: bool) -> (Vec<d::PopSnap>, usize) {
    let dims = 9;
    let k = 4;
    // Four distinct kinds: centres at least 0.3 apart (RMS per number), so they are not one kind.
    let mut centres: Vec<Vec<f64>> = Vec::new();
    while centres.len() < k {
        let c: Vec<f64> = (0..dims).map(|_| g.range(0.0, 1.0)).collect();
        if centres.iter().all(|o| d::pdist(o, &c, &vec![1.0; dims]) >= 0.3) {
            centres.push(c);
        }
    }
    let dir: Vec<f64> = (0..dims).map(|_| g.n()).collect();
    let dn = (dir.iter().map(|x| x * x).sum::<f64>() / dims as f64).sqrt();
    let t0 = 50 + 5 * g.below(9);
    let mut snaps = Vec::new();
    let mut split_year = 0;
    for year in (0..N).step_by(5) {
        let mut members = Vec::new();
        for (ci, c) in centres.iter().enumerate() {
            for m in 0..30 {
                let mut v: Vec<f64> = c.iter().map(|x| x + 0.02 * g.n()).collect();
                if split && ci == 0 && year >= t0 {
                    // Half the members drift away from the other half: 0.006 per year in RMS terms.
                    let sep = (0.006 * (year - t0) as f64).min(0.4);
                    let sg = if m % 2 == 0 { 0.5 } else { -0.5 };
                    for j in 0..dims {
                        v[j] += sg * sep * dir[j] / dn;
                    }
                    if sep >= d::KIND_R && split_year == 0 {
                        split_year = year;
                    }
                }
                members.push(d::Member { v, w: g.range(0.5, 1.5) });
            }
        }
        snaps.push(d::PopSnap { year, members });
    }
    (snaps, split_year)
}

// ---- fields

fn front_world(g: &mut G, planted: bool) -> (Vec<[f64; 6]>, usize) {
    let (w, h) = (64usize, 40usize);
    // Smooth fixed background: sum of a few bumps.
    let bumps: Vec<(f64, f64, f64, f64)> = (0..8).map(|_| (g.range(0.0, w as f64), g.range(0.0, h as f64), g.range(4.0, 12.0), g.range(-1.0, 1.0))).collect();
    let base: Vec<f64> = (0..w * h)
        .map(|i| {
            let (x, y) = ((i % w) as f64, (i / w) as f64);
            bumps.iter().map(|b| b.3 / (1.0 + ((x - b.0).powi(2) + (y - b.1).powi(2)) / (b.2 * b.2))).sum()
        })
        .collect();
    let t0 = 60 + g.below(31);
    let mut stats = Vec::new();
    let mut hist: Vec<Vec<f64>> = Vec::new();
    for t in 0..N {
        let pos = if planted && t >= t0 { (t - t0) as f64 * 1.0 } else { -10.0 };
        let v: Vec<f64> = (0..w * h).map(|i| base[i] + 0.3 * g.n() + if ((i % w) as f64) < pos { 2.0 } else { 0.0 }).collect();
        let f = d::Field { w, h, v: &v, mask: None, base: None };
        let s = d::shape_stats(&f, hist.last().map(|x| x.as_slice()), if hist.len() >= 2 { Some(hist[hist.len() - 2].as_slice()) } else { None });
        stats.push(s);
        hist.push(v);
        if hist.len() > 2 {
            hist.remove(0);
        }
    }
    (stats, t0)
}

// ---- events

fn event_world(g: &mut G, kind: u8, planted: bool) -> (Vec<d::Event>, usize) {
    let t0 = 60 + 10 * g.below(5);
    let groups: Vec<Vec<f64>> = (0..3).map(|_| (0..4).map(|_| g.range(0.0, 1.0)).collect()).collect();
    let mut ev = Vec::new();
    for year in 0..N {
        for _ in 0..60 {
            let a = g.below(3);
            let b = (a + 1 + g.below(2)) % 3;
            let after = planted && year >= t0;
            let (ea, eb, action) = if kind == 0 {
                // interactions: everyone gains a little from meeting; after t0, group 0 starts taking from group 1.
                if after && a == 0 && b == 1 {
                    (0.6 + g.n(), -0.6 + g.n(), 0)
                } else {
                    (0.4 + g.n(), 0.4 + g.n(), 0)
                }
            } else {
                (g.n(), g.n(), g.below(3) as u32)
            };
            let ctx = vec![g.f(), g.f()];
            let mut action = action;
            let mut ctx = ctx;
            if kind == 1 && after && g.f() < 0.04 {
                action = 3;
                ctx = vec![0.9 + 0.1 * g.f(), 0.1 * g.f()];
            }
            let jit = |g: &mut G, v: &Vec<f64>| v.iter().map(|x| x + 0.01 * g.n()).collect::<Vec<f64>>();
            ev.push(d::Event { t: year as f64 + g.f(), x: g.range(0.0, 96.0), y: g.range(0.0, 60.0), actor: jit(g, &groups[a]), target: jit(g, &groups[b]), context: ctx, action, outcome: vec![ea, eb] });
        }
    }
    (ev, t0)
}

fn pairs_row(what: &str, trials: usize, seed: u64, f: impl Fn(&mut G, bool) -> (bool, bool)) -> Row {
    let mut g = G::new(seed);
    let (mut found, mut fa) = (0, 0);
    for _ in 0..trials {
        let (hit, _) = f(&mut g, true);
        found += hit as usize;
        let (_, any) = f(&mut g, false);
        fa += any as usize;
    }
    Row { what: what.into(), found, trials, false_alarms: vec![("same world without it".into(), fa, trials)], note: String::new() }
}

pub fn table(trials: usize) -> Vec<Row> {
    let mut rows = Vec::new();
    rows.push(series_row("out of range: step of 6-8 sd", trials, 1, big_step, d::out_of_range, 3, |_| true));
    rows.push(series_row("change of regime: step of 4-6 sd", trials, 2, step_series, d::regime, d::REGIME_W / 2, |h| h.sub == "level"));
    rows.push(series_row("change of regime: trend from 0 to 0.4-0.6 sd/yr", trials, 3, trend_series, d::regime, d::REGIME_W, |_| true));
    rows.push(series_row("new rhythm: cycle of 3-10 yr, amplitude 2-3 sd, starts", trials, 4, cycle_series, d::rhythm, d::RHYTHM_W, |h| h.sub == "onset"));
    rows.push(series_row("broken forecast: step of 4-6 sd", trials, 5, step_series, d::forecast, d::FORECAST_BLOCK, |_| true));
    rows.push(series_row("broken forecast: red noise starts cycling (amp 3-4 sd)", trials, 6, red_to_cycle, d::forecast, 2 * d::FORECAST_BLOCK, |_| true));
    // Links: planted pair against an unlinked pair, plus the series nulls paired with fresh noise.
    {
        let mut g = G::new(7);
        let (mut found, mut lag_right, mut fa, mut fan) = (0, 0, 0, 0);
        let mut fa_s = vec![("unlinked random walks".to_string(), 0usize, 0usize), ("steady noise vs pure seasonal".to_string(), 0, 0), ("two pure seasonals".to_string(), 0, 0)];
        for _ in 0..trials {
            let (x, y, t0, lag) = link_pair(&mut g, true);
            let h = d::link(&x, &y);
            if near(&h, t0, d::LINK_W, |_| true) {
                found += 1;
                if h.iter().any(|q| q.nums[1].1 as i64 == lag) {
                    lag_right += 1;
                }
            }
            let (x, y, _, _) = link_pair(&mut g, false);
            fa += !d::link(&x, &y).is_empty() as usize;
            fan += 1;
            let a = nulls(&mut g);
            let b = nulls(&mut g);
            fa_s[1].1 += !d::link(&a[0].1, &b[2].1).is_empty() as usize;
            fa_s[2].1 += !d::link(&a[2].1, &b[2].1).is_empty() as usize;
        }
        fa_s[0].1 = fa;
        fa_s[0].2 = fan;
        fa_s[1].2 = trials;
        fa_s[2].2 = trials;
        rows.push(Row { what: "new link: changes start following another series, lag 0-4, r 0.83-0.95".into(), found, trials, false_alarms: fa_s, note: format!("lag reported right in {} of {} found", lag_right, found) });
    }
    rows.push(pairs_row("new kind: one of 4 clusters splits in two (9 numbers)", trials, 8, |g, planted| {
        let (s, sy) = pop_world(g, planted);
        let (h, _) = d::kinds(&s);
        let hit = planted && h.iter().any(|x| (x.sub == "split" || x.sub == "far") && (x.year as i64 - sy as i64).abs() <= 25);
        (hit, !h.is_empty())
    }));
    rows.push(pairs_row("new extreme body: (null only, same populations)", trials, 9, |g, _| {
        let (s, _) = pop_world(g, false);
        let h = d::extremes(&s);
        (true, !h.is_empty())
    }));
    rows.push(pairs_row("new shape: a front sweeps across the field, 1 cell/yr", trials, 10, |g, planted| {
        let (st, t0) = front_world(g, planted);
        let mut hit = false;
        let mut any = false;
        for k in 0..6 {
            let s: Vec<f64> = st.iter().map(|x| x[k]).collect();
            let h = d::new_shape(&s);
            if k == 5 && near(&h, t0, 10, |_| true) {
                hit = true;
            }
            any |= !h.is_empty();
        }
        (hit, any)
    }));
    rows.push(pairs_row("new kind of interaction: a pair turns from both-gain to one-takes", trials, 11, |g, planted| {
        let (ev, t0) = event_world(g, 0, planted);
        let h = d::interactions(&ev);
        (near(&h, t0, 10, |_| true), !h.is_empty())
    }));
    rows.push(pairs_row("new habit: an action in one context rises from 0 to 4%", trials, 12, |g, planted| {
        let (ev, t0) = event_world(g, 1, planted);
        let h = d::habits(&ev);
        (near(&h, t0, 10, |_| true), !h.is_empty())
    }));
    rows
}

pub fn render(rows: &[Row]) -> String {
    let mut s = String::from("| planted pattern | found | false alarms |\n|---|---|---|\n");
    for r in rows {
        let fa: Vec<String> = r.false_alarms.iter().map(|f| format!("{} {}/{}", f.0, f.1, f.2)).collect();
        let found = if r.what.contains("null only") { "-".to_string() } else { format!("{}/{} ({:.0}%)", r.found, r.trials, 100.0 * r.found as f64 / r.trials as f64) };
        s.push_str(&format!("| {}{} | {} | {} |\n", r.what, if r.note.is_empty() { String::new() } else { format!(" ({})", r.note) }, found, fa.join("; ")));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn detectors_find_planted_and_stay_quiet() {
        let rows = table(40);
        println!("{}", render(&rows));
        for r in &rows {
            if !r.what.contains("null only") {
                assert!(r.found * 100 >= r.trials * 80, "{}: found {}/{}", r.what, r.found, r.trials);
            }
            for f in &r.false_alarms {
                assert!(f.1 * 100 <= f.2 * 10, "{}: false alarms on {} {}/{}", r.what, f.0, f.1, f.2);
            }
        }
    }
    #[test]
    fn same_input_same_hits() {
        let mut g = G::new(3);
        let (v, _) = step_series(&mut g);
        let a = format!("{:?}", (d::regime(&v), d::forecast(&v), d::rhythm(&v), d::out_of_range(&v)));
        let b = format!("{:?}", (d::regime(&v), d::forecast(&v), d::rhythm(&v), d::out_of_range(&v)));
        assert_eq!(a, b);
    }
    #[test]
    fn ln_matches_std() {
        for x in [1e-9, 0.3, 1.0, 2.5, 7.0, 1e12] {
            assert!((d::ln(x) - x.ln()).abs() < 1e-10, "{}", x);
        }
    }
}
