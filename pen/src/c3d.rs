//! Candidate C3d (docs/CANDIDATES.md section 34.1): C3c with one rule changed: the holding-back on an option whose sign
//! has hurt is HARM_K x its believed harm with no ceiling or floor on its size (C3c held it to -1..0), and HARM_K is the
//! seventeenth setting (appended last). Everything below is C3c as it stands.
//!
//! Candidate C3c (docs/CANDIDATES.md section 24): C3b plus the on-the-way rule (an option lying on the way to the
//! winner is taken first). Below, C3b as it stands: the instinct tree with each limit patched by a rule (docs/CANDIDATES.md section 17.4): a copy of C3's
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
/// [tune] (C3d: bred, the 17th setting) The factor on a hurtful sign's P[2] for its holding-back.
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
/// [tune] the strength of a place only seen (the kit default is 0.3); passes 4 (0.7) and 5 (0.9) kept it at 0.3.
const NOTICE_S_C3B: f64 = 0.9;
/// [tune] section 24: an option is on the way if detour (cells) x this < its drive before penalties.
const DETOUR_COST: f64 = 0.02;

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

/// The settings to breed (docs/CANDIDATES.md section 27): every constant marked [tune] in this file, per animal. Order in
/// the flat list (`Settable`): 0..6 GAIN (energy, water, alone, cold, tired, damage, full), 7 STIM, 8 REST_FLOOR,
/// 9 BORN_GUESS, 10 FULL_K, 11 CUR_NEWNESS, 12 CUR_CELLS, 13 CONSUME_MIN, 14 NOTICE_S_C3B (the sureness of a seen place,
/// set into the kit), 15 DETOUR_COST, 16 HARM_K (C3d). Default = the constants above. RULE UNWRITTEN: GAIN counts as seven settings (one
/// per need, the full need's is unused by the rule, a(full)=0, and is bred as dead weight).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Tune {
    gain: [f64; NN],
    stim: f64,
    rest_floor: f64,
    born_guess: f64,
    full_k: f64,
    cur_newness: f64,
    cur_cells: f64,
    consume_min: f64,
    notice_s: f64,
    detour_cost: f64,
    harm_k: f64,
}

pub const N_TUNE: usize = NN + 10;

impl Tune {
    pub fn default_tune() -> Tune {
        Tune { gain: GAIN, stim: STIM, rest_floor: REST_FLOOR, born_guess: BORN_GUESS, full_k: FULL_K, cur_newness: CUR_NEWNESS, cur_cells: CUR_CELLS, consume_min: CONSUME_MIN, notice_s: NOTICE_S_C3B, detour_cost: DETOUR_COST, harm_k: HARM_K }
    }
    pub fn default_tune_vec() -> Vec<f64> {
        Tune::default_tune().to_vec()
    }
    fn to_vec(&self) -> Vec<f64> {
        let mut v = self.gain.to_vec();
        v.extend_from_slice(&[self.stim, self.rest_floor, self.born_guess, self.full_k, self.cur_newness, self.cur_cells, self.consume_min, self.notice_s, self.detour_cost, self.harm_k]);
        v
    }
    fn from_slice(v: &[f64]) -> Tune {
        assert_eq!(v.len(), N_TUNE, "a c3d has {} settings", N_TUNE);
        let mut gain = [0.0; NN];
        gain.copy_from_slice(&v[..NN]);
        let o = NN;
        Tune { gain, stim: v[o], rest_floor: v[o + 1], born_guess: v[o + 2], full_k: v[o + 3], cur_newness: v[o + 4], cur_cells: v[o + 5], consume_min: v[o + 6], notice_s: v[o + 7], detour_cost: v[o + 8], harm_k: v[o + 9] }
    }
}

/// The settings every fresh `c3d` gets (from the bench's `--genome FILE`); unset: the constants above.
static GENOME: std::sync::OnceLock<Tune> = std::sync::OnceLock::new();

/// Set the settings every fresh `c3d` of this run gets. Once per run.
pub fn set_genome(w: Vec<f64>) -> Result<(), String> {
    if w.len() != N_TUNE {
        return Err(format!("a c3d genome has {} numbers; got {}", N_TUNE, w.len()));
    }
    GENOME.set(Tune::from_slice(&w)).map_err(|_| "the c3d genome is already set".to_string())
}

impl crate::breed::Settable for C3d {
    fn settings(&self) -> Vec<f64> {
        self.t.to_vec()
    }
    fn set_settings(&mut self, v: &[f64]) {
        self.t = Tune::from_slice(v);
        self.kit.set_notice_s(self.t.notice_s);
    }
}

