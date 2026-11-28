//! The learning network (mind `net`, docs/CANDIDATES.md section 37): the old mind (`mind.rs`) with its table of learned
//! beliefs replaced by a small network that learns in life. Everything else is the old mind's own code, run by
//! `mind::decide` and `mind::finish_act`; this file holds only the network, its store of pairs, its error means and
//! its three extra settings.
//!
//! The network is asked, for one option on offer: by how much will each of the seven needs change if I do this? The
//! old mind's belief is the expected change over time it reads when deciding (`eventual`), so the network learns the
//! same target the table learned there: what the act did plus the look-ahead (gamma x what the next act was believed
//! to bring). Belief = the four inborn entries (read from the creature's born picture, never changed) + the network.
//!
//! Only + - x / sqrt min max abs; no hash maps; draws only from the world seed (hidden weights) and the mind's seeded
//! draws (`boundary::Draws`, the store's replays).

use crate::boundary::{target_props, thing_props, Draws, Props, N_INNER};
use crate::mind::{act, Opt, NN};
use crate::rng::h4;
use crate::world::World;

/// The mind's name on the command line and in the act log.
pub const NAME: &str = "net";
/// Hidden units.
pub const NH: usize = 24;
/// The input row: 7 needs, 9 inner senses, the act as one place in 10, the part (length, mover, lined, holds
/// anything), the props of what it holds (10), the props of the target (10), a flag for no target, and a constant 1.
pub const NIN: usize = 52;
const I_NEEDS: usize = 0;
const I_INNER: usize = 7;
const I_ACT: usize = 16;
const I_PART: usize = 26;
const I_HOLDS: usize = 30;
const I_TARGET: usize = 40;
const I_NO_TARGET: usize = 50;
const I_BIAS: usize = 51;
/// Marked constants (section 37): the store and the pairs relearned at each decision.
pub const STORE: usize = 256;
pub const REPLAY: usize = 4;
/// Builder's choices (marked constants): the even spread of the hidden weights' first draws (-S..S), the rate of the
/// per-act running mean of the error, and its value at birth (1, so a newborn's bonus is curiosity x scale, as the
/// newborn table's curiosity / 1^2).
pub const HIDDEN_SCALE: f64 = 0.5;
pub const ERR_RATE: f64 = 0.1;
pub const ERR_START: f64 = 1.0;
/// The purpose number of the hidden weights' draws (a hash only).
const HIDDEN_PURPOSE: u64 = 0x4E37_0037;

/// The three settings `net` inherits after the 33 of the table mind: learning step, share of the step given to repeated
/// pairs, scale of the error bonus.
pub const N_EXTRA: usize = 3;
pub const X_STEP: usize = 0;
pub const X_SHARE: usize = 1;
pub const X_BONUS: usize = 2;
pub const EXTRA_NAMES: [&str; N_EXTRA] = ["net_step", "net_replay_share", "net_bonus_scale"];
pub const EXTRA_DEFAULT: [f64; N_EXTRA] = [0.05, 1.0, 1.0];
/// Builder's choice: each extra setting held inside these when read from a genome.
const EXTRA_RANGE: [(f64, f64); N_EXTRA] = [(1e-9, 1.0), (0.0, 10.0), (0.0, 1e9)];

pub type Row = [f64; NIN];

pub fn extra_from_slice(g: &[f64]) -> [f64; N_EXTRA] {
    assert_eq!(g.len(), N_EXTRA);
    let mut v = [0.0; N_EXTRA];
    for i in 0..N_EXTRA {
        let x = if g[i].is_finite() { g[i] } else { EXTRA_DEFAULT[i] };
        v[i] = x.max(EXTRA_RANGE[i].0).min(EXTRA_RANGE[i].1);
    }
    v
}

static EXTRA: std::sync::OnceLock<[f64; N_EXTRA]> = std::sync::OnceLock::new();
thread_local! {
    static THREAD_EXTRA: std::cell::RefCell<Option<[f64; N_EXTRA]>> = std::cell::RefCell::new(None);
    /// On while this thread makes worlds whose creatures (made by `add_creature`) have the net mind (`evolve`, the
    /// test situations).
    static THREAD_NET: std::cell::Cell<bool> = std::cell::Cell::new(false);
}

