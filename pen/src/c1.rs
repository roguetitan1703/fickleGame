//! Candidate C1, need columns (docs/CANDIDATES.md section 4), on the shared kit (kit.rs). For every key a row of 7
//! numbers W[key][n], its share of the expected relief of need n; Q[n](option) is the sum over the option's keys.
//! Worth = sum of w[n] Q[n] + newness + 0.02 for the same act on the same target. Learning is Sarsa with traces on
//! the act actually taken. Three names: `c1`; `c1-replay` (after each rest act it relearns 20 remembered acts);
//! `c1-one` (one number per key, learning from sum of w[n] relief[n] as weighed when the act was done).

use crate::boundary::*;
use crate::kit::*;
use crate::mind::act;
use std::collections::BTreeMap;

/// [tune] the bonus for the same act on the same target as the last one.
const SAME: f64 = 0.02;
/// [tune] one decision in this many picks evenly among the options.
const EXPLORE_EVERY: usize = 50;
/// [tune] g = DISCOUNT multiplied by itself once per minute of the act.
const DISCOUNT: f64 = 0.998;
/// [tune] traces fall by g times this after each act.
const TRACE_FALL: f64 = 0.8;
/// [tune] the learning rate.
const RATE: f64 = 0.1;
/// Only this many keys with the freshest traces are kept.
const TRACES_KEPT: usize = 64;
/// Starting values: an approach starts at this share of the take-in's worth; a go-to key at this share of its
/// place's strength.
const APPROACH_SHARE: f64 = 0.9;
const GOTO_SHARE: f64 = 0.5;
/// c1-replay: after each rest act it relearns this many remembered acts, drawn from its last REPLAY_KEEP.
const REPLAYS: usize = 20;
const REPLAY_KEEP: usize = 500;

#[derive(Clone, Copy, PartialEq)]
pub enum Variant {
    Full,
    Replay,
    One,
}

impl Variant {
    fn name(self) -> &'static str {
        match self {
            Variant::Full => "c1",
            Variant::Replay => "c1-replay",
            Variant::One => "c1-one",
        }
    }
    /// numbers per key
    fn cols(self) -> usize {
        if self == Variant::One {
            1
        } else {
            NN
        }
    }
}

/// The act just done, as the mind keeps it until the next decision.
#[derive(Clone)]
struct Done {
    act: u8,
    keys: Vec<Key>,
    /// the weights when it was chosen (c1-one learns from sum of w[n] relief[n] weighed then)
    w: [f64; NN],
}

/// One remembered act for replay: the keys of the option done, its relief, its g, and the keys of the option chosen
/// next.
#[derive(Clone)]
struct Memo {
    done: Vec<Key>,
    relief: [f64; NN],
    g: f64,
    next: Vec<Key>,
}

/// A trace: key, value, and the decision at which it last gained.
#[derive(Clone, Copy)]
struct Trace {
    key: Key,
    e: f64,
    stamp: u64,
}

pub struct C1 {
    v: Variant,
    kit: Kit,
    /// W[key]; c1-one uses column 0 only
    rows: BTreeMap<Key, [f64; NN]>,
    traces: Vec<Trace>,
    done: Option<Done>,
    /// decisions made (stream numbers of the draws, and trace stamps)
    count: u64,
    /// c1-replay: the last 500 acts, oldest first
    memos: Vec<Memo>,
}

impl C1 {
    pub fn new(v: Variant) -> C1 {
        C1 { v, kit: Kit::new(), rows: BTreeMap::new(), traces: vec![], done: None, count: 0, memos: vec![] }
    }

    /// Q[n] of an option's keys (rows absent read 0).
    fn q(&self, keys: &[Key], meter: &mut Meter) -> [f64; NN] {
        let cols = self.v.cols();
        let mut q = [0.0; NN];
        for k in keys {
            meter.add(1);
            if let Some(r) = self.rows.get(k) {
                for n in 0..cols {
                    q[n] += r[n];
                }
                meter.add(cols as u64);
            }
        }
        q
    }

    /// Starting values from the inborn links, for keys of form 2 of a take-in or an approach and for go-to keys, the
    /// first time they are met. All other keys start at 0 (a row is made when first taught).
    fn meet(&mut self, o: &KOpt, w: &[f64; NN], meter: &mut Meter) {
        let k = match o.main_key() {
            Some(k) => k,
            None => return,
        };
        meter.add(1);
        if self.rows.contains_key(&k) {
            return;
        }
        let mut row = [0.0; NN];
        match k {
            Key::Sign(a, _) if a == act::TAKEIN || a == act::APPROACH => {
                let share = if a == act::TAKEIN { 1.0 } else { APPROACH_SHARE };
                let of = self.kit.offer_of(o, meter);
                for n in 0..NN {
                    row[n] = share * of[n];
                }
            }
            Key::GoTo(n) => row[n as usize] = GOTO_SHARE * o.goto_strength,
            _ => return,
        }
        if self.v == Variant::One {
            // one number: the starting row weighed by the weights when it is met
            let mut x = 0.0;
            for n in 0..NN {
                x += w[n] * row[n];
            }
            meter.add(NN as u64);
            row = [0.0; NN];
            row[0] = x;
        }
        self.rows.insert(k, row);
    }

