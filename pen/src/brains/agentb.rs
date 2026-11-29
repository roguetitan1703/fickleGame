//! Agent B's brain (docs/research/26-agent-b-plan.md; log in docs/research/27-agent-b-log.md, "Remedy 3"): approach B
//! of docs/research/28, learn what to do. It works from contract 2 alone and never asks for the world's truth.
//!
//! - No model of outcomes: nothing predicts what an act will do to a reading.
//! - One bounded measure of how the body is doing: minus the sum of each reading's drive, every drive held finite at
//!   its death line. The reward of an act is the change of that measure over it.
//! - A short state: NR leaky units with fixed random links drawn at the first decision, fed the readings, their change
//!   over the last act, what the last act did, the last act's number, light and day length.
//! - A critic: how good the present situation is, a linear read-out of the state, learned by recursive least squares
//!   temporal differences with fading marks (RLS-TD(lambda)), discounted by each act's minutes.
//! - Preferences over the acts on offer: links from each candidate's features (act, the target's row amounts, the part,
//!   and a fixed random mix of these with the state) and, for an act on a look met before, links of that (look, act)
//!   pair to the readings. They move by the critic's surprise (better or worse than expected) times a fading trace of
//!   what was chosen, so earlier acts share the credit (Sutton and Barto ch. 13, with an even spread for the softmax
//!   gradient, since exp is not allowed).
//! - The chooser: preference over its running spread, plus the inborn prior of the act, a bonus for a pair tried few
//!   times and a seeded jitter that shrinks with the pair's count.
//! - What is stored besides links: the looks met (to name a pair), a count of tries per pair, and places where the
//!   measure rose (positions only, offered as walks). None of it predicts an outcome.
//!
//! `set_learning(false)` stops the critic's and the preferences' learning.
//!
//! Operations used: + - * / sqrt min max abs and x/(1+|x|). Numbers in code: sizes, 0, 1, 2, a half and the one
//! division guard of 1/256. Every other number is on the inborn list (`I_*`).

use crate::boundary::*;

pub const NAME: &str = "agentb";

/// Sizes.
const NR: usize = 64;
const NH: usize = 64;
const NA: usize = 16;
const NL: usize = 64;
const NPL: usize = 256;
/// Headings of the walks offered and how many remembered places are offered.
const NHEAD: usize = 8;
const NGOOD: usize = 8;
/// Drive terms: reserve, water, damage, tiredness, cold.
const NK: usize = 5;
/// Readings fed in (0 to 5).
const NRD: usize = 6;
/// Row block: present, length, distance, height, still, hardness, wet, width, weight, edge.
const NRW: usize = 10;
/// Part block: present, length, strength, lined, holding.
const NPT: usize = 5;
/// Reservoir input: readings, their change, changed, share, cut short, minutes, act number, light, day length.
const NU: usize = NRD + NRD + 4 + NA + 2;
/// State block into the hidden layer: reservoir, readings, light, day length.
const NS: usize = NR + NRD + 2;
/// Hidden layer's inputs, by block.
const H_S: usize = 0;
const H_A: usize = H_S + NS;
const H_R: usize = H_A + NA;
const H_P: usize = H_R + NRW;
const NIN: usize = H_P + NPT;
/// A candidate's preference features: act, row, part, hidden.
const P_ACT: usize = 0;
const P_ROW: usize = P_ACT + NA;
const P_PART: usize = P_ROW + NRW;
const P_HID: usize = P_PART + NPT;
const NP: usize = P_HID + NH;
/// A pair's links read: 1 and the six readings.
const NQ: usize = 1 + NRD;
/// The critic's features: bias, readings, drive terms, reservoir, light, day length.
const NV: usize = 1 + NRD + NK + NR + 2;
/// The one division guard.
const G: f64 = 1.0 / 256.0;

