//! Agent B's brain, remedy 4 (docs/research/27-agent-b-log.md, "Remedy 4, episodic worth"): learn what to do from a
//! memory of what followed each act, read by nearest case. It works from contract 2 alone and never asks for the
//! world's truth.
//!
//! - No model of outcomes: nothing predicts what an act will do to a reading.
//! - One bounded measure of how the body is doing (as remedy 3): minus the weighted drives, every drive finite.
//! - A critic: how good the present situation is, a linear read-out of a short state (leaky units with fixed random
//!   links, the readings, the drives, light, day length), learned by RLS-TD(lambda). It is only the baseline.
//! - Cases: for each act on a look met before, and for each act with no look, up to NC cases. A case holds the readings
//!   it was made at, the sum of the worths written into it and their count. A worth is what followed the act: the
//!   change of the measure over the following minutes, discounted by minutes, plus the weight left times the critic's
//!   worth of the present state, less the critic's worth of the state the act was done in. It is written after the
//!   first act and rewritten as the minutes pass, until the weight left is under 1/256: then it is the plain forward
//!   sum (Blundell et al. 2016, with the mean in place of their best; Lengyel and Dayan 2007).
//! - The chooser: each candidate's worth read from its pair's cases by nearness of the readings, over its running
//!   spread, plus the act's inborn prior, a bonus for few nearby counts and a seeded jitter shrinking with them.
//! - Also kept: places where the measure rose (positions only), offered as walks.
//!
//! `set_learning(false)` stops the critic's learning and the writing of cases.
//!
//! Operations used: + - * / sqrt min max abs and x/(1+|x|). Numbers in code: sizes, 0, 1, 2, a half and the one
//! division guard of 1/256. Every other number is on the inborn list (`I_*`).

use crate::boundary::*;

pub const NAME: &str = "agentb-ep";

/// Sizes.
const NR: usize = 64;
const NA: usize = 16;
const NL: usize = 64;
const NPL: usize = 256;
/// Cases kept per pair, and worths still being written.
const NC: usize = 8;
const NOPEN: usize = 4096;
/// Headings of the walks offered and how many remembered places are offered.
const NHEAD: usize = 8;
const NGOOD: usize = 8;
/// Drive terms: reserve, water, damage, tiredness, cold.
const NK: usize = 5;
/// Readings fed in (0 to 5).
const NRD: usize = 6;
/// Reservoir input: readings, their change, changed, share, cut short, minutes, act number, light, day length.
const NU: usize = NRD + NRD + 4 + NA + 2;
/// The critic's features: bias, readings, drive terms, reservoir, light, day length.
const NV: usize = 1 + NRD + NK + NR + 2;
/// Pairs: (look, act) for each look slot, then one row of acts with no look. A walk to a remembered place is the
/// pair of that row at act number NA - 1 (no contract act uses it).
const NPAIR: usize = (NL + 1) * NA;
const PAIR_PLACE: usize = NL * NA + NA - 1;
/// The one division guard.
const G: f64 = 1.0 / 256.0;

/// Places of the inborn list (the same 40 places as remedy 3; 10 and 18 mean new things).
const I_SET: usize = 0;
const I_LW: usize = 1;
const I_LD: usize = 2;
const I_WT: usize = 3;
const I_WC: usize = 4;
const I_DAYQ: usize = 5;
const I_HOR: usize = 6;
const I_TRACE: usize = 7;
const I_FORGET: usize = 8;
const I_P0: usize = 9;
/// width of nearness, in readings over their scales
const I_WIDTH: usize = 10;
const I_TEMP: usize = 11;
const I_BONUS: usize = 12;
const I_WRES: usize = 13;
const I_RIN: usize = 14;
const I_RRHO: usize = 15;
const I_RTLO: usize = 16;
const I_RTHI: usize = 17;
/// counts' worth of doubt an estimate starts with
const I_DOUBT: usize = 18;
const I_WWAT: usize = 19;
const I_WDAM: usize = 20;
const I_WALK: usize = 21;
const I_PRIOR: usize = 22;
const I_LINW: usize = I_PRIOR + NA;
const I_LINR: usize = I_LINW + 1;
pub const N_INBORN: usize = I_LINR + 1;

