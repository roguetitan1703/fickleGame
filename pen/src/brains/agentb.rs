//! Agent B's brain (docs/research/26-agent-b-plan.md, log in docs/research/27-agent-b-log.md). It works from contract 2
//! alone and never asks for the world's truth.
//!
//! - A short state: NR leaky units with fixed random links drawn at the first decision (a reservoir), fed the readings,
//!   their change over the last act, what the last act did, the last act's number, light and day length. Each unit fades
//!   at its own pace, from the inborn fastest to the inborn slowest time.
//! - A look memory: per look met (the exact colour and smell pair of a row) and act number, a count and the running
//!   mean of what the act did (change of reserve, water and damage readings, changed, share). It records every act and
//!   every reading alike and only feeds the learned read-out (and the bonus for untried pairs).
//! - A place memory: up to NPL places (own place, in blocks) where an act took in energy or water, each with the same
//!   record. Each is offered as a walk there.
//! - The chooser: every offered act and walk is described by its act number, the target's row (amounts only, never the
//!   colour or smell numbers), the part, the memory's record for it, the readings and the state, mixed by a fixed random
//!   layer of NH units. NK read-outs, one per reading 0 to NK-1, predict that reading's discounted change from now on.
//!   An act's worth is these read-outs weighted by the drive's slope now; it chooses the best after a bonus for an
//!   untried pair and a seeded jitter.
//! - Learning: the read-outs by recursive least squares temporal-difference learning with traces (RLS-TD(lambda)), on
//!   the acts it chose, discounted by each act's minutes, slowly forgetting; surprising samples weigh more, to a cap.
//! - The drive (inborn): each reading's slope toward its death line, steep near it; the reserve's slope 1/r^2 less a
//!   set-point number (0: always pays, less each time; 1: nothing above the founder's reserve).
//!
//! `set_learning(false)` stops the read-outs' learning only; the memories keep recording (docs/LOG.md, the rulings on
//! Agent B's two pages, E-B2).
//!
//! Operations used: + - * / sqrt min max abs and x/(1+|x|). Numbers in code: sizes, 0, 1, 2, a half and the one
//! division guard of 1/256. Every other number is on the inborn list (`I_*`).

use crate::boundary::*;

pub const NAME: &str = "agentb";
/// The same brain, except that `freeze_learning` also stops the place memory (docs/research/27-agent-b-log.md, the
/// restart of 30 Nov: the place memory is both what was perceived where and what acts did there, so it is run both ways).
pub const NAME_FP: &str = "agentb-fp";
/// The same brain, except that `freeze_learning` leaves the running scales and the spread of worth going on (only the
/// read-outs and the look memory stop): the other way of drawing the line for the scales.
pub const NAME_FS: &str = "agentb-fs";
/// The remedy of 30 Nov (docs/research/27-agent-b-log.md, "A remedy, proposed and not built", let through in docs/LOG.md):
/// for an option of the decision whose pair has a record in the look memory, the act's own change of the reserve, water
/// and damage readings is the record's (its mean rise, less its fall share times the level now) in place of the
/// read-out's prediction of the act's own change; the read-out of the change after the act is kept. Nothing else differs.
pub const NAME_REC: &str = "agentb-rec";
/// A diagnostic arm, not a candidate ("Rover B", docs/LOG.md of 30 Nov): `agentb` exactly, except that when its own
/// choice is rest, with the light reading above a half and the fullness reading under a half, the move-on option of
/// the decision is done instead (if none is offered, the rest stands). Learning runs on what was done.
pub const NAME_S: &str = "agentb-s";
/// Act numbers of contract 2: move on, rest.
const ACT_MOVEON: usize = 2;
const ACT_REST: usize = 3;

/// Sizes.
const NR: usize = 64;
const NH: usize = 64;
const NA: usize = 16;
const NL: usize = 64;
const NPL: usize = 256;
/// Headings of the walks offered (east, south) and how many remembered places that gave something are offered.
const NHEAD: usize = 8;
const NGOOD: usize = 8;
/// Read-outs: readings 0 reserve, 1 water, 2 damage, 3 tired, 4 cold.
const NK: usize = 5;
/// Readings a record follows (0 reserve, 1 water, 2 damage).
const NT: usize = 3;
/// Fields of a record (running means): the rise of each followed reading; its fall; where it stood before the act;
/// changed; share. A reading cannot fall below 0, so how far an act lowers it is kept as the share mean fall / mean
/// level (falls from high levels weigh most).
const NM: usize = 3 * NT + 2;
const M_UP: usize = 0;
const M_FALL: usize = NT;
const M_LVL: usize = 2 * NT;
const M_CHG: usize = 3 * NT;
const M_SHARE: usize = 3 * NT + 1;
/// Fields of the memory block per record: a confidence, then rises, falls expected from the level now, changed, share.
const NB: usize = 2 * NT + 3;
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
/// Memory block: the pair's record and the look's pooled record.
const NMEM: usize = 2 * NB;
/// Hidden layer's inputs, by block.
const H_S: usize = 0;
const H_A: usize = H_S + NS;
const H_R: usize = H_A + NA;
const H_P: usize = H_R + NRW;
const H_M: usize = H_P + NPT;
const NIN: usize = H_M + NMEM;
/// Plain features (straight into the read-outs), by block.
const X_BIAS: usize = 0;
const X_ACT: usize = X_BIAS + 1;
const X_MEM: usize = X_ACT + NA;
const X_ROW: usize = X_MEM + NMEM;
const X_PART: usize = X_ROW + NRW;
const X_READ: usize = X_PART + NPT;
const X_INNER: usize = X_READ + NRD;
const NX: usize = X_INNER + 2;
/// All features: plain, then hidden.
const NF: usize = NX + NH;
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
const I_SURP: usize = 10;
const I_TEMP: usize = 11;
const I_BONUS: usize = 12;
const I_MRATE: usize = 13;
const I_RIN: usize = 14;
const I_RRHO: usize = 15;
const I_RTLO: usize = 16;
const I_RTHI: usize = 17;
const I_HSCALE: usize = 18;
const I_MEM: usize = 19;
const I_PLACE: usize = 20;
const I_WALK: usize = 21;
const I_PRIOR: usize = 22;
pub const N_INBORN: usize = I_PRIOR + NA;

/// Contract places used: inner light, day length, own place east and south; row colour and smell; the act number a
/// walk to a place is filed under (go to).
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

/// A record: a count and running means.
#[derive(Clone, Copy, Default)]
struct Rec {
    n: f64,
    m: [f64; NM],
}

impl Rec {
    fn add(&mut self, v: &[f64; NM], floor: f64) {
        let rate = (1.0 / (self.n + 1.0)).max(floor);
        for f in 0..NM {
            self.m[f] += rate * (v[f] - self.m[f]);
        }
        self.n += 1.0;
    }
    /// The share of a followed reading's level an act takes away.
    fn fall_share(&self, k: usize) -> f64 {
        if self.m[M_LVL + k] > 0.0 {
            self.m[M_FALL + k] / self.m[M_LVL + k]
        } else {
            0.0
        }
    }
}

