//! Candidate C3b, the instinct tree with each limit patched by a rule (docs/CANDIDATES.md section 17.4). Not built
//! yet: a placeholder that owns a kit, keeps it up to date and always rests, so the builder of C3b edits only this
//! file.

use crate::boundary::*;
use crate::kit::*;
use crate::mind::act;

pub struct C3b {
    kit: Kit,
    /// decisions made
    count: u64,
}

impl Mind for C3b {
    fn name(&self) -> &'static str {
        "c3b"
    }

    fn decide(&mut self, s: &Senses, last: Option<&Outcome>, _d: &Draws, meter: &mut Meter) -> Choice {
        let opts = self.kit.begin(s, last, meter);
        meter.add(self.kit.upkeep);
        let pick = opts.iter().position(|o| o.act == act::REST).unwrap_or(0);
        self.kit.chose(s, &opts[pick]);
        self.count += 1;
        Choice { which: opts[pick].which, cause: Cause { need: None, kind: K_OTHER, strength: 0.0 } }
    }

    fn save(&self) -> Vec<u8> {
        let mut v = header("c3b");
        put_u64(&mut v, self.count);
        self.kit.save_into(&mut v);
        v
    }

    fn load(bytes: &[u8]) -> Self {
        let mut r = Reader::new(body_of("c3b", bytes));
        let count = r.u64();
        let kit = Kit::load_from(&mut r);
        C3b { kit, count }
    }

    fn size_bytes(&self) -> usize {
        self.save().len()
    }
}

/// A fresh mind, for `boundary::make`.
pub fn new() -> Box<dyn Mind> {
    Box::new(C3b { kit: Kit::new(), count: 0 })
}

/// A mind from what `save` gave, for `boundary::load_named`.
pub fn load(bytes: &[u8]) -> Box<dyn Mind> {
    Box::new(<C3b as Mind>::load(bytes))
}