const IN_LIGHT: usize = 0;
const IN_DAYLEN: usize = 1;
const IN_EAST: usize = 7;
const IN_SOUTH: usize = 8;
const ROW_COLOUR: usize = 6;
const ROW_SMELL: usize = 7;
const ACT_GOTO: usize = 9;

fn sq(x: f64) -> f64 {
    x / (1.0 + x.abs())
}

#[derive(Clone, Copy)]
struct Case {
    x: [f64; NRD],
    sum: f64,
    cnt: f64,
    stamp: u64,
}

/// A worth still being written: its case, the critic's worth where the act was done, the discounted sum so far, the
/// weight left, and what it has put into the case's sum.
#[derive(Clone, Copy)]
struct Open {
    pair: usize,
    ci: usize,
    stamp: u64,
    base: f64,
    ret: f64,
    w: f64,
    put: f64,
}

struct Cand {
    which: Which,
    act: usize,
    key: Option<(u64, u64)>,
    pair: Option<usize>,
    at: Option<(f64, f64)>,
}

pub struct AgentBEp {
    inb: Vec<f64>,
    learning: bool,
    ready: bool,
    draws: u64,
    wr: Vec<f64>,
    wu: Vec<f64>,
    tau: Vec<f64>,
    res: Vec<f64>,
    v: Vec<f64>,
    pv: Vec<f64>,
    zv: Vec<f64>,
    prev_psi: Vec<f64>,
    prev_m: f64,
    has_prev: bool,
    looks: Vec<(u64, u64)>,
    cases: Vec<Vec<Case>>,
    open: Vec<Open>,
    stamp: u64,
    places: Vec<(f64, f64, f64)>,
    // running mean square of the first worths written, and their count
    wsq: f64,
    nw: f64,
    chg_sq: [f64; NRD],
    nchg: f64,
    last_act: usize,
    last_at: Option<(f64, f64)>,
}

impl AgentBEp {
    pub fn new() -> AgentBEp {
        AgentBEp {
            inb: vec![],
            learning: true,
            ready: false,
            draws: 0,
            wr: vec![],
            wu: vec![],
            tau: vec![],
            res: vec![0.0; NR],
            v: vec![0.0; NV],
            pv: vec![],
            zv: vec![0.0; NV],
            prev_psi: vec![0.0; NV],
            prev_m: 0.0,
            has_prev: false,
            looks: vec![],
            cases: vec![vec![]; NPAIR],
            open: vec![],
            stamp: 0,
            places: vec![],
            wsq: 0.0,
            nw: 0.0,
            chg_sq: [0.0; NRD],
            nchg: 0.0,
            last_act: 0,
            last_at: None,
        }
    }

    fn n(&self, k: usize) -> f64 {
        self.inb.get(k).copied().unwrap_or(0.0)
    }

    fn minutes(&self, k: usize) -> f64 {
        let q = self.n(I_DAYQ);
        let v = self.n(k);
        q * q * q * q * v * v
    }

    fn draw(&mut self, d: &Draws) -> f64 {
        let x = d.f(self.draws);
        self.draws += 1;
        x
    }

    fn init(&mut self, d: &Draws) {
        let rho = self.n(I_RRHO) / (NR as f64).sqrt();
        let rin = self.n(I_RIN) / (NU as f64).sqrt();
        let mut wr = vec![0.0; NR * NR];
        for i in 0..NR * NR {
            wr[i] = rho * (2.0 * self.draw(d) - 1.0);
        }
        let mut wu = vec![0.0; NR * NU];
        for i in 0..NR * NU {
            wu[i] = rin * (2.0 * self.draw(d) - 1.0);
        }
        let lo = self.minutes(I_RTLO).sqrt().sqrt();
        let hi = self.minutes(I_RTHI).sqrt().sqrt();
        let mut tau = vec![0.0; NR];
        for i in 0..NR {
            let s = lo + (hi - lo) * (i as f64) / ((NR - 1) as f64);
            tau[i] = s * s * s * s;
        }
        let p0 = self.n(I_P0);
        let mut p = vec![0.0; NV * NV];
        for i in 0..NV {
            p[i * NV + i] = p0;
        }
        self.wr = wr;
        self.wu = wu;
        self.tau = tau;
        self.pv = p;
        self.ready = true;
    }

