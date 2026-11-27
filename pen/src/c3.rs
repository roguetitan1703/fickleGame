//! Candidate C3, an instinct tree (docs/CANDIDATES.md section 6), on the shared kit (kit.rs). After Tyrrell's extended
//! free-flow hierarchy: one system per need (not the full need) with activity A[n] = h[n] gain[n]; a middle level of
//! consume, approach, go where it is remembered, and look about as a system's fallback; holdings-back from fullness and from harm; and a
//! bottom level where each option gathers every drive p and holding-back q sent to it and Tyrrell's rule gives its
//! activity. The tree's own strengths stay as born; the mind learns only through the kit's cue table and places.

use crate::boundary::*;
use crate::kit::*;
use crate::mind::act;

/// [tune] top-level gain per need (as written all 1; energy tuned to 1.1, tuning pass 9).
const GAIN: [f64; NN] = [1.1, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0];
/// [tune] the factor on a thing's offer for its stimulus (offers of things only; a place's strength is used as it
/// is). As written 10; tuned to 12 (tuning pass 8).
const STIM: f64 = 12.0;
/// [tune] if no option's activity is above this, it rests.
const REST_FLOOR: f64 = 0.02;
/// [tune] the born guess of the stimulus of a never-tried thing, for energy and for water (inborn link 4).
const BORN_GUESS: f64 = 0.6;
/// [tune] the strength of the fullness holding-back (a multiplier on the full need squared).
const FULL_K: f64 = 1.0;
/// The factor on a hurtful sign's P[2] for its holding-back (not marked for tuning).
const HARM_K: f64 = 10.0;
/// Penalties (time, doubt), Tyrrell's final figures, as holdings-back.
const PEN_APPROACH: (f64, f64) = (-0.08, -0.02);
const PEN_GOTO: (f64, f64) = (-0.20, -0.35);
const PEN_LOOK: (f64, f64) = (-0.25, -0.35);

/// Everything sent to one option: drives p (above 0) and holdings-back q (below 0), and where the drives came from.
#[derive(Default)]
struct Inbox {
    p: Vec<f64>,
    q: Vec<f64>,
    /// drive by need (for the cause)
    by_need: [f64; NN],
    inborn: f64,
    learned: f64,
}

impl Inbox {
    fn drive(&mut self, n: usize, v: f64, learned: bool) {
        self.p.push(v);
        self.by_need[n] += v;
        if learned {
            self.learned += v;
        } else {
            self.inborn += v;
        }
    }
    /// Tyrrell's rule for the activity of an option.
    fn activity(&self, meter: &mut Meter) -> f64 {
        let mut top = 0.0;
        if !self.p.is_empty() {
            let mut mx = f64::NEG_INFINITY;
            let mut sum = 0.0;
            for &x in self.p.iter() {
                if x > mx {
                    mx = x;
                }
                sum += x;
            }
            let c = self.p.len() as f64;
            let a = 1.0 / (c * c);
            top = (mx + a * sum) / (1.0 + a);
            meter.add(self.p.len() as u64 + 3);
        }
        top + low_side(&self.q, meter)
    }
}

/// The holdings-back side of Tyrrell's rule: (lowest q + b sum q) / (1 + b), b = 1 / (count of q)^2; 0 with none.
fn low_side(q: &[f64], meter: &mut Meter) -> f64 {
    if q.is_empty() {
        return 0.0;
    }
    let mut mn = f64::INFINITY;
    let mut sum = 0.0;
    for &x in q.iter() {
        if x < mn {
            mn = x;
        }
        sum += x;
    }
    let c = q.len() as f64;
    let b = 1.0 / (c * c);
    meter.add(q.len() as u64 + 3);
    (mn + b * sum) / (1.0 + b)
}

/// Whether a node ends above 0 (section 6, look about): its drive above 0, and its drive plus the holdings-back side
/// of Tyrrell's rule over its own penalties and the fullness and harm holdings-back sent to the same option, above 0.
/// A node has one drive, so the drive side is the drive itself.
fn ends_above(drive: f64, pen: Option<(f64, f64)>, extra: &[f64], meter: &mut Meter) -> bool {
    if drive <= 0.0 {
        return false;
    }
    let mut q: Vec<f64> = Vec::with_capacity(4);
    if let Some(p) = pen {
        q.push(p.0);
        q.push(p.1);
    }
    q.extend_from_slice(extra);
    drive + low_side(&q, meter) > 0.0
}