/// What it was doing when it chose, to be judged by the outcome.
#[derive(Clone, Copy)]
struct Pend {
    key: Option<(u64, u64)>,
    act: usize,
    /// the place the act is filed under: where it stood, or for a walk the place walked to
    east: f64,
    south: f64,
    lvl: [f64; NT],
}

/// One candidate this decision: what to give back, its features, its pair record's count (for the bonus).
struct Cand {
    which: Which,
    act: usize,
    key: Option<(u64, u64)>,
    phi: Vec<f64>,
    n: f64,
    /// for a walk, the place walked to
    at: Option<(f64, f64)>,
    /// which hope it carries (see `hope`): 0 none, 1 a look never met, 2 an act never made, 3 a place never tried
    hope: u8,
}

/// Parts of a candidate's score kept for `explain`: the five read-outs' worth over the scale (reserve, water, damage,
/// tired, cold), the inborn prior of the act, the bonus for few trials, the hope of a trial never made, the jitter.
const NWHY: usize = NK + 4;
const WHY_NAMES: [&str; NWHY] = ["reserve", "water", "damage", "tired", "cold", "prior", "few", "hope", "jitter"];

#[derive(Clone, Copy)]
struct Why {
    /// the option's index, or `usize::MAX` for a walk to a place
    opt: usize,
    total: f64,
    t: [f64; NWHY],
    n: f64,
    source: u8,
    hope: u8,
    /// for an option whose pair has a record (else zeros, `has_rec` false): per followed reading the record's own change
    /// as the remedy reads it (rise less fall share times the level now), the read-out's prediction of the act's own
    /// change, and the record's plain mean change (rise less fall) of the water reading
    has_rec: bool,
    own: [f64; NT],
    ro: [f64; NT],
    recm_w: f64,
}

pub struct AgentB {
    /// the last decision's candidates, for `explain` (not saved; nothing the brain does reads it)
    why: Vec<Why>,
    why_chosen: usize,
    why_pos: (f64, f64),
    inb: Vec<f64>,
    learning: bool,
    /// `freeze_learning` was called: nothing learned about what an act is worth or does changes from then on
    frozen: bool,
    /// the `agentb-fp` arm: the freeze stops the place memory too
    fp: bool,
    /// the `agentb-fs` arm: the freeze leaves the running scales and the spread going on
    fs: bool,
    /// the `agentb-rec` arm: a pair's record gives the act's own change
    rec: bool,
    /// the `agentb-s` arm: rest in the light with the gut under half full becomes move on
    keep: bool,
    /// at the last decision (`agentb-s` only, for `explain`): 0 the rule did not apply, 1 it fired, 2 it applied and no
    /// move on was offered
    ovr: u8,
    ready: bool,
    draws: u64,
    // fixed random links
    wr: Vec<f64>,
    wu: Vec<f64>,
    tau: Vec<f64>,
    wh: Vec<f64>,
    // state
    res: Vec<f64>,
    // read-outs: the act's own change (`theta_r`, fitted straight) and the change after it (`theta`, by
    // temporal differences); each with its fit's spread
    theta_r: Vec<f64>,
    p_r: Vec<f64>,
    theta: Vec<f64>,
    p: Vec<f64>,
    z: Vec<f64>,
    prev_phi: Vec<f64>,
    has_prev: bool,
    // memories
    looks: Vec<(u64, u64)>,
    lrec: Vec<[Rec; NA]>,
    lpool: Vec<Rec>,
    none_rec: [Rec; NA],
    places: Vec<(f64, f64, Rec)>,
    /// per remembered place, a record per act number
    pacts: Vec<[Rec; NA]>,
    // running scales: sums of squares of the readings' changes, of changed and of share
    dsq: [f64; NRD],
    csq: [f64; 2],
    // each read-out reading's average change a minute (slowly forgetting sums of changes and of minutes)
    rate_num: [f64; NK],
    rate_den: f64,
    nseen: f64,
    spread: f64,
    nspread: f64,
    surp: f64,
    nsurp: f64,
    pend: Option<Pend>,
    last_act: usize,
}

impl AgentB {
    pub fn new() -> AgentB {
        AgentB {
            why: vec![],
            why_chosen: 0,
            why_pos: (0.0, 0.0),
            inb: vec![],
            learning: true,
            frozen: false,
            fp: false,
            fs: false,
            rec: false,
            keep: false,
            ovr: 0,
            ready: false,
            draws: 0,
            wr: vec![],
            wu: vec![],
            tau: vec![],
            wh: vec![],
            res: vec![0.0; NR],
            theta_r: vec![0.0; NK * NF],
            p_r: vec![],
            theta: vec![0.0; NK * NF],
            p: vec![],
            z: vec![0.0; NF],
            prev_phi: vec![0.0; NF],
            has_prev: false,
            looks: vec![],
            lrec: vec![],
            lpool: vec![],
            none_rec: [Rec::default(); NA],
            places: vec![],
            pacts: vec![],
            dsq: [0.0; NRD],
            csq: [0.0; 2],
            rate_num: [0.0; NK],
            rate_den: 0.0,
            nseen: 0.0,
            spread: 0.0,
            nspread: 0.0,
            surp: 0.0,
            nsurp: 0.0,
            pend: None,
            last_act: 0,
        }
    }

    pub fn new_fp() -> AgentB {
        let mut a = AgentB::new();
        a.fp = true;
        a
    }

    pub fn new_fs() -> AgentB {
        let mut a = AgentB::new();
        a.fs = true;
        a
    }

    pub fn new_rec() -> AgentB {
        let mut a = AgentB::new();
        a.rec = true;
        a
    }

    pub fn new_s() -> AgentB {
        let mut a = AgentB::new();
        a.keep = true;
        a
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
        let mut p = vec![0.0; NF * NF];
        for i in 0..NF {
            p[i * NF + i] = p0;
        }
        self.wr = wr;
        self.wu = wu;
        self.wh = wh;
        self.tau = tau;
        self.p_r = p.clone();
        self.p = p;
        self.ready = true;
    }

    /// The drive's slopes now, one per read-out: what a rise of that reading is worth.
    fn slopes(&self, needs: &[f64]) -> [f64; NK] {
        let r = needs[0].max(G);
        let w0 = (1.0 / (r * r) - self.n(I_SET)).max(0.0);
        [w0, -Self::toward_line(needs[1], self.n(I_LW)), -Self::toward_line(needs[2], self.n(I_LD)), -self.n(I_WT), -self.n(I_WC)]
    }

    /// The slope of a reading that harms as it rises to its death line `l`: the derivative of u^2/(1-u), u its share of
    /// the line; 0 when comfortable, steep near the line.
    fn toward_line(x: f64, l: f64) -> f64 {
        let l = l.max(G);
        let u = (x / l).max(0.0);
        let rest = (1.0 - u).max(G);
        u * (2.0 - u) / (l * rest * rest)
    }

