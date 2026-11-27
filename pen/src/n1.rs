//! Candidate N1, a small network that scores options (docs/CANDIDATES.md section 23.1). The kit and its options are
//! C3b's (take in a thing in reach, approach a sensed thing, go to a remembered place, go and look at a block, rest).
//! Each option is described by a row of 23 numbers; twelve hidden units z = W1 . row, a = z / (1 + |z|); score =
//! w2 . a + b. The highest score is done, equal scores to the first listed; no draw. The 289 weights are fixed in life
//! (the animal's inheritance, bred by `evolve`), saved and loaded with the kit.

use crate::boundary::*;
use crate::breed::Settable;
use crate::kit::*;
use crate::mind::act;
use std::sync::OnceLock;

/// Numbers in the row of one option.
pub const ROW: usize = 23;
/// Hidden units.
pub const HID: usize = 12;
/// Weights: W1 (HID rows of ROW, unit by unit), then w2 (HID), then b.
pub const N_W: usize = ROW * HID + HID + 1;
/// The factor on a thing's offer in the row (12 x P[n], held to -1..1).
const STIM: f64 = 12.0;
/// What an untried thing is believed to give energy and water.
const BORN_GUESS: f64 = 0.6;
/// Cells away are divided by this (and held to 1).
const CELLS_SCALE: f64 = 32.0;

/// The five kinds of option, in the order of row places 17 to 21.
const K_TAKEIN: usize = 0;
const K_APPROACH: usize = 1;
const K_PLACE: usize = 2;
const K_BLOCK: usize = 3;
const K_REST: usize = 4;

/// The weights every fresh `n1` gets (from the bench's `--genome FILE`); unset: all 0.
static GENOME: OnceLock<Vec<f64>> = OnceLock::new();

/// Set the weights every fresh `n1` of this run gets. Once per run.
pub fn set_genome(w: Vec<f64>) -> Result<(), String> {
    if w.len() != N_W {
        return Err(format!("an n1 genome has {} numbers; got {}", N_W, w.len()));
    }
    GENOME.set(w).map_err(|_| "the n1 genome is already set".to_string())
}

pub struct N1 {
    kit: Kit,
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
struct Cand {
    /// its place in the option list (looks are appended after the kit's options)
    oi: usize,
    /// the block, for a go-and-look
    look: Option<(i32, i32)>,
    row: [f64; ROW],
}

impl N1 {
    pub fn new() -> N1 {
        let w = GENOME.get().cloned().unwrap_or_else(|| vec![0.0; N_W]);
        N1 { kit: Kit::new(), w }
    }

    /// The row of 23 numbers for an option (section 23.1). Places 1 to 7 the needs, 8 to 14 what it is believed to
    /// give, 15 cells away / 32 held to 1, 16 newness for a block, 17 to 21 its kind, 22 same aim, 23 always 1.
    fn row(h: &[f64; NN], given: &[f64; NN], cells: f64, newness: f64, kind: usize, same: bool, meter: &mut Meter) -> [f64; ROW] {
        let mut r = [0.0; ROW];
        r[..NN].copy_from_slice(h);
        r[NN..2 * NN].copy_from_slice(given);
        r[14] = (cells / CELLS_SCALE).min(1.0);
        r[15] = newness;
        r[16 + kind] = 1.0;
        r[21] = if same { 1.0 } else { 0.0 };
        r[22] = 1.0;
        meter.add(ROW as u64);
        r
    }

    /// score = w2 . a + b, a = z / (1 + |z|), z = W1 . row.
    fn score(&self, row: &[f64; ROW], meter: &mut Meter) -> f64 {
        let w = &self.w;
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
}

impl Settable for N1 {
    fn settings(&self) -> Vec<f64> {
        self.w.clone()
    }
    fn set_settings(&mut self, v: &[f64]) {
        assert_eq!(v.len(), N_W, "an n1 has {} settings", N_W);
        self.w.copy_from_slice(v);
    }
}

impl Mind for N1 {
    fn name(&self) -> &'static str {
        "n1"
    }