fn clamp(x: f64, lo: f64, hi: f64) -> f64 {
    x.max(lo).min(hi)
}

pub struct C3 {
    kit: Kit,
    /// decisions made (stream numbers of the draws)
    count: u64,
}

impl C3 {
    pub fn new() -> C3 {
        C3 { kit: Kit::new(), count: 0 }
    }

    /// A drive node: drive v = A[n] x bracket. Above 0 it is sent as a drive, with the node's penalties as two
    /// holdings-back; below 0 it is sent as a holding-back; 0 sends nothing.
    fn node(ib: &mut Inbox, n: usize, v: f64, learned: bool, pen: (f64, f64)) {
        if v > 0.0 {
            ib.drive(n, v, learned);
            ib.q.push(pen.0);
            ib.q.push(pen.1);
        } else if v < 0.0 {
            ib.q.push(v);
        }
    }
}

impl Mind for C3 {
    fn name(&self) -> &'static str {
        "c3"
    }

    fn decide(&mut self, s: &Senses, last: Option<&Outcome>, d: &Draws, meter: &mut Meter) -> Choice {
        let opts = self.kit.begin(s, last, meter);
        let h = |n: usize| s.needs.get(n).copied().unwrap_or(0.0);
        // top level: the activity of each need's system (the full need has none)
        let mut a = [0.0; NN];
        for n in 0..NN {
            a[n] = h(n) * GAIN[n];
        }
        a[FULL] = 0.0;
        meter.add(NN as u64);
        // the needs whose systems have middle-level nodes (damage drives only rest; full has no system)
        const NODE_NEEDS: [usize; 4] = [ENERGY, WATER, ALONE, COLD];
        const LOOK_NEEDS: [usize; 2] = [ENERGY, WATER];
        // stimulus of a thing for each need: 10 x offer held to -1..1; a never-tried sign: a born guess
        let stim_of = |kit: &Kit, sg: Sign, wet: bool, meter: &mut Meter| -> ([f64; NN], bool) {
            let of = kit.offer(sg, wet, meter);
            let untried = kit.untried(sg);
            let mut st = [0.0; NN];
            for n in 0..NN {
                st[n] = if untried { if n == ENERGY || n == WATER { BORN_GUESS } else { 0.0 } } else { clamp(STIM * of[n], -1.0, 1.0) };
            }
            meter.add(NN as u64);
            (st, untried)
        };
        // for each need: does some node under its system (other than looking about) end above 0 (section 14)
        let mut ends = [false; NN];
        let mut moveons: Vec<usize> = vec![];
        let mut boxes: Vec<Inbox> = Vec::with_capacity(opts.len());
        for (oi, o) in opts.iter().enumerate() {
            let mut ib = Inbox::default();
            let (st, untried) = match o.sign {
                Some(sg) => stim_of(&self.kit, sg, o.wet, meter),
                None => ([0.0; NN], false),
            };
            // whether a need's stimulus rests on what was learned (a tried sign's cue table), not the born guess
            let learned_of = |_n: usize| !untried;
            // holding back: any act on a thing whose sign has hurt
            let mut harm: Option<f64> = None;
            if o.sign.is_some() {
                let p2 = self.kit.cues.get(&o.sign.unwrap()).map_or(0.0, |c| c.p[DAMAGE]);
                meter.add(1);
                if p2 < 0.0 {
                    harm = Some(clamp(HARM_K * p2, -1.0, 0.0));
                }
            }
            match o.act {
                x if x == act::TAKEIN && o.in_reach => {
                    // holding back: fullness, the need squared, for a take-in whose target has a stimulus above 0 for
                    // energy (an untried thing's born guess counts; section 13, change 4)
                    let full = if st[ENERGY] > 0.0 && h(FULL) > 0.0 {
                        meter.add(1);
                        Some(-(FULL_K * h(FULL) * h(FULL)))
                    } else {
                        None
                    };
                    // the fullness and harm holdings-back sent to this option count as each consume node's own
                    let extra: Vec<f64> = full.iter().chain(harm.iter()).copied().collect();
                    for &n in NODE_NEEDS.iter() {
                        meter.add(1);
                        // consume has no penalties
                        let v = a[n] * st[n];
                        if v > 0.0 {
                            ib.drive(n, v, learned_of(n));
                            if LOOK_NEEDS.contains(&n) && !ends[n] {
                                ends[n] = ends_above(v, None, &extra, meter);
                            }
                        } else if v < 0.0 {
                            ib.q.push(v);
                        }
                    }
                    if let Some(f) = full {
                        ib.q.push(f);
                    }
                }
                x if x == act::APPROACH && !o.in_reach => {
                    let extra: Vec<f64> = harm.iter().copied().collect();
                    for &n in NODE_NEEDS.iter() {
                        meter.add(1);
                        let v = a[n] * st[n];
                        Self::node(&mut ib, n, v, learned_of(n), PEN_APPROACH);
                        if LOOK_NEEDS.contains(&n) && !ends[n] {
                            ends[n] = ends_above(v, Some(PEN_APPROACH), &extra, meter);
                        }
                    }
                }
                x if x == act::GOTO => {
                    if let Some(n) = o.goto_need {
                        if NODE_NEEDS.contains(&n) {
                            // A[n] x the place's strength, how surely the need is answered there (section 15)
                            meter.add(1);
                            let v = a[n] * o.goto_strength;
                            Self::node(&mut ib, n, v, true, PEN_GOTO);
                            if LOOK_NEEDS.contains(&n) && !ends[n] {
                                ends[n] = ends_above(v, Some(PEN_GOTO), &[], meter);
                            }
                        }
                    }
                }
                x if x == act::MOVEON => {
                    // look about is filled in below, once every other node is known
                    moveons.push(oi);
                }
                x if x == act::REST => {
                    // tired and damage drive only the rest option
                    meter.add(2);
                    if a[TIRED] > 0.0 {
                        ib.drive(TIRED, a[TIRED], false);
                    }
                    if a[DAMAGE] > 0.0 {
                        ib.drive(DAMAGE, a[DAMAGE], false);
                    }
                }
                _ => {}
            }
            if let Some(q) = harm {
                ib.q.push(q);
            }
            boxes.push(ib);
        }
        // look about (energy and water only): the move-on option, only when no other node under the need's system
        // ends above 0; looking about is a system's fallback (section 14)
        for &oi in moveons.iter() {
            for &n in LOOK_NEEDS.iter() {
                meter.add(1);
                if !ends[n] {
                    Self::node(&mut boxes[oi], n, a[n], false, PEN_LOOK);
                }
            }
        }
        let worths: Vec<f64> = boxes.iter().map(|b| b.activity(meter)).collect();
        let base = self.count * 64;
        let best = pick_best(&worths, d, base + 2, meter);
        let pick = if worths[best] > REST_FLOOR {
            best
        } else {
            // none above 0.02: it rests (a drive that small is not worth an act)
            opts.iter().position(|o| o.act == act::REST).unwrap_or(best)
        };
        let chosen = &opts[pick];
        let ib = &boxes[pick];
        let c = cause(&ib.by_need, Parts { inborn: ib.inborn, learned: ib.learned, newness: 0.0, carrying: 0.0 }, worths[pick]);
        self.kit.chose(s, chosen);
        self.count += 1;
        Choice { which: chosen.which, cause: c }
    }

    fn save(&self) -> Vec<u8> {
        let mut v = header("c3");
        put_u64(&mut v, self.count);
        self.kit.save_into(&mut v);
        v
    }

    fn load(bytes: &[u8]) -> Self {
        let mut r = Reader::new(body_of("c3", bytes));
        let count = r.u64();
        let kit = Kit::load_from(&mut r);
        C3 { kit, count }
    }

    fn size_bytes(&self) -> usize {
        self.save().len()
    }
}

/// A fresh mind, for `boundary::make`.
pub fn new() -> Box<dyn Mind> {
    Box::new(C3::new())
}

/// A mind from what `save` gave, for `boundary::load_named`.
pub fn load(bytes: &[u8]) -> Box<dyn Mind> {
    Box::new(<C3 as Mind>::load(bytes))
}
