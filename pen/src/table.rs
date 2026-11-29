//! The table animal (docs/LOG.md E27, review six B3): a brain that works from the contract alone (docs/CONTRACT.md
//! version 2). It is not a measuring tool: it never asks for the world's truth or the whole world. Its rules are the
//! lead's; its numbers are its inborn list, set mechanically by `table-fit` (table_fit.rs) from worlds 1 to 10.
//!
//! It holds two boxes, a food box and a water box: a lower and an upper bound on each of five places of a perceived
//! thing's row, all known without touching: 0 length, 10 width, 4 height, 6 colour, 7 smell (`PLACES`). A thing is in a
//! box when every one of those places, multiplied by its scale (`SCALE`), lies within the bounds.
//!
//! Each decision, the first rule that applies:
//! (a) lying down, as the sleeper: from the first decision at which the inner day length reads below the threshold (inborn
//!     number 0) having read above it, until it reads above it again, it does only (b) and rest;
//! (b) a water need above 0.5, until below 0.1: a take-in offered on a thing in the water box, take it; else a thing in
//!     the water box perceived, approach the nearest; else walk on (rule e);
//! (c) a take-in offered on a thing in the food box and fullness below 1: take it;
//! (d) a thing in the food box perceived with an approach offered (more than 1 cell away): approach the nearest;
//! (e) by day (light reading 1): walk on in its heading (a go-to WALK_BLOCKS blocks along one of eight headings); when the
//!     last walk moved it less than one cell (the contract's "cut short" always reads 0, so a walk that failed is known
//!     from its own place, inner senses 7 and 8), turn to a heading drawn by a seeded draw; by night, rest.
//!
//! The inborn list (at most 21 numbers used): 0 the day-length threshold; 1 to 5 the food box's lower bounds and 6 to 10
//! its upper bounds; 11 to 15 the water box's lower bounds and 16 to 20 its upper bounds, each in the order of `PLACES`
//! and on the scale of `SCALE`. A missing number reads 0.

use crate::boundary::*;

pub const NAME: &str = "table-animal";

/// Row places a box bounds, in order: length, width, height, colour, smell (docs/CONTRACT.md 1d; all always known).
pub const PLACES: [usize; 5] = [0, 10, 4, 6, 7];
pub const NP: usize = 5;
/// Each place is multiplied by this before it is compared with the bounds, so that the judge's 1/256 steps are fine
/// enough and the bounds lie within -8 and 8: colour and smell are whole numbers up to 255, so over 32.
pub const SCALE: [f64; NP] = [1.0, 1.0, 1.0, 1.0 / 32.0, 1.0 / 32.0];
/// Places of the inborn list.
pub const I_THRESHOLD: usize = 0;
pub const I_FOOD_LO: usize = 1;
pub const I_FOOD_HI: usize = 1 + NP;
pub const I_WATER_LO: usize = 1 + 2 * NP;
pub const I_WATER_HI: usize = 1 + 3 * NP;
pub const N_INBORN: usize = 1 + 4 * NP;