pub struct C3d {
    t: Tune,
    kit: Kit,
    /// decisions made (stream numbers of the draws)
    count: u64,
    /// change 2: per need, the strongest stored place at the last decision (x, y, strength), after that decision's
    /// `begin`. The kit does not say when a place's sureness was halved on arriving, so it is detected from this.
    strongest: [Option<(f64, f64, f64)>; NN],
    /// section 26 (b): the target (x, y) and the cells to it at the decision where an option was done as on the way;
    /// cleared at any decision where none was.
    last_way: Option<(f64, f64, f64)>,
}

impl C3d {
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

impl Mind for C3d {
    fn name(&self) -> &'static str {
        "c3d"
    }

    fn decide(&mut self, s: &Senses, last: Option<&Outcome>, d: &Draws, meter: &mut Meter) -> Choice {
        let t = self.t;
        let opts = self.kit.begin(s, last, meter);
        meter.add(self.kit.upkeep);
        let (hx, hy) = (s.inner[I_X], s.inner[I_Y]);
        let arrived = self.arrivals(hx, hy, meter);
        let h = |n: usize| s.needs.get(n).copied().unwrap_or(0.0);
        // top level: the activity of each need's system (the full need has none)
        let mut a = [0.0; NN];
        for n in 0..NN {
            a[n] = h(n) * t.gain[n];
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
                st[n] = if untried { if n == ENERGY || n == WATER { t.born_guess } else { 0.0 } } else { clamp(t.stim * of[n], -1.0, 1.0) };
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
        // section 24: per option, for an approach or go-to, (the need, its drive before penalties) when the need is
        // above 0.1; and the option's harm holding-back (0 when none)
        let mut ways: Vec<Option<(usize, f64)>> = Vec::with_capacity(opts.len());
        let mut harms: Vec<f64> = Vec::with_capacity(opts.len());
        for (oi, o) in opts.iter().enumerate() {
            let mut ib = Inbox::default();
            let mut way: Option<(usize, f64)> = None;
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
                    // C3d: no ceiling or floor (c3c held it to -1..0)
                    harm = Some(t.harm_k * p2);
                }
            }
            match o.act {
                x if x == act::TAKEIN && o.in_reach => {
                    // holding back: fullness, the need squared, for a take-in whose target has a stimulus above 0 for
                    // energy (an untried thing's born guess counts; section 13, change 4)
                    let full = if st[ENERGY] > 0.0 && h(FULL) > 0.0 {
                        meter.add(1);
                        Some(-(t.full_k * h(FULL) * h(FULL)))
                    } else {
                        None
                    };
                    // the fullness and harm holdings-back sent to this option count as each consume node's own
                    let extra: Vec<f64> = full.iter().chain(harm.iter()).copied().collect();
                    for &n in NODE_NEEDS.iter() {
                        meter.add(1);
                        // change 4: a consume node counts only when its need is above 0.1
                        if h(n) <= t.consume_min {
                            continue;
                        }
                        // consume has no penalties
                        let v = a[n] * st[n];
                        if v > 0.0 {
                            // section 26: a take-in in reach is a candidate (detour 0). RULE UNWRITTEN: its "need" is the
                            // one with the largest consume drive (need above 0.1 is already ensured here).
                            if way.map_or(true, |w| v > w.1) {
                                way = Some((n, v));
                            }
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
                        // RULE UNWRITTEN: an approach option may serve several needs; its "need" is the one with the
                        // largest drive (above 0 and with the need above 0.1), first listed on a tie.
                        if v > 0.0 && h(n) > t.consume_min && way.map_or(true, |w| v > w.1) {
                            way = Some((n, v));
                        }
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
                            // section 26: a go-to is a candidate only if it passes the tree's own gate (`ca`); its drive
                            // before penalties is A[n] x strength; its need must be above 0.1 and the drive above 0.
                            if !ca[n] && h(n) > t.consume_min && a[n] * o.goto_strength > 0.0 {
                                way = Some((n, a[n] * o.goto_strength));
                            }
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
            ways.push(way);
            harms.push(harm.unwrap_or(0.0));
            boxes.push(ib);
        }
        // look about (energy and water only): the move-on option, only when no other node under the need's system
        // ends above 0 (a system's fallback, section 14), or (change 2) when the animal has just arrived at the
        // need's strongest place and found nothing, whatever the level of the need
        for &oi in moveons.iter() {
            for &n in LOOK_NEEDS.iter() {
                meter.add(1);
                if !ends[n] || arrived[n] {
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
        if worths[best] <= t.rest_floor {
            let looks = self.kit.looks(s, meter);
            let mut top = f64::NEG_INFINITY;
            for l in looks.iter() {
                meter.add(2);
                let v = t.cur_newness * l.newness - t.cur_cells * l.cells;
                if v > top {
                    top = v;
                    // it must itself be above the rest floor to be chosen
                    look_pick = if v > t.rest_floor { Some(*l) } else { None };
                }
            }
        }
        let choice = if let Some(l) = look_pick {
            let o = l.opt();
            self.kit.chose(s, &o);
            self.kit.mark_look(l.block);
            // cause for T14: no need
            let strength = t.cur_newness * l.newness - t.cur_cells * l.cells;
            Choice { which: l.which, cause: Cause { need: None, kind: K_NEWNESS, strength } }
        } else {
            let pick = if worths[best] > t.rest_floor {
                best
            } else {
                // none above 0.02: it rests (a drive that small is not worth an act)
                opts.iter().position(|o| o.act == act::REST).unwrap_or(best)
            };
            // section 24, on the way: only when the winner is an approach or a go-to
            let mut pick = pick;
            let mut way_need: Option<usize> = None;
            // where an approach or go-to option leads, in the own measure
            let target_at = |o: &KOpt| -> Option<(f64, f64)> {
                if o.act == act::APPROACH {
                    o.target.and_then(|t| s.things.get(t)).map(|t| (hx + t.props[P_EAST] / CELLS_PER_UNIT, hy + t.props[P_SOUTH] / CELLS_PER_UNIT))
                } else if o.act == act::GOTO && o.goto_need.is_some() {
                    Some(o.goto_at)
                } else {
                    None
                }
            };
            // TEMPORARY trace (environment variable C3C_TRACE); it changes nothing in the decision
            let trace = std::env::var_os("C3C_TRACE").is_some();
            let mut tr = String::new();
            let kind_of = |o: &KOpt| -> String {
                let k = match o.act { x if x == act::APPROACH => "approach", x if x == act::GOTO => "goto", x if x == act::TAKEIN => "takein", x if x == act::REST => "rest", x if x == act::MOVEON => "moveon", _ => "other" };
                format!("{}{}", k, if o.wet { "(wet)" } else { "" })
            };
            let aim_of = |o: &KOpt| -> String {
                match target_at(o) {
                    Some(t) => format!("{:.1}c", cells_between(hx, hy, t.0, t.1)),
                    None => "-".to_string(),
                }
            };
            let need_of = |xi: usize| -> String {
                match (ways[xi], opts[xi].goto_need) {
                    (Some((n, _)), _) => format!("{}", n),
                    (None, Some(n)) => format!("{}*", n),
                    _ => "-".to_string(),
                }
            };
            let winner0 = pick;
            if trace {
                tr.push_str(&format!(
                    "t {} pos {:.2},{:.2} needs E {:.3} W {:.3} | winner {} need {} aim {} act {:.4} | water-held {:?}",
                    s.tick, hx, hy, h(ENERGY), h(WATER), kind_of(&opts[pick]), need_of(pick), aim_of(&opts[pick]), worths[pick], self.strongest[WATER]
                ));
                for (xi, x) in opts.iter().enumerate() {
                    if (x.act == act::APPROACH || x.act == act::GOTO || x.act == act::TAKEIN) && (x.wet || x.goto_need == Some(WATER)) {
                        tr.push_str(&format!(" | water-opt {} {} str {:.2} wopt-act {:.4}", kind_of(x), aim_of(x), x.goto_strength, worths[xi]));
                    }
                }
            }
            if let Some(w) = target_at(&opts[pick]) {
                let direct = cells_between(hx, hy, w.0, w.1);
                let mut found: Option<(usize, f64)> = None;
                for (xi, x) in opts.iter().enumerate() {
                    if xi == pick {
                        continue;
                    }
                    meter.add(2);
                    let Some((_n, drive)) = ways[xi] else { continue };
                    // section 26: a take-in in reach has detour 0 and no place to walk to
                    let takein = x.act == act::TAKEIN && x.in_reach;
                    let xt = if takein { (hx, hy) } else if let Some(t) = target_at(x) { t } else { continue };
                    let detour = if takein { 0.0 } else { (cells_between(hx, hy, xt.0, xt.1) + cells_between(xt.0, xt.1, w.0, w.1) - direct).max(0.0) };
                    // section 26 (b): done as on the way last time and the animal is no nearer to it: not a candidate
                    let stuck = !takein && self.last_way.map_or(false, |l| (l.0 - xt.0).abs() < 1e-6 && (l.1 - xt.1).abs() < 1e-6 && cells_between(hx, hy, xt.0, xt.1) >= l.2);
                    let on = detour * t.detour_cost < drive && harms[xi] == 0.0 && !stuck;
                    if trace {
                        tr.push_str(&format!(
                            " | cand {} need {} from-animal {:.1} to-winner {:.1} detour {:.1} drive {:.3} harm {:.2} on-way {}",
                            kind_of(x), need_of(xi), cells_between(hx, hy, xt.0, xt.1), cells_between(xt.0, xt.1, w.0, w.1), detour, drive, harms[xi], if on { "yes" } else { "no" }
                        ));
                    }
                    // strictly smaller wins, so ties go to the first listed
                    if on && found.map_or(true, |f| detour < f.1) {
                        found = Some((xi, detour));
                    }
                }
                if let Some((xi, _)) = found {
                    pick = xi;
                    way_need = ways[xi].map(|w| w.0);
                }
            }
            // remember an on-the-way option done now (section 26 b); any other decision clears it
            self.last_way = None;
            if pick != winner0 {
                if let Some(t) = target_at(&opts[pick]) {
                    self.last_way = Some((t.0, t.1, cells_between(hx, hy, t.0, t.1)));
                }
            }
            if trace {
                tr.push_str(&format!(" | done {} need {} aim {} replaced {} (winner {} aim {})", kind_of(&opts[pick]), need_of(pick), aim_of(&opts[pick]), pick != winner0, kind_of(&opts[winner0]), aim_of(&opts[winner0])));
                eprintln!("{}", tr);
            }
            let chosen = &opts[pick];
            let ib = &boxes[pick];
            let mut c = cause(&ib.by_need, Parts { inborn: ib.inborn, learned: ib.learned, newness: 0.0, carrying: 0.0 }, worths[pick]);
            // the cause given is the on-the-way option's need
            if let Some(n) = way_need {
                c.need = Some(n as u8);
            }
            self.kit.chose(s, chosen);
            Choice { which: chosen.which, cause: c }
        };
        self.count += 1;
        choice
    }

    fn save(&self) -> Vec<u8> {
        let mut v = header("c3d");
        put_u64(&mut v, self.count);
        for x in self.t.to_vec() {
            put_f64(&mut v, x);
        }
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
        match self.last_way {
            Some((x, y, d)) => {
                put_u8(&mut v, 1);
                put_f64(&mut v, x);
                put_f64(&mut v, y);
                put_f64(&mut v, d);
            }
            None => put_u8(&mut v, 0),
        }
        self.kit.save_into(&mut v);
        v
    }

    fn load(bytes: &[u8]) -> Self {
        let mut r = Reader::new(body_of("c3d", bytes));
        let count = r.u64();
        let tv: Vec<f64> = (0..N_TUNE).map(|_| r.f64()).collect();
        let t = Tune::from_slice(&tv);
        let mut strongest = [None; NN];
        for n in 0..NN {
            if r.u8() == 1 {
                strongest[n] = Some((r.f64(), r.f64(), r.f64()));
            }
        }
        let last_way = if r.u8() == 1 { Some((r.f64(), r.f64(), r.f64())) } else { None };
        let kit = Kit::load_from(&mut r);
        C3d { t, kit, count, strongest, last_way }
    }

    fn size_bytes(&self) -> usize {
        self.save().len()
    }
}

/// A fresh mind, for `boundary::make`.
pub fn new() -> Box<dyn Mind> {
    Box::new(C3d::fresh())
}

impl C3d {
    /// A fresh mind with the bench's genome if one was given, else the default settings.
    pub fn new() -> C3d {
        C3d::fresh()
    }
    fn fresh() -> C3d {
        let t = GENOME.get().copied().unwrap_or_else(Tune::default_tune);
        let mut kit = Kit::new();
        kit.set_notice_s(t.notice_s);
        C3d { t, kit, count: 0, strongest: [None; NN], last_way: None }
    }
}

/// A mind from what `save` gave, for `boundary::load_named`.
pub fn load(bytes: &[u8]) -> Box<dyn Mind> {
    Box::new(<C3d as Mind>::load(bytes))
}