    /// Move every key in `moved` (key, trace) by RATE d[n] trace.
    fn step(&mut self, moved: &[(Key, f64)], d: &[f64; NN], meter: &mut Meter) {
        let cols = self.v.cols();
        for &(k, e) in moved {
            let r = self.rows.entry(k).or_insert([0.0; NN]);
            for n in 0..cols {
                r[n] += RATE * d[n] * e;
            }
            meter.add(1 + cols as u64);
        }
    }

    /// d[n] = relief[n] + g Q[n](next) - Q[n](done); c1-one uses the single amount sum of w[n] relief[n].
    fn delta(&self, done: &[Key], relief: &[f64; NN], w_done: &[f64; NN], g: f64, next: &[Key], meter: &mut Meter) -> [f64; NN] {
        let qn = self.q(next, meter);
        let qd = self.q(done, meter);
        let mut d = [0.0; NN];
        if self.v == Variant::One {
            let mut b = 0.0;
            for n in 0..NN {
                b += w_done[n] * relief[n];
            }
            meter.add(NN as u64 + 1);
            d[0] = b + g * qn[0] - qd[0];
        } else {
            for n in 0..NN {
                d[n] = relief[n] + g * qn[n] - qd[n];
            }
            meter.add(NN as u64);
        }
        d
    }

    /// Sarsa with traces, from the act just done to the option chosen next.
    fn learn(&mut self, done: &Done, o: &Outcome, next: &[Key], d: &Draws, meter: &mut Meter) {
        let relief = relief(o);
        let g = pow_steps(DISCOUNT, o.minutes);
        let delta = self.delta(&done.keys, &relief, &done.w, g, next, meter);
        // traces: all fall by g 0.8, then each key of the option just done gains 1 / (number of its keys)
        let fall = g * TRACE_FALL;
        for t in self.traces.iter_mut() {
            t.e *= fall;
        }
        meter.add(self.traces.len() as u64);
        let gain = 1.0 / done.keys.len() as f64;
        for &k in done.keys.iter() {
            meter.add(1);
            match self.traces.iter_mut().find(|t| t.key == k) {
                Some(t) => {
                    t.e += gain;
                    t.stamp = self.count;
                }
                None => self.traces.push(Trace { key: k, e: gain, stamp: self.count }),
            }
        }
        if self.traces.len() > TRACES_KEPT {
            // the freshest: last gained latest, then the larger trace, then key order
            self.traces.sort_by(|a, b| b.stamp.cmp(&a.stamp).then(b.e.partial_cmp(&a.e).unwrap()).then(a.key.cmp(&b.key)));
            self.traces.truncate(TRACES_KEPT);
        }
        let moved: Vec<(Key, f64)> = self.traces.iter().map(|t| (t.key, t.e)).collect();
        self.step(&moved, &delta, meter);
        if self.v == Variant::Replay {
            self.memos.push(Memo { done: done.keys.clone(), relief, g, next: next.to_vec() });
            if self.memos.len() > REPLAY_KEEP {
                self.memos.remove(0);
            }
            if done.act == act::REST {
                // relearn 20 remembered acts, drawn from the last 500, with the same rule and no traces: each key of
                // the remembered option moves by its share 1 / (number of its keys)
                for i in 0..REPLAYS {
                    let m = self.memos[d.below(self.count * 64 + 8 + i as u64, self.memos.len())].clone();
                    let delta = self.delta(&m.done, &m.relief, &done.w, m.g, &m.next, meter);
                    let share = 1.0 / m.done.len() as f64;
                    let moved: Vec<(Key, f64)> = m.done.iter().map(|&k| (k, share)).collect();
                    self.step(&moved, &delta, meter);
                }
            }
        }
    }
}

