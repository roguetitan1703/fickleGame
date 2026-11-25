//! Bodies: a list of parts. Everything below is worked out from the part numbers, never declared.

use crate::materials::Tables;

#[derive(Clone, Debug)]
pub struct Part {
    pub mark: u8,
    pub name: &'static str,
    pub len: f64,
    pub wid: f64,
    pub thick: f64,
    pub edge: f64,
    pub freedom: f64,
    pub mover: f64,
    pub lined: bool,
    pub mat: usize,
}

impl Part {
    pub fn weight(&self) -> f64 {
        self.len * self.wid * self.thick * 1000.0
    }
    pub fn push(&self) -> f64 {
        self.mover * self.wid * self.thick * 300000.0
    }
    pub fn stroke(&self, held_len: f64) -> f64 {
        (self.len + held_len) * self.freedom
    }
    pub fn strike_energy(&self, held_len: f64) -> f64 {
        self.push() * self.stroke(held_len)
    }
    pub fn grip(&self) -> f64 {
        self.push() * self.freedom
    }
    pub fn reach(&self, held_len: f64) -> f64 {
        self.len + 0.3 + held_len
    }
    pub fn contact_area(&self) -> f64 {
        self.wid * self.thick * (1.0 - 0.9 * self.edge)
    }
}

#[allow(clippy::too_many_arguments)]
fn part(mark: u8, name: &'static str, len: f64, wid: f64, thick: f64, edge: f64, freedom: f64, mover: f64, lined: bool, mat: usize) -> Part {
    Part { mark, name, len, wid, thick, edge, freedom, mover, lined, mat }
}

/// The seed creature, hand-made, one kind. Trunk, jaw, two forelimbs, two hindlimbs, tail.
pub fn seed_body(t: &Tables) -> Vec<Part> {
    let flesh = t.id("flesh");
    let tooth = t.id("tooth");
    vec![
        part(1, "trunk", 0.35, 0.12, 0.10, 0.0, 0.0, 0.0, false, flesh),
        part(2, "jaw", 0.10, 0.08, 0.06, 0.6, 0.3, 0.4, true, tooth),
        part(3, "forelimb", 0.25, 0.03, 0.03, 0.1, 0.9, 0.5, false, flesh),
        part(3, "forelimb", 0.25, 0.03, 0.03, 0.1, 0.9, 0.5, false, flesh),
        part(4, "hindlimb", 0.30, 0.05, 0.05, 0.0, 0.5, 0.6, false, flesh),
        part(4, "hindlimb", 0.30, 0.05, 0.05, 0.0, 0.5, 0.6, false, flesh),
        part(5, "tail", 0.40, 0.02, 0.02, 0.0, 1.0, 0.3, false, flesh),
    ]
}

pub fn body_weight(parts: &[Part]) -> f64 {
    parts.iter().map(|p| p.weight()).sum()
}

/// Longest bare reach of any moving part.
pub fn bare_reach(parts: &[Part]) -> f64 {
    let mut r = 0.0;
    for p in parts {
        if p.mover > 0.0 && p.reach(0.0) > r {
            r = p.reach(0.0);
        }
    }
    r
}