    /// The remembered place within half a block each way of a point (in blocks from birth), if any.
    fn place_index(&self, e: f64, so: f64) -> Option<usize> {
        self.places.iter().position(|pl| (pl.0 - e).abs() <= 0.5 && (pl.1 - so).abs() <= 0.5)
    }

    fn look_index(&self, key: (u64, u64)) -> Option<usize> {
        self.looks.iter().position(|&k| k == key)
    }

    /// The record of a pair and the pooled record of its look (empty when not met or the memory is off).
    fn recs(&self, key: Option<(u64, u64)>, act: usize) -> (Rec, Rec) {
        match key {
            Some(k) => match self.look_index(k) {
                Some(i) => (self.lrec[i][act], self.lpool[i]),
                None => (Rec::default(), Rec::default()),
            },
            None => (self.none_rec[act], self.none_rec[act]),
        }
    }

    /// Root mean square of a reading's change over all acts so far.
    fn rms_d(&self, k: usize) -> f64 {
        if self.nseen > 0.0 {
            (self.dsq[k] / self.nseen).sqrt() + G
        } else {
            1.0
        }
    }

    fn rms_c(&self, f: usize) -> f64 {
        if self.nseen > 0.0 {
            (self.csq[f] / self.nseen).sqrt() + G
        } else {
            1.0
        }
    }

    /// One record as NB features against the readings now: confidence; each followed reading's expected rise and
    /// expected fall (the share times where it stands now), on the scale of that reading's changes so far; changed;
    /// share. Plain (`hid` false): straight amounts, so that the read-out can carry a share seen at low levels to a
    /// high level, and a rare large change (a drink when thirsty) stands far out. For the hidden layer: squashed.
    fn rec_block(&self, a: &Rec, needs: &[f64], hid: bool, out: &mut [f64]) {
        let c = a.n / (a.n + 1.0);
        out[0] = c;
        for k in 0..NT {
            let s = self.rms_d(k);
            let up = a.m[M_UP + k] / s;
            let fall = a.fall_share(k) * needs[k].max(0.0) / s;
            if hid {
                out[1 + k] = c * sq(up);
                out[1 + NT + k] = c * sq(fall);
            } else {
                out[1 + k] = c * up;
                out[1 + NT + k] = c * fall;
            }
        }
        if hid {
            out[1 + 2 * NT] = c * sq(a.m[M_CHG] / self.rms_c(0));
            out[2 + 2 * NT] = c * sq(a.m[M_SHARE] / self.rms_c(1));
        } else {
            out[1 + 2 * NT] = c * a.m[M_CHG];
            out[2 + 2 * NT] = c * a.m[M_SHARE];
        }
    }

    fn mem_block(&self, a: &Rec, b: &Rec, needs: &[f64], hid: bool, out: &mut [f64]) {
        self.rec_block(a, needs, hid, &mut out[..NB]);
        self.rec_block(b, needs, hid, &mut out[NB..]);
    }

    /// Writes down what the last act did: running scales, the look memory, the place memory.
    fn record(&mut self, o: &Outcome) {
        let share = if o.share < 0.0 { 0.0 } else { o.share };
        let changed = if o.target_changed { 1.0 } else { 0.0 };
        if self.frozen {
            // learning frozen: the running scales, the rates and the look memory (what acts do) stay as they are; the
            // place memory goes on being written unless this is the `agentb-fp` arm; the scales go on in `agentb-fs`
            if self.fs {
                for k in 0..NRD {
                    self.dsq[k] += o.need_change[k] * o.need_change[k];
                }
                self.csq[0] += changed * changed;
                self.csq[1] += share * share;
                self.nseen += 1.0;
            }
            let pend = match self.pend.take() {
                Some(p) => p,
                None => return,
            };
            if !self.fp {
                self.record_place(&pend, o, share, changed);
            }
            return;
        }
        for k in 0..NRD {
            self.dsq[k] += o.need_change[k] * o.need_change[k];
        }
        self.csq[0] += changed * changed;
        self.csq[1] += share * share;
        self.nseen += 1.0;
        let m = (o.minutes as f64).max(1.0);
        let fg = self.minutes(I_FORGET);
        let keep = fg / (fg + m);
        for k in 0..NK {
            self.rate_num[k] = keep * self.rate_num[k] + o.need_change[k];
        }
        self.rate_den = keep * self.rate_den + m;
        let pend = match self.pend.take() {
            Some(p) => p,
            None => return,
        };
        let v = Self::outcome_vec(&pend, o, share, changed);
        let floor = self.n(I_MRATE);
        if self.n(I_MEM) > 0.0 {
            match pend.key {
                Some(key) => {
                    let i = match self.look_index(key) {
                        Some(i) => i,
                        None => {
                            if self.looks.len() < NL {
                                self.looks.push(key);
                                self.lrec.push([Rec::default(); NA]);
                                self.lpool.push(Rec::default());
                                self.looks.len() - 1
                            } else {
                                // the look met least is forgotten
                                let mut j = 0;
                                for q in 1..NL {
                                    if self.lpool[q].n < self.lpool[j].n {
                                        j = q;
                                    }
                                }
                                self.looks[j] = key;
                                self.lrec[j] = [Rec::default(); NA];
                                self.lpool[j] = Rec::default();
                                j
                            }
                        }
                    };
                    self.lrec[i][pend.act].add(&v, floor);
                    self.lpool[i].add(&v, floor);
                }
                None => self.none_rec[pend.act].add(&v, floor),
            }
        }
        self.record_place(&pend, o, share, changed);
    }

    /// What an act did, as one sample of a record.
    fn outcome_vec(pend: &Pend, o: &Outcome, share: f64, changed: f64) -> [f64; NM] {
        let mut v = [0.0; NM];
        for k in 0..NT {
            let dk = o.need_change[k];
            v[M_UP + k] = dk.max(0.0);
            v[M_FALL + k] = (-dk).max(0.0);
            v[M_LVL + k] = pend.lvl[k].max(0.0);
        }
        v[M_CHG] = changed;
        v[M_SHARE] = share;
        v
    }

    /// The place memory: every act is filed under its place (a walk under the place walked to).
    fn record_place(&mut self, pend: &Pend, o: &Outcome, share: f64, changed: f64) {
        let v = Self::outcome_vec(pend, o, share, changed);
        let floor = self.n(I_MRATE);
        if self.n(I_PLACE) > 0.0 {
            let i = match self.place_index(pend.east, pend.south) {
                Some(i) => i,
                None => {
                    if self.places.len() < NPL {
                        self.places.push((pend.east, pend.south, Rec::default()));
                        self.pacts.push([Rec::default(); NA]);
                        self.places.len() - 1
                    } else {
                        let mut j = 0;
                        for q in 1..NPL {
                            if self.places[q].2.n < self.places[j].2.n {
                                j = q;
                            }
                        }
                        self.places[j] = (pend.east, pend.south, Rec::default());
                        self.pacts[j] = [Rec::default(); NA];
                        j
                    }
                }
            };
            self.places[i].2.add(&v, floor);
            self.pacts[i][pend.act].add(&v, floor);
        }
    }