/// Places of the inborn list.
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
const I_ALPHA: usize = 10;
const I_TEMP: usize = 11;
const I_BONUS: usize = 12;
const I_WRES: usize = 13;
const I_RIN: usize = 14;
const I_RRHO: usize = 15;
const I_RTLO: usize = 16;
const I_RTHI: usize = 17;
const I_HSCALE: usize = 18;
const I_WWAT: usize = 19;
const I_WDAM: usize = 20;
const I_WALK: usize = 21;
const I_PRIOR: usize = 22;
/// Straight-line weights beside the water drive's square and beside the reserve drive (0 in the physics-only list).
const I_LINW: usize = I_PRIOR + NA;
const I_LINR: usize = I_LINW + 1;
pub const N_INBORN: usize = I_LINR + 1;

/// Contract places used: inner light, day length, own place east and south; row colour and smell; the act number a
/// walk is (go to).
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

/// One candidate this decision.
struct Cand {
    which: Which,
    act: usize,
    /// the look slot of its target, if met before
    slot: Option<usize>,
    /// its target's look, if any
    key: Option<(u64, u64)>,
    phi: Vec<f64>,
    /// tries of its pair (or of its act number with no look)
    n: f64,
    /// for a walk, the place walked to
    at: Option<(f64, f64)>,
}

/// A (look, act) pair in the fading trace: its slot, act, the readings it was chosen at, and its mark.
#[derive(Clone, Copy)]
struct PairMark {
    slot: usize,
    act: usize,
    q: [f64; NQ],
    w: f64,
}

pub struct AgentB {
    inb: Vec<f64>,
    learning: bool,
    ready: bool,
    draws: u64,
    // fixed random links
    wr: Vec<f64>,
    wu: Vec<f64>,
    tau: Vec<f64>,
    wh: Vec<f64>,
    // state
    res: Vec<f64>,
    // the critic: links, its fit's spread, its fading marks, the state features at the last decision
    v: Vec<f64>,
    pv: Vec<f64>,
    zv: Vec<f64>,
    prev_psi: Vec<f64>,
    prev_m: f64,
    has_prev: bool,
    // the preferences: links from candidate features, their fading mark, and the pairs' links and marks
    theta: Vec<f64>,
    ztheta: Vec<f64>,
    pair: Vec<f64>,
    marks: Vec<PairMark>,
    // looks met and tries per pair; tries per act number with no look
    looks: Vec<(u64, u64)>,
    tries: Vec<f64>,
    none_tries: [f64; NA],
    // places where the measure rose, with how often
    places: Vec<(f64, f64, f64)>,
    // running scales: the surprise's mean square, the preferences' spread across candidates, the trace's size
    dsq: f64,
    nd: f64,
    chg_sq: [f64; NRD],
    nchg: f64,
    spread: f64,
    nspread: f64,
    last_act: usize,
    last_at: Option<(f64, f64)>,
}

impl AgentB {
    pub fn new() -> AgentB {
        AgentB {
            inb: vec![],
            learning: true,
            ready: false,
            draws: 0,
            wr: vec![],
            wu: vec![],
            tau: vec![],
            wh: vec![],
            res: vec![0.0; NR],
            v: vec![0.0; NV],
            pv: vec![],
            zv: vec![0.0; NV],
            prev_psi: vec![0.0; NV],
            prev_m: 0.0,
            has_prev: false,
            theta: vec![0.0; NP],
            ztheta: vec![0.0; NP],
            pair: vec![0.0; NL * NA * NQ],
            marks: vec![],
            looks: vec![],
            tries: vec![0.0; NL * NA],
            none_tries: [0.0; NA],
            places: vec![],
            dsq: 0.0,
            nd: 0.0,
            chg_sq: [0.0; NRD],
            nchg: 0.0,
            spread: 0.0,
            nspread: 0.0,
            last_act: 0,
            last_at: None,
        }
    }

    fn n(&self, k: usize) -> f64 {
        self.inb.get(k).copied().unwrap_or(0.0)
    }

    /// Minutes of a time given on the list as the square root of days (a day is DAYQ^4 minutes).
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

