//! Candidate C7, reckon each option by how much better off it leaves the body (docs/CANDIDATES.md section 17.3), and
//! its variant c7-two. Not built yet: a placeholder that owns a kit, keeps it up to date and always rests, so the
//! builder of C7 edits only this file.

use crate::boundary::*;
use crate::kit::*;
use crate::mind::act;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Variant {
    /// `c7`: single options
    One,
    /// `c7-two`: also ordered pairs of the four best single options
    Two,
}

impl Variant {
    fn name(self) -> &'static str {
        match self {
            Variant::One => "c7",
            Variant::Two => "c7-two",
        }
    }
}

pub struct C7 {
    v: Variant,
    kit: Kit,
    /// decisions made
    count: u64,
}

impl C7 {
    pub fn new(v: Variant) -> C7 {
        C7 { v, kit: Kit::new(), count: 0 }
    }
}

impl Mind for C7 {
    fn name(&self) -> &'static str {
        self.v.name()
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
        let mut v = header(self.v.name());
        put_u64(&mut v, self.count);
        self.kit.save_into(&mut v);
        v
    }

    fn load(bytes: &[u8]) -> Self {
        // the variant is the name the saved bytes begin with
        let n = bytes[0] as usize;
        let v = match &bytes[1..1 + n] {
            b"c7" => Variant::One,
            b"c7-two" => Variant::Two,
            _ => panic!("saved bytes are not of a C7 mind"),
        };
        let mut r = Reader::new(body_of(v.name(), bytes));
        let count = r.u64();
        let kit = Kit::load_from(&mut r);
        C7 { v, kit, count }
    }

    fn size_bytes(&self) -> usize {
        self.save().len()
    }
}

/// A mind from what `save` gave (the variant is read from the name it begins with), for `boundary::load_named`.
pub fn load(bytes: &[u8]) -> Box<dyn Mind> {
    Box::new(<C7 as Mind>::load(bytes))
}
