//! Candidate C3b, the instinct tree with each limit patched by a rule (docs/CANDIDATES.md section 17.4): a copy of C3's
//! logic (c3.rs, section 6) with four changes: (1) the go-to penalty grows with distance, (2) a need's look-about also
//! fires on arriving at its strongest place and finding nothing, (3) a curiosity system with one node, go and look at
//! a block, (4) a consume node counts only when its need is above 0.1. The kit's upkeep is charged to this mind.

use crate::boundary::*;
use crate::kit::*;
use crate::mind::act;

/// [tune] top-level gain per need (copied from C3 as it stands).
const GAIN: [f64; NN] = [1.1, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0];
/// [tune] the factor on a thing's offer for its stimulus (copied from C3 as it stands).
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
const PEN_LOOK: (f64, f64) = (-0.25, -0.35);
const PEN_GOTO: (f64, f64) = (-0.20, -0.35);
/// [tune] change 3: curiosity value = CUR_NEWNESS x newness - CUR_CELLS x cells.
const CUR_NEWNESS: f64 = 0.05;
const CUR_CELLS: f64 = 0.002;
/// [tune] change 4: a consume node counts only when its need is above this.
const CONSUME_MIN: f64 = 0.1;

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

/// Cells between two points in the own measure (the larger of the two offsets, as the boundary measures distance).
fn cells_between(ax: f64, ay: f64, bx: f64, by: f64) -> f64 {
    let dx = (ax - bx) * CELLS_PER_UNIT;
    let dy = (ay - by) * CELLS_PER_UNIT;
    dx.abs().max(dy.abs())
}

pub struct C3b {
    kit: Kit,
    /// decisions made (stream numbers of the draws)
    count: u64,
    /// change 2: per need, the strongest stored place at the last decision (x, y, strength), after that decision's
    /// `begin`. The kit does not say when a place's sureness was halved on arriving, so it is detected from this.
    strongest: [Option<(f64, f64, f64)>; NN],
    /// TEMPORARY switches for ablation runs only (environment variables, not saved): a patch off for a run.
    no_arrival: bool,
    no_curiosity: bool,
    no_threshold: bool,
}

/// TEMPORARY: an environment switch is on when the variable is set.
fn env_on(k: &str) -> bool {
    std::env::var_os(k).is_some()
}

impl C3b {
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

    /// Change 2: for each need, whether the animal has just arrived at its strongest place (as of the last decision)
    /// and had that place's sureness halved (or dropped by the halving). Then the snapshot is renewed.
    fn arrivals(&mut self, hx: f64, hy: f64, meter: &mut Meter) -> [bool; NN] {
        let mut out = [false; NN];
        for n in 0..NN {
            if let Some((x, y, s0)) = self.strongest[n] {
                meter.add(2);
                // RULE UNWRITTEN: "halved" is read as the same stored place (same x, y) now holding at most half of
                // its old strength, or gone with half of its old strength under the kit's drop level 0.05, and the
                // animal within the kit's forgetting distance (2 cells) of it now.
                let near = cells_between(x, y, hx, hy) <= FORGET_CELLS;
                match self.kit.places[n].iter().find(|p| p.x == x && p.y == y) {
                    Some(p) => out[n] = near && p.s <= 0.5 * s0 + 1e-12,
                    None => out[n] = near && 0.5 * s0 < DROP_UNDER,
                }
            }
            // strongest now (ties to the first stored, as the kit picks)
            let mut best: Option<(f64, f64, f64)> = None;
            for p in self.kit.places[n].iter() {
                meter.add(1);
                if best.map_or(true, |b| p.s > b.2) {
                    best = Some((p.x, p.y, p.s));
                }
            }
            self.strongest[n] = best;
        }
        out
    }
}