impl Mind for C1 {
    fn name(&self) -> &'static str {
        self.v.name()
    }

    fn decide(&mut self, s: &Senses, last: Option<&Outcome>, d: &Draws, meter: &mut Meter) -> Choice {
        let opts = self.kit.begin(s, last, meter);
        let w = weights(&s.needs, meter);
        for o in opts.iter() {
            self.meet(o, &w, meter);
        }
        // worth of each option, and its parts
        let mut worths = Vec::with_capacity(opts.len());
        let mut per: Vec<([f64; NN], f64, f64, f64)> = Vec::with_capacity(opts.len());
        for o in opts.iter() {
            let q = self.q(&o.keys, meter);
            let mut pn = [0.0; NN];
            let mut v = 0.0;
            if self.v == Variant::One {
                v = q[0];
            } else {
                for n in 0..NN {
                    pn[n] = w[n] * q[n];
                    v += pn[n];
                }
                meter.add(NN as u64);
            }
            let nw = self.kit.newness(o, meter);
            let b = if self.kit.same_as_last(o) { SAME } else { 0.0 };
            worths.push(v + nw + b);
            per.push((pn, v, nw, b));
        }
        let base = self.count * 64;
        let pick = if d.below(base, EXPLORE_EVERY) == 0 { d.below(base + 1, opts.len()) } else { pick_best(&worths, d, base + 2, meter) };
        let chosen = &opts[pick];
        // learn from the act just done, now that the option chosen next is known
        if let (Some(o), Some(done)) = (last, self.done.take()) {
            self.learn(&done, o, &chosen.keys, d, meter);
        }
        // the cause: the need with the largest share; the value counts as inborn while its option's key has never
        // been chosen (it is still the starting value from the inborn links), else as learned
        let (mut pn, v, nw, b) = per[pick];
        if self.v == Variant::One {
            // one number holds no shares by need: the need weighing most now is named
            let mut big = 0;
            for n in 1..NN {
                if w[n] > w[big] {
                    big = n;
                }
            }
            pn = [0.0; NN];
            pn[big] = 1.0;
        }
        let fresh = chosen.main_key().map_or(false, |k| self.kit.times(&k) == 0);
        let parts = if fresh { Parts { inborn: v, learned: 0.0, newness: nw, carrying: b } } else { Parts { inborn: 0.0, learned: v, newness: nw, carrying: b } };
        let c = cause(&pn, parts, worths[pick]);
        self.kit.chose(s, chosen);
        self.done = Some(Done { act: chosen.act, keys: chosen.keys.clone(), w });
        self.count += 1;
        Choice { which: chosen.which, cause: c }
    }

    fn save(&self) -> Vec<u8> {
        let mut v = header(self.v.name());
        let cols = self.v.cols();
        put_u64(&mut v, self.count);
        self.kit.save_into(&mut v);
        put_u32(&mut v, self.rows.len() as u32);
        for (k, r) in self.rows.iter() {
            put_key(&mut v, k);
            for n in 0..cols {
                put_f64(&mut v, r[n]);
            }
        }
        put_u8(&mut v, self.traces.len() as u8);
        for t in self.traces.iter() {
            put_key(&mut v, &t.key);
            put_f64(&mut v, t.e);
            put_u64(&mut v, t.stamp);
        }
        match &self.done {
            Some(dn) => {
                put_u8(&mut v, 1);
                put_u8(&mut v, dn.act);
                put_u8(&mut v, dn.keys.len() as u8);
                for k in dn.keys.iter() {
                    put_key(&mut v, k);
                }
                for x in dn.w.iter() {
                    put_f64(&mut v, *x);
                }
            }
            None => put_u8(&mut v, 0),
        }
        put_u32(&mut v, self.memos.len() as u32);
        for m in self.memos.iter() {
            put_u8(&mut v, m.done.len() as u8);
            for k in m.done.iter() {
                put_key(&mut v, k);
            }
            for x in m.relief.iter() {
                put_f64(&mut v, *x);
            }
            put_f64(&mut v, m.g);
            put_u8(&mut v, m.next.len() as u8);
            for k in m.next.iter() {
                put_key(&mut v, k);
            }
        }
        v
    }

    fn load(bytes: &[u8]) -> Self {
        // the variant is the name the saved bytes begin with
        let n = bytes[0] as usize;
        let v = match &bytes[1..1 + n] {
            b"c1" => Variant::Full,
            b"c1-replay" => Variant::Replay,
            b"c1-one" => Variant::One,
            _ => panic!("saved bytes are not of a C1 mind"),
        };
        load(v, bytes)
    }

    fn size_bytes(&self) -> usize {
        self.save().len()
    }
}

/// A C1 mind from what `save` gave.
pub fn load(v: Variant, bytes: &[u8]) -> C1 {
    let mut r = Reader::new(body_of(v.name(), bytes));
    let cols = v.cols();
    let count = r.u64();
    let kit = Kit::load_from(&mut r);
    let nr = r.u32();
    let mut rows = BTreeMap::new();
    for _ in 0..nr {
        let k = r.key();
        let mut row = [0.0; NN];
        for n in 0..cols {
            row[n] = r.f64();
        }
        rows.insert(k, row);
    }
    let nt = r.u8();
    let mut traces = Vec::with_capacity(nt as usize);
    for _ in 0..nt {
        let key = r.key();
        let e = r.f64();
        let stamp = r.u64();
        traces.push(Trace { key, e, stamp });
    }
    let done = if r.u8() == 1 {
        let act = r.u8();
        let nk = r.u8();
        let keys = (0..nk).map(|_| r.key()).collect();
        let mut w = [0.0; NN];
        for x in w.iter_mut() {
            *x = r.f64();
        }
        Some(Done { act, keys, w })
    } else {
        None
    };
    let nm = r.u32();
    let mut memos = Vec::with_capacity(nm as usize);
    for _ in 0..nm {
        let nd = r.u8();
        let done: Vec<Key> = (0..nd).map(|_| r.key()).collect();
        let mut relief = [0.0; NN];
        for x in relief.iter_mut() {
            *x = r.f64();
        }
        let g = r.f64();
        let nn = r.u8();
        let next: Vec<Key> = (0..nn).map(|_| r.key()).collect();
        memos.push(Memo { done, relief, g, next });
    }
    C1 { v, kit, rows, traces, done, count, memos }
}