    /// The fixed random links, drawn once at the first decision.
    fn init(&mut self, d: &Draws) {
        let rho = self.n(I_RRHO) / (NR as f64).sqrt();
        let rin = self.n(I_RIN) / (NU as f64).sqrt();
        let hs = self.n(I_HSCALE) / (NIN as f64).sqrt();
        let mut wr = vec![0.0; NR * NR];
        for i in 0..NR * NR {
            wr[i] = rho * (2.0 * self.draw(d) - 1.0);
        }
        let mut wu = vec![0.0; NR * NU];
        for i in 0..NR * NU {
            wu[i] = rin * (2.0 * self.draw(d) - 1.0);
        }
        let mut wh = vec![0.0; NH * NIN];
        for i in 0..NH * NIN {
            wh[i] = hs * (2.0 * self.draw(d) - 1.0);
        }
        // time constants: fourth roots spaced evenly from the fastest to the slowest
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
        self.wh = wh;
        self.tau = tau;
        self.pv = p;
        self.ready = true;
    }

    /// Each reading's drive, every one finite: reserve 1/(1+r) less half the set-point (not below 0); water and damage
    /// the square of the reading over its death line (held at 1); tiredness and cold the reading times its weight.
    fn drives(&self, needs: &[f64]) -> [f64; NK] {
        let r = needs[0].max(0.0);
        let res = (1.0 / (1.0 + r) - self.n(I_SET) / 2.0).max(0.0) + self.n(I_LINR) * (1.0 - r.min(1.0));
        let unit = |x: f64, l: f64| (x / l.max(G)).max(0.0).min(1.0);
        let uw = unit(needs[1], self.n(I_LW));
        let ud = unit(needs[2], self.n(I_LD));
        [res, uw * uw + self.n(I_LINW) * uw, ud * ud, self.n(I_WT) * needs[3].max(0.0), self.n(I_WC) * needs[4].max(0.0)]
    }

    /// The measure of how the body is doing: minus the weighted drives.
    fn measure(&self, needs: &[f64]) -> f64 {
        let d = self.drives(needs);
        -(self.n(I_WRES) * d[0] + self.n(I_WWAT) * d[1] + self.n(I_WDAM) * d[2] + d[3] + d[4])
    }

    /// The critic's features of the state now.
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