/// The acts of contract 2 by number (docs/CONTRACT.md 1f).
const APPROACH: u8 = 0;
const REST: u8 = 3;
const TAKEIN: u8 = 7;
/// Readings (1b): water missing, fullness. Inner senses (1c): light, inner day length, own place east and south.
const R_WATER: usize = 1;
const R_FULL: usize = 5;
const I_LIGHT: usize = 0;
const I_DAYLEN: usize = 1;
const I_EAST: usize = 7;
const I_SOUTH: usize = 8;
/// Row places: offset east and south (cells).
const P_EAST: usize = 2;
const P_SOUTH: usize = 3;
/// The lead's water rule (as the grazer's): start above 0.5, stop below 0.1.
const THIRSTY: f64 = 0.5;
const QUENCHED: f64 = 0.1;
/// Blocks a walk on aims ahead (8 cells to a block); a walk runs at most 10 minutes.
const WALK_BLOCKS: f64 = 4.0;
/// The eight headings (east, south).
const HEADINGS: [(f64, f64); 8] = [(1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (-1.0, 1.0), (-1.0, 0.0), (-1.0, -1.0), (0.0, -1.0), (1.0, -1.0)];
/// A heading not yet drawn.
const NO_HEADING: u8 = 255;

pub struct TableAnimal {
    inb: Vec<f64>,
    drinking: bool,
    asleep: bool,
    primed: bool,
    heading: u8,
    /// draws made (the stream number of the next draw)
    count: u64,
    /// own place (inner 7, 8) when the last walk on began, if the last act chosen was a walk on
    walk_from: Option<(f64, f64)>,
}

impl TableAnimal {
    pub fn new() -> TableAnimal {
        TableAnimal { inb: vec![], drinking: false, asleep: false, primed: false, heading: NO_HEADING, count: 0, walk_from: None }
    }
    fn n(&self, k: usize) -> f64 {
        self.inb.get(k).copied().unwrap_or(0.0)
    }
    /// Whether a row lies in the box whose bounds begin at inborn places `lo` and `hi`.
    pub fn in_box(&self, row: &Row24, lo: usize, hi: usize, meter: &mut Meter) -> bool {
        for k in 0..NP {
            meter.add(1);
            let v = row[PLACES[k]] * SCALE[k];
            if v < self.n(lo + k) || v > self.n(hi + k) {
                return false;
            }
        }
        true
    }
    fn draw_heading(&mut self, d: &Draws) {
        self.heading = d.below(self.count, HEADINGS.len()) as u8;
        self.count += 1;
    }
}

fn choice(which: Which, need: Option<usize>, s: &Senses) -> Choice {
    let strength = need.map_or(0.0, |k| s.needs[k]);
    Choice { which, cause: Cause { need: need.map(|k| k as u8), kind: 0, strength } }
}

fn rest(s: &Senses) -> Choice {
    let i = s.options.iter().position(|o| o.act == REST && o.target.is_none()).unwrap_or(0);
    choice(Which::Option(i), None, s)
}

impl TableAnimal {
    /// The rows in a box (lo, hi), as a list of whether each perceived row is in it.
    fn marks(&self, s: &Senses, lo: usize, hi: usize, meter: &mut Meter) -> Vec<bool> {
        s.things.iter().map(|t| t.row.as_ref().map_or(false, |r| self.in_box(r, lo, hi, meter))).collect()
    }
    /// A take-in offered on a marked row (the first offered, which is on the nearest such row in the list's order).
    fn take_in(s: &Senses, marks: &[bool]) -> Option<usize> {
        s.options.iter().position(|o| o.act == TAKEIN && o.target.map_or(false, |ti| marks[ti]))
    }
    /// An approach offered on the nearest marked row (by squared offset; ties to the first).
    fn approach(s: &Senses, marks: &[bool], meter: &mut Meter) -> Option<usize> {
        let mut best: Option<(f64, usize)> = None;
        for (i, o) in s.options.iter().enumerate() {
            meter.add(1);
            if o.act != APPROACH {
                continue;
            }
            if let Some(ti) = o.target {
                if !marks[ti] {
                    continue;
                }
                let r = &s.things[ti].props;
                let d2 = r[P_EAST] * r[P_EAST] + r[P_SOUTH] * r[P_SOUTH];
                if best.map_or(true, |b| d2 < b.0) {
                    best = Some((d2, i));
                }
            }
        }
        best.map(|b| b.1)
    }
    /// Rule (e): by day walk on in the heading; by night rest.
    fn walk_on(&mut self, s: &Senses, d: &Draws, need: Option<usize>) -> Choice {
        if s.inner[I_LIGHT] == 0.0 {
            return rest(s);
        }
        if self.heading == NO_HEADING {
            self.draw_heading(d);
        }
        let (hx, hy) = HEADINGS[self.heading as usize];
        self.walk_from = Some((s.inner[I_EAST], s.inner[I_SOUTH]));
        choice(Which::GoTo(hx * WALK_BLOCKS, hy * WALK_BLOCKS), need, s)
    }
}

impl Mind for TableAnimal {
    fn name(&self) -> &'static str {
        NAME
    }
    fn decide(&mut self, s: &Senses, _last: Option<&Outcome>, d: &Draws, meter: &mut Meter) -> Choice {
        meter.add(1);
        // a walk on that moved it less than one cell (8 cells to a block): turn to a drawn heading
        if let Some((x0, y0)) = self.walk_from.take() {
            let moved = (s.inner[I_EAST] - x0).abs().max((s.inner[I_SOUTH] - y0).abs()) * 8.0;
            if moved < 1.0 {
                self.draw_heading(d);
            }
        }
        // (a) lying down, by the inner day length against the threshold
        let dl = s.inner[I_DAYLEN];
        let thr = self.n(I_THRESHOLD);
        if !self.asleep {
            if dl > thr {
                self.primed = true;
            } else if self.primed && dl < thr {
                self.asleep = true;
                self.primed = false;
            }
        } else if dl > thr {
            self.asleep = false;
            self.primed = true;
        }
        // (b) water
        let w = s.needs[R_WATER];
        if self.drinking && w < QUENCHED {
            self.drinking = false;
        }
        if !self.drinking && w > THIRSTY {
            self.drinking = true;
        }
        if self.drinking {
            let marks = self.marks(s, I_WATER_LO, I_WATER_HI, meter);
            if let Some(i) = Self::take_in(s, &marks) {
                return choice(Which::Option(i), Some(R_WATER), s);
            }
            if let Some(i) = Self::approach(s, &marks, meter) {
                return choice(Which::Option(i), Some(R_WATER), s);
            }
            return self.walk_on(s, d, Some(R_WATER));
        }
        if self.asleep {
            return rest(s);
        }
        let marks = self.marks(s, I_FOOD_LO, I_FOOD_HI, meter);
        // (c) eat what is offered in the food box while the gut has room
        if s.needs[R_FULL] < 1.0 {
            if let Some(i) = Self::take_in(s, &marks) {
                return choice(Which::Option(i), Some(0), s);
            }
        }
        // (d) approach the nearest thing in the food box
        if let Some(i) = Self::approach(s, &marks, meter) {
            return choice(Which::Option(i), Some(0), s);
        }
        // (e) walk on by day, rest by night
        self.walk_on(s, d, None)
    }
    fn save(&self) -> Vec<u8> {
        let mut v = vec![NAME.len() as u8];
        v.extend_from_slice(NAME.as_bytes());
        v.push(self.inb.len() as u8);
        for x in self.inb.iter() {
            v.extend_from_slice(&x.to_le_bytes());
        }
        v.push(self.drinking as u8);
        v.push(self.asleep as u8);
        v.push(self.primed as u8);
        v.push(self.heading);
        v.extend_from_slice(&self.count.to_le_bytes());
        match self.walk_from {
            Some((x, y)) => {
                v.push(1);
                v.extend_from_slice(&x.to_le_bytes());
                v.extend_from_slice(&y.to_le_bytes());
            }
            None => v.push(0),
        }
        v
    }
    fn load(bytes: &[u8]) -> Self {
        let h = NAME.len() + 1;
        assert!(bytes.len() > h && bytes[0] as usize == NAME.len() && &bytes[1..h] == NAME.as_bytes(), "saved bytes do not begin with the name {}", NAME);
        let b = &bytes[h..];
        let f = |k: usize| f64::from_le_bytes(b[k..k + 8].try_into().unwrap());
        let n = b[0] as usize;
        let inb: Vec<f64> = (0..n).map(|i| f(1 + 8 * i)).collect();
        let mut k = 1 + 8 * n;
        let (drinking, asleep, primed, heading) = (b[k] == 1, b[k + 1] == 1, b[k + 2] == 1, b[k + 3]);
        k += 4;
        let count = u64::from_le_bytes(b[k..k + 8].try_into().unwrap());
        k += 8;
        let walk_from = if b[k] == 1 { Some((f(k + 1), f(k + 9))) } else { None };
        TableAnimal { inb, drinking, asleep, primed, heading, count, walk_from }
    }
    fn size_bytes(&self) -> usize {
        8 * self.inb.len() + 4 + 8 + 17
    }
    fn inborn(&self) -> Vec<f64> {
        self.inb.clone()
    }
    fn set_inborn(&mut self, list: &[f64]) {
        self.inb = list.to_vec();
    }
}
