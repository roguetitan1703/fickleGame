//! Candidate N2 (docs/CANDIDATES.md section 28.1): N1 with a wider row that sees the other options. The kit and its
//! options are N1's (take in a thing in reach, approach a sensed thing, go to a remembered place, go and look at a
//! block, rest). Each option is described by a row of 37 numbers: N1's 23, then for each of the seven needs the
//! largest "given" among the take-in and approach options on offer (7 numbers), then for each need the largest
//! sureness among the remembered places on offer for it (7 numbers); these 14 are the same for every option at a
//! decision. Sixteen hidden units z = W1 . row, a = z / (1 + |z|); score = w2 . a + b. The highest score is done,
//! equal scores to the first listed; no draw. The 609 weights are fixed in life (copied from the teacher by
//! `imitate`, then bred by `evolve`), saved and loaded with the kit.
//!
//! The rows are built by `N2::options`, which the life (`decide`) and the recording for copying (`imitate.rs`) both
//! call, so the rows copied from are the rows the mind sees in life.

use crate::boundary::*;
use crate::breed::Settable;
use crate::kit::*;
use crate::mind::act;
use std::sync::OnceLock;

/// Numbers in the row of one option.
pub const ROW: usize = 37;
/// Hidden units.
pub const HID: usize = 16;
/// Weights: W1 (HID rows of ROW, unit by unit), then w2 (HID), then b.
pub const N_W: usize = ROW * HID + HID + 1;
/// The factor on a thing's offer in the row (12 x P[n], held to -1..1), as N1.
const STIM: f64 = 12.0;
/// What an untried thing is believed to give energy and water, as N1.
const BORN_GUESS: f64 = 0.6;
/// Cells away are divided by this (and held to 1), as N1.
const CELLS_SCALE: f64 = 32.0;
/// Where the 14 shared numbers start: 23..30 the largest given per need, 30..37 the largest sureness per need.
pub const SHARED_GIVEN: usize = 23;
pub const SHARED_SURE: usize = 30;

/// The five kinds of option, in the order of row places 17 to 21.
pub const K_TAKEIN: usize = 0;
pub const K_APPROACH: usize = 1;
pub const K_PLACE: usize = 2;
pub const K_BLOCK: usize = 3;
pub const K_REST: usize = 4;
pub const KIND_NAMES: [&str; 5] = ["take-in", "approach", "go-to", "look", "rest"];

/// The weights every fresh `n2` gets (from the bench's `--genome FILE`); unset: all 0.
static GENOME: OnceLock<Vec<f64>> = OnceLock::new();

/// Set the weights every fresh `n2` of this run gets. Once per run.
pub fn set_genome(w: Vec<f64>) -> Result<(), String> {
    if w.len() != N_W {
        return Err(format!("an n2 genome has {} numbers; got {}", N_W, w.len()));
    }
    GENOME.set(w).map_err(|_| "the n2 genome is already set".to_string())
}

pub struct N2 {
    pub(crate) kit: Kit,
    /// the inheritance, N_W numbers
    w: Vec<f64>,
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

/// One option as the network sees it.
#[derive(Clone)]
pub struct Cand {
    /// its place in the option list (looks are appended after the kit's options)
    pub oi: usize,
    /// the block, for a go-and-look
    pub look: Option<(i32, i32)>,
    /// one of the five kinds
    pub kind: usize,
    pub row: [f64; ROW],
}

/// score = w2 . a + b, a = z / (1 + |z|), z = W1 . row (w holds N_W numbers).
pub fn score_with(w: &[f64], row: &[f64; ROW], meter: &mut Meter) -> f64 {
    let mut out = w[N_W - 1];
    for j in 0..HID {
        let wj = &w[j * ROW..(j + 1) * ROW];
        let mut z = 0.0;
        for i in 0..ROW {
            z += wj[i] * row[i];
        }
        let a = z / (1.0 + z.abs());
        out += w[ROW * HID + j] * a;
    }
    // ROW x HID multiply-adds, HID activations, HID multiply-adds of the output, and b
    meter.add((ROW * HID + 2 * HID + 1) as u64);
    out
}

/// The option with the highest score; equal scores to the first listed. None with no options.
pub fn best_of(w: &[f64], cands: &[Cand], meter: &mut Meter) -> Option<(usize, f64)> {
    let mut pick: Option<(usize, f64)> = None;
    for (ci, c) in cands.iter().enumerate() {
        let sc = score_with(w, &c.row, meter);
        if pick.map_or(true, |p| sc > p.1) {
            pick = Some((ci, sc));
        }
    }
    pick
}

impl N2 {
    pub fn new() -> N2 {
        let w = GENOME.get().cloned().unwrap_or_else(|| vec![0.0; N_W]);
        N2 { kit: Kit::new(), w }
    }

