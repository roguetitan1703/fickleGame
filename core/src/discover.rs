//! Detectors that do not know what they are looking for.
//!
//! Every function here is pure and works on generic inputs: yearly series of numbers, per-cell
//! fields, bags of numeric vectors (populations) and a stream of events. Nothing reads a name:
//! callers attach names to the hits when they print them. Nothing here touches a `World`, so the
//! recorder cannot change the simulation. The maths uses only + - * / and sqrt, and every loop runs
//! in a fixed order, so the same inputs give the same hits.
//!
//! A `Hit` carries a year, a score (1.0 means "just at the threshold"), a direction, a timescale and
//! the numbers that justify it. The thresholds are the `pub const`s below; `docs/DISCOVER.md`
//! lists them.

/// Years at the start of a world that no detector judges (the world is still settling in).
pub const SETTLE: usize = 25;

/// One detector's finding, before the caller names it.
#[derive(Clone, Debug)]
pub struct Hit {
    pub detector: &'static str,
    /// What kind of change inside the detector, e.g. "level", "onset", "split".
    pub sub: &'static str,
    /// 0-based year the change is placed at.
    pub year: usize,
    /// Strength relative to the detector's threshold (1.0 = just at it).
    pub score: f64,
    /// +1 up / rising / positive, -1 down / falling / negative, 0 none.
    pub dir: i8,
    /// Typical timescale in years (a period, a lag, a window), 0 if none.
    pub timescale: f64,
    /// Size of the change in the series' own units of past variation.
    pub size: f64,
    /// A second input the hit involves (index given by the caller), e.g. the other series of a link.
    pub other: Option<usize>,
    /// Place on a map, in cells, if the hit has one.
    pub place: Option<(f64, f64)>,
    pub nums: Vec<(&'static str, f64)>,
    /// A vector the hit is about (e.g. a cluster's centre), empty if none.
    pub vec: Vec<f64>,
}

impl Hit {
    fn new(detector: &'static str, sub: &'static str, year: usize, score: f64, dir: i8) -> Hit {
        Hit { detector, sub, year, score, dir, timescale: 0.0, size: 0.0, other: None, place: None, nums: Vec::new(), vec: Vec::new() }
    }
}

// ---------------------------------------------------------------- small statistics

pub fn mean(v: &[f64]) -> f64 {
    if v.is_empty() {
        0.0
    } else {
        v.iter().sum::<f64>() / v.len() as f64
    }
}
pub fn sd(v: &[f64]) -> f64 {
    if v.len() < 2 {
        return 0.0;
    }
    let m = mean(v);
    (v.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / (v.len() - 1) as f64).sqrt()
}
/// Least-squares line through (0..n, v): (slope, intercept).
pub fn linfit(v: &[f64]) -> (f64, f64) {
    let n = v.len() as f64;
    if v.len() < 2 {
        return (0.0, mean(v));
    }
    let xm = (n - 1.0) / 2.0;
    let ym = mean(v);
    let (mut sxy, mut sxx) = (0.0, 0.0);
    for (i, y) in v.iter().enumerate() {
        let dx = i as f64 - xm;
        sxy += dx * (y - ym);
        sxx += dx * dx;
    }
    let s = if sxx > 0.0 { sxy / sxx } else { 0.0 };
    (s, ym - s * xm)
}
pub fn detrend(v: &[f64]) -> Vec<f64> {
    let (s, c) = linfit(v);
    v.iter().enumerate().map(|(i, y)| y - (c + s * i as f64)).collect()
}
/// Lag-1 autocorrelation.
pub fn r1(v: &[f64]) -> f64 {
    let m = mean(v);
    let den: f64 = v.iter().map(|x| (x - m) * (x - m)).sum();
    if den <= 0.0 || v.len() < 3 {
        return 0.0;
    }
    let num: f64 = (1..v.len()).map(|i| (v[i] - m) * (v[i - 1] - m)).sum();
    num / den
}
pub fn corr(a: &[f64], b: &[f64]) -> f64 {
    let n = a.len().min(b.len());
    if n < 3 {
        return 0.0;
    }
    let (ma, mb) = (mean(&a[..n]), mean(&b[..n]));
    let (mut sab, mut saa, mut sbb) = (0.0, 0.0, 0.0);
    for i in 0..n {
        sab += (a[i] - ma) * (b[i] - mb);
        saa += (a[i] - ma) * (a[i] - ma);
        sbb += (b[i] - mb) * (b[i] - mb);
    }
    if saa <= 1e-300 || sbb <= 1e-300 {
        0.0
    } else {
        sab / (saa * sbb).sqrt()
    }
}
/// The smallest variation we believe in for a series of this size: protects against series that
/// are perfectly smooth, where any wiggle would otherwise be infinitely surprising.
fn floor_of(v: &[f64]) -> f64 {
    let m = v.iter().map(|x| x.abs()).sum::<f64>() / v.len().max(1) as f64;
    1e-6 * m + 1e-12
}

/// Share of the series' own spread (after settling) below which no change counts: a series that
/// is perfectly smooth would otherwise make any bend infinitely surprising.
pub const RESOLUTION: f64 = 0.05;

/// The smallest variation we believe in for this series: `RESOLUTION` of its spread after settling.
pub fn res_floor(v: &[f64]) -> f64 {
    let s = if v.len() > SETTLE + 2 { sd(&v[SETTLE..]) } else { sd(v) };
    (RESOLUTION * s).max(floor_of(v))
}

/// The smallest step between distinct values of the series (a count moves by whole numbers, a
/// share of 10 years by tenths); 0 for continuous series.
pub fn quantum(v: &[f64]) -> f64 {
    let mut s: Vec<f64> = v.to_vec();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap());
    s.dedup();
    if s.len() < 2 || s.len() * 3 > v.len() {
        // Mostly distinct values: treat as continuous.
        return 0.0;
    }
    (1..s.len()).map(|i| s[i] - s[i - 1]).fold(f64::MAX, f64::min)
}

/// Median of absolute values.
pub fn mad0(v: &[f64]) -> f64 {
    let mut a: Vec<f64> = v.iter().map(|x| x.abs()).collect();
    if a.is_empty() {
        return 0.0;
    }
    a.sort_by(|x, y| x.partial_cmp(y).unwrap());
    let n = a.len();
    if n % 2 == 1 {
        a[n / 2]
    } else {
        0.5 * (a[n / 2 - 1] + a[n / 2])
    }
}

/// A series that sits at one exact value in at least this share of years (most often zero: no fire
/// in this area this year) is intermittent.
pub const INTERMITTENT: f64 = 0.4;
/// Years in the window over which an intermittent series is turned into "how often".
pub const OFTEN_W: usize = 10;

/// If the series is intermittent, how often it leaves its usual value: for each year, the share of
/// the last `OFTEN_W` years in which it did. None if the series is not intermittent.
pub fn intermittent(v: &[f64]) -> Option<Vec<f64>> {
    if v.is_empty() {
        return None;
    }
    let mut s: Vec<f64> = v.to_vec();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let (mut best, mut cnt, mut mode) = (0usize, 0usize, s[0]);
    for i in 0..s.len() {
        if i > 0 && s[i] == s[i - 1] {
            cnt += 1;
        } else {
            cnt = 1;
        }
        if cnt > best {
            best = cnt;
            mode = s[i];
        }
    }
    if (best as f64) < INTERMITTENT * v.len() as f64 {
        return None;
    }
    Some(
        (0..v.len())
            .map(|t| {
                let a = (t + 1).saturating_sub(OFTEN_W);
                v[a..=t].iter().filter(|x| **x != mode).count() as f64 / OFTEN_W as f64
            })
            .collect(),
    )
}

/// Solve a small linear system A x = b (A n by n, row-major) by elimination with pivoting.
pub fn solve(a: &[f64], b: &[f64], n: usize) -> Option<Vec<f64>> {
    let mut m = a.to_vec();
    let mut r = b.to_vec();
    for c in 0..n {
        let mut p = c;
        for k in c + 1..n {
            if m[k * n + c].abs() > m[p * n + c].abs() {
                p = k;
            }
        }
        if m[p * n + c].abs() < 1e-300 {
            return None;
        }
        if p != c {
            for j in 0..n {
                m.swap(c * n + j, p * n + j);
            }
            r.swap(c, p);
        }
        for k in c + 1..n {
            let f = m[k * n + c] / m[c * n + c];
            if f != 0.0 {
                for j in c..n {
                    m[k * n + j] -= f * m[c * n + j];
                }
                r[k] -= f * r[c];
            }
        }
    }
    let mut x = vec![0.0; n];
    for c in (0..n).rev() {
        let mut s = r[c];
        for j in c + 1..n {
            s -= m[c * n + j] * x[j];
        }
        x[c] = s / m[c * n + c];
    }
    Some(x)
}

/// Peaks of a score list above `thr`, at least `gap` apart, strongest first, then by time.
fn peaks(z: &[(usize, f64)], thr: f64, gap: usize) -> Vec<(usize, f64)> {
    let mut c: Vec<(usize, f64)> = z.iter().cloned().filter(|p| p.1 >= thr && p.1.is_finite()).collect();
    c.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap().then(a.0.cmp(&b.0)));
    let mut out: Vec<(usize, f64)> = Vec::new();
    for p in c {
        if out.iter().all(|q| (q.0 as i64 - p.0 as i64).unsigned_abs() as usize >= gap) {
            out.push(p);
        }
    }
    out.sort_by_key(|p| p.0);
    out
}