    /// Each reading's drive (as remedy 3, with the straight-line weights).
    fn drives(&self, needs: &[f64]) -> [f64; NK] {
        let r = needs[0].max(0.0);
        let res = (1.0 / (1.0 + r) - self.n(I_SET) / 2.0).max(0.0) + self.n(I_LINR) * (1.0 - r.min(1.0));
        let unit = |x: f64, l: f64| (x / l.max(G)).max(0.0).min(1.0);
        let uw = unit(needs[1], self.n(I_LW));
        let ud = unit(needs[2], self.n(I_LD));
        [res, uw * uw + self.n(I_LINW) * uw, ud * ud, self.n(I_WT) * needs[3].max(0.0), self.n(I_WC) * needs[4].max(0.0)]
    }

    fn measure(&self, needs: &[f64]) -> f64 {
        let d = self.drives(needs);
        -(self.n(I_WRES) * d[0] + self.n(I_WWAT) * d[1] + self.n(I_WDAM) * d[2] + d[3] + d[4])
    }

    /// Where a case is made: reserve, water over its death line, damage over its death line, tiredness, cold,
    /// fullness (the readings that are already fractions are taken as they are).
    fn place_of(&self, needs: &[f64]) -> [f64; NRD] {
        let mut x = [0.0; NRD];
        x[0] = needs[0].max(0.0).min(2.0);
        x[1] = (needs[1] / self.n(I_LW).max(G)).max(0.0).min(1.0);
        x[2] = (needs[2] / self.n(I_LD).max(G)).max(0.0).min(1.0);
        for k in 3..NRD {
            x[k] = needs[k];
        }
        x
    }

    fn psi(&self, s: &Senses) -> Vec<f64> {
        let mut x = vec![0.0; NV];
        x[0] = 1.0;
        for k in 0..NRD {
            x[1 + k] = sq(s.needs[k]);
        }
        let d = self.drives(&s.needs);
        x[1 + NRD..1 + NRD + NK].copy_from_slice(&d);
        x[1 + NRD + NK..1 + NRD + NK + NR].copy_from_slice(&self.res);
        x[NV - 2] = s.inner[IN_LIGHT];
        x[NV - 1] = s.inner[IN_DAYLEN];
        x
    }

    fn value(&self, psi: &[f64]) -> f64 {
        let mut q = 0.0;
        for i in 0..NV {
            q += self.v[i] * psi[i];
        }
        q
    }

    fn look_index(&self, key: (u64, u64)) -> Option<usize> {
        self.looks.iter().position(|&k| k == key)
    }

    /// The slot of a look, made when new (the look with the fewest counts is forgotten when full).
    fn slot_for(&mut self, key: (u64, u64)) -> usize {
        if let Some(i) = self.look_index(key) {
            return i;
        }
        if self.looks.len() < NL {
            self.looks.push(key);
            return self.looks.len() - 1;
        }
        let mut j = 0;
        let mut least = f64::MAX;
        for i in 0..NL {
            let mut t = 0.0;
            for a in 0..NA {
                for c in self.cases[i * NA + a].iter() {
                    t += c.cnt;
                }
            }
            if t < least {
                least = t;
                j = i;
            }
        }
        self.looks[j] = key;
        for a in 0..NA {
            self.cases[j * NA + a].clear();
        }
        j
    }

    fn place_index(&self, e: f64, so: f64) -> Option<usize> {
        self.places.iter().position(|pl| (pl.0 - e).abs() <= 0.5 && (pl.1 - so).abs() <= 0.5)
    }

    fn step_state(&mut self, s: &Senses, o: Option<&Outcome>, meter: &mut Meter) {
        let mut u = [0.0; NU];
        for k in 0..NRD {
            u[k] = sq(s.needs[k]);
        }
        let mut minutes = 1.0;
        if let Some(o) = o {
            self.nchg += 1.0;
            for k in 0..NRD {
                self.chg_sq[k] += o.need_change[k] * o.need_change[k];
                u[NRD + k] = sq(o.need_change[k] / ((self.chg_sq[k] / self.nchg).sqrt() + G));
            }
            u[2 * NRD] = if o.target_changed { 1.0 } else { 0.0 };
            u[2 * NRD + 1] = if o.share < 0.0 { 0.0 } else { sq(o.share) };
            u[2 * NRD + 2] = o.cut_short;
            u[2 * NRD + 3] = sq(o.minutes as f64);
            minutes = (o.minutes as f64).max(1.0);
            u[2 * NRD + 4 + self.last_act] = 1.0;
        }
        u[NU - 2] = s.inner[IN_LIGHT];
        u[NU - 1] = s.inner[IN_DAYLEN];
        let mut next = vec![0.0; NR];
        for i in 0..NR {
            let mut a = 0.0;
            let wr = &self.wr[i * NR..(i + 1) * NR];
            for j in 0..NR {
                a += wr[j] * self.res[j];
            }
            let wu = &self.wu[i * NU..(i + 1) * NU];
            for k in 0..NU {
                a += wu[k] * u[k];
            }
            let keep = self.tau[i] / (self.tau[i] + minutes);
            next[i] = keep * self.res[i] + (1.0 - keep) * sq(a);
        }
        meter.add((NR * (NR + NU)) as u64);
        self.res = next;
    }