    /// N1's 23 numbers for an option (section 23.1); places 24 to 37 are filled by `options` once every option is known.
    fn row(h: &[f64; NN], given: &[f64; NN], cells: f64, newness: f64, kind: usize, same: bool, meter: &mut Meter) -> [f64; ROW] {
        let mut r = [0.0; ROW];
        r[..NN].copy_from_slice(h);
        r[NN..2 * NN].copy_from_slice(given);
        r[14] = (cells / CELLS_SCALE).min(1.0);
        r[15] = newness;
        r[16 + kind] = 1.0;
        r[21] = if same { 1.0 } else { 0.0 };
        r[22] = 1.0;
        meter.add(23);
        r
    }

    /// The decision's first half, the same in life and in the recording: the kit learns from the last outcome and
    /// lists the options (`begin`), the looks are appended, and each of the options N2 can name gets its row of 37.
    /// Returns every option (the kit's, then the looks) and the candidates with their rows.
    pub fn options(&mut self, s: &Senses, last: Option<&Outcome>, meter: &mut Meter) -> (Vec<KOpt>, Vec<Cand>) {
        let mut opts = self.kit.begin(s, last, meter);
        // the kit's round-two upkeep is charged to this mind, as to C3b and N1
        meter.add(self.kit.upkeep);
        let looks = self.kit.looks(s, meter);
        let mut h = [0.0; NN];
        for n in 0..NN {
            h[n] = s.needs.get(n).copied().unwrap_or(0.0);
        }
        let (hx, hy) = (s.inner[I_X], s.inner[I_Y]);
        let last_choice = self.kit.last.clone();
        // RULE UNWRITTEN (literal reading, as N1): only the five kinds of option the row can name are options of N2:
        // take in a thing in reach, approach a sensed thing not in reach, a kit go-to to a remembered place, go and
        // look at a block, rest. Every other act of the body is left out, so it is never chosen.
        let mut cands: Vec<Cand> = Vec::with_capacity(opts.len() + looks.len());
        for (oi, o) in opts.iter().enumerate() {
            meter.add(1);
            if (o.act == act::TAKEIN && o.in_reach) || (o.act == act::APPROACH && !o.in_reach) {
                let (sg, ti) = match (o.sign, o.target) {
                    (Some(sg), Some(ti)) => (sg, ti),
                    _ => continue,
                };
                // as N1: 12 x P[n] held to -1..1; an untried thing 0.6 for energy and water and 0 for the rest
                let of = self.kit.offer(sg, o.wet, meter);
                let untried = self.kit.untried(sg);
                let mut given = [0.0; NN];
                for n in 0..NN {
                    given[n] = if untried {
                        if n == ENERGY || n == WATER {
                            BORN_GUESS
                        } else {
                            0.0
                        }
                    } else {
                        clamp(STIM * of[n], -1.0, 1.0)
                    };
                }
                meter.add(NN as u64);
                // as N1: the same aim for a thing is the same thing (token) as the act chosen last
                let same = last_choice.as_ref().map_or(false, |l| l.token.is_some() && l.token == o.token);
                let kind = if o.act == act::TAKEIN { K_TAKEIN } else { K_APPROACH };
                let row = Self::row(&h, &given, s.things[ti].props[P_DIST], 0.0, kind, same, meter);
                cands.push(Cand { oi, look: None, kind, row });
            } else if o.act == act::GOTO && o.goto_need.is_some() {
                let n = o.goto_need.unwrap();
                let mut given = [0.0; NN];
                given[n] = o.goto_strength;
                // as N1: the same aim for a place is a go-to for the same need to the same place as the act chosen last
                let same = last_choice.as_ref().map_or(false, |l| l.act == act::GOTO && l.goto_need == Some(n) && l.goto_at == Some(o.goto_at));
                let cells = cells_between(hx, hy, o.goto_at.0, o.goto_at.1);
                meter.add(2);
                let row = Self::row(&h, &given, cells, 0.0, K_PLACE, same, meter);
                cands.push(Cand { oi, look: None, kind: K_PLACE, row });
            } else if o.act == act::REST {
                // as N1: rest aims at nothing, so its place 22 is always 0
                let row = Self::row(&h, &[0.0; NN], 0.0, 0.0, K_REST, false, meter);
                cands.push(Cand { oi, look: None, kind: K_REST, row });
            }
        }
        for l in looks.iter() {
            let oi = opts.len();
            opts.push(l.opt());
            let same = last_choice.as_ref().map_or(false, |x| x.look == Some(l.block));
            let row = Self::row(&h, &[0.0; NN], l.cells, l.newness, K_BLOCK, same, meter);
            cands.push(Cand { oi, look: Some(l.block), kind: K_BLOCK, row });
        }
        // section 28.1, the 14 shared numbers: per need, the largest "given" (row places 8 to 14) among the take-in
        // and approach options now on offer, and the largest sureness among the go-to options for that need.
        // RULE UNWRITTEN (literal readings): "on offer" is the options N2 can choose (an in-reach take-in, an
        // out-of-reach approach, a kit go-to); a need with no such option gets 0; a "given" may be below 0 (a thing
        // that hurts) and the largest is taken as it is, below 0 included; the sureness of a remembered place on offer
        // is its go-to's strength (the kit offers one go-to per need, the strongest place more than 4 cells away).
        let mut big_given: [Option<f64>; NN] = [None; NN];
        let mut big_sure: [Option<f64>; NN] = [None; NN];
        for c in cands.iter() {
            meter.add(NN as u64);
            match c.kind {
                K_TAKEIN | K_APPROACH => {
                    for n in 0..NN {
                        let g = c.row[NN + n];
                        if big_given[n].map_or(true, |b| g > b) {
                            big_given[n] = Some(g);
                        }
                    }
                }
                K_PLACE => {
                    let o = &opts[c.oi];
                    let n = o.goto_need.unwrap();
                    if big_sure[n].map_or(true, |b| o.goto_strength > b) {
                        big_sure[n] = Some(o.goto_strength);
                    }
                }
                _ => {}
            }
        }
        for c in cands.iter_mut() {
            for n in 0..NN {
                c.row[SHARED_GIVEN + n] = big_given[n].unwrap_or(0.0);
                c.row[SHARED_SURE + n] = big_sure[n].unwrap_or(0.0);
            }
            meter.add(14);
        }
        (opts, cands)
    }