// ---------------------------------------------------------------- 1. out of range

/// Years of history after settling before the range is trusted.
pub const RANGE_HIST: usize = 30;
/// A value must pass the all-time high (or low) by this many standard deviations of the history.
pub const RANGE_K: f64 = 2.5;
/// ... and by at least this share of the history's mean size: a quantity that moves 1% past its
/// record is not news, however smooth it was.
pub const RANGE_REL: f64 = 0.02;

/// A series leaves its own all-time range (after settling) by a margin scaled to its past spread.
/// After a hit in one direction, the next needs the series to come back inside first.
pub fn out_of_range(v: &[f64]) -> Vec<Hit> {
    let n = v.len();
    let mut out = Vec::new();
    if n < SETTLE + RANGE_HIST + 1 {
        return out;
    }
    let fl = res_floor(v).max(0.5 * quantum(v));
    let (mut s1, mut s2, mut k, mut sa) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
    let (mut hi, mut lo) = (f64::MIN, f64::MAX);
    let (mut armed_up, mut armed_dn) = (true, true);
    let (mut back_up, mut back_dn) = (f64::MAX, f64::MIN);
    for t in SETTLE..n {
        let x = v[t];
        if t >= SETTLE + RANGE_HIST {
            let m = s1 / k;
            let sdv = ((s2 / k - m * m).max(0.0) * k / (k - 1.0)).sqrt().max(fl);
            let margin = (RANGE_K * sdv).max(RANGE_REL * sa / k);
            if x < back_up {
                armed_up = true;
            }
            if x > back_dn {
                armed_dn = true;
            }
            if armed_up && x > hi + margin {
                let mut h = Hit::new("out of range", "high", t, (x - hi) / margin, 1);
                h.size = (x - hi) / sdv;
                h.nums = vec![("value", x), ("previous high", hi), ("previous low", lo), ("past spread", sdv)];
                out.push(h);
                armed_up = false;
                back_up = hi;
            }
            if armed_dn && x < lo - margin {
                let mut h = Hit::new("out of range", "low", t, (lo - x) / margin, -1);
                h.size = (lo - x) / sdv;
                h.nums = vec![("value", x), ("previous high", hi), ("previous low", lo), ("past spread", sdv)];
                out.push(h);
                armed_dn = false;
                back_dn = lo;
            }
        }
        s1 += x;
        s2 += x * x;
        sa += x.abs();
        k += 1.0;
        hi = hi.max(x);
        lo = lo.min(x);
    }
    out
}

// ---------------------------------------------------------------- 2. change of regime

/// Years on each side of a candidate change.
pub const REGIME_W: usize = 20;
/// z-scores needed for a step in level, a change of trend and a change of year-to-year spread.
pub const REGIME_Z_STEP: f64 = 5.5;
pub const REGIME_Z_TREND: f64 = 5.5;
pub const REGIME_Z_SPREAD: f64 = 5.0;
/// A step must leave at most this share of the misfit a smooth parabola
/// leaves (inverted: the parabola's misfit over the step model's, at least this).
pub const REGIME_ABRUPT: f64 = 2.0;

fn quad_design(w: usize) -> (Vec<[f64; 3]>, [f64; 9]) {
    let rows: Vec<[f64; 3]> = (0..2 * w)
        .map(|i| {
            let u = (i as f64 - (w as f64 - 0.5)) / w as f64;
            [1.0, u, u * u]
        })
        .collect();
    let mut xtx = [0.0f64; 9];
    for r in &rows {
        for a in 0..3 {
            for b in 0..3 {
                xtx[a * 3 + b] += r[a] * r[b];
            }
        }
    }
    let mut inv = [0.0f64; 9];
    for c in 0..3 {
        let mut e = [0.0; 3];
        e[c] = 1.0;
        let col = solve(&xtx, &e, 3).unwrap();
        for r in 0..3 {
            inv[r * 3 + c] = col[r];
        }
    }
    (rows, inv)
}

/// The inverse of X'X for the joint model over 2W points: intercept, slope, step at W, change of
/// slope at W.
fn regime_design(w: usize) -> (Vec<[f64; 4]>, [f64; 16]) {
    let mut rows = Vec::with_capacity(2 * w);
    for i in 0..2 * w {
        let u = (i as f64 - (w as f64 - 0.5)) / w as f64;
        let after = if i >= w { 1.0 } else { 0.0 };
        rows.push([1.0, u, after, after * u]);
    }
    let mut xtx = [0.0f64; 16];
    for r in &rows {
        for a in 0..4 {
            for b in 0..4 {
                xtx[a * 4 + b] += r[a] * r[b];
            }
        }
    }
    let mut inv = [0.0f64; 16];
    for c in 0..4 {
        let mut e = [0.0; 4];
        e[c] = 1.0;
        let col = solve(&xtx, &e, 4).unwrap();
        for r in 0..4 {
            inv[r * 4 + c] = col[r];
        }
    }
    (rows, inv)
}

/// The level, the trend or the year-to-year spread of a series shifts and stays shifted for at
/// least `REGIME_W` years. Fits one model over the W years before and after each year: a line plus
/// a step plus a change of slope, and compares the spread of what is left on each side. Noise that
/// follows itself from year to year (lag-1 correlation) widens the error bars.
pub fn regime(v: &[f64]) -> Vec<Hit> {
    let n = v.len();
    let w = REGIME_W;
    let mut out = Vec::new();
    if n < SETTLE + 2 * w {
        return out;
    }
    let (rows, inv) = regime_design(w);
    let (qrows, qinv) = quad_design(w);
    let fl = res_floor(v);
    // Spread is judged on the median size of what is left (one spike does not change it), never
    // below half the series' own step between values.
    let sfl = fl.max(0.5 * quantum(v));
    // How strongly the noise follows itself, from the whole series' year-to-year changes (for
    // lag-1 correlation phi the changes have lag-1 correlation -(1-phi)/2); steps and trends hardly
    // touch this estimate, unlike one taken from the short windows.
    let mut dv: Vec<f64> = (1..n).map(|i| v[i] - v[i - 1]).collect();
    // Clip the rare large jumps (a step is one huge change) so they cannot drive the estimate.
    let mut ad: Vec<f64> = dv.iter().map(|x| x.abs()).collect();
    let mad = quantile(&mut ad, 0.5);
    if mad > 0.0 {
        for x in dv.iter_mut() {
            *x = x.clamp(-5.0 * mad, 5.0 * mad);
        }
    }
    let phi_all = (1.0 + 2.0 * r1(&dv)).clamp(0.0, 0.85);
    let (mut zs, mut zt, mut zv) = (Vec::new(), Vec::new(), Vec::new());
    let mut info: Vec<(usize, [f64; 8])> = Vec::new();
    for t in SETTLE + w..=n - w {
        let y = &v[t - w..t + w];
        let mut xty = [0.0f64; 4];
        for (i, r) in rows.iter().enumerate() {
            for a in 0..4 {
                xty[a] += r[a] * y[i];
            }
        }
        let mut b = [0.0f64; 4];
        for a in 0..4 {
            for c in 0..4 {
                b[a] += inv[a * 4 + c] * xty[c];
            }
        }
        let res: Vec<f64> = rows.iter().enumerate().map(|(i, r)| y[i] - (b[0] * r[0] + b[1] * r[1] + b[2] * r[2] + b[3] * r[3])).collect();
        // The same window under a smooth bend (a parabola): a change of regime must fit clearly
        // better than a bend, or it is only a curve.
        let mut qy = [0.0f64; 3];
        for (i, r) in qrows.iter().enumerate() {
            for a in 0..3 {
                qy[a] += r[a] * y[i];
            }
        }
        let mut qb = [0.0f64; 3];
        for a in 0..3 {
            for c in 0..3 {
                qb[a] += qinv[a * 3 + c] * qy[c];
            }
        }
        let rss_q: f64 = qrows.iter().enumerate().map(|(i, r)| (y[i] - (qb[0] * r[0] + qb[1] * r[1] + qb[2] * r[2])).powi(2)).sum();
        let rss_p: f64 = res.iter().map(|x| x * x).sum();
        let abrupt = rss_q / (rss_p + (fl * fl) * (2 * w) as f64);
        let (ra, rb) = (&res[..w], &res[w..]);
        let ssa: f64 = ra.iter().map(|x| x * x).sum();
        let ssb: f64 = rb.iter().map(|x| x * x).sum();
        // Each side's noise level, floored; the joint level uses the quieter side so that a jump in
        // spread does not hide a jump in level.
        let sda = (ssa / (w - 2) as f64).sqrt().max(fl);
        let sdb = (ssb / (w - 2) as f64).sqrt().max(fl);
        let sig = sda.min(sdb).max(((ssa + ssb) / (2 * w - 4) as f64).sqrt() * 0.5).max(fl);
        // Lag-1 correlation of what is left, over both sides, with the usual small-sample correction
        // (a short window underestimates it).
        let r0 = r1(&res);
        let rr = (r0 + (1.0 + 4.0 * r0.max(0.0)) / (2 * w) as f64).max(phi_all).clamp(0.0, 0.85);
        let infl = ((1.0 + rr) / (1.0 - rr)).sqrt();
        let step = b[2] + b[3] * (0.5 / w as f64);
        let se_step = sig * infl * inv[2 * 4 + 2].sqrt();
        let se_trend = sig * infl * inv[3 * 4 + 3].sqrt();
        let z_step = step.abs() / se_step;
        let z_trend = b[3].abs() / se_trend;
        let dfe = (w as f64 - 2.0) * (1.0 - rr) / (1.0 + rr);
        // Median absolute residual, scaled to a standard deviation; its log has about 1.36 times
        // the variance of the log of a standard deviation.
        let ma = (1.4826 * mad0(ra)).max(sfl);
        let mb = (1.4826 * mad0(rb)).max(sfl);
        let lr = (mb / ma).ln_approx();
        let z_spread = (2.0 * lr).abs() / (1.36 * 4.0 / dfe.max(2.0)).sqrt();
        // A step must also be at least RANGE_REL of the window's mean size.
        let msize = y.iter().map(|q| q.abs()).sum::<f64>() / y.len() as f64;
        let ok = abrupt >= REGIME_ABRUPT && step.abs() >= RANGE_REL * msize;
        zs.push((t, if ok { z_step } else { 0.0 }));
        // A smooth series (its noise near the resolution floor) bends without any change of
        // regime; there a change of trend must also beat the parabola. In a noisy series the
        // test above already carries the noise.
        let smooth = sda.min(sdb) <= 1.2 * fl;
        zt.push((t, if ok || !smooth { z_trend } else { 0.0 }));
        zv.push((t, z_spread));
        info.push((t, [step, b[3] / w as f64, sda, sdb, b[1] / w as f64, rr, ma, mb]));
    }
    let get = |t: usize| info.iter().find(|p| p.0 == t).unwrap().1;
    for (t, z) in peaks(&zs, REGIME_Z_STEP, w) {
        let i = get(t);
        let mut h = Hit::new("change of regime", "level", t, z / REGIME_Z_STEP, if i[0] > 0.0 { 1 } else { -1 });
        h.size = i[0].abs() / i[2].min(i[3]).max(fl);
        h.timescale = w as f64;
        h.nums = vec![("step", i[0]), ("z", z), ("noise before", i[2]), ("noise after", i[3]), ("lag-1 correlation", i[5])];
        out.push(h);
    }
    for (t, z) in peaks(&zt, REGIME_Z_TREND, w) {
        let i = get(t);
        let mut h = Hit::new("change of regime", "trend", t, z / REGIME_Z_TREND, if i[1] > 0.0 { 1 } else { -1 });
        h.size = (i[1] * w as f64).abs() / i[2].min(i[3]).max(fl);
        h.timescale = w as f64;
        h.nums = vec![("trend before per year", i[4]), ("trend after per year", i[4] + i[1]), ("z", z), ("noise before", i[2])];
        out.push(h);
    }
    for (t, z) in peaks(&zv, REGIME_Z_SPREAD, w) {
        let i = get(t);
        let mut h = Hit::new("change of regime", "spread", t, z / REGIME_Z_SPREAD, if i[7] > i[6] { 1 } else { -1 });
        h.size = (i[7] / i[6]).max(i[6] / i[7]);
        h.timescale = w as f64;
        h.nums = vec![("spread before", i[6]), ("spread after", i[7]), ("z", z)];
        out.push(h);
    }
    out
}