    /// The slot of a look, made when new (the look tried least is forgotten when full).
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
            let t: f64 = self.tries[i * NA..(i + 1) * NA].iter().sum();
            if t < least {
                least = t;
                j = i;
            }
        }
        self.looks[j] = key;
        for a in 0..NA {
            self.tries[j * NA + a] = 0.0;
            for q in 0..NQ {
                self.pair[(j * NA + a) * NQ + q] = 0.0;
            }
        }
        self.marks.retain(|m| m.slot != j);
        j
    }

    fn place_index(&self, e: f64, so: f64) -> Option<usize> {
        self.places.iter().position(|pl| (pl.0 - e).abs() <= 0.5 && (pl.1 - so).abs() <= 0.5)
    }

    /// Moves the short state on by the last act.
    fn step_state(&mut self, s: &Senses, o: Option<&Outcome>, meter: &mut Meter) {
        let mut u = [0.0; NU];
        for k in 0..NRD {
            u[k] = sq(s.needs[k]);
        }
        let mut minutes = 1.0;
        if let Some(o) = o {
            // each reading's change over its root mean square so far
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

    fn row_block(r: &Row24) -> [f64; NRW] {
        [1.0, sq(r[0]), sq(r[1]), sq(r[4]), sq(r[5]), sq(r[8]), sq(r[9]), sq(r[10]), sq(r[11]), sq(r[12])]
    }

    /// Hidden pre-activation of a block of inputs starting at column `c0`.
    fn pre_block(&self, c0: usize, x: &[f64], out: &mut [f64], meter: &mut Meter) {
        for h in 0..NH {
            let w = &self.wh[h * NIN + c0..h * NIN + c0 + x.len()];
            let mut a = 0.0;
            for j in 0..x.len() {
                a += w[j] * x[j];
            }
            out[h] += a;
        }
        meter.add((NH * x.len()) as u64);
    }

    /// The candidates of this decision with their features.
    fn candidates(&self, s: &Senses, meter: &mut Meter) -> Vec<Cand> {
        let mut sin = [0.0; NS];
        sin[..NR].copy_from_slice(&self.res);
        for k in 0..NRD {
            sin[NR + k] = sq(s.needs[k]);
        }
        sin[NR + NRD] = s.inner[IN_LIGHT];
        sin[NR + NRD + 1] = s.inner[IN_DAYLEN];
        let mut base = [0.0; NH];
        self.pre_block(H_S, &sin, &mut base, meter);
        let mut rowf: Vec<[f64; NRW]> = Vec::with_capacity(s.things.len());
        let mut rowpre: Vec<[f64; NH]> = Vec::with_capacity(s.things.len());
        for t in s.things.iter() {
            let rf = match &t.row {
                Some(r) => Self::row_block(r),
                None => [0.0; NRW],
            };
            let mut pr = [0.0; NH];
            self.pre_block(H_R, &rf, &mut pr, meter);
            rowf.push(rf);
            rowpre.push(pr);
        }
        let mut out = Vec::with_capacity(s.options.len() + NHEAD + NGOOD);
        let build = |which: Which, act: usize, key: Option<(u64, u64)>, rf: &[f64; NRW], rp: Option<&[f64; NH]>, part: [f64; NPT], at: Option<(f64, f64)>, meter: &mut Meter| -> Cand {
            let mut phi = vec![0.0; NP];
            phi[P_ACT + act] = 1.0;
            phi[P_ROW..P_ROW + NRW].copy_from_slice(rf);
            phi[P_PART..P_PART + NPT].copy_from_slice(&part);
            let mut pre = base;
            match rp {
                Some(rp) => {
                    for h in 0..NH {
                        pre[h] += rp[h];
                    }
                }
                None => self.pre_block(H_R, rf, &mut pre, meter),
            }
            for h in 0..NH {
                pre[h] += self.wh[h * NIN + H_A + act];
            }
            self.pre_block(H_P, &part, &mut pre, meter);
            for h in 0..NH {
                phi[P_HID + h] = sq(pre[h]);
            }
            let slot = key.and_then(|k| self.look_index(k));
            let n = match slot {
                Some(i) => self.tries[i * NA + act],
                None => self.none_tries[act],
            };
            Cand { which, act, slot, key, phi, n, at }
        };
        for (i, o) in s.options.iter().enumerate() {
            let act = (o.act as usize).min(NA - 1);
            let part = match &o.part {
                Some(pt) => [1.0, sq(pt.len), pt.mover, if pt.lined { 1.0 } else { 0.0 }, if pt.holds.is_some() { 1.0 } else { 0.0 }],
                None => [0.0; NPT],
            };
            let (key, rf, rp) = match o.target {
                Some(ti) => {
                    let key = s.things[ti].row.as_ref().map(|r| (r[ROW_COLOUR].to_bits(), r[ROW_SMELL].to_bits()));
                    (key, rowf[ti], Some(&rowpre[ti]))
                }
                None => (None, [0.0; NRW], None),
            };
            out.push(build(Which::Option(i), act, key, &rf, rp, part, None, meter));
        }
        // walks: eight headings, and the nearest remembered places where the measure rose (the row's "present" place
        // marks a remembered place)
        let (e, so) = (s.inner[IN_EAST], s.inner[IN_SOUTH]);
        let walk = self.n(I_WALK);
        let diag = (0.5f64).sqrt();
        let heads: [(f64, f64); NHEAD] = [(1.0, 0.0), (diag, diag), (0.0, 1.0), (-diag, diag), (-1.0, 0.0), (-diag, -diag), (0.0, -1.0), (diag, -diag)];
        let mut targets: Vec<(f64, f64, bool)> = heads.iter().map(|h| (e + walk * h.0, so + walk * h.1, false)).collect();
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
            targets.push((self.places[i].0, self.places[i].1, true));
        }
        for &(te, ts, known) in targets.iter() {
            let (dx, dy) = (te - e, ts - so);
            let mut rf = [0.0; NRW];
            rf[0] = if known { 1.0 } else { 0.0 };
            rf[2] = sq((dx * dx + dy * dy).sqrt());
            out.push(build(Which::GoTo(dx, dy), ACT_GOTO, None, &rf, None, [0.0; NPT], Some((te, ts)), meter));
        }
        out
    }

    /// The readings a pair's links read.
    fn qvec(needs: &[f64]) -> [f64; NQ] {
        let mut q = [0.0; NQ];
        q[0] = 1.0;
        for k in 0..NRD {
            q[1 + k] = sq(needs[k]);
        }
        q
    }

    /// A candidate's preference (before the prior, bonus and jitter).
    fn preference(&self, cd: &Cand, q: &[f64; NQ]) -> f64 {
        let mut h = 0.0;
        for i in 0..NP {
            h += self.theta[i] * cd.phi[i];
        }
        if let Some(i) = cd.slot {
            let w = &self.pair[(i * NA + cd.act) * NQ..(i * NA + cd.act + 1) * NQ];
            for k in 0..NQ {
                h += w[k] * q[k];
            }
        }
        h
    }

    /// The critic's and the preferences' learning from the last act, now that its reward and the state after it are
    /// known.
    fn learn(&mut self, psi1: &[f64], m1: f64, o: &Outcome, meter: &mut Meter) {
        let m = (o.minutes as f64).max(1.0);
        let hor = self.minutes(I_HOR);
        let gamma = hor / (hor + m);
        let fg = self.minutes(I_FORGET);
        let mu = (fg / (fg + m)).max(G);
        let p0 = self.n(I_P0);
        let reward = m1 - self.prev_m;
        let delta = reward + gamma * self.value(psi1) - self.value(&self.prev_psi);
        // the critic, by RLS-TD(lambda): its mark zv was laid down when the last act was chosen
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
        // the preferences: the surprise over its running size, times the fading marks
        self.dsq += delta * delta;
        self.nd += 1.0;
        let dn = delta / ((self.dsq / self.nd).sqrt() + G);
        let alpha = self.n(I_ALPHA);
        let mut zz = 0.0;
        for i in 0..NP {
            zz += self.ztheta[i] * self.ztheta[i];
        }
        let step = alpha * dn / (1.0 + zz);
        for i in 0..NP {
            self.theta[i] += step * self.ztheta[i];
        }
        for mk in self.marks.iter() {
            let base = (mk.slot * NA + mk.act) * NQ;
            let mut qq = 0.0;
            for k in 0..NQ {
                qq += mk.q[k] * mk.q[k];
            }
            let st = alpha * dn * mk.w / (1.0 + qq);
            for k in 0..NQ {
                self.pair[base + k] += st * mk.q[k];
            }
        }
        meter.add((2 * NP + self.marks.len() * NQ) as u64);
    }
}