    /// Nearness of two places of cases: 1/(1 + d^2/width^2), squared.
    fn near(&self, a: &[f64; NRD], b: &[f64; NRD]) -> f64 {
        let wd = self.n(I_WIDTH).max(G);
        let mut d2 = 0.0;
        for k in 0..NRD {
            let e = a[k] - b[k];
            d2 += e * e;
        }
        let k = 1.0 / (1.0 + d2 / (wd * wd));
        k * k
    }

    /// A pair's worth here and the nearby count.
    fn estimate(&self, pair: Option<usize>, x: &[f64; NRD]) -> (f64, f64) {
        let pair = match pair {
            Some(p) => p,
            None => return (0.0, 0.0),
        };
        let mut sw = 0.0;
        let mut sn = 0.0;
        for c in self.cases[pair].iter() {
            let k = self.near(x, &c.x);
            sw += k * c.sum;
            sn += k * c.cnt;
        }
        (sw / (sn + self.n(I_DOUBT) + G), sn)
    }

    fn candidates(&self, s: &Senses, meter: &mut Meter) -> Vec<Cand> {
        let mut out = Vec::with_capacity(s.options.len() + NHEAD + NGOOD);
        for (i, o) in s.options.iter().enumerate() {
            let act = (o.act as usize).min(NA - 2);
            let key = o.target.and_then(|ti| s.things[ti].row.as_ref().map(|r| (r[ROW_COLOUR].to_bits(), r[ROW_SMELL].to_bits())));
            let pair = match key {
                Some(k) => self.look_index(k).map(|j| j * NA + act),
                None => Some(NL * NA + act),
            };
            out.push(Cand { which: Which::Option(i), act, key, pair, at: None });
        }
        let (e, so) = (s.inner[IN_EAST], s.inner[IN_SOUTH]);
        let walk = self.n(I_WALK);
        let diag = (0.5f64).sqrt();
        let heads: [(f64, f64); NHEAD] = [(1.0, 0.0), (diag, diag), (0.0, 1.0), (-diag, diag), (-1.0, 0.0), (-diag, -diag), (0.0, -1.0), (diag, -diag)];
        for h in heads.iter() {
            let (te, ts) = (e + walk * h.0, so + walk * h.1);
            out.push(Cand { which: Which::GoTo(te - e, ts - so), act: ACT_GOTO, key: None, pair: Some(NL * NA + ACT_GOTO), at: Some((te, ts)) });
        }
        let mut good: Vec<(f64, usize)> = vec![];
        for (i, pl) in self.places.iter().enumerate() {
            let (dx, dy) = (pl.0 - e, pl.1 - so);
            if dx.abs().max(dy.abs()) > 0.5 {
                good.push((dx * dx + dy * dy, i));
            }
        }
        meter.add(self.places.len() as u64);
        good.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(core::cmp::Ordering::Equal));
        for &(_, i) in good.iter().take(NGOOD) {
            let (te, ts) = (self.places[i].0, self.places[i].1);
            out.push(Cand { which: Which::GoTo(te - e, ts - so), act: ACT_GOTO, key: None, pair: Some(PAIR_PLACE), at: Some((te, ts)) });
        }
        out
    }

    /// The critic by RLS-TD(lambda), and the worths still being written, from the last act's reward.
    fn learn(&mut self, psi1: &[f64], m1: f64, o: &Outcome, meter: &mut Meter) {
        let m = (o.minutes as f64).max(1.0);
        let hor = self.minutes(I_HOR);
        let gamma = hor / (hor + m);
        let fg = self.minutes(I_FORGET);
        let mu = (fg / (fg + m)).max(G);
        let p0 = self.n(I_P0);
        let reward = m1 - self.prev_m;
        let delta = reward + gamma * self.value(psi1) - self.value(&self.prev_psi);
        let mut d = vec![0.0; NV];
        for i in 0..NV {
            d[i] = self.prev_psi[i] - gamma * psi1[i];
        }
        let mut pz = vec![0.0; NV];
        for i in 0..NV {
            let row = &self.pv[i * NV..(i + 1) * NV];
            let mut a = 0.0;
            for j in 0..NV {
                a += row[j] * self.zv[j];
            }
            pz[i] = a;
        }
        let mut dp = vec![0.0; NV];
        for i in 0..NV {
            let di = d[i];
            if di == 0.0 {
                continue;
            }
            let row = &self.pv[i * NV..(i + 1) * NV];
            for j in 0..NV {
                dp[j] += di * row[j];
            }
        }
        let mut den = mu;
        for i in 0..NV {
            den += d[i] * pz[i];
        }
        meter.add((3 * NV * NV) as u64);
        if den > G {
            let k = delta / den;
            for i in 0..NV {
                self.v[i] += pz[i] * k;
            }
            let mut trace = 0.0;
            for i in 0..NV {
                let ki = pz[i] / den;
                let row = &mut self.pv[i * NV..(i + 1) * NV];
                for j in 0..NV {
                    row[j] = (row[j] - ki * dp[j]) / mu;
                }
                trace += row[i];
            }
            let cap = p0 * NV as f64;
            if trace > cap {
                let f = cap / trace;
                for x in self.pv.iter_mut() {
                    *x *= f;
                }
            }
        }
        // the worths: the reward joins each open sum with its weight, the weight fades by the discount, and the worth
        // (sum, plus the weight left times the worth of now, less the worth where the act was done) is rewritten
        let vnow = self.value(psi1);
        for op in self.open.iter_mut() {
            let first = op.w == 1.0;
            op.ret += op.w * reward;
            op.w *= gamma;
            let worth = op.ret + op.w * vnow - op.base;
            let ok = op.ci < self.cases[op.pair].len() && self.cases[op.pair][op.ci].stamp == op.stamp;
            if ok {
                self.cases[op.pair][op.ci].sum += worth - op.put;
            }
            op.put = worth;
            if first {
                self.wsq += worth * worth;
                self.nw += 1.0;
            }
        }
        meter.add((4 * self.open.len()) as u64);
        self.open.retain(|op| op.w > G);
    }

    /// A new case for the chosen pair (or a count more on a near one), and its worth opened.
    fn write(&mut self, pair: usize, x: [f64; NRD], base: f64) {
        let wd = self.n(I_WIDTH);
        let mut best: Option<(f64, usize)> = None;
        for (i, c) in self.cases[pair].iter().enumerate() {
            let mut d2 = 0.0;
            for k in 0..NRD {
                let e = x[k] - c.x[k];
                d2 += e * e;
            }
            if best.map_or(true, |b| d2 < b.0) {
                best = Some((d2, i));
            }
        }
        let ci = match best {
            // within half the width: the same case
            Some((d2, i)) if 2.0 * d2.sqrt() < wd => {
                self.cases[pair][i].cnt += 1.0;
                i
            }
            _ => {
                self.stamp += 1;
                let nc = Case { x, sum: 0.0, cnt: 1.0, stamp: self.stamp };
                if self.cases[pair].len() < NC {
                    self.cases[pair].push(nc);
                    self.cases[pair].len() - 1
                } else {
                    let mut j = 0;
                    for i in 1..NC {
                        if self.cases[pair][i].cnt < self.cases[pair][j].cnt {
                            j = i;
                        }
                    }
                    self.cases[pair][j] = nc;
                    j
                }
            }
        };
        let stamp = self.cases[pair][ci].stamp;
        if self.open.len() >= NOPEN {
            self.open.remove(0);
        }
        self.open.push(Open { pair, ci, stamp, base, ret: 0.0, w: 1.0, put: 0.0 });
    }
}