/// `--genome FILE` with `--mind net`: 36 numbers, the 33 table settings then the three above.
pub fn set_genome(w: Vec<f64>) -> Result<(), String> {
    let n = crate::mind::N_TUNE + N_EXTRA;
    if w.len() != n {
        return Err(format!("a net genome has {} numbers; got {}", n, w.len()));
    }
    crate::mind::set_genome(w[..crate::mind::N_TUNE].to_vec())?;
    EXTRA.set(extra_from_slice(&w[crate::mind::N_TUNE..])).map_err(|_| "the net genome is already set".to_string())
}

/// For `evolve`: the 36 settings of every world made on this thread from now on (none: back to the run's own).
pub fn set_thread_genome(g: Option<&[f64]>) {
    crate::mind::set_thread_genome(g.map(|g| &g[..crate::mind::N_TUNE]));
    THREAD_EXTRA.with(|c| *c.borrow_mut() = g.map(|g| extra_from_slice(&g[crate::mind::N_TUNE..])));
}

/// The extra settings a new world gets: this thread's (evolve), else the run's genome, else the defaults.
pub fn extra_for() -> [f64; N_EXTRA] {
    if let Some(t) = THREAD_EXTRA.with(|c| *c.borrow()) {
        return t;
    }
    EXTRA.get().copied().unwrap_or(EXTRA_DEFAULT)
}

pub fn set_thread_net(on: bool) {
    THREAD_NET.with(|c| c.set(on));
}
pub fn thread_net() -> bool {
    THREAD_NET.with(|c| c.get())
}

/// Run `f` with this thread's creatures made as `net` when `on` (the flag is put back afterwards).
pub fn with_net<T>(on: bool, f: impl FnOnce() -> T) -> T {
    let was = thread_net();
    set_thread_net(on || was);
    let r = f();
    set_thread_net(was);
    r
}

/// The 36 default settings.
pub fn default_vec() -> Vec<f64> {
    let mut v = crate::mind::Tune::default_vec();
    v.extend_from_slice(&EXTRA_DEFAULT);
    v
}

// ---------- the input row ----------

/// Builder's choice: each prop scaled to roughly -1..1. Length over own trunk x / (1 + x); distance and offsets in cells
/// / 12 (the day sense range); height above reach in metres / 3, held to -1..1; still as it is; colour and smell
/// numbers / 16; hardness h / (1 + h) when touched, -1 when not; wet as it is.
fn scaled(p: &Props) -> [f64; 10] {
    let h = if p[8] < 0.0 { -1.0 } else { p[8] / (1.0 + p[8]) };
    [p[0] / (1.0 + p[0].abs()), p[1] / 12.0, p[2] / 12.0, p[3] / 12.0, (p[4] / 3.0).max(-1.0).min(1.0), p[5], p[6] / 16.0, p[7] / 16.0, h, p[9]]
}

/// The row for one option. `inner` is `boundary::inner` for this creature now. As the old mind's keys read them:
/// taking in is done with an emptied part, so what the part holds is left out; an option with no part reads the
/// first thing held by any part.
pub fn row(w: &World, ci: usize, o: &Opt, g: &[f64; NN], inner: &[f64; N_INNER]) -> Row {
    let c = &w.creatures[ci];
    let mut r = [0.0; NIN];
    for k in 0..NN {
        r[I_NEEDS + k] = g[k];
    }
    // inner senses as they come, but the own place (8 m blocks from birth) / 12, the big pen's width in blocks
    for i in 0..N_INNER {
        r[I_INNER + i] = if i >= 7 { inner[i] / 12.0 } else { inner[i] };
    }
    r[I_ACT + (o.act as usize).min(9)] = 1.0;
    if o.part != 255 {
        let pt = &c.parts[o.part as usize];
        // part lengths run 0.10 to 0.40 m
        r[I_PART] = pt.len / 0.4;
        r[I_PART + 1] = pt.mover;
        r[I_PART + 2] = if pt.lined { 1.0 } else { 0.0 };
    }
    let held = if o.act == act::TAKEIN {
        None
    } else if o.part != 255 {
        c.held[o.part as usize]
    } else {
        c.held.iter().flatten().next().copied()
    };
    if let Some(id) = held {
        r[I_PART + 3] = 1.0;
        let p = scaled(&thing_props(w, ci, id, true));
        r[I_HOLDS..I_HOLDS + 10].copy_from_slice(&p);
    }
    match target_props(w, ci, o.target) {
        Some(p) => r[I_TARGET..I_TARGET + 10].copy_from_slice(&scaled(&p)),
        None => r[I_NO_TARGET] = 1.0,
    }
    r[I_BIAS] = 1.0;
    r
}

// ---------- the network ----------