/// Natural log for positive numbers without the platform's `ln`: written out so the core stays
/// free of transcendental calls in any path the simulation could reach. Accurate to about 1e-12.
trait LnApprox {
    fn ln_approx(self) -> f64;
}
impl LnApprox for f64 {
    fn ln_approx(self) -> f64 {
        if !(self > 0.0) || !self.is_finite() {
            return 0.0;
        }
        let mut x = self;
        let mut k = 0.0;
        while x > 2.0 {
            x /= 2.0;
            k += 1.0;
        }
        while x < 1.0 {
            x *= 2.0;
            k -= 1.0;
        }
        // ln(x) = 2 atanh((x-1)/(x+1))
        let y = (x - 1.0) / (x + 1.0);
        let y2 = y * y;
        let (mut term, mut sum) = (y, 0.0);
        let mut j = 1.0;
        while j < 60.0 {
            sum += term / j;
            term *= y2;
            j += 2.0;
        }
        2.0 * sum + k * std::f64::consts::LN_2
    }
}
pub fn ln(x: f64) -> f64 {
    x.ln_approx()
}

// ---------------------------------------------------------------- 3. new rhythm

pub const RHYTHM_W: usize = 40;
pub const RHYTHM_PMAX: usize = 10;
/// Cycle strength (peak of the autocorrelation minus the deepest trough before it) needed to call
/// a window rhythmic, and below which it is steady.
pub const RHYTHM_ON: f64 = 1.0;
pub const RHYTHM_OFF: f64 = 0.75;
/// Autocorrelation the peak itself must reach, and how low the trough before it must go (a cycle
/// is out of step with itself half a period on; slow wandering is not).
pub const RHYTHM_PEAK: f64 = 0.4;
pub const RHYTHM_TROUGH: f64 = -0.25;

/// Autocorrelation of a detrended window for lags 0..=pmax, each lag normalised by its own count.
pub fn acf(x: &[f64], pmax: usize) -> Vec<f64> {
    let d = detrend(x);
    let n = d.len();
    let den: f64 = d.iter().map(|v| v * v).sum::<f64>() / n as f64;
    let mut out = vec![1.0];
    for p in 1..=pmax {
        if p >= n || den <= 1e-300 {
            out.push(0.0);
            continue;
        }
        let num: f64 = (0..n - p).map(|i| d[i] * d[i + p]).sum::<f64>() / (n - p) as f64;
        out.push(num / den);
    }
    out
}

/// (strength, period, peak autocorrelation) of the best cycle in a window.
pub fn cycle_strength(x: &[f64]) -> (f64, usize, f64) {
    let a = acf(x, RHYTHM_PMAX);
    let mut best: Vec<(usize, f64)> = Vec::new();
    let mut lowest = a[1];
    for p in 2..=RHYTHM_PMAX {
        let left = a[p] >= a[p - 1];
        let right = p == RHYTHM_PMAX || a[p] >= a[p + 1];
        if left && right && lowest <= RHYTHM_TROUGH {
            best.push((p, a[p] - lowest));
        }
        lowest = lowest.min(a[p]);
    }
    let top = best.iter().map(|b| b.1).fold(0.0f64, f64::max);
    // The shortest period close to the strongest, so a harmonic does not win.
    for b in &best {
        if b.1 >= 0.85 * top && top > 0.0 {
            return (b.1, b.0, a[b.0]);
        }
    }
    (0.0, 0, 0.0)
}

/// A steady series starts cycling, or a cycling series changes its period. Windows of
/// `RHYTHM_W` years slide along; one hit per series for each kind of change.
pub fn rhythm(v: &[f64]) -> Vec<Hit> {
    let n = v.len();
    let w = RHYTHM_W;
    let mut out = Vec::new();
    if n < SETTLE + 2 * w {
        return out;
    }
    if sd(v) <= floor_of(v) {
        return out;
    }
    // Window ending at e (exclusive).
    let mut st: Vec<(usize, f64, usize, f64)> = Vec::new();
    for e in SETTLE + w..=n {
        let (s, p, pk) = cycle_strength(&v[e - w..e]);
        st.push((e, s, p, pk));
    }
    let rhythmic = |k: usize| st[k].1 >= RHYTHM_ON && st[k].3 >= RHYTHM_PEAK;
    let persists = |k: usize, p: usize| {
        let mut good = 0;
        let mut tot = 0;
        for j in k..(k + 8).min(st.len()) {
            tot += 1;
            if rhythmic(j) && (st[j].2 as i64 - p as i64).abs() <= 1 + p as i64 / 5 {
                good += 1;
            }
        }
        tot >= 4 && good * 3 >= tot * 2
    };
    let mut onset_done = false;
    let mut change_done = false;
    for k in 0..st.len() {
        if !rhythmic(k) || !persists(k, st[k].2) {
            continue;
        }
        let p = st[k].2;
        // A fully earlier window.
        if k >= w {
            let b = k - w;
            if !onset_done {
                // Steady before: the fully earlier window is not rhythmic, at most a fifth of all
                // earlier windows were, and their mean strength was low.
                let nb = (b + 1) as f64;
                let frac = (0..=b).filter(|&j| rhythmic(j)).count() as f64 / nb;
                let mean_s = (0..=b).map(|j| st[j].1).sum::<f64>() / nb;
                if !rhythmic(b) && frac <= 0.2 && mean_s <= RHYTHM_OFF {
                    let mut h = Hit::new("new rhythm", "onset", st[k].0 - w / 2, st[k].1 / RHYTHM_ON, 1);
                    h.timescale = p as f64;
                    h.size = st[k].1;
                    h.nums = vec![("period years", p as f64), ("cycle strength", st[k].1), ("strength before", st[b].1), ("peak autocorrelation", st[k].3)];
                    out.push(h);
                    onset_done = true;
                }
            }
            if !change_done && rhythmic(b) && persists(b, st[b].2) {
                let p0 = st[b].2;
                let d = (p as f64 - p0 as f64).abs();
                // Each period must hold in two thirds of all windows on its own side, and the new
                // one must not be a multiple of the old (a harmonic taking over in a noisy window).
                let near_p = |j: usize, q: usize| rhythmic(j) && (st[j].2 as i64 - q as i64).abs() <= 1 + q as i64 / 5;
                let old_holds = (0..=b).filter(|&j| near_p(j, p0)).count() * 3 >= (b + 1) * 2;
                let new_holds = (k..st.len()).filter(|&j| near_p(j, p)).count() * 3 >= (st.len() - k) * 2;
                let ratio = if p > p0 { p as f64 / p0 as f64 } else { p0 as f64 / p as f64 };
                let harmonic = (ratio - ratio.round()).abs() < 0.15;
                if d >= 2.0 && d / p0 as f64 >= 0.25 && old_holds && new_holds && !harmonic {
                    let mut h = Hit::new("new rhythm", "period change", st[k].0 - w / 2, st[k].1.min(st[b].1) / RHYTHM_ON, if p > p0 { 1 } else { -1 });
                    h.timescale = p as f64;
                    h.size = d / p0 as f64;
                    h.nums = vec![("period before", p0 as f64), ("period after", p as f64), ("cycle strength", st[k].1)];
                    out.push(h);
                    change_done = true;
                }
            }
        }
    }
    out
}