impl Mind for C3b {
    fn name(&self) -> &'static str {
        "c3b"
    }

    fn decide(&mut self, s: &Senses, last: Option<&Outcome>, d: &Draws, meter: &mut Meter) -> Choice {
        let opts = self.kit.begin(s, last, meter);
        meter.add(self.kit.upkeep);
        let (hx, hy) = (s.inner[I_X], s.inner[I_Y]);
        let arrived = self.arrivals(hx, hy, meter);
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
        // a consume or approach node of the system ends above 0 (gates the go-to node)
        let mut ca = [false; NN];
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
                        // change 4: a consume node counts only when its need is above 0.1
                        if h(n) <= CONSUME_MIN && !self.no_threshold {
                            continue;
                        }
                        // consume has no penalties
                        let v = a[n] * st[n];
                        if v > 0.0 {
                            ib.drive(n, v, learned_of(n));
                            if ends_above(v, None, &extra, meter) {
                                ca[n] = true;
                                if LOOK_NEEDS.contains(&n) {
                                    ends[n] = true;
                                }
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
                        if ends_above(v, Some(PEN_APPROACH), &extra, meter) {
                            ca[n] = true;
                            if LOOK_NEEDS.contains(&n) {
                                ends[n] = true;
                            }
                        }
                    }
                }
                x if x == act::GOTO => {
                    if let Some(n) = o.goto_need {
                        if NODE_NEEDS.contains(&n) {
                            // A[n] x the place's strength, how surely the need is answered there (section 15)
                            meter.add(2);
                            // Change 1 (revised): C3's fixed pair of penalties; the go-to node of a system counts only
                            // when no consume node and no approach node of the same system ends above 0 (`ca`; the
                            // body's options come before the kit's go-tos, so `ca` is complete here). RULE UNWRITTEN:
                            // the gate covers all four systems with nodes, not only the two that look about.
                            if !ca[n] {
                                let v = a[n] * o.goto_strength;
                                Self::node(&mut ib, n, v, true, PEN_GOTO);
                                if LOOK_NEEDS.contains(&n) && !ends[n] {
                                    ends[n] = ends_above(v, Some(PEN_GOTO), &[], meter);
                                }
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
        // ends above 0 (a system's fallback, section 14), or (change 2) when the animal has just arrived at the
        // need's strongest place and found nothing, whatever the level of the need
        for &oi in moveons.iter() {
            for &n in LOOK_NEEDS.iter() {
                meter.add(1);
                if !ends[n] || (arrived[n] && !self.no_arrival) {
                    Self::node(&mut boxes[oi], n, a[n], false, PEN_LOOK);
                }
            }
        }
        let worths: Vec<f64> = boxes.iter().map(|b| b.activity(meter)).collect();
        let base = self.count * 64;
        let best = pick_best(&worths, d, base + 2, meter);
        // change 3, curiosity: counted only when no other system's best node is above the rest floor. RULE UNWRITTEN:
        // "no other system's best node above the floor" is read as no option's activity above the floor (so tired's
        // rest, when above the floor, beats it).
        let mut look_pick: Option<Look> = None;
        if worths[best] <= REST_FLOOR && !self.no_curiosity {
            let looks = self.kit.looks(s, meter);
            let mut top = f64::NEG_INFINITY;
            for l in looks.iter() {
                meter.add(2);
                let v = CUR_NEWNESS * l.newness - CUR_CELLS * l.cells;
                if v > top {
                    top = v;
                    // it must itself be above the rest floor to be chosen
                    look_pick = if v > REST_FLOOR { Some(*l) } else { None };
                }
            }
        }
        let choice = if let Some(l) = look_pick {
            let o = l.opt();
            self.kit.chose(s, &o);
            self.kit.mark_look(l.block);
            // cause for T14: no need
            let strength = CUR_NEWNESS * l.newness - CUR_CELLS * l.cells;
            Choice { which: l.which, cause: Cause { need: None, kind: K_NEWNESS, strength } }
        } else {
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
            Choice { which: chosen.which, cause: c }
        };
        self.count += 1;
        choice
    }

    fn save(&self) -> Vec<u8> {
        let mut v = header("c3b");
        put_u64(&mut v, self.count);
        for n in 0..NN {
            match self.strongest[n] {
                Some((x, y, s)) => {
                    put_u8(&mut v, 1);
                    put_f64(&mut v, x);
                    put_f64(&mut v, y);
                    put_f64(&mut v, s);
                }
                None => put_u8(&mut v, 0),
            }
        }
        self.kit.save_into(&mut v);
        v
    }

    fn load(bytes: &[u8]) -> Self {
        let mut r = Reader::new(body_of("c3b", bytes));
        let count = r.u64();
        let mut strongest = [None; NN];
        for n in 0..NN {
            if r.u8() == 1 {
                strongest[n] = Some((r.f64(), r.f64(), r.f64()));
            }
        }
        let kit = Kit::load_from(&mut r);
        C3b { kit, count, strongest, no_arrival: env_on("C3B_NO_ARRIVAL"), no_curiosity: env_on("C3B_NO_CURIOSITY"), no_threshold: env_on("C3B_NO_THRESHOLD") }
    }

    fn size_bytes(&self) -> usize {
        self.save().len()
    }
}

/// A fresh mind, for `boundary::make`.
pub fn new() -> Box<dyn Mind> {
    Box::new(C3b { kit: Kit::new(), count: 0, strongest: [None; NN], no_arrival: env_on("C3B_NO_ARRIVAL"), no_curiosity: env_on("C3B_NO_CURIOSITY"), no_threshold: env_on("C3B_NO_THRESHOLD") })
}

/// A mind from what `save` gave, for `boundary::load_named`.
pub fn load(bytes: &[u8]) -> Box<dyn Mind> {
    Box::new(<C3b as Mind>::load(bytes))
}