#[derive(Clone)]
pub struct Pair {
    pub row: Row,
    /// what the inborn entries believed of this row
    pub inborn: [f64; NN],
    /// what was learned toward: what the act did plus the look-ahead
    pub target: [f64; NN],
    /// what the act did
    pub actual: [f64; NN],
    /// the act eased all there was to ease of this need (the old mind's rule: an act cannot show that it fails to ease
    /// a need that is not there)
    pub at_room: [bool; NN],
}

pub struct Net {
    /// hidden weights, NH rows of NIN (the last input is the constant 1)
    pub w1: Vec<f64>,
    /// output weights, NN rows of NH + 1 (the last is the bias)
    pub w2: Vec<f64>,
    pub store: Vec<Pair>,
    /// where the next pair goes once the store is full
    pub next: usize,
    /// per act, the running mean of how wrong the guesses were (the sum over the needs of |belief - target|)
    pub err: [f64; 10],
}

impl Net {
    /// A newborn: hidden weights from the world seed (the same for every animal of a run), output weights 0.
    pub fn new(world_seed: u64) -> Net {
        let mut w1 = vec![0.0; NH * NIN];
        for (i, v) in w1.iter_mut().enumerate() {
            let f = (h4(world_seed, i as u64, 0, HIDDEN_PURPOSE) >> 11) as f64 / (1u64 << 53) as f64;
            *v = HIDDEN_SCALE * (2.0 * f - 1.0);
        }
        Net { w1, w2: vec![0.0; NN * (NH + 1)], store: Vec::with_capacity(STORE), next: 0, err: [ERR_START; 10] }
    }

    fn forward(&self, x: &Row, z: &mut [f64; NH], a: &mut [f64; NH]) -> [f64; NN] {
        for j in 0..NH {
            let wj = &self.w1[j * NIN..(j + 1) * NIN];
            let mut s = 0.0;
            for i in 0..NIN {
                s += wj[i] * x[i];
            }
            z[j] = s;
            a[j] = s / (1.0 + s.abs());
        }
        let mut out = [0.0; NN];
        for k in 0..NN {
            let wk = &self.w2[k * (NH + 1)..(k + 1) * (NH + 1)];
            let mut s = wk[NH];
            for j in 0..NH {
                s += wk[j] * a[j];
            }
            out[k] = s;
        }
        out
    }

    /// What the network adds to the inborn belief for this row.
    pub fn ask(&self, x: &Row) -> [f64; NN] {
        let (mut z, mut a) = ([0.0; NH], [0.0; NH]);
        self.forward(x, &mut z, &mut a)
    }

    /// One step down the slope of half the squared error of (inborn + output) against `target`, over the needs
    /// `used(k, belief_k)` keeps. Returns the sum over the kept needs of |belief - target| before the step.
    fn step(&mut self, x: &Row, inborn: &[f64; NN], target: &[f64; NN], used: &dyn Fn(usize, f64) -> bool, lr: f64) -> f64 {
        let (mut z, mut a) = ([0.0; NH], [0.0; NH]);
        let out = self.forward(x, &mut z, &mut a);
        let mut e = [0.0; NN];
        let mut abs = 0.0;
        for k in 0..NN {
            let belief = inborn[k] + out[k];
            if used(k, belief) {
                e[k] = belief - target[k];
                abs += e[k].abs();
            }
        }
        // the slope at each hidden unit, through the output weights before they move; the slope of a is 1 / (1 + |z|)^2
        let mut delta = [0.0; NH];
        for j in 0..NH {
            let mut d = 0.0;
            for k in 0..NN {
                d += e[k] * self.w2[k * (NH + 1) + j];
            }
            let q = 1.0 + z[j].abs();
            delta[j] = d / (q * q);
        }
        for k in 0..NN {
            if e[k] == 0.0 {
                continue;
            }
            let wk = &mut self.w2[k * (NH + 1)..(k + 1) * (NH + 1)];
            let g = lr * e[k];
            for j in 0..NH {
                wk[j] -= g * a[j];
            }
            wk[NH] -= g;
        }
        for j in 0..NH {
            if delta[j] == 0.0 {
                continue;
            }
            let wj = &mut self.w1[j * NIN..(j + 1) * NIN];
            let g = lr * delta[j];
            for i in 0..NIN {
                wj[i] -= g * x[i];
            }
        }
        abs
    }