// ---------------------------------------------------------------- 4. new link

pub const LINK_W: usize = 30;
pub const LINK_LAG: usize = 5;
/// Correlation of year-to-year changes that counts as linked, and below which two series count as
/// independent.
pub const LINK_ON: f64 = 0.7;
pub const LINK_OFF: f64 = 0.5;

/// Best lagged correlation of a's and b's year-to-year changes in a window: (r, lag), lag > 0
/// meaning a moves first.
fn best_cc(da: &[f64], db: &[f64]) -> (f64, i64) {
    let n = da.len();
    let mut best = (0.0f64, 0i64);
    for lag in -(LINK_LAG as i64)..=(LINK_LAG as i64) {
        let (x, y): (Vec<f64>, Vec<f64>) = if lag >= 0 {
            let l = lag as usize;
            (da[..n - l].to_vec(), db[l..].to_vec())
        } else {
            let l = (-lag) as usize;
            (da[l..].to_vec(), db[..n - l].to_vec())
        };
        let r = corr(&x, &y);
        if r.abs() > best.0.abs() + 1e-12 {
            best = (r, lag);
        }
    }
    best
}

/// Two series whose year-to-year changes were unrelated start moving together or opposite, with a
/// lag of up to `LINK_LAG` years. Reports which moves first.
pub fn link(a: &[f64], b: &[f64]) -> Vec<Hit> {
    let n = a.len().min(b.len());
    let w = LINK_W;
    let mut out = Vec::new();
    if n < SETTLE + 2 * w + 2 {
        return out;
    }
    let da: Vec<f64> = (1..n).map(|i| a[i] - a[i - 1]).collect();
    let db: Vec<f64> = (1..n).map(|i| b[i] - b[i - 1]).collect();
    if sd(&da) <= res_floor(a) * 0.2 || sd(&db) <= res_floor(b) * 0.2 {
        return out;
    }
    // Prewhiten: smooth changes follow themselves from year to year, and two smooth series
    // correlate by accident. Take out each one's own lag-1 echo before comparing.
    let white = |x: &[f64]| -> Vec<f64> {
        let p = r1(x).clamp(0.0, 0.95);
        let mut o = vec![x[0] * (1.0 - p * p).sqrt()];
        o.extend((1..x.len()).map(|i| x[i] - p * x[i - 1]));
        o
    };
    // Clip single huge changes (one fire year) so one outlier cannot make a correlation.
    let clip = |x: Vec<f64>| -> Vec<f64> {
        let m = 1.4826 * mad0(&x);
        if m <= 0.0 {
            return x;
        }
        x.into_iter().map(|v| v.clamp(-4.0 * m, 4.0 * m)).collect()
    };
    let da = clip(white(&da));
    let db = clip(white(&db));
    let step = 3;
    let mut st: Vec<(usize, f64, i64)> = Vec::new();
    let mut e = SETTLE + w;
    while e <= n - 1 {
        let (r, l) = best_cc(&da[e - w..e], &db[e - w..e]);
        st.push((e, r, l));
        e += step;
    }
    let half = w / 2 / step;
    let full = w / step;
    for k in full..st.len() {
        let (_, r, l) = st[k];
        if r.abs() < LINK_ON {
            continue;
        }
        let Some(nx) = st.get(k + half) else { break };
        let same = nx.1.abs() >= LINK_ON - 0.1 && nx.1.signum() == r.signum() && (nx.2 - l).abs() <= 1;
        if !same {
            continue;
        }
        // Independent before: at this lag (give or take a year), at most a tenth of the fully
        // earlier windows reached LINK_OFF, and on average they stayed well below it.
        let at_lag = |j: usize| -> f64 {
            let e = st[j].0;
            let (da_w, db_w) = (&da[e - w..e], &db[e - w..e]);
            let mut m = 0.0f64;
            for ll in l - 1..=l + 1 {
                let ll2 = ll;
                let (x, y): (Vec<f64>, Vec<f64>) = if ll2 >= 0 {
                    let q = ll2 as usize;
                    (da_w[..w - q].to_vec(), db_w[q..].to_vec())
                } else {
                    let q = (-ll2) as usize;
                    (da_w[q..].to_vec(), db_w[..w - q].to_vec())
                };
                m = m.max(corr(&x, &y).abs());
            }
            m
        };
        let prior: Vec<f64> = (0..=k - full).map(at_lag).collect();
        let high = prior.iter().filter(|r| **r >= LINK_OFF).count();
        let before_ok = high * 10 <= prior.len() && mean(&prior) < LINK_OFF * 0.7;
        if !before_ok {
            // Once linked (or linked from the start) there is nothing new to report.
            return out;
        }
        let mut h = Hit::new("new link", if r > 0.0 { "together" } else { "opposite" }, st[k].0 - w / 2, r.abs().min(nx.1.abs()) / LINK_ON, if r > 0.0 { 1 } else { -1 });
        h.timescale = l.unsigned_abs() as f64;
        h.size = r.abs();
        let before = prior.iter().cloned().fold(0.0f64, f64::max);
        h.nums = vec![("correlation", r), ("lag years (positive: first series leads)", l as f64), ("strongest before", before)];
        out.push(h);
        return out;
    }
    out
}

// ---------------------------------------------------------------- 5. broken forecast

pub const FORECAST_FIT: usize = 50;
pub const FORECAST_BLOCK: usize = 8;
/// Mean squared forecast error over the block, in units of the fit's own error, that counts as
/// failing badly.
pub const FORECAST_R: f64 = 6.0;
/// Least number of different values in the fit window.
pub const FORECAST_DISTINCT: usize = 8;

/// A predictor fitted on the past of the series (yesterday's value, the two before it, a constant
/// for the trend, and the value one cycle ago if the past cycles) and frozen; its errors over the
/// next `FORECAST_BLOCK` years are compared with its errors on the past.
pub fn forecast(v: &[f64]) -> Vec<Hit> {
    let n = v.len();
    let mut out = Vec::new();
    let fit = FORECAST_FIT;
    let blk = FORECAST_BLOCK;
    if n < SETTLE + fit + blk {
        return out;
    }
    let fl = res_floor(v);
    let mut z: Vec<(usize, f64)> = Vec::new();
    let mut info: Vec<(usize, f64, f64, usize)> = Vec::new();
    let qv = quantum(v);
    let mut hist: Vec<f64> = Vec::with_capacity(n);
    for t in SETTLE + fit..=n - blk {
        let past = &v[t - fit..t];
        // A past with fewer than FORECAST_DISTINCT different values (a count that sat still, a
        // "how often" share that stayed at zero) cannot train a predictor; leaving such a past is
        // the out-of-range detector's business.
        let mut dv: Vec<f64> = past.to_vec();
        dv.sort_by(|a, b| a.partial_cmp(b).unwrap());
        dv.dedup();
        if dv.len() < FORECAST_DISTINCT {
            continue;
        }
        let (cs, cp, _) = cycle_strength(past);
        let p = if cs >= RHYTHM_ON && cp > 3 { cp } else { 0 };
        let lags = if p > 0 { p } else { 3 };
        let k = if p > 0 { 5 } else { 4 };
        // Fixed-size, so predicting does not allocate (it runs over the whole history per origin).
        let feat = |i: usize| -> [f64; 5] { [1.0, v[i - 1], v[i - 2], v[i - 3], if p > 0 { v[i - p] } else { 0.0 }] };
        let start = t - fit + lags;
        let m = t - start;
        if m < k + 5 {
            continue;
        }
        // Normal equations with a whisper of ridge so a flat series stays solvable; values are
        // centred on the window's mean so the constant does not swamp them.
        let c0 = mean(past);
        let mut xtx = vec![0.0f64; k * k];
        let mut xty = vec![0.0f64; k];
        for i in start..t {
            let mut f = feat(i);
            for j in 1..k {
                f[j] -= c0;
            }
            let y = v[i] - c0;
            for a in 0..k {
                xty[a] += f[a] * y;
                for b in 0..k {
                    xtx[a * k + b] += f[a] * f[b];
                }
            }
        }
        let tr: f64 = (0..k).map(|a| xtx[a * k + a]).sum::<f64>() / k as f64;
        for a in 0..k {
            xtx[a * k + a] += 1e-9 * tr + 1e-300;
        }
        let Some(beta) = solve(&xtx, &xty, k) else { continue };
        let pred = |i: usize| -> f64 {
            let mut f = feat(i);
            for j in 1..k {
                f[j] -= c0;
            }
            c0 + (0..k).map(|a| beta[a] * f[a]).sum::<f64>()
        };
        let rss: f64 = (start..t).map(|i| (v[i] - pred(i)).powi(2)).sum();
        // The same frozen predictor over all the history since settling: if the past already had
        // misses this large now and then (rare spikes), they are not news.
        // If it already missed this badly twice (the second-largest past miss), it is not news.
        hist.clear();
        hist.extend((SETTLE + lags..t).map(|i| (v[i] - pred(i)).abs()));
        let (mut m1, mut m2) = (f64::MIN, f64::MIN);
        for &e in hist.iter() {
            if e > m1 {
                m2 = m1;
                m1 = e;
            } else if e > m2 {
                m2 = e;
            }
        }
        let second = if hist.len() >= 2 { m2 } else { 0.0 };
        let q95 = if hist.len() >= 20 { quantile(&mut hist, 0.95) / 1.96 } else { 0.0 };
        let q95 = q95.max(second / 3.0);
        let sig = (rss / (m - k) as f64).sqrt().max(0.05 * sd(past)).max(fl).max(q95).max(qv);
        let r: f64 = (t..t + blk).map(|i| ((v[i] - pred(i)) / sig).powi(2)).sum::<f64>() / blk as f64;
        z.push((t, r));
        info.push((t, r, sig, p));
    }
    for (t, r) in peaks(&z, FORECAST_R, 2 * blk) {
        let i = info.iter().find(|q| q.0 == t).unwrap();
        // Direction: were the actual values mostly above or below the forecast? Recomputing the
        // sign cheaply from the block's mean against the past window's mean.
        let after = mean(&v[t..t + blk]);
        let before = mean(&v[t - blk..t]);
        // Score linear in the size of the miss, like the other detectors' z-scores.
        let mut h = Hit::new("broken forecast", "", t, (r / FORECAST_R).sqrt(), if after >= before { 1 } else { -1 });
        h.size = r.sqrt();
        h.timescale = blk as f64;
        h.nums = vec![("error over fit error (squared)", r), ("fit error", i.2), ("cycle used (years, 0 none)", i.3 as f64)];
        out.push(h);
    }
    out
}