impl Mind for AgentBEp {
    fn name(&self) -> &'static str {
        NAME
    }

    fn decide(&mut self, s: &Senses, last: Option<&Outcome>, d: &Draws, meter: &mut Meter) -> Choice {
        meter.add(1);
        if !self.ready {
            self.init(d);
        }
        let m1 = self.measure(&s.needs);
        if let (true, Some(_)) = (self.has_prev, last) {
            if m1 > self.prev_m {
                let (e, so) = self.last_at.unwrap_or((s.inner[IN_EAST], s.inner[IN_SOUTH]));
                match self.place_index(e, so) {
                    Some(i) => self.places[i].2 += 1.0,
                    None => {
                        if self.places.len() < NPL {
                            self.places.push((e, so, 1.0));
                        } else {
                            let mut j = 0;
                            for q in 1..NPL {
                                if self.places[q].2 < self.places[j].2 {
                                    j = q;
                                }
                            }
                            self.places[j] = (e, so, 1.0);
                        }
                    }
                }
            }
        }
        if last.is_none() {
            self.has_prev = false;
        }
        self.step_state(s, last, meter);
        let psi1 = self.psi(s);
        if let (true, Some(o)) = (self.has_prev, last) {
            if self.learning {
                self.learn(&psi1, m1, o, meter);
            }
        }
        let x = self.place_of(&s.needs);
        let cands = self.candidates(s, meter);
        let scale = (self.wsq / (self.nw + G)).sqrt() + G;
        let (temp, bonus) = (self.n(I_TEMP), self.n(I_BONUS));
        let mut best: Option<(f64, usize, f64, f64)> = None;
        for (c, cd) in cands.iter().enumerate() {
            let (w, near) = self.estimate(cd.pair, &x);
            let nov = bonus / (1.0 + near);
            let jitter = temp * (2.0 * self.draw(d) - 1.0) / (1.0 + near).sqrt();
            let sc = w / scale + self.n(I_PRIOR + cd.act) + nov + jitter;
            if best.map_or(true, |b| sc > b.0) {
                best = Some((sc, c, nov, w / scale));
            }
        }
        meter.add((cands.len() * NC * NRD) as u64);
        let (_, c, nov, wsc) = best.unwrap_or((0.0, 0, 0.0, 0.0));
        let m = last.map_or(1.0, |o| (o.minutes as f64).max(1.0));
        let hor = self.minutes(I_HOR);
        let tr = self.minutes(I_TRACE);
        let fade = if self.has_prev { (hor / (hor + m)) * (tr / (tr + m)) } else { 0.0 };
        for i in 0..NV {
            self.zv[i] = fade * self.zv[i] + psi1[i];
        }
        let (act, key, at) = (cands[c].act, cands[c].key, cands[c].at);
        if self.learning {
            let pair = match key {
                Some(k) => Some(self.slot_for(k) * NA + act),
                None => cands[c].pair,
            };
            if let Some(p) = pair {
                let base = self.value(&psi1);
                self.write(p, x, base);
            }
        }
        self.prev_psi = psi1;
        self.prev_m = m1;
        self.has_prev = true;
        self.last_act = act;
        self.last_at = at;
        let dr = self.drives(&s.needs);
        let mut need = None;
        let mut strength = 0.0;
        for k in 0..NK {
            if dr[k] > strength {
                strength = dr[k];
                need = Some(k as u8);
            }
        }
        let kind = if nov > wsc.abs() { 2 } else { 1 };
        Choice { which: cands[c].which, cause: Cause { need, kind, strength } }
    }

    fn save(&self) -> Vec<u8> {
        let mut v = vec![NAME.len() as u8];
        v.extend_from_slice(NAME.as_bytes());
        let mut w = Wr { v };
        w.list(&self.inb);
        w.u(self.learning as u64);
        w.u(self.ready as u64);
        w.u(self.draws);
        w.list(&self.wr);
        w.list(&self.wu);
        w.list(&self.tau);
        w.list(&self.res);
        w.list(&self.v);
        w.list(&self.pv);
        w.list(&self.zv);
        w.list(&self.prev_psi);
        w.f(self.prev_m);
        w.u(self.has_prev as u64);
        w.u(self.looks.len() as u64);
        for &(a, b) in self.looks.iter() {
            w.u(a);
            w.u(b);
        }
        for cs in self.cases.iter() {
            w.u(cs.len() as u64);
            for c in cs.iter() {
                w.list(&c.x);
                w.f(c.sum);
                w.f(c.cnt);
                w.u(c.stamp);
            }
        }
        w.u(self.open.len() as u64);
        for op in self.open.iter() {
            w.u(op.pair as u64);
            w.u(op.ci as u64);
            w.u(op.stamp);
            w.f(op.base);
            w.f(op.ret);
            w.f(op.w);
            w.f(op.put);
        }
        w.u(self.stamp);
        w.u(self.places.len() as u64);
        for pl in self.places.iter() {
            w.f(pl.0);
            w.f(pl.1);
            w.f(pl.2);
        }
        w.f(self.wsq);
        w.f(self.nw);
        w.list(&self.chg_sq);
        w.f(self.nchg);
        w.u(self.last_act as u64);
        match self.last_at {
            Some((e, so)) => {
                w.u(1);
                w.f(e);
                w.f(so);
            }
            None => w.u(0),
        }
        w.v
    }

    fn load(bytes: &[u8]) -> Self {
        let h = NAME.len() + 1;
        assert!(bytes.len() > h && bytes[0] as usize == NAME.len() && &bytes[1..h] == NAME.as_bytes(), "saved bytes do not begin with the name {}", NAME);
        let mut r = Rd { b: &bytes[h..], k: 0 };
        let mut a = AgentBEp::new();
        a.inb = r.list();
        a.learning = r.u() == 1;
        a.ready = r.u() == 1;
        a.draws = r.u();
        a.wr = r.list();
        a.wu = r.list();
        a.tau = r.list();
        a.res = r.list();
        a.v = r.list();
        a.pv = r.list();
        a.zv = r.list();
        a.prev_psi = r.list();
        a.prev_m = r.f();
        a.has_prev = r.u() == 1;
        let nl = r.u() as usize;
        for _ in 0..nl {
            let k = (r.u(), r.u());
            a.looks.push(k);
        }
        for p in 0..NPAIR {
            let n = r.u() as usize;
            for _ in 0..n {
                let xl = r.list();
                let mut x = [0.0; NRD];
                x.copy_from_slice(&xl);
                let (sum, cnt, stamp) = (r.f(), r.f(), r.u());
                a.cases[p].push(Case { x, sum, cnt, stamp });
            }
        }
        let no = r.u() as usize;
        for _ in 0..no {
            let (pair, ci, stamp) = (r.u() as usize, r.u() as usize, r.u());
            let (base, ret, w, put) = (r.f(), r.f(), r.f(), r.f());
            a.open.push(Open { pair, ci, stamp, base, ret, w, put });
        }
        a.stamp = r.u();
        let np = r.u() as usize;
        for _ in 0..np {
            let (e, so, c) = (r.f(), r.f(), r.f());
            a.places.push((e, so, c));
        }
        a.wsq = r.f();
        a.nw = r.f();
        let cs = r.list();
        a.chg_sq.copy_from_slice(&cs);
        a.nchg = r.f();
        a.last_act = r.u() as usize;
        a.last_at = if r.u() == 1 { Some((r.f(), r.f())) } else { None };
        a
    }

    fn size_bytes(&self) -> usize {
        let nc: usize = self.cases.iter().map(|c| c.len()).sum();
        8 * (self.inb.len() + self.wr.len() + self.wu.len() + self.tau.len() + self.res.len() + self.v.len() + self.pv.len() + self.zv.len() + self.prev_psi.len() + 16)
            + nc * 8 * (NRD + 3)
            + self.open.len() * 8 * 7
            + self.looks.len() * 16
            + self.places.len() * 24
    }

    fn set_learning(&mut self, on: bool) {
        self.learning = on;
    }

    fn inborn(&self) -> Vec<f64> {
        self.inb.clone()
    }

    fn set_inborn(&mut self, list: &[f64]) {
        self.inb = list.to_vec();
    }
}

