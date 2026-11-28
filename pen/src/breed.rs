//! Settings to breed (docs/CANDIDATES.md section 23.2): a mind that offers its settings as a flat list of numbers that
//! can be read and set. `evolve` reaches minds only through this file, so a further mind (C3b's constants) is made
//! breedable by implementing `Settable` for it and adding one line to `make_with`; the tool does not change.

use crate::boundary::Mind;

/// A mind whose settings can be read and set as a flat list of numbers.
pub trait Settable {
    fn settings(&self) -> Vec<f64>;
    /// `v` has as many numbers as `settings` gives.
    fn set_settings(&mut self, v: &[f64]);
}

fn boxed<M: Mind + Settable + 'static>(mut m: M, v: Option<&[f64]>) -> (Box<dyn Mind>, usize) {
    if let Some(v) = v {
        m.set_settings(v);
    }
    let n = m.settings().len();
    (Box::new(m), n)
}

/// A fresh mind of a breedable kind with these settings (none: its own), and how many settings it has; none for a
/// kind that cannot be bred.
pub fn make_with(name: &str, v: Option<&[f64]>) -> Option<(Box<dyn Mind>, usize)> {
    match name {
        // a fresh n1 with no settings given has all weights 0 (or the bench's genome); evolve always gives them
        "n1" => Some(boxed(crate::n1::N1::new(), v)),
        // a fresh n2 with no settings given has all weights 0 (or the bench's genome)
        "n2" => Some(boxed(crate::n2::N2::new(), v)),
        "c3c" => Some(boxed(crate::c3c::C3c::new(), v)),
        "c3d" => Some(boxed(crate::c3d::C3d::new(), v)),
        _ => None,
    }
}

/// The default settings of a breedable kind (what a fresh mind with no genome holds).
pub fn default_settings(name: &str) -> Option<Vec<f64>> {
    match name {
        "c3c" => Some(crate::c3c::Tune::default_tune_vec()),
        "c3d" => Some(crate::c3d::Tune::default_tune_vec()),
        // the old table mind: its settings live in the world (`mind::Tune`), set per life by `evolve` (a thread's genome)
        "table" => Some(crate::mind::Tune::default_vec()),
        // the net mind: the table's 33 then its three (learning step, share for repeated pairs, error-bonus scale)
        "net" => Some(crate::net::default_vec()),
        _ => None,
    }
}

/// How many settings a breedable kind has.
pub fn settings_len(name: &str) -> Option<usize> {
    if name == "table" {
        return Some(crate::mind::N_TUNE);
    }
    if name == "net" {
        return Some(crate::mind::N_TUNE + crate::net::N_EXTRA);
    }
    make_with(name, None).map(|m| m.1)
}

/// Settings as text: one number per line, written so that reading it back gives the same bits (Rust's shortest
/// round-trip form).
pub fn to_text(v: &[f64]) -> String {
    let mut s = String::with_capacity(v.len() * 24);
    for x in v.iter() {
        s.push_str(&format!("{:?}\n", x));
    }
    s
}

/// Settings from text: one number per line (blank lines skipped).
pub fn from_text(t: &str) -> Result<Vec<f64>, String> {
    let mut out = vec![];
    for (i, line) in t.lines().enumerate() {
        let l = line.trim();
        if l.is_empty() {
            continue;
        }
        out.push(l.parse::<f64>().map_err(|e| format!("line {}: {} ({})", i + 1, l, e))?);
    }
    Ok(out)
}
