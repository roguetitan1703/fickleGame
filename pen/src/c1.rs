//! Candidate C1, need columns (docs/CANDIDATES.md section 4, as revised after the first build), on the shared kit
//! (kit.rs). For every key a row of 7 numbers W[key][n], all starting at 0: what experience has added to the expected
//! relief of need n. What it is born expecting, B[n](option), is read live from the cue table and the places at every
//! use and never copied in. Q[n](option) = B[n](option) + the sum of W[key][n] over the option's keys.
//! Worth = sum of w[n] Q[n] + newness + 0.002 for the same act on the same target. Learning is Sarsa with traces on
//! the act actually taken, judged against rbar[n], the life's running mean of relief per minute. Three names: `c1`;
//! `c1-replay` (after each rest act it relearns 20 remembered acts); `c1-one` (one number per key, learning from
//! sum of w[n] relief[n] as weighed when the act was done).

use crate::boundary::*;
use crate::kit::*;
use crate::mind::act;
use std::collections::BTreeMap;

/// [tune] the bonus for the same act on the same target as the last one.
const SAME: f64 = 0.002;
/// [tune] one decision in this many picks evenly among the options.
const EXPLORE_EVERY: usize = 50;
/// [tune] g = DISCOUNT multiplied by itself once per minute of the act.
const DISCOUNT: f64 = 0.998;
/// [tune] traces fall by g times this after each act.
const TRACE_FALL: f64 = 0.8;
/// [tune] the learning rate.
const RATE: f64 = 0.1;
/// The rate of rbar, the running mean of relief per minute.
const RBAR_RATE: f64 = 0.01;
/// Only this many keys with the freshest traces are kept.
const TRACES_KEPT: usize = 64;
/// Born expectations: an approach is this share of the target's offer; a go-to this share of its place's strength.
const APPROACH_SHARE: f64 = 0.9;
const GOTO_SHARE: f64 = 0.5;
/// [tune] inborn link 5: move on is born expecting this much for energy and for water.
const MOVE_ON: f64 = 0.03;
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

/// What an option's born expectation is read from: its act, its target's sign and wetness, and for a go-to the need
/// its place serves and where that place is stored (places never move, so it is found again by where it is).
#[derive(Clone, Copy)]
struct Born {
    act: u8,
    sign: Option<Sign>,
    wet: bool,
    goto: Option<(usize, f64, f64)>,
}

impl Born {
    fn of(o: &KOpt) -> Born {
        Born { act: o.act, sign: o.sign, wet: o.wet, goto: o.goto_need.map(|n| (n, o.goto_at.0, o.goto_at.1)) }
    }
    fn save_into(&self, v: &mut Vec<u8>) {
        put_u8(v, self.act);
        put_opt_sign(v, self.sign);
        put_u8(v, self.wet as u8);
        match self.goto {
            Some((n, x, y)) => {
                put_u8(v, 1);
                put_u32(v, n as u32);
                put_f64(v, x);
                put_f64(v, y);
            }
            None => put_u8(v, 0),
        }
    }
    fn load_from(r: &mut Reader) -> Born {
        let act = r.u8();
        let sign = r.opt_sign();
        let wet = r.u8() == 1;
        let goto = if r.u8() == 1 {
            let n = r.u32() as usize;
            let x = r.f64();
            let y = r.f64();
            Some((n, x, y))
        } else {
            None
        };
        Born { act, sign, wet, goto }
    }
}

/// The act just done, as the mind keeps it until the next decision.
#[derive(Clone)]
struct Done {
    act: u8,
    keys: Vec<Key>,
    born: Born,
    /// the weights when it was chosen (c1-one learns from sum of w[n] relief[n] weighed then)
    w: [f64; NN],
}

/// One remembered act for replay: the option done, its relief, minutes and g, and the option chosen next.
#[derive(Clone)]
struct Memo {
    done: Vec<Key>,
    done_born: Born,
    relief: [f64; NN],
    minutes: i64,
    g: f64,
    next: Vec<Key>,
    next_born: Born,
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
    /// the running mean of relief per minute, per need; c1-one uses rbar[0] only, on sum of w[n] relief[n]
    rbar: [f64; NN],
    traces: Vec<Trace>,
    done: Option<Done>,
    /// decisions made (stream numbers of the draws, and trace stamps)
    count: u64,
    /// c1-replay: the last 500 acts, oldest first
    memos: Vec<Memo>,
}

impl C1 {
    pub fn new(v: Variant) -> C1 {
        C1 { v, kit: Kit::new(), rows: BTreeMap::new(), rbar: [0.0; NN], traces: vec![], done: None, count: 0, memos: vec![] }
    }