    /// What an act record would give now, weighted by the drive: the reserve's rise, water's and damage's fall (its
    /// share times the level now).
    fn rec_gain(r: &Rec, needs: &[f64], w: &[f64; NK]) -> f64 {
        let mut g = w[0].abs() * r.m[M_UP];
        for k in 1..NT {
            g += w[k].abs() * r.fall_share(k) * needs[k].max(0.0);
        }
        g
    }

    /// The record of the act that gave most at a remembered place (each act number is kept apart, so one drink among
    /// many other acts there is not diluted).
    fn place_best(&self, i: usize, needs: &[f64], w: &[f64; NK]) -> Rec {
        let mut best = Rec::default();
        let mut bg = 0.0;
        for r in self.pacts[i].iter() {
            if r.n > 0.0 {
                let g = Self::rec_gain(r, needs, w);
                if best.n == 0.0 || g > bg {
                    best = *r;
                    bg = g;
                }
            }
        }
        best
    }

    /// Moves the short state on by the last act.
    fn step_state(&mut self, s: &Senses, o: Option<&Outcome>, meter: &mut Meter) {
        let mut u = [0.0; NU];
        for k in 0..NRD {
            u[k] = sq(s.needs[k]);
        }
        let mut minutes = 1.0;
        if let Some(o) = o {
            for k in 0..NRD {
                u[NRD + k] = sq(o.need_change[k] / self.rms_d(k));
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
        // state block
        let mut sin = [0.0; NS];
        sin[..NR].copy_from_slice(&self.res);
        for k in 0..NRD {
            sin[NR + k] = sq(s.needs[k]);
        }
        sin[NR + NRD] = s.inner[IN_LIGHT];
        sin[NR + NRD + 1] = s.inner[IN_DAYLEN];
        let mut base = [0.0; NH];
        self.pre_block(H_S, &sin, &mut base, meter);
        // row blocks of perceived things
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
        let mut plain = [0.0; NX];
        plain[X_BIAS] = 1.0;
        for k in 0..NRD {
            plain[X_READ + k] = s.needs[k];
        }
        plain[X_INNER] = s.inner[IN_LIGHT];
        plain[X_INNER + 1] = s.inner[IN_DAYLEN];
        let mut out = Vec::with_capacity(s.options.len() + self.places.len());
        let mut build = |which: Which, act: usize, key: Option<(u64, u64)>, rf: &[f64; NRW], rp: Option<&[f64; NH]>, part: [f64; NPT], ra: Rec, rb: Rec, at: Option<(f64, f64)>, meter: &mut Meter| {
            let mut phi = vec![0.0; NF];
            phi[..NX].copy_from_slice(&plain);
            phi[X_ACT + act] = 1.0;
            let mut mem = [0.0; NMEM];
            self.mem_block(&ra, &rb, &s.needs, false, &mut mem);
            phi[X_MEM..X_MEM + NMEM].copy_from_slice(&mem);
            self.mem_block(&ra, &rb, &s.needs, true, &mut mem);
            phi[X_ROW..X_ROW + NRW].copy_from_slice(rf);
            phi[X_PART..X_PART + NPT].copy_from_slice(&part);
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
            self.pre_block(H_M, &mem, &mut pre, meter);
            for h in 0..NH {
                phi[NX + h] = sq(pre[h]);
            }
            meter.add(NH as u64);
            // which hope it carries: 3 a place never tried, 1 a look never met, 2 an act never made on it, 0 none
            let hope = if at.is_some() {
                if rb.n == 0.0 { 3 } else { 0 }
            } else if key.is_some() && rb.n == 0.0 {
                1
            } else if ra.n == 0.0 {
                2
            } else {
                0
            };
            out.push(Cand { which, act, key, phi, n: ra.n, at, hope });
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
            let (ra, rb) = self.recs(key, act);
            build(Which::Option(i), act, key, &rf, rp, part, ra, rb, None, meter);
        }
        if self.n(I_PLACE) <= 0.0 {
            return out;
        }
        // walks: along eight headings, and to the nearest remembered places where the reserve rose or the water
        // reading fell. The pair's record is what walks did; the second record is what the act that gave most at
        // that place did (the place's records are kept per act number).
        let wq = self.slopes(&s.needs);
        let (e, so) = (s.inner[IN_EAST], s.inner[IN_SOUTH]);
        let walk = self.n(I_WALK);
        let diag = (0.5f64).sqrt();
        let heads: [(f64, f64); NHEAD] = [(1.0, 0.0), (diag, diag), (0.0, 1.0), (-diag, diag), (-1.0, 0.0), (-diag, -diag), (0.0, -1.0), (diag, -diag)];
        let mut targets: Vec<(f64, f64)> = heads.iter().map(|h| (e + walk * h.0, so + walk * h.1)).collect();
        let mut good: Vec<(f64, usize)> = vec![];
        for (i, pl) in self.places.iter().enumerate() {
            let (dx, dy) = (pl.0 - e, pl.1 - so);
            if dx.abs().max(dy.abs()) > 0.5 && (pl.2.m[M_UP] > 0.0 || pl.2.m[M_FALL + 1] > 0.0) {
                good.push((dx * dx + dy * dy, i));
            }
        }
        meter.add(self.places.len() as u64);
        good.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(core::cmp::Ordering::Equal));
        for &(_, i) in good.iter().take(NGOOD) {
            targets.push((self.places[i].0, self.places[i].1));
        }
        for &(te, ts) in targets.iter() {
            let (dx, dy) = (te - e, ts - so);
            let mut rf = [0.0; NRW];
            rf[2] = sq((dx * dx + dy * dy).sqrt());
            let pl = self.place_index(te, ts).map_or(Rec::default(), |i| self.place_best(i, &s.needs, &wq));
            meter.add(self.places.len() as u64);
            build(Which::GoTo(dx, dy), ACT_GOTO, None, &rf, None, [0.0; NPT], self.none_rec[ACT_GOTO], pl, Some((te, ts)), meter);
        }
        out
    }

    /// What an untried pair may be expected to give, weighted by the drive: the mean of what every pair and place tried
    /// so far would give now (the reserve's rise; water's and damage's fall, as its share times the level now), with a
    /// prior of one pair that puts things right (water and damage to 0, the reserve up to the founder's) counted as one
    /// in two (the rule of succession).
    /// Three kinds of trial are hoped for apart: a look never met (`.0`, from the looks met), an act never made on a
    /// look or with no target (`.1`, per act number, from the pairs of that act), a place never tried (`.2`, from the
    /// places).
    fn hope(&self, needs: &[f64], w: &[f64; NK], meter: &mut Meter) -> (f64, [f64; NA], f64) {
        let mut prior = [0.0; NT];
        prior[0] = (1.0 - needs[0]).max(0.0);
        for k in 1..NT {
            prior[k] = needs[k].max(0.0);
        }
        // sums of what records would give now (weighted by the drive) and their count
        let gain = |r: &Rec| -> f64 {
            let mut g = w[0].abs() * r.m[M_UP];
            for k in 1..NT {
                g += w[k].abs() * r.fall_share(k) * needs[k].max(0.0);
            }
            g
        };
        let mut p0 = 0.0;
        for k in 0..NT {
            p0 += w[k].abs() * prior[k];
        }
        let est = |sum: f64, cnt: f64| (p0 + sum) / (cnt + 2.0);
        let (mut s_look, mut c_look) = (0.0, 0.0);
        let mut s_act = [0.0; NA];
        let mut c_act = [0.0; NA];
        for i in 0..self.looks.len() {
            if self.lpool[i].n > 0.0 {
                s_look += gain(&self.lpool[i]);
                c_look += 1.0;
            }
            for a in 0..NA {
                let r = &self.lrec[i][a];
                if r.n > 0.0 {
                    s_act[a] += gain(r);
                    c_act[a] += 1.0;
                }
            }
        }
        for a in 0..NA {
            let r = &self.none_rec[a];
            if r.n > 0.0 {
                s_act[a] += gain(r);
                c_act[a] += 1.0;
            }
        }
        let (mut s_pl, mut c_pl) = (0.0, 0.0);
        for pl in self.places.iter() {
            s_pl += gain(&pl.2);
            c_pl += 1.0;
        }
        meter.add((NT * (self.looks.len() * (NA + 1) + NA + self.places.len())) as u64);
        let mut acts = [0.0; NA];
        for a in 0..NA {
            acts[a] = est(s_act[a], c_act[a]);
        }
        (est(s_look, c_look), acts, est(s_pl, c_pl))
    }

    /// Holds a fit's spread to where it began (its trace at most P0 times the number of features).
    fn cap_spread(p: &mut [f64], trace: f64, p0: f64) {
        let cap = p0 * NF as f64;
        if trace > cap {
            let f = cap / trace;
            for x in p.iter_mut() {
                *x *= f;
            }
        }
    }

    /// One learning step, from the last chosen features to the ones chosen now. First the act's own change, by
    /// recursive least squares straight on what the readings did; then the change after it, by RLS-TD(lambda) toward
    /// the discounted worth of the act chosen now (its own change as now predicted plus the change after it).
    fn learn(&mut self, phi1: &[f64], o: &Outcome, w: &[f64; NK], meter: &mut Meter) {
        let m = (o.minutes as f64).max(1.0);
        let hor = self.minutes(I_HOR);
        let gamma = hor / (hor + m);
        let fg = self.minutes(I_FORGET);
        let mu = (fg / (fg + m)).max(G);
        let p0 = self.n(I_P0);
        // the act's own change, beyond the reading's average change a minute over the act's minutes (so that a short
        // act is not worth more for being short)
        let mut dr = [0.0; NK];
        let mut e = 0.0;
        for k in 0..NK {
            let th = &self.theta_r[k * NF..(k + 1) * NF];
            let mut q = 0.0;
            for i in 0..NF {
                q += th[i] * self.prev_phi[i];
            }
            let rate = if self.rate_den > 0.0 { self.rate_num[k] / self.rate_den } else { 0.0 };
            dr[k] = o.need_change[k] - rate * m - q;
            e += w[k] * dr[k];
        }
        let e = e.abs();
        self.surp += (e - self.surp) / (self.nsurp + 1.0);
        self.nsurp += 1.0;
        let omega = (e / (self.surp + G)).max(1.0).min(self.n(I_SURP).max(1.0));
        let mut pr = vec![0.0; NF];
        for i in 0..NF {
            let row = &self.p_r[i * NF..(i + 1) * NF];
            let mut a = 0.0;
            for j in 0..NF {
                a += row[j] * self.prev_phi[j];
            }
            pr[i] = a;
        }
        let mut den_r = mu / omega;
        for i in 0..NF {
            den_r += self.prev_phi[i] * pr[i];
        }
        meter.add((2 * NF * NF + 2 * NK * NF) as u64);
        if den_r > G {
            for k in 0..NK {
                let dk = dr[k] / den_r;
                let th = &mut self.theta_r[k * NF..(k + 1) * NF];
                for i in 0..NF {
                    th[i] += pr[i] * dk;
                }
            }
            let mut trace = 0.0;
            for i in 0..NF {
                let ki = pr[i] / den_r;
                let row = &mut self.p_r[i * NF..(i + 1) * NF];
                for j in 0..NF {
                    row[j] = (row[j] - ki * pr[j]) / mu;
                }
                trace += row[i];
            }
            Self::cap_spread(&mut self.p_r, trace, p0);
        }
        // the change after it
        let mut d = vec![0.0; NF];
        for i in 0..NF {
            d[i] = self.prev_phi[i] - gamma * phi1[i];
        }
        let mut delta = [0.0; NK];
        for k in 0..NK {
            let th = &self.theta[k * NF..(k + 1) * NF];
            let tr = &self.theta_r[k * NF..(k + 1) * NF];
            let mut q = 0.0;
            let mut r1 = 0.0;
            for i in 0..NF {
                q += th[i] * d[i];
                r1 += tr[i] * phi1[i];
            }
            delta[k] = gamma * r1 - q;
        }
        let mut pz = vec![0.0; NF];
        for i in 0..NF {
            let row = &self.p[i * NF..(i + 1) * NF];
            let mut a = 0.0;
            for j in 0..NF {
                a += row[j] * self.z[j];
            }
            pz[i] = a;
        }
        let mut dp = vec![0.0; NF];
        for i in 0..NF {
            let di = d[i];
            if di == 0.0 {
                continue;
            }
            let row = &self.p[i * NF..(i + 1) * NF];
            for j in 0..NF {
                dp[j] += di * row[j];
            }
        }
        let mut den = mu / omega;
        for i in 0..NF {
            den += d[i] * pz[i];
        }
        meter.add((3 * NF * NF + NK * NF) as u64);
        if !(den > G) {
            return;
        }
        for k in 0..NK {
            let dk = delta[k] / den;
            let th = &mut self.theta[k * NF..(k + 1) * NF];
            for i in 0..NF {
                th[i] += pz[i] * dk;
            }
        }
        let mut trace = 0.0;
        for i in 0..NF {
            let ki = pz[i] / den;
            let row = &mut self.p[i * NF..(i + 1) * NF];
            for j in 0..NF {
                row[j] = (row[j] - ki * dp[j]) / mu;
            }
            trace += row[i];
        }
        Self::cap_spread(&mut self.p, trace, p0);
    }
}

impl Mind for AgentB {
    fn name(&self) -> &'static str {
        if self.fp {
            NAME_FP
        } else if self.fs {
            NAME_FS
        } else if self.rec {
            NAME_REC
        } else if self.keep {
            NAME_S
        } else {
            NAME
        }
    }

