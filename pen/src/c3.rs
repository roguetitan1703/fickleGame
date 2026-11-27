//! Candidate C3, an instinct tree (docs/CANDIDATES.md section 6). Not built yet: this file holds only a stub, so
//! the builder of C3 edits only this file (and uses kit.rs without editing it).

use crate::boundary::*;

pub struct C3;

impl Mind for C3 {
    fn name(&self) -> &'static str {
        "c3"
    }
    fn decide(&mut self, _s: &Senses, _last: Option<&Outcome>, _d: &Draws, _meter: &mut Meter) -> Choice {
        stop()
    }
    fn save(&self) -> Vec<u8> {
        stop()
    }
    fn load(_bytes: &[u8]) -> Self {
        stop()
    }
    fn size_bytes(&self) -> usize {
        0
    }
}

fn stop() -> ! {
    eprintln!("the mind c3 is not built yet (docs/CANDIDATES.md section 6)");
    std::process::exit(2)
}

/// A fresh mind, for `boundary::make`.
pub fn new() -> Box<dyn Mind> {
    stop()
}

/// A mind from what `save` gave, for `boundary::load_named`.
pub fn load(_bytes: &[u8]) -> Box<dyn Mind> {
    stop()
}