    /// The decision's last half: the kit keeps what was chosen (and marks a chosen block).
    pub fn finish(&mut self, s: &Senses, o: &KOpt, look: Option<(i32, i32)>) {
        if let Some(b) = look {
            self.kit.mark_look(b);
        }
        self.kit.chose(s, o);
    }
}

impl Settable for N2 {
    fn settings(&self) -> Vec<f64> {
        self.w.clone()
    }
    fn set_settings(&mut self, v: &[f64]) {
        assert_eq!(v.len(), N_W, "an n2 has {} settings", N_W);
        self.w.copy_from_slice(v);
    }
}

impl Mind for N2 {
    fn name(&self) -> &'static str {
        "n2"
    }

    fn decide(&mut self, s: &Senses, last: Option<&Outcome>, _d: &Draws, meter: &mut Meter) -> Choice {
        let (opts, cands) = self.options(s, last, meter);
        let (oi, look, cause_of) = match best_of(&self.w, &cands, meter) {
            Some((ci, sc)) => {
                let c = &cands[ci];
                // cause (T14), as N1: the need with the largest h[n] x |given[n]| for the chosen option, or none
                let mut per = [0.0; NN];
                for n in 0..NN {
                    per[n] = c.row[n] * c.row[NN + n].abs();
                }
                meter.add(NN as u64);
                let mut cs = cause(&per, Parts::default(), sc);
                // as N1 (reporting only): newness for a block, else inborn
                cs.kind = if c.look.is_some() { K_NEWNESS } else { K_INBORN };
                (c.oi, c.look, cs)
            }
            // no option of the five kinds (the body always offers rest, so not expected): the first option
            None => (0, None, Cause { need: None, kind: K_OTHER, strength: 0.0 }),
        };
        let o = opts[oi].clone();
        self.finish(s, &o, look);
        Choice { which: o.which, cause: cause_of }
    }

    fn save(&self) -> Vec<u8> {
        let mut v = header("n2");
        for &x in self.w.iter() {
            put_f64(&mut v, x);
        }
        self.kit.save_into(&mut v);
        v
    }

    fn load(bytes: &[u8]) -> Self {
        let mut r = Reader::new(body_of("n2", bytes));
        let mut w = vec![0.0; N_W];
        for x in w.iter_mut() {
            *x = r.f64();
        }
        let kit = Kit::load_from(&mut r);
        N2 { kit, w }
    }

    fn size_bytes(&self) -> usize {
        self.save().len()
    }
}

/// A fresh mind, for `boundary::make` (the bench's genome if one was given, else all 0).
pub fn new() -> Box<dyn Mind> {
    Box::new(N2::new())
}

/// A mind from what `save` gave, for `boundary::load_named`.
pub fn load(bytes: &[u8]) -> Box<dyn Mind> {
    Box::new(<N2 as Mind>::load(bytes))
}