    fn decide(&mut self, s: &Senses, last: Option<&Outcome>, d: &Draws, meter: &mut Meter) -> Choice {
        meter.add(1);
        if !self.ready {
            self.init(d);
        }
        if let Some(o) = last {
            self.record(o);
        } else {
            self.pend = None;
            self.has_prev = false;
        }
        self.step_state(s, last, meter);
        let w = self.slopes(&s.needs);
        let cands = self.candidates(s, meter);
        // worth of each candidate: each reading's predicted change (the act's own and after it), weighted by the drive
        let mut thq = vec![0.0; NK * NF];
        for i in 0..NK * NF {
            thq[i] = self.theta_r[i] + self.theta[i];
        }
        let mut worth = vec![0.0; cands.len()];
        let mut parts = vec![[0.0; NK]; cands.len()];
        // per candidate: an option whose pair has a record; the record's own change (rise less fall share times the
        // level now); the read-out's prediction of the act's own change; the record's mean change of water
        let mut recw = vec![(false, [0.0; NT], [0.0; NT], 0.0); cands.len()];
        for (c, cd) in cands.iter().enumerate() {
            if matches!(cd.which, Which::Option(_)) && cd.n > 0.0 {
                let (ra, _) = self.recs(cd.key, cd.act);
                let mut own = [0.0; NT];
                let mut ro = [0.0; NT];
                for k in 0..NT {
                    own[k] = ra.m[M_UP + k] - ra.fall_share(k) * s.needs[k].max(0.0);
                    let th = &self.theta_r[k * NF..(k + 1) * NF];
                    let mut q = 0.0;
                    for i in 0..NF {
                        q += th[i] * cd.phi[i];
                    }
                    ro[k] = q;
                }
                recw[c] = (true, own, ro, ra.m[M_UP + 1] - ra.m[M_FALL + 1]);
            }
            let mut b = 0.0;
            for k in 0..NK {
                let mut q = 0.0;
                if self.rec && recw[c].0 && k < NT {
                    // the remedy: the record's own change, and the read-out of the change after the act
                    let th = &self.theta[k * NF..(k + 1) * NF];
                    for i in 0..NF {
                        q += th[i] * cd.phi[i];
                    }
                    q += recw[c].1[k];
                } else {
                    let th = &thq[k * NF..(k + 1) * NF];
                    for i in 0..NF {
                        q += th[i] * cd.phi[i];
                    }
                }
                parts[c][k] = w[k] * q;
                b += w[k] * q;
            }
            worth[c] = b;
        }
        meter.add((cands.len() * NK * NF) as u64);
        // spread of worth across candidates, averaged over life
        let nc = cands.len() as f64;
        let mean = worth.iter().sum::<f64>() / nc;
        let var = worth.iter().map(|b| (b - mean) * (b - mean)).sum::<f64>() / nc;
        let sd = var.sqrt();
        if !self.frozen || self.fs {
            let rate = (1.0 / (self.nspread + 1.0)).max(self.n(I_MRATE));
            self.spread += rate * (sd - self.spread);
            self.nspread += 1.0;
        }
        let scale = self.spread + G;
        let (temp, bonus) = (self.n(I_TEMP), self.n(I_BONUS));
        let pot = self.hope(&s.needs, &w, meter);
        let mut best: Option<(f64, usize)> = None;
        let mut best_bonus = 0.0;
        let mut whys = core::mem::take(&mut self.why);
        whys.clear();
        for (c, cd) in cands.iter().enumerate() {
            // a bonus for a pair tried few times; a trial never made also carries its kind's hope
            let h = match cd.hope {
                1 => pot.0,
                2 => pot.1[cd.act],
                3 => pot.2,
                _ => 0.0,
            };
            let nov = bonus / (1.0 + cd.n) + bonus * h / scale;
            // the jitter shrinks as the pair's count grows (the spread of a mean of n trials goes as 1/sqrt(n)), so a
            // kind of act offered many times over (sixteen walks, an act on every thing in reach) does not win the
            // draw for being many (remedy 1, docs/research/27-agent-b-log.md)
            let jitter = temp * (2.0 * self.draw(d) - 1.0) / (1.0 + cd.n).sqrt();
            let sc = worth[c] / scale + self.n(I_PRIOR + cd.act) + nov + jitter;
            // kept for `explain` only (read by the decision print); nothing below reads it
            let mut t = [0.0; NWHY];
            for k in 0..NK {
                t[k] = parts[c][k] / scale;
            }
            t[NK] = self.n(I_PRIOR + cd.act);
            t[NK + 1] = bonus / (1.0 + cd.n);
            t[NK + 2] = bonus * h / scale;
            t[NK + 3] = jitter;
            let source = if cd.n > 0.0 {
                3
            } else if self.nsurp > 0.0 {
                2
            } else if t[NK] != 0.0 {
                1
            } else {
                0
            };
            let opt = match cd.which {
                Which::Option(i) => i,
                Which::GoTo(..) => usize::MAX,
            };
            let (has_rec, own, ro, recm_w) = recw[c];
            whys.push(Why { opt, total: sc, t, n: cd.n, source, hope: cd.hope, has_rec, own, ro, recm_w });
            if best.map_or(true, |b| sc > b.0) {
                best = Some((sc, c));
                best_bonus = nov;
            }
        }
        let mut c = best.map_or(0, |b| b.1);
        if self.keep {
            // the arm's one rule: the brain's own rest, in the light, with the gut under half full, becomes move on
            self.ovr = 0;
            if matches!(cands[c].which, Which::Option(_)) && cands[c].act == ACT_REST && s.inner[IN_LIGHT] > 0.5 && s.needs[r_full(s)] < 0.5 {
                match cands.iter().position(|cd| matches!(cd.which, Which::Option(_)) && cd.act == ACT_MOVEON) {
                    Some(m) => {
                        c = m;
                        self.ovr = 1;
                    }
                    None => self.ovr = 2,
                }
            }
        }
        self.why = whys;
        self.why_chosen = c;
        self.why_pos = (s.inner[IN_EAST], s.inner[IN_SOUTH]);
        let chosen = &cands[c];
        // learn from the last act now that the next one is chosen
        if let (true, Some(o)) = (self.has_prev, last) {
            if self.learning && !self.frozen {
                let phi1 = chosen.phi.clone();
                self.learn(&phi1, o, &w, meter);
            }
        }
        if let (true, Some(o)) = (self.has_prev, last) {
            let m = (o.minutes as f64).max(1.0);
            let hor = self.minutes(I_HOR);
            let tr = self.minutes(I_TRACE);
            let fade = (hor / (hor + m)) * (tr / (tr + m));
            for i in 0..NF {
                self.z[i] = fade * self.z[i] + chosen.phi[i];
            }
        } else {
            self.z.copy_from_slice(&chosen.phi);
        }
        self.prev_phi.copy_from_slice(&chosen.phi);
        self.has_prev = true;
        let mut lvl = [0.0; NT];
        lvl.copy_from_slice(&s.needs[..NT]);
        let (east, south) = chosen.at.unwrap_or((s.inner[IN_EAST], s.inner[IN_SOUTH]));
        self.pend = Some(Pend { key: chosen.key, act: chosen.act, east, south, lvl });
        self.last_act = chosen.act;
        // the reason: the reading that weighed most in the chosen act's worth
        let mut need = None;
        let mut strength = 0.0;
        for k in 0..NK {
            if parts[c][k].abs() > strength {
                strength = parts[c][k].abs();
                need = Some(k as u8);
            }
        }
        let kind = if best_bonus > (worth[c] / scale).abs() { 2 } else { 1 };
        Choice { which: chosen.which, cause: Cause { need, kind, strength } }
    }