// ---------------------------------------------------------------- 6 and 7. populations

/// One member of a population: its numbers (genes, body) and its weight (mass, count).
#[derive(Clone, Debug)]
pub struct Member {
    pub v: Vec<f64>,
    pub w: f64,
}

#[derive(Clone, Debug)]
pub struct PopSnap {
    pub year: usize,
    pub members: Vec<Member>,
}

/// Members lighter than this share of the whole population are left out of clustering and
/// records (a single fresh mutant is not a kind).
pub const POP_MIN_SHARE: f64 = 0.002;
/// Radius of a cluster, as the root-mean-square difference per number, each number scaled by its
/// range in the first snapshot.
pub const KIND_R: f64 = 0.12;
/// A cluster counts as matched to an earlier one within this distance.
pub const KIND_MATCH: f64 = 0.15;
/// A new cluster this far from every cluster ever seen is a new kind.
pub const KIND_FAR: f64 = 0.3;
/// Clusters below this share are ignored.
pub const KIND_SHARE: f64 = 0.01;
/// Snapshots a cluster must live to count as long-lived.
pub const KIND_LONG: usize = 6;

#[derive(Clone, Debug)]
pub struct Cluster {
    pub c: Vec<f64>,
    pub share: f64,
    pub n: usize,
}

/// Scale of each number: its range over the members (floored).
pub fn pop_scale(members: &[Member]) -> Vec<f64> {
    let d = members.first().map(|m| m.v.len()).unwrap_or(0);
    let mut sc = vec![0.0; d];
    for j in 0..d {
        let (mut lo, mut hi) = (f64::MAX, f64::MIN);
        for m in members {
            lo = lo.min(m.v[j]);
            hi = hi.max(m.v[j]);
        }
        sc[j] = hi - lo;
    }
    let mx = sc.iter().cloned().fold(0.0f64, f64::max);
    for s in sc.iter_mut() {
        *s = s.max(0.05 * mx).max(1e-12);
    }
    sc
}

pub fn pdist(a: &[f64], b: &[f64], sc: &[f64]) -> f64 {
    let mut s = 0.0;
    for j in 0..a.len() {
        let d = (a[j] - b[j]) / sc[j];
        s += d * d;
    }
    (s / a.len().max(1) as f64).sqrt()
}

/// Leader clustering, heaviest first, then one pass of moving members to the nearest centre.
pub fn clusters(members: &[Member], sc: &[f64], r: f64) -> Vec<Cluster> {
    let tot: f64 = members.iter().map(|m| m.w).sum();
    if tot <= 0.0 {
        return Vec::new();
    }
    let mut idx: Vec<usize> = (0..members.len()).filter(|&i| members[i].w >= POP_MIN_SHARE * tot).collect();
    idx.sort_by(|&a, &b| members[b].w.partial_cmp(&members[a].w).unwrap().then(a.cmp(&b)));
    let mut leaders: Vec<usize> = Vec::new();
    for &i in &idx {
        if !leaders.iter().any(|&l| pdist(&members[l].v, &members[i].v, sc) <= r) {
            leaders.push(i);
        }
    }
    let d = sc.len();
    let mut cs: Vec<(Vec<f64>, f64, usize)> = leaders.iter().map(|_| (vec![0.0; d], 0.0, 0)).collect();
    for &i in &idx {
        let mut best = (0usize, f64::MAX);
        for (k, &l) in leaders.iter().enumerate() {
            let dd = pdist(&members[l].v, &members[i].v, sc);
            if dd < best.1 {
                best = (k, dd);
            }
        }
        let c = &mut cs[best.0];
        for j in 0..d {
            c.0[j] += members[i].v[j] * members[i].w;
        }
        c.1 += members[i].w;
        c.2 += 1;
    }
    cs.into_iter()
        .filter(|c| c.1 > 0.0)
        .map(|c| Cluster { c: c.0.iter().map(|x| x / c.1).collect(), share: c.1 / tot, n: c.2 })
        .filter(|c| c.share >= KIND_SHARE)
        .collect()
}

struct Track {
    c: Vec<f64>,
    first: usize,
    last: usize,
    shares: Vec<(usize, f64)>,
    alive: bool,
}