    fn decide(&mut self, s: &Senses, last: Option<&Outcome>, _d: &Draws, meter: &mut Meter) -> Choice {
        let mut opts = self.kit.begin(s, last, meter);
        // the kit's round-two upkeep is charged to this mind, as to C3b
        meter.add(self.kit.upkeep);
        let looks = self.kit.looks(s, meter);
        let mut h = [0.0; NN];
        for n in 0..NN {
            h[n] = s.needs.get(n).copied().unwrap_or(0.0);
        }
        let (hx, hy) = (s.inner[I_X], s.inner[I_Y]);
        let last_choice = self.kit.last.clone();
        // RULE UNWRITTEN (literal reading): only the five kinds of option the row can name are options of N1: take in
        // a thing in reach, approach a sensed thing not in reach, a kit go-to to a remembered place, go and look at a
        // block, rest. Every other act of the body (move on, retreat, strike, push, grip, release, a take-in out of
        // reach, an approach in reach) is left out, so it is never chosen.
        let mut cands: Vec<Cand> = Vec::with_capacity(opts.len() + looks.len());
        for (oi, o) in opts.iter().enumerate() {
            meter.add(1);
            if (o.act == act::TAKEIN && o.in_reach) || (o.act == act::APPROACH && !o.in_reach) {
                let (sg, ti) = match (o.sign, o.target) {
                    (Some(sg), Some(ti)) => (sg, ti),
                    _ => continue,
                };
                // 12 x P[n] held to -1..1 (the kit's offer, with its wet rule for water, as C3b reads it); an untried
                // thing 0.6 for energy and water. RULE UNWRITTEN (literal reading, as C3b): an untried thing gives 0
                // to the other needs (its blame, if any, is not in the row).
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
                // RULE UNWRITTEN (literal reading, C7's): "aims where the last decision aimed" for a thing is the same
                // thing (token) as the act chosen last, whatever that act (a take-in after an approach of it counts).
                let same = last_choice.as_ref().map_or(false, |l| l.token.is_some() && l.token == o.token);
                let kind = if o.act == act::TAKEIN { K_TAKEIN } else { K_APPROACH };
                let row = Self::row(&h, &given, s.things[ti].props[P_DIST], 0.0, kind, same, meter);
                cands.push(Cand { oi, look: None, row });
            } else if o.act == act::GOTO && o.goto_need.is_some() {
                let n = o.goto_need.unwrap();
                let mut given = [0.0; NN];
                given[n] = o.goto_strength;
                // RULE UNWRITTEN (literal reading, C7's): the same aim for a place is a go-to for the same need to the
                // same place as the act chosen last.
                let same = last_choice.as_ref().map_or(false, |l| l.act == act::GOTO && l.goto_need == Some(n) && l.goto_at == Some(o.goto_at));
                let cells = cells_between(hx, hy, o.goto_at.0, o.goto_at.1);
                meter.add(2);
                let row = Self::row(&h, &given, cells, 0.0, K_PLACE, same, meter);
                cands.push(Cand { oi, look: None, row });
            } else if o.act == act::REST {
                // RULE UNWRITTEN (literal reading): rest aims at nothing, so its place 22 is always 0
                let row = Self::row(&h, &[0.0; NN], 0.0, 0.0, K_REST, false, meter);
                cands.push(Cand { oi, look: None, row });
            }
        }
        for l in looks.iter() {
            let oi = opts.len();
            opts.push(l.opt());
            let same = last_choice.as_ref().map_or(false, |x| x.look == Some(l.block));
            let row = Self::row(&h, &[0.0; NN], l.cells, l.newness, K_BLOCK, same, meter);
            cands.push(Cand { oi, look: Some(l.block), row });
        }
        // the highest score; equal scores to the first listed
        let mut pick: Option<(usize, f64)> = None;
        for (ci, c) in cands.iter().enumerate() {
            let sc = self.score(&c.row, meter);
            if pick.map_or(true, |p| sc > p.1) {
                pick = Some((ci, sc));
            }
        }
        let (oi, cause_of) = match pick {
            Some((ci, sc)) => {
                let c = &cands[ci];
                // cause (T14): the need with the largest h[n] x |given[n]| for the chosen option, or none
                let mut per = [0.0; NN];
                for n in 0..NN {
                    per[n] = h[n] * c.row[NN + n].abs();
                }
                meter.add(NN as u64);
                let mut cs = cause(&per, Parts::default(), sc);
                // RULE UNWRITTEN (reporting only, 3.6): the kind is newness for a block, else inborn (the weights are
                // the inheritance)
                cs.kind = if c.look.is_some() { K_NEWNESS } else { K_INBORN };
                if let Some(b) = c.look {
                    self.kit.mark_look(b);
                }
                (c.oi, cs)
            }
            // no option of the five kinds (the body always offers rest, so not expected): the first option
            None => (0, Cause { need: None, kind: K_OTHER, strength: 0.0 }),
        };
        let o = opts[oi].clone();
        self.kit.chose(s, &o);
        Choice { which: o.which, cause: cause_of }
    }

    fn save(&self) -> Vec<u8> {
        let mut v = header("n1");
        for &x in self.w.iter() {
            put_f64(&mut v, x);
        }
        self.kit.save_into(&mut v);
        v
    }

    fn load(bytes: &[u8]) -> Self {
        let mut r = Reader::new(body_of("n1", bytes));
        let mut w = vec![0.0; N_W];
        for x in w.iter_mut() {
            *x = r.f64();
        }
        let kit = Kit::load_from(&mut r);
        N1 { kit, w }
    }

    fn size_bytes(&self) -> usize {
        self.save().len()
    }
}

/// A fresh mind, for `boundary::make` (the bench's genome if one was given, else all 0).
pub fn new() -> Box<dyn Mind> {
    Box::new(N1::new())
}

/// A mind from what `save` gave, for `boundary::load_named`.
pub fn load(bytes: &[u8]) -> Box<dyn Mind> {
    Box::new(<N1 as Mind>::load(bytes))
}