impl Mind for AgentB {
    fn name(&self) -> &'static str {
        NAME
    }

    fn decide(&mut self, s: &Senses, last: Option<&Outcome>, d: &Draws, meter: &mut Meter) -> Choice {
        meter.add(1);
        if !self.ready {
            self.init(d);
        }
        // a place where the measure rose over the last act is remembered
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
        let cands = self.candidates(s, meter);
        let q = Self::qvec(&s.needs);
        let prefs: Vec<f64> = cands.iter().map(|cd| self.preference(cd, &q)).collect();
        meter.add((cands.len() * (NP + NQ)) as u64);
        let nc = cands.len() as f64;
        let mean = prefs.iter().sum::<f64>() / nc;
        let var = prefs.iter().map(|b| (b - mean) * (b - mean)).sum::<f64>() / nc;
        let rate = (1.0 / (self.nspread + 1.0)).max(G);
        self.spread += rate * (var.sqrt() - self.spread);
        self.nspread += 1.0;
        let scale = self.spread + G;
        let (temp, bonus) = (self.n(I_TEMP), self.n(I_BONUS));
        let mut best: Option<(f64, usize)> = None;
        let mut best_bonus = 0.0;
        for (c, cd) in cands.iter().enumerate() {
            let nov = bonus / (1.0 + cd.n);
            // the jitter shrinks as the pair's count grows (remedy 1)
            let jitter = temp * (2.0 * self.draw(d) - 1.0) / (1.0 + cd.n).sqrt();
            let sc = prefs[c] / scale + self.n(I_PRIOR + cd.act) + nov + jitter;
            if best.map_or(true, |b| sc > b.0) {
                best = Some((sc, c));
                best_bonus = nov;
            }
        }
        let c = best.map_or(0, |b| b.1);
        // the marks: they fade by discount times trace length over the last act's minutes, then the chosen
        // candidate's features less the mean of those on offer are added
        let m = last.map_or(1.0, |o| (o.minutes as f64).max(1.0));
        let hor = self.minutes(I_HOR);
        let tr = self.minutes(I_TRACE);
        let fade = if self.has_prev { (hor / (hor + m)) * (tr / (tr + m)) } else { 0.0 };
        let mut mphi = vec![0.0; NP];
        for cd in cands.iter() {
            for i in 0..NP {
                mphi[i] += cd.phi[i] / nc;
            }
        }
        for i in 0..NP {
            self.ztheta[i] = fade * self.ztheta[i] + cands[c].phi[i] - mphi[i];
        }
        for mk in self.marks.iter_mut() {
            mk.w *= fade;
        }
        self.marks.retain(|mk| mk.w > G);
        for i in 0..NV {
            self.zv[i] = fade * self.zv[i] + psi1[i];
        }
        meter.add((cands.len() * NP + 2 * NP + NV) as u64);
        let (act, key, at) = (cands[c].act, cands[c].key, cands[c].at);
        match key {
            Some(k) => {
                let slot = self.slot_for(k);
                self.tries[slot * NA + act] += 1.0;
                self.marks.push(PairMark { slot, act, q, w: 1.0 });
            }
            None => self.none_tries[act] += 1.0,
        }
        self.prev_psi = psi1;
        self.prev_m = m1;
        self.has_prev = true;
        self.last_act = act;
        self.last_at = at;
        // the reason: the drive that weighs most now
        let dr = self.drives(&s.needs);
        let mut need = None;
        let mut strength = 0.0;
        for k in 0..NK {
            if dr[k] > strength {
                strength = dr[k];
                need = Some(k as u8);
            }
        }
        let kind = if best_bonus > (prefs[c] / scale).abs() { 2 } else { 1 };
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
        w.list(&self.wh);
        w.list(&self.res);
        w.list(&self.v);
        w.list(&self.pv);
        w.list(&self.zv);
        w.list(&self.prev_psi);
        w.f(self.prev_m);
        w.u(self.has_prev as u64);
        w.list(&self.theta);
        w.list(&self.ztheta);
        w.list(&self.pair);
        w.u(self.marks.len() as u64);
        for mk in self.marks.iter() {
            w.u(mk.slot as u64);
            w.u(mk.act as u64);
            w.list(&mk.q);
            w.f(mk.w);
        }
        w.u(self.looks.len() as u64);
        for &(a, b) in self.looks.iter() {
            w.u(a);
            w.u(b);
        }
        w.list(&self.tries);
        w.list(&self.none_tries);
        w.u(self.places.len() as u64);
        for pl in self.places.iter() {
            w.f(pl.0);
            w.f(pl.1);
            w.f(pl.2);
        }
        w.f(self.dsq);
        w.f(self.nd);
        w.list(&self.chg_sq);
        w.f(self.nchg);
        w.f(self.spread);
        w.f(self.nspread);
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
        let mut a = AgentB::new();
        a.inb = r.list();
        a.learning = r.u() == 1;
        a.ready = r.u() == 1;
        a.draws = r.u();
        a.wr = r.list();
        a.wu = r.list();
        a.tau = r.list();
        a.wh = r.list();
        a.res = r.list();
        a.v = r.list();
        a.pv = r.list();
        a.zv = r.list();
        a.prev_psi = r.list();
        a.prev_m = r.f();
        a.has_prev = r.u() == 1;
        a.theta = r.list();
        a.ztheta = r.list();
        a.pair = r.list();
        let nm = r.u() as usize;
        for _ in 0..nm {
            let slot = r.u() as usize;
            let act = r.u() as usize;
            let ql = r.list();
            let mut q = [0.0; NQ];
            q.copy_from_slice(&ql);
            let w = r.f();
            a.marks.push(PairMark { slot, act, q, w });
        }
        let nl = r.u() as usize;
        for _ in 0..nl {
            let k = (r.u(), r.u());
            a.looks.push(k);
        }
        a.tries = r.list();
        let nt = r.list();
        a.none_tries.copy_from_slice(&nt);
        let np = r.u() as usize;
        for _ in 0..np {
            let (e, so, c) = (r.f(), r.f(), r.f());
            a.places.push((e, so, c));
        }
        a.dsq = r.f();
        a.nd = r.f();
        let cs = r.list();
        a.chg_sq.copy_from_slice(&cs);
        a.nchg = r.f();
        a.spread = r.f();
        a.nspread = r.f();
        a.last_act = r.u() as usize;
        a.last_at = if r.u() == 1 { Some((r.f(), r.f())) } else { None };
        a
    }

    fn size_bytes(&self) -> usize {
        8 * (self.inb.len() + self.wr.len() + self.wu.len() + self.tau.len() + self.wh.len() + self.res.len() + self.v.len() + self.pv.len() + self.zv.len() + self.prev_psi.len() + self.theta.len() + self.ztheta.len() + self.pair.len() + self.tries.len() + NA + 8)
            + self.marks.len() * 8 * (NQ + 3)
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

/// A diagnostic only (docs/research/27-agent-b-log.md): the same brain under another name, which prints one line a
/// decision of what the brain itself sees and does. It changes nothing the brain does. It is to be removed before the
/// last hand-in.
pub const NAME_SEE: &str = "agentb-see";

pub struct AgentBSee {
    a: AgentB,
}

impl AgentBSee {
    pub fn new() -> AgentBSee {
        AgentBSee { a: AgentB::new() }
    }
}

impl Mind for AgentBSee {
    fn name(&self) -> &'static str {
        NAME_SEE
    }

    fn decide(&mut self, s: &Senses, last: Option<&Outcome>, d: &Draws, meter: &mut Meter) -> Choice {
        // the drink's rank by preference, from the brain's state before it decides
        let wi = s.things.len().wrapping_sub(1);
        let wat = s.things.last().and_then(|t| t.row.as_ref()).filter(|r| r[9] == 1.0 && r[5] == 1.0).map_or(-1.0, |r| r[1]);
        let ch = self.a.decide(s, last, d, meter);
        let a = &self.a;
        let (act, drink) = match ch.which {
            Which::GoTo(..) => (ACT_GOTO, false),
            Which::Option(oi) => {
                // act 7 is take in (contract 2)
                let o = &s.options[oi];
                (o.act as usize, wat >= 0.0 && o.act == 7 && o.target == Some(wi))
            }
        };
        let o = last.map_or(String::from("- - - - - -"), |o| format!("{} {:.1} {:.4} {:.6} {:.5} {}", o.minutes, o.energy_in, o.water_in, o.need_change[0], o.need_change[1], o.cut_short));
        eprintln!("SEE {:x} {:.5} {:.4} {:.4} {} {} {} | {} | {:.6} {:.6} {:.8}", a.wr[0].to_bits(), s.needs[0], s.needs[1], s.needs[2], wat, act, drink as u8, o, a.value(&a.prev_psi), a.prev_m, 0.0);
        if s.needs[1] > 0.5 && wat >= 0.0 {
            let mut m0 = Meter { n: 0 };
            let cands = a.candidates(s, &mut m0);
            let q = AgentB::qvec(&s.needs);
            let prefs: Vec<f64> = cands.iter().map(|cd| a.preference(cd, &q)).collect();
            let dr = cands.iter().position(|cd| match cd.which {
                Which::Option(oi) => cd.act == 7 && s.options[oi].target == Some(wi),
                _ => false,
            });
            if let Some(c) = dr {
                let rank = prefs.iter().filter(|&&x| x > prefs[c]).count();
                eprintln!("DRK {:x} {:.3} {} {} {}", a.wr[0].to_bits(), s.needs[1], rank, cands.len(), drink as u8);
            }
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
        AgentBSee { a: AgentB::load(&v) }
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