/// Clusters in a population's number space, followed through time: a cluster far from all earlier
/// ones, a cluster splitting into two that stay apart, a long-lived cluster dying out, and a
/// cluster's share exploding. Also returns the cluster count and spread of the last snapshot.
pub fn kinds(snaps: &[PopSnap]) -> (Vec<Hit>, Vec<(usize, usize, f64)>) {
    let mut out = Vec::new();
    let mut summary = Vec::new();
    let Some(first) = snaps.iter().find(|s| s.members.len() >= 2) else { return (out, summary) };
    let sc = pop_scale(&first.members);
    let mut tracks: Vec<Track> = Vec::new();
    let mut seen: Vec<Vec<f64>> = Vec::new();
    let mut split_wait: Vec<(usize, usize, usize, f64)> = Vec::new(); // (track a, track b, snap index, dist)
    for (si, s) in snaps.iter().enumerate() {
        let cl = clusters(&s.members, &sc, KIND_R);
        // Spread: mean distance between cluster centres.
        let mut spread = 0.0;
        let mut np = 0.0;
        for a in 0..cl.len() {
            for b in a + 1..cl.len() {
                spread += pdist(&cl[a].c, &cl[b].c, &sc);
                np += 1.0;
            }
        }
        summary.push((s.year, cl.len(), if np > 0.0 { spread / np } else { 0.0 }));
        // Match greedily by distance, one to one, to live tracks.
        let mut pairs: Vec<(f64, usize, usize)> = Vec::new();
        for (ci, c) in cl.iter().enumerate() {
            for (ti, t) in tracks.iter().enumerate() {
                if t.alive {
                    let d = pdist(&c.c, &t.c, &sc);
                    if d <= KIND_MATCH {
                        pairs.push((d, ci, ti));
                    }
                }
            }
        }
        pairs.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap().then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
        let mut cm = vec![usize::MAX; cl.len()];
        let mut tm = vec![false; tracks.len()];
        for (_, ci, ti) in &pairs {
            if cm[*ci] == usize::MAX && !tm[*ti] {
                cm[*ci] = *ti;
                tm[*ti] = true;
            }
        }
        let settled = s.year >= SETTLE;
        // Tracks that ended.
        for ti in 0..tracks.len() {
            if tracks[ti].alive && !tm[ti] {
                tracks[ti].alive = false;
                let t = &tracks[ti];
                let lived = t.shares.len();
                if settled && lived >= KIND_LONG {
                    // Confirm: nothing near it in this and the next two snapshots.
                    let back = (si..(si + 3).min(snaps.len())).any(|sj| {
                        let c2 = if sj == si { cl.clone() } else { clusters(&snaps[sj].members, &sc, KIND_R) };
                        c2.iter().any(|c| pdist(&c.c, &t.c, &sc) <= KIND_MATCH * 1.5)
                    });
                    if !back && si + 2 < snaps.len() {
                        let peak = t.shares.iter().map(|x| x.1).fold(0.0f64, f64::max);
                        let mut h = Hit::new("new kind", "extinction", s.year, (lived as f64 / KIND_LONG as f64).min(4.0) * (peak / 0.05).min(2.0).max(0.5), -1);
                        h.timescale = (t.last - t.first) as f64;
                        h.size = peak;
                        h.other = Some(ti);
                        h.vec = t.c.clone();
                        h.nums = vec![("years lived", (t.last - t.first) as f64), ("largest share", peak), ("last share", t.shares.last().unwrap().1)];
                        out.push(h);
                    }
                }
            }
        }
        // New clusters.
        for ci in 0..cl.len() {
            if cm[ci] != usize::MAX {
                let ti = cm[ci];
                tracks[ti].c = cl[ci].c.clone();
                tracks[ti].last = s.year;
                tracks[ti].shares.push((s.year, cl[ci].share));
                continue;
            }
            let dmin = seen.iter().map(|c| pdist(c, &cl[ci].c, &sc)).fold(f64::MAX, f64::min);
            let ti = tracks.len();
            // Its nearest live track that did continue: a split from it?
            let mut near: Option<(usize, f64)> = None;
            for (tj, t) in tracks.iter().enumerate() {
                if t.alive && tm.get(tj).copied().unwrap_or(false) {
                    let d = pdist(&t.c, &cl[ci].c, &sc);
                    if d <= KIND_MATCH * 2.0 && near.map_or(true, |n| d < n.1) {
                        near = Some((tj, d));
                    }
                }
            }
            tracks.push(Track { c: cl[ci].c.clone(), first: s.year, last: s.year, shares: vec![(s.year, cl[ci].share)], alive: true });
            if settled && si > 0 {
                if dmin >= KIND_FAR {
                    let mut h = Hit::new("new kind", "far", s.year, dmin / KIND_FAR, 1);
                    h.size = dmin;
                    h.other = Some(ti);
                    h.vec = cl[ci].c.clone();
                    h.nums = vec![("distance to nearest kind ever seen", dmin), ("share", cl[ci].share)];
                    out.push(h);
                } else if let Some((tj, d)) = near {
                    // A cluster coming back where one that died out was is a return, not a split.
                    let back = tracks[..ti].iter().any(|t| !t.alive && pdist(&t.c, &cl[ci].c, &sc) <= KIND_MATCH);
                    if !back {
                        split_wait.push((tj, ti, si, d));
                    }
                }
            }
        }
        for t in tracks.iter_mut() {
            if t.alive && t.last != s.year {
                t.alive = false;
            }
        }
        // Splits confirmed when both sides still live two snapshots later and are no closer.
        let mut keep = Vec::new();
        for (a, b, s0, d0) in split_wait.drain(..) {
            if si < s0 + 2 {
                keep.push((a, b, s0, d0));
                continue;
            }
            let (ta, tb) = (&tracks[a], &tracks[b]);
            if ta.alive && tb.alive {
                let d = pdist(&ta.c, &tb.c, &sc);
                if d >= d0 * 0.9 && d >= KIND_R {
                    let mut h = Hit::new("new kind", "split", snaps[s0].year, (d / KIND_R).min(4.0), 1);
                    h.size = d;
                    h.timescale = (s.year - snaps[s0].year) as f64;
                    h.other = Some(b);
                    h.vec = tb.c.clone();
                    h.nums = vec![("distance at split", d0), ("distance now", d), ("share of new branch", tb.shares.last().unwrap().1)];
                    out.push(h);
                }
            }
        }
        split_wait = keep;
        // Share exploding: at least four times its share of 20 years ago (or its first), to 15%.
        for (ti, t) in tracks.iter().enumerate() {
            if !t.alive || !settled {
                continue;
            }
            let now = t.shares.last().unwrap().1;
            let old = t.shares.iter().rev().find(|x| x.0 + 20 <= s.year).or(t.shares.first()).unwrap();
            if now >= 0.15 && now >= 4.0 * old.1 && old.0 < s.year {
                // Only the first time this track explodes.
                let tag = (ti, "boom");
                if !out.iter().any(|h| h.sub == tag.1 && h.other == Some(ti)) {
                    let mut h = Hit::new("new kind", "boom", s.year, (now / old.1 / 4.0).min(4.0), 1);
                    h.size = now / old.1;
                    h.timescale = (s.year - old.0) as f64;
                    h.other = Some(ti);
                    h.vec = t.c.clone();
                    h.nums = vec![("share before", old.1), ("share now", now)];
                    out.push(h);
                }
            }
        }
        for c in &cl {
            if !seen.iter().any(|x| pdist(x, &c.c, &sc) < 1e-9) {
                seen.push(c.c.clone());
            }
        }
    }
    (out, summary)
}

/// A new record must pass the old one by this share of the range seen so far.
pub const EXTREME_MARGIN: f64 = 0.1;

/// Any number in a population passes the highest or lowest value ever seen in this world (by a
/// margin), counting only members with at least `POP_MIN_SHARE` of the weight.
pub fn extremes(snaps: &[PopSnap]) -> Vec<Hit> {
    let mut out = Vec::new();
    let d = snaps.iter().find_map(|s| s.members.first().map(|m| m.v.len())).unwrap_or(0);
    let (mut hi, mut lo) = (vec![f64::MIN; d], vec![f64::MAX; d]);
    let (mut rhi, mut rlo) = (vec![f64::MIN; d], vec![f64::MAX; d]);
    for s in snaps {
        let tot: f64 = s.members.iter().map(|m| m.w).sum();
        let (mut shi, mut slo) = (vec![f64::MIN; d], vec![f64::MAX; d]);
        for m in &s.members {
            if m.w < POP_MIN_SHARE * tot || tot <= 0.0 {
                continue;
            }
            for j in 0..d {
                shi[j] = shi[j].max(m.v[j]);
                slo[j] = slo[j].min(m.v[j]);
            }
        }
        for j in 0..d {
            if shi[j] == f64::MIN {
                continue;
            }
            if s.year >= SETTLE && hi[j] > f64::MIN {
                // A number that has never varied has no range; judge it against a tenth of its size.
                let range = (hi[j] - lo[j]).max(0.1 * hi[j].abs().max(lo[j].abs())).max(1e-9);
                let mref = rhi[j].max(hi[j]);
                if shi[j] > mref + EXTREME_MARGIN * range {
                    let mut h = Hit::new("new extreme body", "highest", s.year, (shi[j] - mref) / (EXTREME_MARGIN * range), 1);
                    h.other = Some(j);
                    h.size = (shi[j] - mref) / range;
                    h.nums = vec![("new value", shi[j]), ("old record", mref), ("range so far", range)];
                    out.push(h);
                    rhi[j] = shi[j];
                }
                let mref = rlo[j].min(lo[j]);
                if slo[j] < mref - EXTREME_MARGIN * range {
                    let mut h = Hit::new("new extreme body", "lowest", s.year, (mref - slo[j]) / (EXTREME_MARGIN * range), -1);
                    h.other = Some(j);
                    h.size = (mref - slo[j]) / range;
                    h.nums = vec![("new value", slo[j]), ("old record", mref), ("range so far", range)];
                    out.push(h);
                    rlo[j] = slo[j];
                }
            }
            hi[j] = hi[j].max(shi[j]);
            lo[j] = lo[j].min(slo[j]);
        }
    }
    out
}

// ---------------------------------------------------------------- 8. shapes on the map

/// Names of the shape statistics, in the order `shape_stats` returns them.
pub const SHAPE_STATS: [&str; 6] = ["bands", "sharp edges", "patches", "isolated patches", "rings", "moving front"];

/// A field on the map: w by h cells, a value per cell, cells to ignore (e.g. the sea) and a base
/// field whose differences explain edges (e.g. height).
pub struct Field<'a> {
    pub w: usize,
    pub h: usize,
    pub v: &'a [f64],
    pub mask: Option<&'a [bool]>,
    pub base: Option<&'a [f64]>,
}

fn quantile(v: &mut Vec<f64>, q: f64) -> f64 {
    if v.is_empty() {
        return 0.0;
    }
    let k = ((v.len() - 1) as f64 * q) as usize;
    *v.select_nth_unstable_by(k, |a, b| a.partial_cmp(b).unwrap()).1
}