    fn save(&self) -> Vec<u8> {
        let name = self.name();
        let mut v = vec![name.len() as u8];
        v.extend_from_slice(name.as_bytes());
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
        w.list(&self.theta_r);
        w.list(&self.p_r);
        w.list(&self.theta);
        w.list(&self.p);
        w.list(&self.z);
        w.list(&self.prev_phi);
        w.u(self.has_prev as u64);
        w.u(self.looks.len() as u64);
        for i in 0..self.looks.len() {
            w.u(self.looks[i].0);
            w.u(self.looks[i].1);
            for a in 0..NA {
                w.rec(&self.lrec[i][a]);
            }
            w.rec(&self.lpool[i]);
        }
        for a in 0..NA {
            w.rec(&self.none_rec[a]);
        }
        w.u(self.places.len() as u64);
        for (pl, pa) in self.places.iter().zip(self.pacts.iter()) {
            w.f(pl.0);
            w.f(pl.1);
            w.rec(&pl.2);
            for r in pa.iter() {
                w.rec(r);
            }
        }
        w.list(&self.dsq);
        w.list(&self.csq);
        w.list(&self.rate_num);
        w.f(self.rate_den);
        for x in [self.nseen, self.spread, self.nspread, self.surp, self.nsurp] {
            w.f(x);
        }
        match self.pend {
            Some(p) => {
                w.u(1);
                match p.key {
                    Some(k) => {
                        w.u(1);
                        w.u(k.0);
                        w.u(k.1);
                    }
                    None => w.u(0),
                }
                w.u(p.act as u64);
                w.f(p.east);
                w.f(p.south);
                w.list(&p.lvl);
            }
            None => w.u(0),
        }
        w.u(self.last_act as u64);
        // written only once frozen, so an unfrozen brain saves the same bytes as before the freeze existed
        if self.frozen {
            w.u(1);
        }
        w.v
    }