/// A diagnostic only: the same brain under another name, printing one line a decision of what the brain itself sees
/// and does, in the format of `agentb-see`. It changes nothing the brain does. It is to be removed before the last
/// hand-in.
pub const NAME_SEE: &str = "agentb-ep-see";

pub struct AgentBEpSee {
    a: AgentBEp,
}

impl AgentBEpSee {
    pub fn new() -> AgentBEpSee {
        AgentBEpSee { a: AgentBEp::new() }
    }
}

impl Mind for AgentBEpSee {
    fn name(&self) -> &'static str {
        NAME_SEE
    }

    fn decide(&mut self, s: &Senses, last: Option<&Outcome>, d: &Draws, meter: &mut Meter) -> Choice {
        let wi = s.things.len().wrapping_sub(1);
        let wat = s.things.last().and_then(|t| t.row.as_ref()).filter(|r| r[9] == 1.0 && r[5] == 1.0).map_or(-1.0, |r| r[1]);
        // the drink's rank by worth alone, from the brain's state before it decides
        let mut drk = None;
        if s.needs[1] > 0.5 && wat >= 0.0 && self.a.ready {
            let mut m0 = Meter { n: 0 };
            let cands = self.a.candidates(s, &mut m0);
            let x = self.a.place_of(&s.needs);
            let ws: Vec<f64> = cands.iter().map(|cd| self.a.estimate(cd.pair, &x).0).collect();
            let dr = cands.iter().position(|cd| match cd.which {
                Which::Option(oi) => cd.act == 7 && s.options[oi].target == Some(wi),
                _ => false,
            });
            if let Some(c) = dr {
                drk = Some((ws.iter().filter(|&&w| w > ws[c]).count(), cands.len()));
            }
        }
        let ch = self.a.decide(s, last, d, meter);
        let a = &self.a;
        let (act, drink) = match ch.which {
            Which::GoTo(..) => (ACT_GOTO, false),
            Which::Option(oi) => {
                let o = &s.options[oi];
                (o.act as usize, wat >= 0.0 && o.act == 7 && o.target == Some(wi))
            }
        };
        let o = last.map_or(String::from("- - - - - -"), |o| format!("{} {:.1} {:.4} {:.6} {:.5} {}", o.minutes, o.energy_in, o.water_in, o.need_change[0], o.need_change[1], o.cut_short));
        eprintln!("SEE {:x} {:.5} {:.4} {:.4} {} {} {} | {} | {:.6} {:.6} {:.8}", a.wr[0].to_bits(), s.needs[0], s.needs[1], s.needs[2], wat, act, drink as u8, o, a.value(&a.prev_psi), a.prev_m, 0.0);
        if let Some((rank, n)) = drk {
            eprintln!("DRK {:x} {:.3} {} {} {}", a.wr[0].to_bits(), s.needs[1], rank, n, drink as u8);
        }
        ch
    }

    fn save(&self) -> Vec<u8> {
        let b = self.a.save();
        let mut v = vec![NAME_SEE.len() as u8];
        v.extend_from_slice(NAME_SEE.as_bytes());
        v.extend_from_slice(&b[NAME.len() + 1..]);
        v
    }

    fn load(bytes: &[u8]) -> Self {
        let mut v = vec![NAME.len() as u8];
        v.extend_from_slice(NAME.as_bytes());
        v.extend_from_slice(&bytes[NAME_SEE.len() + 1..]);
        AgentBEpSee { a: AgentBEp::load(&v) }
    }

    fn size_bytes(&self) -> usize {
        self.a.size_bytes()
    }

    fn set_learning(&mut self, on: bool) {
        self.a.set_learning(on);
    }

    fn inborn(&self) -> Vec<f64> {
        self.a.inborn()
    }

    fn set_inborn(&mut self, list: &[f64]) {
        self.a.set_inborn(list);
    }
}

struct Wr {
    v: Vec<u8>,
}

impl Wr {
    fn f(&mut self, x: f64) {
        self.v.extend_from_slice(&x.to_le_bytes());
    }
    fn u(&mut self, x: u64) {
        self.v.extend_from_slice(&x.to_le_bytes());
    }
    fn list(&mut self, xs: &[f64]) {
        self.u(xs.len() as u64);
        for &x in xs {
            self.f(x);
        }
    }
}

struct Rd<'a> {
    b: &'a [u8],
    k: usize,
}

impl<'a> Rd<'a> {
    fn f(&mut self) -> f64 {
        let x = f64::from_le_bytes(self.b[self.k..self.k + 8].try_into().unwrap());
        self.k += 8;
        x
    }
    fn u(&mut self) -> u64 {
        let x = u64::from_le_bytes(self.b[self.k..self.k + 8].try_into().unwrap());
        self.k += 8;
        x
    }
    fn list(&mut self) -> Vec<f64> {
        let n = self.u() as usize;
        (0..n).map(|_| self.f()).collect()
    }
}