/// Statistics of a field's pattern (see `SHAPE_STATS`), given also the two previous snapshots of
/// the same field for the moving front (pass None when there are none).
///
/// - bands: how much more the field changes over 3 cells going one way than the other
///   (log ratio of the two directional variograms; 0 when the same both ways).
/// - sharp edges: share of neighbour pairs whose difference is over 4 times the median difference
///   while the base field differs less than its median.
/// - patches: connected patches of the top tenth of values, per thousand cells.
/// - isolated patches: share of top-tenth cells in patches of 4 cells or fewer.
/// - rings: holes in top-tenth patches (pieces of lower ground fully surrounded), per thousand cells.
/// - moving front: how well this year's change matches last year's change moved by one to three
///   cells along one of the eight compass directions, beyond how well it matches it in place.
pub fn shape_stats(f: &Field, prev: Option<&[f64]>, prev2: Option<&[f64]>) -> [f64; 6] {
    let (w, h) = (f.w, f.h);
    let n = w * h;
    let ok = |i: usize| f.mask.map_or(true, |m| !m[i]) && f.v[i].is_finite();
    let mut out = [0.0f64; 6];
    // bands
    let (mut gx, mut nx, mut gy, mut ny) = (0.0, 0.0, 0.0, 0.0);
    let lag = 3;
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            if !ok(i) {
                continue;
            }
            if x + lag < w && ok(i + lag) {
                let d = f.v[i + lag] - f.v[i];
                gx += d * d;
                nx += 1.0;
            }
            if y + lag < h && ok(i + lag * w) {
                let d = f.v[i + lag * w] - f.v[i];
                gy += d * d;
                ny += 1.0;
            }
        }
    }
    if nx > 0.0 && ny > 0.0 && gx > 0.0 && gy > 0.0 {
        out[0] = ln((gx / nx) / (gy / ny));
    }
    // sharp edges
    let mut diffs = Vec::new();
    let mut bdiffs = Vec::new();
    let mut pairs = Vec::new();
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            if !ok(i) {
                continue;
            }
            for j in [if x + 1 < w { Some(i + 1) } else { None }, if y + 1 < h { Some(i + w) } else { None }].into_iter().flatten() {
                if ok(j) {
                    let d = (f.v[j] - f.v[i]).abs();
                    let bd = f.base.map_or(0.0, |b| (b[j] - b[i]).abs());
                    diffs.push(d);
                    bdiffs.push(bd);
                    pairs.push((d, bd));
                }
            }
        }
    }
    if !pairs.is_empty() {
        let md = quantile(&mut diffs.clone(), 0.5);
        let mb = quantile(&mut bdiffs.clone(), 0.5);
        let thr = if md > 0.0 { 4.0 * md } else { quantile(&mut diffs, 0.9) };
        if thr > 0.0 {
            let e = pairs.iter().filter(|p| p.0 > thr && p.1 <= mb).count();
            out[1] = e as f64 / pairs.len() as f64;
        }
    }
    // patches of the top tenth
    let mut vals: Vec<f64> = (0..n).filter(|&i| ok(i)).map(|i| f.v[i]).collect();
    let cells = vals.len().max(1) as f64;
    let q = quantile(&mut vals, 0.9);
    let lo_q = quantile(&mut vals, 0.0);
    if q > lo_q {
        let top: Vec<bool> = (0..n).map(|i| ok(i) && f.v[i] > q).collect();
        let (lab, sizes) = components(&top, w, h);
        let _ = lab;
        let ntop: usize = sizes.iter().sum();
        out[2] = sizes.len() as f64 * 1000.0 / cells;
        out[3] = if ntop > 0 { sizes.iter().filter(|s| **s <= 4).sum::<usize>() as f64 / ntop as f64 } else { 0.0 };
        // holes: components of not-top (and not masked) cells that touch neither the border nor a
        // masked cell.
        let low: Vec<bool> = (0..n).map(|i| ok(i) && !top[i]).collect();
        let (labl, sl) = components(&low, w, h);
        let mut open = vec![false; sl.len()];
        for y in 0..h {
            for x in 0..w {
                let i = y * w + x;
                if labl[i] == usize::MAX {
                    continue;
                }
                let border = x == 0 || y == 0 || x == w - 1 || y == h - 1;
                let near_mask = [(x > 0, i.wrapping_sub(1)), (x + 1 < w, i + 1), (y > 0, i.wrapping_sub(w)), (y + 1 < h, i + w)].iter().any(|&(c, j)| c && !ok(j));
                if border || near_mask {
                    open[labl[i]] = true;
                }
            }
        }
        out[4] = open.iter().filter(|o| !**o).count() as f64 * 1000.0 / cells;
    }
    // moving front
    if let (Some(p1), Some(p2)) = (prev, prev2) {
        let d1: Vec<f64> = (0..n).map(|i| if ok(i) { f.v[i] - p1[i] } else { 0.0 }).collect();
        let d0: Vec<f64> = (0..n).map(|i| if ok(i) { p1[i] - p2[i] } else { 0.0 }).collect();
        let cc = |dx: i64, dy: i64| -> f64 {
            let (mut sab, mut saa, mut sbb) = (0.0, 0.0, 0.0);
            for y in 0..h as i64 {
                let yy = y - dy;
                if yy < 0 || yy >= h as i64 {
                    continue;
                }
                for x in 0..w as i64 {
                    let xx = x - dx;
                    if xx < 0 || xx >= w as i64 {
                        continue;
                    }
                    let a = d1[(y * w as i64 + x) as usize];
                    let b = d0[(yy * w as i64 + xx) as usize];
                    sab += a * b;
                    saa += a * a;
                    sbb += b * b;
                }
            }
            if saa > 0.0 && sbb > 0.0 {
                sab / (saa * sbb).sqrt()
            } else {
                0.0
            }
        };
        let c0 = cc(0, 0);
        let mut best = f64::MIN;
        // One to three cells along the eight compass directions.
        for r in 1i64..=3 {
            for (dx, dy) in [(1i64, 0i64), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                best = best.max(cc(dx * r, dy * r));
            }
        }
        out[5] = (best - c0.max(0.0)).max(0.0);
    }
    out
}