    /// The old mind's room rule, as the table applied it per need: when the act eased all there was to ease and the
    /// belief expects more ease than that, that need is not learned from.
    fn room_rule(p: &Pair) -> impl Fn(usize, f64) -> bool + '_ {
        move |k: usize, belief: f64| !(p.at_room[k] && belief < p.actual[k])
    }

    /// After an own act: one step, the act's error mean moves, and the pair goes into the store.
    pub fn learn_own(&mut self, a: u8, p: Pair, lr: f64) {
        let abs = self.step(&p.row, &p.inborn, &p.target, &Net::room_rule(&p), lr);
        let ai = (a as usize).min(9);
        self.err[ai] += ERR_RATE * (abs - self.err[ai]);
        if self.store.len() < STORE {
            self.store.push(p);
        } else {
            self.store[self.next] = p;
            self.next = (self.next + 1) % STORE;
        }
    }

    /// At each decision: REPLAY pairs from the store, picked by the mind's seeded draws, learned again.
    pub fn replay(&mut self, d: &Draws, lr: f64) {
        let n = self.store.len();
        if n == 0 {
            return;
        }
        for r in 0..REPLAY {
            let p = self.store[d.below(r as u64, n)].clone();
            self.step(&p.row, &p.inborn, &p.target, &Net::room_rule(&p), lr);
        }
    }

    /// What another animal was seen to do, learned the same way (every need; the table's watching had no room rule).
    pub fn watch(&mut self, x: &Row, inborn: &[f64; NN], target: &[f64; NN], lr: f64) {
        self.step(x, inborn, target, &|_, _| true, lr);
    }

    pub fn hash_into(&self, u: &mut dyn FnMut(u64)) {
        for v in self.w1.iter().chain(self.w2.iter()).chain(self.err.iter()) {
            u(v.to_bits());
        }
        u(self.store.len() as u64);
        u(self.next as u64);
        for p in self.store.iter() {
            for v in p.row.iter().chain(p.inborn.iter()).chain(p.target.iter()).chain(p.actual.iter()) {
                u(v.to_bits());
            }
            for b in p.at_room.iter() {
                u(*b as u64);
            }
        }
    }

    /// The whole state: weights, the store, the ten error means.
    pub fn save(&self) -> Vec<u8> {
        let mut v = vec![NAME.len() as u8];
        v.extend_from_slice(NAME.as_bytes());
        let f = |x: f64, v: &mut Vec<u8>| v.extend_from_slice(&x.to_bits().to_le_bytes());
        for &x in self.w1.iter().chain(self.w2.iter()).chain(self.err.iter()) {
            f(x, &mut v);
        }
        v.extend_from_slice(&(self.store.len() as u64).to_le_bytes());
        v.extend_from_slice(&(self.next as u64).to_le_bytes());
        for p in self.store.iter() {
            for &x in p.row.iter().chain(p.inborn.iter()).chain(p.target.iter()).chain(p.actual.iter()) {
                f(x, &mut v);
            }
            for &b in p.at_room.iter() {
                v.push(b as u8);
            }
        }
        v
    }

    pub fn load(bytes: &[u8]) -> Net {
        let h = 1 + NAME.len();
        assert!(bytes.len() >= h && &bytes[1..h] == NAME.as_bytes(), "saved bytes are not a net mind");
        let mut i = h;
        let u = |i: &mut usize| -> u64 {
            let mut a = [0u8; 8];
            a.copy_from_slice(&bytes[*i..*i + 8]);
            *i += 8;
            u64::from_le_bytes(a)
        };
        let mut w1 = vec![0.0; NH * NIN];
        for x in w1.iter_mut() {
            *x = f64::from_bits(u(&mut i));
        }
        let mut w2 = vec![0.0; NN * (NH + 1)];
        for x in w2.iter_mut() {
            *x = f64::from_bits(u(&mut i));
        }
        let mut err = [0.0; 10];
        for x in err.iter_mut() {
            *x = f64::from_bits(u(&mut i));
        }
        let n = u(&mut i) as usize;
        let next = u(&mut i) as usize;
        let mut store = Vec::with_capacity(STORE);
        for _ in 0..n {
            let mut p = Pair { row: [0.0; NIN], inborn: [0.0; NN], target: [0.0; NN], actual: [0.0; NN], at_room: [false; NN] };
            for x in p.row.iter_mut().chain(p.inborn.iter_mut()).chain(p.target.iter_mut()).chain(p.actual.iter_mut()) {
                *x = f64::from_bits(u(&mut i));
            }
            for b in p.at_room.iter_mut() {
                *b = bytes[i] != 0;
                i += 1;
            }
            store.push(p);
        }
        Net { w1, w2, store, next, err }
    }
}