    fn load(bytes: &[u8]) -> Self {
        let is = |nm: &str| bytes.len() > nm.len() && bytes[0] as usize == nm.len() && &bytes[1..nm.len() + 1] == nm.as_bytes();
        let (fp, fs, rec, keep) = (is(NAME_FP), is(NAME_FS), is(NAME_REC), is(NAME_S));
        let name = if fp {
            NAME_FP
        } else if fs {
            NAME_FS
        } else if rec {
            NAME_REC
        } else if keep {
            NAME_S
        } else {
            NAME
        };
        let h = name.len() + 1;
        assert!(bytes.len() > h && bytes[0] as usize == name.len() && &bytes[1..h] == name.as_bytes(), "saved bytes do not begin with the name {}", name);
        let mut r = Rd { b: &bytes[h..], k: 0 };
        let mut a = AgentB::new();
        a.fp = fp;
        a.fs = fs;
        a.rec = rec;
        a.keep = keep;
        a.inb = r.list();
        a.learning = r.u() == 1;
        a.ready = r.u() == 1;
        a.draws = r.u();
        a.wr = r.list();
        a.wu = r.list();
        a.tau = r.list();
        a.wh = r.list();
        a.res = r.list();
        a.theta_r = r.list();
        a.p_r = r.list();
        a.theta = r.list();
        a.p = r.list();
        a.z = r.list();
        a.prev_phi = r.list();
        a.has_prev = r.u() == 1;
        let nl = r.u() as usize;
        for _ in 0..nl {
            let k = (r.u(), r.u());
            let mut recs = [Rec::default(); NA];
            for q in 0..NA {
                recs[q] = r.rec();
            }
            a.looks.push(k);
            a.lrec.push(recs);
            a.lpool.push(r.rec());
        }
        for q in 0..NA {
            a.none_rec[q] = r.rec();
        }
        let np = r.u() as usize;
        for _ in 0..np {
            let (e, so) = (r.f(), r.f());
            a.places.push((e, so, r.rec()));
            let mut pa = [Rec::default(); NA];
            for q in 0..NA {
                pa[q] = r.rec();
            }
            a.pacts.push(pa);
        }
        let dsq = r.list();
        a.dsq.copy_from_slice(&dsq);
        let csq = r.list();
        a.csq.copy_from_slice(&csq);
        let rn = r.list();
        a.rate_num.copy_from_slice(&rn);
        a.rate_den = r.f();
        a.nseen = r.f();
        a.spread = r.f();
        a.nspread = r.f();
        a.surp = r.f();
        a.nsurp = r.f();
        if r.u() == 1 {
            let key = if r.u() == 1 { Some((r.u(), r.u())) } else { None };
            let act = r.u() as usize;
            let (east, south) = (r.f(), r.f());
            let mut lvl = [0.0; NT];
            lvl.copy_from_slice(&r.list());
            a.pend = Some(Pend { key, act, east, south, lvl });
        }
        a.last_act = r.u() as usize;
        a.frozen = r.k < r.b.len() && r.u() == 1;
        a
    }

    fn size_bytes(&self) -> usize {
        8 * (self.inb.len() + self.wr.len() + self.wu.len() + self.tau.len() + self.wh.len() + self.res.len() + self.theta_r.len() + self.p_r.len() + self.theta.len() + self.p.len() + 2 * NF)
            + self.looks.len() * (16 + (NA + 1) * 8 * (NM + 1))
            + NA * 8 * (NM + 1)
            + self.places.len() * 8 * (NM + 3 + NA * (NM + 1))
            + 8 * (NRD + 2 + NT + 8)
    }

    fn set_learning(&mut self, on: bool) {
        self.learning = on;
    }

    /// From now on the read-outs, their fit spreads, the running scales and rates, the spread of worth and the look
    /// memory stay as they are; the reservoir and the place memory go on (the place memory stops too in `agentb-fp`).
    fn freeze_learning(&mut self) {
        self.frozen = true;
    }