/// 4-connected components of the true cells: (label per cell, usize::MAX if none; sizes).
pub fn components(m: &[bool], w: usize, h: usize) -> (Vec<usize>, Vec<usize>) {
    let n = w * h;
    let mut lab = vec![usize::MAX; n];
    let mut sizes = Vec::new();
    let mut stack = Vec::new();
    for s in 0..n {
        if !m[s] || lab[s] != usize::MAX {
            continue;
        }
        let id = sizes.len();
        let mut size = 0;
        lab[s] = id;
        stack.push(s);
        while let Some(i) = stack.pop() {
            size += 1;
            let (x, y) = (i % w, i / w);
            let mut go = |j: usize| {
                if m[j] && lab[j] == usize::MAX {
                    lab[j] = id;
                    stack.push(j);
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
        sizes.push(size);
    }
    (lab, sizes)
}

/// Where a field changed most between two snapshots: the centre of the top 2% of changed cells.
pub fn change_centre(w: usize, h: usize, a: &[f64], b: &[f64], mask: Option<&[bool]>) -> (f64, f64) {
    let n = w * h;
    let mut d: Vec<(f64, usize)> = (0..n).filter(|&i| mask.map_or(true, |m| !m[i])).map(|i| ((a[i] - b[i]).abs(), i)).collect();
    d.sort_by(|x, y| y.0.partial_cmp(&x.0).unwrap().then(x.1.cmp(&y.1)));
    let k = (d.len() / 50).max(1).min(d.len());
    if k == 0 {
        return (w as f64 / 2.0, h as f64 / 2.0);
    }
    let (mut sx, mut sy) = (0.0, 0.0);
    for p in &d[..k] {
        sx += (p.1 % w) as f64;
        sy += (p.1 / w) as f64;
    }
    (sx / k as f64, sy / k as f64)
}

/// A shape statistic series leaving its own past range: the "new shape on the map" detector is
/// out-of-range applied to each statistic of each field.
pub fn new_shape(stat: &[f64]) -> Vec<Hit> {
    // A statistic that mostly sits at one value (the field had no pattern of that kind, e.g. no
    // burnt ground at all) is not judged.
    if intermittent(stat).is_some() {
        return Vec::new();
    }
    out_of_range(stat)
        .into_iter()
        .map(|mut h| {
            h.detector = "new shape on the map";
            h
        })
        .collect()
}

// ---------------------------------------------------------------- 9 and 10. events

/// One thing that happened: who did what to whom, and what it did to each of them.
/// `outcome[0]` is the change to the actor (energy, survival), `outcome[1]` the change to the target.
/// `context` holds the actor's needs and surroundings, for habits.
#[derive(Clone, Debug)]
pub struct Event {
    pub t: f64,
    pub x: f64,
    pub y: f64,
    pub actor: Vec<f64>,
    pub target: Vec<f64>,
    pub context: Vec<f64>,
    pub action: u32,
    pub outcome: Vec<f64>,
}

/// Years per window for the event detectors.
pub const EVENT_WINDOW: f64 = 10.0;
/// Meetings a pair needs in a window before its effect is judged.
pub const EVENT_MIN_MEET: usize = 20;
/// An effect counts as a gain or a loss when its mean is this many standard errors from zero.
pub const EVENT_SIGN_Z: f64 = 3.0;
/// ... and counts as no effect when within this many standard errors of zero.
pub const EVENT_ZERO_Z: f64 = 1.0;
/// Radius of an actor or target group, as in `KIND_R`.
pub const EVENT_GROUP_R: f64 = 0.15;

fn sign_of(v: &[f64]) -> i8 {
    let m = mean(v);
    let se = sd(v) / (v.len() as f64).sqrt();
    let z = if se > 0.0 { m / se } else if m != 0.0 { 1e9 * m.signum() } else { 0.0 };
    if z >= EVENT_SIGN_Z {
        1
    } else if z <= -EVENT_SIGN_Z {
        -1
    } else if z.abs() < EVENT_ZERO_Z {
        0
    } else {
        9
    }
}

fn leader_of(leaders: &mut Vec<Vec<f64>>, v: &[f64], sc: &[f64], r: f64) -> usize {
    for (k, l) in leaders.iter().enumerate() {
        if pdist(l, v, sc) <= r {
            return k;
        }
    }
    leaders.push(v.to_vec());
    leaders.len() - 1
}

fn windows(ev: &[Event]) -> Vec<(usize, Vec<&Event>)> {
    let mut out: Vec<(usize, Vec<&Event>)> = Vec::new();
    for e in ev {
        let k = (e.t / EVENT_WINDOW).floor().max(0.0) as usize;
        match out.iter_mut().find(|w| w.0 == k) {
            Some(w) => w.1.push(e),
            None => out.push((k, vec![e])),
        }
    }
    out.sort_by_key(|w| w.0);
    out
}

/// Pairs of groups whose effect on each other per meeting shows a sign pattern (gain, loss, none
/// for each side) not seen before in this world, or a known pattern at least three times stronger
/// than ever before.
pub fn interactions(ev: &[Event]) -> Vec<Hit> {
    let mut out = Vec::new();
    if ev.is_empty() {
        return out;
    }
    let ws = windows(ev);
    let first: Vec<Member> = ws[0].1.iter().flat_map(|e| [Member { v: e.actor.clone(), w: 1.0 }, Member { v: e.target.clone(), w: 1.0 }]).collect();
    let sc = pop_scale(&first);
    let mut leaders: Vec<Vec<f64>> = Vec::new();
    let mut seen: Vec<((i8, i8), f64)> = Vec::new();
    let mut seen_pairs: Vec<(usize, usize, u32)> = Vec::new();
    for (wi, (k, list)) in ws.iter().enumerate() {
        // (actor group, target group, action) -> outcomes
        let mut acc: Vec<((usize, usize, u32), Vec<(f64, f64)>, f64, f64)> = Vec::new();
        for e in list {
            let a = leader_of(&mut leaders, &e.actor, &sc, EVENT_GROUP_R);
            let b = leader_of(&mut leaders, &e.target, &sc, EVENT_GROUP_R);
            let key = (a, b, e.action);
            let o = (e.outcome.first().copied().unwrap_or(0.0), e.outcome.get(1).copied().unwrap_or(0.0));
            match acc.iter_mut().find(|x| x.0 == key) {
                Some(x) => {
                    x.1.push(o);
                    x.2 += e.x;
                    x.3 += e.y;
                }
                None => acc.push((key, vec![o], e.x, e.y)),
            }
        }
        let mut found: Vec<((i8, i8), f64, (usize, usize, u32), [f64; 4], f64, f64)> = Vec::new();
        for (key, os, sx, sy) in &acc {
            if os.len() < EVENT_MIN_MEET {
                continue;
            }
            let ax: Vec<f64> = os.iter().map(|o| o.0).collect();
            let bx: Vec<f64> = os.iter().map(|o| o.1).collect();
            let sgn = |v: &[f64]| -> (i8, f64, f64) {
                let m = mean(v);
                let se = sd(v) / (v.len() as f64).sqrt();
                let z = if se > 0.0 { m / se } else if m != 0.0 { 1e9 * m.signum() } else { 0.0 };
                (if z >= EVENT_SIGN_Z { 1 } else if z <= -EVENT_SIGN_Z { -1 } else if z.abs() < EVENT_ZERO_Z { 0 } else { 9 }, m, z)
            };
            let (sa, ma, za) = sgn(&ax);
            let (sb, mb, zb) = sgn(&bx);
            if sa == 9 || sb == 9 {
                // Neither clearly a gain or loss nor clearly nothing: not judged this window.
                continue;
            }
            let strength = ma.abs().max(mb.abs());
            found.push(((sa, sb), strength, *key, [ma, mb, za, zb], sx / os.len() as f64, sy / os.len() as f64));
        }
        // What the same pairs show in the next window, so a pattern must hold for two windows.
        let next: Vec<((usize, usize, u32), (i8, i8))> = match ws.get(wi + 1) {
            Some((_, nl)) => {
                let mut acc2: Vec<((usize, usize, u32), Vec<(f64, f64)>)> = Vec::new();
                let mut l2 = leaders.clone();
                for e in nl {
                    let a = leader_of(&mut l2, &e.actor, &sc, EVENT_GROUP_R);
                    let b = leader_of(&mut l2, &e.target, &sc, EVENT_GROUP_R);
                    let o = (e.outcome.first().copied().unwrap_or(0.0), e.outcome.get(1).copied().unwrap_or(0.0));
                    match acc2.iter_mut().find(|x| x.0 == (a, b, e.action)) {
                        Some(x) => x.1.push(o),
                        None => acc2.push(((a, b, e.action), vec![o])),
                    }
                }
                acc2.into_iter()
                    .filter(|x| x.1.len() >= EVENT_MIN_MEET)
                    .map(|(k, os)| {
                        let ax: Vec<f64> = os.iter().map(|o| o.0).collect();
                        let bx: Vec<f64> = os.iter().map(|o| o.1).collect();
                        (k, (sign_of(&ax), sign_of(&bx)))
                    })
                    .collect()
            }
            None => Vec::new(),
        };
        for (pat, strength, key, m, px, py) in &found {
            if *pat == (0, 0) {
                continue;
            }
            let holds = next.iter().any(|x| x.0 == *key && x.1 == *pat);
            if !holds {
                continue;
            }
            let prev = seen.iter().find(|s| s.0 == *pat).map(|s| s.1);
            let new_pair = !seen_pairs.contains(key);
            if wi > 0 {
                let (sub, score) = match prev {
                    None => ("new sign pattern", (m[2].abs().max(m[3].abs()) / EVENT_SIGN_Z).min(4.0)),
                    Some(p) if *strength >= 3.0 * p && p > 0.0 => ("stronger", strength / (3.0 * p)),
                    _ => ("", 0.0),
                };
                if !sub.is_empty() {
                    let mut h = Hit::new("new kind of interaction", sub, k * EVENT_WINDOW as usize, score.max(1.0), pat.0);
                    h.place = Some((*px, *py));
                    h.size = *strength;
                    h.timescale = EVENT_WINDOW;
                    h.nums = vec![
                        ("effect on actor", m[0]),
                        ("effect on target", m[1]),
                        ("actor sign", pat.0 as f64),
                        ("target sign", pat.1 as f64),
                        ("actor group", key.0 as f64),
                        ("target group", key.1 as f64),
                        ("action", key.2 as f64),
                        ("new pair", if new_pair { 1.0 } else { 0.0 }),
                    ];
                    out.push(h);
                }
            }
        }
        for (pat, strength, key, _, _, _) in &found {
            match seen.iter_mut().find(|s| s.0 == *pat) {
                Some(s) => s.1 = s.1.max(*strength),
                None => seen.push((*pat, *strength)),
            }
            if !seen_pairs.contains(key) {
                seen_pairs.push(*key);
            }
        }
    }
    out
}

/// Share of a window's events a habit needs, and below which it counts as absent.
pub const HABIT_ON: f64 = 0.01;
pub const HABIT_OFF: f64 = 0.002;
pub const HABIT_MIN: usize = 10;

/// An action in a context (the actor's needs and surroundings in three coarse levels each, cut at
/// the first window's thirds) that was near absent and becomes common, and stays common in the next
/// window.
pub fn habits(ev: &[Event]) -> Vec<Hit> {
    let mut out = Vec::new();
    if ev.is_empty() {
        return out;
    }
    let ws = windows(ev);
    let d = ev[0].context.len();
    let mut cuts = vec![(0.0, 0.0); d];
    for j in 0..d {
        let mut v: Vec<f64> = ws[0].1.iter().map(|e| e.context[j]).collect();
        cuts[j] = (quantile(&mut v.clone(), 1.0 / 3.0), quantile(&mut v, 2.0 / 3.0));
    }
    let key = |e: &Event| -> (u32, Vec<u8>) { (e.action, (0..d).map(|j| if e.context[j] <= cuts[j].0 { 0 } else if e.context[j] <= cuts[j].1 { 1 } else { 2 }).collect()) };
    let mut freq: Vec<(usize, Vec<((u32, Vec<u8>), usize)>, usize)> = Vec::new();
    for (k, list) in &ws {
        let mut c: Vec<((u32, Vec<u8>), usize)> = Vec::new();
        for e in list {
            let kk = key(e);
            match c.iter_mut().find(|x| x.0 == kk) {
                Some(x) => x.1 += 1,
                None => c.push((kk, 1)),
            }
        }
        freq.push((*k, c, list.len()));
    }
    let share = |wi: usize, kk: &(u32, Vec<u8>)| -> (f64, usize) {
        let (_, c, tot) = &freq[wi];
        let n = c.iter().find(|x| &x.0 == kk).map(|x| x.1).unwrap_or(0);
        (n as f64 / (*tot).max(1) as f64, n)
    };
    let mut done: Vec<(u32, Vec<u8>)> = Vec::new();
    for wi in 1..freq.len().saturating_sub(1) {
        for (kk, _) in &freq[wi].1 {
            if done.contains(kk) {
                continue;
            }
            let (s, n) = share(wi, kk);
            let (s2, _) = share(wi + 1, kk);
            let before = (0..wi).map(|j| share(j, kk).0).fold(0.0f64, f64::max);
            if s >= HABIT_ON && n >= HABIT_MIN && before < HABIT_OFF && s2 >= HABIT_ON * 0.5 {
                let mut h = Hit::new("new habit", "", freq[wi].0 * EVENT_WINDOW as usize, (s / HABIT_ON).min(4.0), 1);
                h.size = s;
                h.timescale = EVENT_WINDOW;
                let mut nums = vec![("share of events", s), ("share before", before), ("share next window", s2), ("action", kk.0 as f64)];
                for (j, b) in kk.1.iter().enumerate().take(6) {
                    nums.push((["context 1 level", "context 2 level", "context 3 level", "context 4 level", "context 5 level", "context 6 level"][j], *b as f64));
                }
                h.nums = nums;
                out.push(h);
                done.push(kk.clone());
            }
        }
    }
    out
}