    /// The sum of W[key][n] over an option's keys (rows absent read 0).
    fn wsum(&self, keys: &[Key], meter: &mut Meter) -> [f64; NN] {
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

    /// B[n](option), read from the cue table and the places as they stand now: a take-in, the target's offer; an
    /// approach, 0.9 times that; a go-to, 0.5 times its place's strength for the place's need (0 if the place is gone);
    /// move on, 0.03 for energy and for water; otherwise 0.
    fn born(&self, b: &Born, meter: &mut Meter) -> [f64; NN] {
        let mut x = [0.0; NN];
        match b.act {
            act::TAKEIN | act::APPROACH => {
                if let Some(sg) = b.sign {
                    let share = if b.act == act::TAKEIN { 1.0 } else { APPROACH_SHARE };
                    let of = self.kit.offer(sg, b.wet, meter);
                    for n in 0..NN {
                        x[n] = share * of[n];
                    }
                    meter.add(NN as u64);
                }
            }
            act::GOTO => {
                if let Some((n, px, py)) = b.goto {
                    for p in self.kit.places[n].iter() {
                        meter.add(1);
                        if p.x == px && p.y == py {
                            x[n] = GOTO_SHARE * p.s;
                            break;
                        }
                    }
                }
            }
            act::MOVEON => {
                x[ENERGY] = MOVE_ON;
                x[WATER] = MOVE_ON;
            }
            _ => {}
        }
        x
    }

    /// Q of an option: c1 and c1-replay, B[n] + sum of W[key][n] per need; c1-one, in column 0, sum of w[n] B[n]
    /// (weighed by the weights now) + sum of W[key].
    fn q(&self, keys: &[Key], b: &Born, w: &[f64; NN], meter: &mut Meter) -> [f64; NN] {
        let bn = self.born(b, meter);
        let s = self.wsum(keys, meter);
        let mut q = [0.0; NN];
        if self.v == Variant::One {
            let mut x = 0.0;
            for n in 0..NN {
                x += w[n] * bn[n];
            }
            q[0] = x + s[0];
        } else {
            for n in 0..NN {
                q[n] = bn[n] + s[n];
            }
        }
        meter.add(NN as u64);
        q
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

    /// The amount learned from: relief per need; c1-one, in column 0, sum of w[n] relief[n] weighed when the act was
    /// done.
    fn amount(&self, relief: &[f64; NN], w_done: &[f64; NN], meter: &mut Meter) -> [f64; NN] {
        if self.v == Variant::One {
            let mut b = 0.0;
            for n in 0..NN {
                b += w_done[n] * relief[n];
            }
            meter.add(NN as u64);
            let mut a = [0.0; NN];
            a[0] = b;
            a
        } else {
            *relief
        }
    }

    /// d[n] = amount[n] - m rbar[n] + g Q[n](next) - Q[n](done), both Q with B as it stands now and the weights now.
    #[allow(clippy::too_many_arguments)]
    fn delta(&self, done: &[Key], done_b: &Born, amount: &[f64; NN], m: f64, g: f64, next: &[Key], next_b: &Born, w_now: &[f64; NN], meter: &mut Meter) -> [f64; NN] {
        let qn = self.q(next, next_b, w_now, meter);
        let qd = self.q(done, done_b, w_now, meter);
        let mut d = [0.0; NN];
        for n in 0..self.v.cols() {
            d[n] = amount[n] - m * self.rbar[n] + g * qn[n] - qd[n];
        }
        meter.add(self.v.cols() as u64);
        d
    }

    /// Sarsa with traces, from the act just done to the option chosen next; then rbar moves toward this act's relief
    /// per minute.
    fn learn(&mut self, done: &Done, o: &Outcome, next: &[Key], next_b: &Born, w_now: &[f64; NN], d: &Draws, meter: &mut Meter) {
        let relief = relief(o);
        let g = pow_steps(DISCOUNT, o.minutes);
        // an act takes at least one minute; the floor only keeps a division by zero out
        let m = o.minutes.max(1) as f64;
        let amount = self.amount(&relief, &done.w, meter);
        let delta = self.delta(&done.keys, &done.born, &amount, m, g, next, next_b, w_now, meter);
        for n in 0..self.v.cols() {
            self.rbar[n] += RBAR_RATE * (amount[n] / m - self.rbar[n]);
        }
        meter.add(self.v.cols() as u64);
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
            self.memos.push(Memo { done: done.keys.clone(), done_born: done.born, relief, minutes: o.minutes, g, next: next.to_vec(), next_born: *next_b });
            if self.memos.len() > REPLAY_KEEP {
                self.memos.remove(0);
            }
            if done.act == act::REST {
                // relearn 20 remembered acts, drawn from the last 500, with the same rule and no traces: each key of
                // the remembered option moves by its share 1 / (number of its keys). B is read as it stands now;
                // rbar, a mean over the life lived, is read but not moved by acts relived.
                for i in 0..REPLAYS {
                    let mm = self.memos[d.below(self.count * 64 + 8 + i as u64, self.memos.len())].clone();
                    let amount = self.amount(&mm.relief, &done.w, meter);
                    let delta = self.delta(&mm.done, &mm.done_born, &amount, mm.minutes.max(1) as f64, mm.g, &mm.next, &mm.next_born, w_now, meter);
                    let share = 1.0 / mm.done.len() as f64;
                    let moved: Vec<(Key, f64)> = mm.done.iter().map(|&k| (k, share)).collect();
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
        // worth of each option, and its parts: per-need shares, the inborn part (from B), the learned part (from W)
        let mut worths = Vec::with_capacity(opts.len());
        let mut per: Vec<([f64; NN], f64, f64, f64, f64)> = Vec::with_capacity(opts.len());
        for o in opts.iter() {
            let bn = self.born(&Born::of(o), meter);
            let sn = self.wsum(&o.keys, meter);
            let mut pn = [0.0; NN];
            let (mut inborn, mut learned) = (0.0, 0.0);
            for n in 0..NN {
                inborn += w[n] * bn[n];
            }
            if self.v == Variant::One {
                learned = sn[0];
            } else {
                for n in 0..NN {
                    pn[n] = w[n] * (bn[n] + sn[n]);
                    learned += w[n] * sn[n];
                }
            }
            meter.add(2 * NN as u64);
            let nw = self.kit.newness(o, meter);
            let b = if self.kit.same_as_last(o) { SAME } else { 0.0 };
            worths.push(inborn + learned + nw + b);
            per.push((pn, inborn, learned, nw, b));
        }
        let base = self.count * 64;
        let pick = if d.below(base, EXPLORE_EVERY) == 0 { d.below(base + 1, opts.len()) } else { pick_best(&worths, d, base + 2, meter) };
        let chosen = &opts[pick];
        let chosen_b = Born::of(chosen);
        // learn from the act just done, now that the option chosen next is known
        if let (Some(o), Some(done)) = (last, self.done.take()) {
            self.learn(&done, o, &chosen.keys, &chosen_b, &w, d, meter);
        }
        // the cause: the need with the largest share; the kind whose part (inborn B, learned W, newness, carrying) is
        // largest
        let (mut pn, inborn, learned, nw, b) = per[pick];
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
        let c = cause(&pn, Parts { inborn, learned, newness: nw, carrying: b }, worths[pick]);
        self.kit.chose(s, chosen);
        self.done = Some(Done { act: chosen.act, keys: chosen.keys.clone(), born: chosen_b, w });
        self.count += 1;
        Choice { which: chosen.which, cause: c }
    }

    fn save(&self) -> Vec<u8> {
        let mut v = header(self.v.name());
        let cols = self.v.cols();
        put_u64(&mut v, self.count);
        for x in self.rbar.iter() {
            put_f64(&mut v, *x);
        }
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
                dn.born.save_into(&mut v);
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
            m.done_born.save_into(&mut v);
            for x in m.relief.iter() {
                put_f64(&mut v, *x);
            }
            put_i64(&mut v, m.minutes);
            put_f64(&mut v, m.g);
            put_u8(&mut v, m.next.len() as u8);
            for k in m.next.iter() {
                put_key(&mut v, k);
            }
            m.next_born.save_into(&mut v);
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
    let mut rbar = [0.0; NN];
    for x in rbar.iter_mut() {
        *x = r.f64();
    }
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
        let born = Born::load_from(&mut r);
        let mut w = [0.0; NN];
        for x in w.iter_mut() {
            *x = r.f64();
        }
        Some(Done { act, keys, born, w })
    } else {
        None
    };
    let nm = r.u32();
    let mut memos = Vec::with_capacity(nm as usize);
    for _ in 0..nm {
        let nd = r.u8();
        let done: Vec<Key> = (0..nd).map(|_| r.key()).collect();
        let done_born = Born::load_from(&mut r);
        let mut relief = [0.0; NN];
        for x in relief.iter_mut() {
            *x = r.f64();
        }
        let minutes = r.i64();
        let g = r.f64();
        let nn = r.u8();
        let next: Vec<Key> = (0..nn).map(|_| r.key()).collect();
        let next_born = Born::load_from(&mut r);
        memos.push(Memo { done, done_born, relief, minutes, g, next, next_born });
    }
    C1 { v, kit, rows, rbar, traces, done, count, memos }
}