    /// For each option of the last decision: its score and the parts it is the sum of (`WHY_NAMES`), `hk` the kind of
    /// hope it carried (0 none, 1 a look never met, 2 an act never made on it, 3 a place never tried), the trials in its
    /// pair's record, and its source (3 the pair has a record in memory, 2 the read-outs have learned, 1 an inborn prior,
    /// 0 nothing). Walks to places are not options of the decision; so the entry of the first option also carries `bw`,
    /// the best walk's score, and when a walk was chosen its parts as `cw_` and the name.
    fn explain(&self) -> Vec<OptionWhy> {
        let mut out = vec![];
        let mut bw: Option<&Why> = None;
        for y in self.why.iter() {
            if y.opt == usize::MAX && bw.map_or(true, |b| y.total > b.total) {
                bw = Some(y);
            }
        }
        for y in self.why.iter() {
            if y.opt == usize::MAX {
                continue;
            }
            let mut terms: Vec<(String, f64)> = WHY_NAMES.iter().zip(y.t.iter()).map(|(n, v)| (n.to_string(), *v)).collect();
            terms.push(("hk".to_string(), y.hope as f64));
            if y.has_rec {
                // what the pair's record says the act does to the reserve, water and damage readings (as the remedy
                // reads it), the read-out's prediction of the same, and the record's plain mean change of water
                for (k, nm) in ["r", "w", "d"].iter().enumerate() {
                    terms.push((format!("own_{}", nm), y.own[k]));
                }
                for (k, nm) in ["r", "w", "d"].iter().enumerate() {
                    terms.push((format!("ro_{}", nm), y.ro[k]));
                }
                terms.push(("recm_w".to_string(), y.recm_w));
            }
            if out.is_empty() {
                if let Some(b) = bw {
                    terms.push(("bw".to_string(), b.total));
                }
                if let Some(ch) = self.why.get(self.why_chosen).filter(|ch| ch.opt == usize::MAX) {
                    terms.push(("cw_total".to_string(), ch.total));
                    for (n, v) in WHY_NAMES.iter().zip(ch.t.iter()) {
                        terms.push((format!("cw_{}", n), *v));
                    }
                    terms.push(("cw_hk".to_string(), ch.hope as f64));
                    terms.push(("cw_trials".to_string(), ch.n));
                }
                // remembered water: places where the water reading fell, how many, and the nearest in blocks
                let (mut nw, mut dw) = (0.0, -1.0);
                for pl in self.places.iter() {
                    if pl.2.m[M_FALL + 1] > 0.0 {
                        nw += 1.0;
                        let (dx, dy) = (pl.0 - self.why_pos.0, pl.1 - self.why_pos.1);
                        let dd = (dx * dx + dy * dy).sqrt();
                        if dw < 0.0 || dd < dw {
                            dw = dd;
                        }
                    }
                }
                terms.push(("wplaces".to_string(), nw));
                terms.push(("wnear".to_string(), dw));
                if self.keep {
                    // the arm's rule at this decision: 0 did not apply, 1 fired, 2 applied with no move on offered
                    terms.push(("ovr".to_string(), self.ovr as f64));
                }
            }
            out.push(OptionWhy { option: y.opt, total: y.total, terms, trials: y.n as u32, source: y.source });
        }
        out
    }

    fn inborn(&self) -> Vec<f64> {
        self.inb.clone()
    }

    fn set_inborn(&mut self, list: &[f64]) {
        self.inb = list.to_vec();
    }
}

/// A diagnostic only (docs/research/27-agent-b-log.md, the measurements before remedy 1): the same brain under another
/// name, which prints one line a decision of what the brain itself sees and predicts. It changes nothing the brain does.
/// It is to be removed before the last hand-in.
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
        let ch = self.a.decide(s, last, d, meter);
        let a = &self.a;
        let wi = s.things.len().wrapping_sub(1);
        let wat = s.things.last().and_then(|t| t.row.as_ref()).filter(|r| r[9] == 1.0 && r[5] == 1.0).map_or(-1.0, |r| r[1]);
        let (act, drink) = match ch.which {
            Which::GoTo(..) => (ACT_GOTO, false),
            Which::Option(oi) => {
                // act 7 is take in (contract 2)
                let o = &s.options[oi];
                (o.act as usize, wat >= 0.0 && o.act == 7 && o.target == Some(wi))
            }
        };
        let (mut pr, mut pc) = (0.0, 0.0);
        for i in 0..NF {
            pr += a.theta_r[i] * a.prev_phi[i];
            pc += a.theta[i] * a.prev_phi[i];
        }
        let rate = a.rate_num[0] / (a.rate_den + G);
        let o = last.map_or(String::from("- - - - - -"), |o| format!("{} {:.1} {:.4} {:.6} {:.5} {}", o.minutes, o.energy_in, o.water_in, o.need_change[0], o.need_change[1], o.cut_short));
        eprintln!("SEE {:x} {:.5} {:.4} {:.4} {} {} {} | {} | {:.6} {:.6} {:.8}", a.wr[0].to_bits(), s.needs[0], s.needs[1], s.needs[2], wat, act, drink as u8, o, pr, pc, rate);
        // when thirsty: what the memory expects of water from a take-in of the water row and from the best remembered
        // place, against what the read-outs predict, and where each ranks
        if s.needs[1] > 0.5 {
            let mut m0 = Meter { n: 0 };
            let cands = a.candidates(s, &mut m0);
            let w = a.slopes(&s.needs);
            let mut worth = vec![0.0; cands.len()];
            let mut predw = vec![(0.0, 0.0); cands.len()];
            for (c, cd) in cands.iter().enumerate() {
                for k in 0..NK {
                    let (mut q, mut qa) = (0.0, 0.0);
                    for i in 0..NF {
                        q += a.theta_r[k * NF + i] * cd.phi[i];
                        qa += a.theta[k * NF + i] * cd.phi[i];
                    }
                    worth[c] += w[k] * (q + qa);
                    if k == 1 {
                        predw[c] = (q, qa);
                    }
                }
            }
            let rank = |c: usize| worth.iter().filter(|&&x| x > worth[c]).count();
            let s1 = a.rms_d(1);
            let fall = |cd: &Cand, pooled: usize| cd.phi[X_MEM + pooled * NB + 1 + NT + 1] * s1;
            let mut ti = String::from("-");
            let mut gp = String::from("-");
            let mut best_good: Option<usize> = None;
            for (c, cd) in cands.iter().enumerate() {
                match cd.which {
                    Which::Option(oi) => {
                        if wat >= 0.0 && cd.act == 7 && s.options[oi].target == Some(wi) {
                            ti = format!("{:.4} {:.4} {:.5} {:.5} {:.5} {}", fall(cd, 0), fall(cd, 1), predw[c].0, predw[c].1, worth[c], rank(c));
                        }
                    }
                    Which::GoTo(..) => {
                        if c >= s.options.len() + NHEAD && best_good.map_or(true, |b| fall(cd, 1) > fall(&cands[b], 1)) {
                            best_good = Some(c);
                        }
                    }
                }
            }
            if let Some(c) = best_good {
                gp = format!("{:.4} {:.5} {:.5} {:.5} {}", fall(&cands[c], 1), predw[c].0, predw[c].1, worth[c], rank(c));
            }
            let chosen = worth.iter().cloned().fold(f64::MIN, f64::max);
            eprintln!("THR {:x} {:.4} {} {} {} | {} | {} | {:.5} {:.5}", a.wr[0].to_bits(), s.needs[1], wat, cands.len(), act, ti, gp, chosen, w[1]);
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
    fn rec(&mut self, r: &Rec) {
        self.f(r.n);
        for &x in r.m.iter() {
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
    fn rec(&mut self) -> Rec {
        let n = self.f();
        let mut m = [0.0; NM];
        for x in m.iter_mut() {
            *x = self.f();
        }
        Rec { n, m }
    }
}
