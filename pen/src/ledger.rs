//! The ledger (docs/LOG.md E16 (a)): the books of energy (kJ) and dry matter (g) of a whole world from its first minute
//! to its last, kept by the world only when asked for. It reads; it changes nothing.
//!
//! Stocks (`Stock`): things not gone (food energy by their material; dry matter = fresh weight x (1 - water share)),
//! the bodies of the dead lying as things (things labelled "body"), every animal's gut (living or dead), the living
//! animals' fat and lean, and the bodies of the dead still in their records (no body left lying). Lean is valued at what
//! burning it yields (4 kJ a gram); fat at 33.5 kJ a gram; the matter of a body is its lean mass plus its fat mass.
//!
//! Flows, booked where they happen: grown (every thing that appears by a rule of growth), placed and removed by a
//! change of the world, eaten (things into guts), spent as heat by the bodies, the energy the body's rules destroy
//! (lean built at 13 kJ a gram holds 4; of a surplus laid as fat, 27% lost; fat above its cap lost), the matter the
//! body's rules destroy or make (dry matter leaving the gut, fat laid and burned, lean built and burned), decay's
//! removals, things that wander gone at the end of their life or cleared at the hard season, spoiling (energy lost and
//! dry matter changed as a material becomes another), and the energy of a body at death that its body of flesh does
//! not carry (flesh is no food).

use crate::body::{FAT_KJ_PER_KG, LEAN_BURN_KJ_PER_KG};
use crate::body::MinuteOut;
use crate::things::Place;
use crate::world::*;

/// Energy (kJ) and dry matter (g) together.
#[derive(Clone, Copy, Debug, Default)]
pub struct Em {
    pub kj: f64,
    pub g: f64,
}

impl Em {
    pub fn add(&mut self, kj: f64, g: f64) {
        self.kj += kj;
        self.g += g;
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Stock {
    pub things: Em,
    pub dead_lying: Em,
    pub guts: Em,
    pub fat: Em,
    pub lean: Em,
    pub dead_records: Em,
}

impl Stock {
    pub fn of(w: &World) -> Stock {
        let mut s = Stock::default();
        for t in w.things.iter() {
            if t.place == Place::Gone {
                continue;
            }
            let (kj, g) = w.em_of(t.id);
            if t.label == "body" {
                s.dead_lying.add(kj, g);
            } else {
                s.things.add(kj, g);
            }
        }
        for c in w.creatures.iter() {
            let b = &c.body;
            s.guts.add(b.e_g, b.g * 1000.0);
            let (fat, lean) = (Em { kj: b.fat, g: b.fat / FAT_KJ_PER_KG * 1000.0 }, Em { kj: b.lean * LEAN_BURN_KJ_PER_KG, g: b.lean * 1000.0 });
            if c.alive {
                s.fat.add(fat.kj, fat.g);
                s.lean.add(lean.kj, lean.g);
            } else {
                // the body left lying holds this animal's lean and fat; without it the record still does
                let left_body = w.settings.dead_body && c.death.map_or(false, |d| d.1 != "removed");
                if !left_body {
                    s.dead_records.add(fat.kj + lean.kj, fat.g + lean.g);
                }
            }
        }
        s
    }
    pub fn total(&self) -> Em {
        let mut e = Em::default();
        for x in [self.things, self.dead_lying, self.guts, self.fat, self.lean, self.dead_records] {
            e.add(x.kj, x.g);
        }
        e
    }
}

#[derive(Clone, Debug, Default)]
pub struct Ledger {
    pub start: Stock,
    /// while a change of the world is applied: what appears is placed, not grown
    pub placing: bool,
    pub grown: Em,
    pub placed: Em,
    pub removed_change: Em,
    pub eaten: Em,
    pub decayed: Em,
    pub aged: Em,
    pub cleared: Em,
    pub spoiled: Em,
    /// kJ spent by the bodies (all of it ends as heat), and digested out of the guts
    pub heat: f64,
    pub digested: f64,
    pub build_loss: f64,
    pub lay_loss: f64,
    pub cap_loss: f64,
    /// grams: dry matter out of the guts; fat laid and burned; lean built and burned
    pub gut_out_g: f64,
    pub fat_laid_g: f64,
    pub fat_burned_g: f64,
    pub lean_built_g: f64,
    pub lean_burned_g: f64,
    /// at deaths that leave a body: the body's energy (fat plus lean) that its flesh does not carry, and the grams of
    /// the bodies left
    pub death_kj: f64,
    pub death_g: f64,
    pub minutes: u64,
}

impl Ledger {
    pub fn new(w: &World) -> Ledger {
        Ledger { start: Stock::of(w), ..Ledger::default() }
    }
    pub fn new_thing(&mut self, kj: f64, g: f64) {
        if self.placing {
            self.placed.add(kj, g);
        } else {
            self.grown.add(kj, g);
        }
    }
    pub fn minute(&mut self, o: &MinuteOut) {
        self.minutes += 1;
        self.heat += o.spent;
        self.digested += o.digested;
        self.build_loss += o.build_loss;
        self.lay_loss += o.lay_loss;
        self.cap_loss += o.cap_loss;
        self.gut_out_g += o.gut_dm_out * 1000.0;
        self.fat_laid_g += o.fat_laid / FAT_KJ_PER_KG * 1000.0;
        self.fat_burned_g += o.fat_burned / FAT_KJ_PER_KG * 1000.0;
        self.lean_built_g += o.lean_built * 1000.0;
        self.lean_burned_g += o.lean_burned * 1000.0;
    }

    /// (residual energy kJ, residual matter g): start + in - out - end.
    pub fn residual(&self, end: &Stock) -> (f64, f64) {
        let (s, e) = (self.start.total(), end.total());
        let kj = s.kj + self.grown.kj + self.placed.kj - self.heat - self.build_loss - self.lay_loss - self.cap_loss - self.decayed.kj - self.aged.kj - self.cleared.kj - self.spoiled.kj - self.removed_change.kj - self.death_kj - e.kj;
        let g = s.g + self.grown.g + self.placed.g - self.gut_out_g + self.fat_laid_g - self.fat_burned_g + self.lean_built_g - self.lean_burned_g - self.decayed.g - self.aged.g - self.cleared.g - self.spoiled.g - self.removed_change.g - e.g;
        (kj, g)
    }

    /// The books as text lines (each prefixed by `pre`).
    pub fn text(&self, end: &Stock, pre: &str) -> String {
        let (rk, rg) = self.residual(end);
        let st = |s: &Stock, k: bool| -> String {
            let v = |e: Em| if k { e.kj } else { e.g };
            format!(
                "things {:.3}, the dead lying {:.3}, guts {:.3}, fat {:.3}, lean {:.3}, the dead in their records {:.3}; all {:.3}",
                v(s.things), v(s.dead_lying), v(s.guts), v(s.fat), v(s.lean), v(s.dead_records), v(s.total())
            )
        };
        let mut t = String::new();
        t.push_str(&format!("{}energy, kJ:\n", pre));
        t.push_str(&format!("{}  stood at the start: {}\n", pre, st(&self.start, true)));
        t.push_str(&format!("{}  grown {:.3}; placed by the change {:.3}\n", pre, self.grown.kj, self.placed.kj));
        t.push_str(&format!("{}  taken in by animals {:.3} (into guts); digested out of guts {:.3}; left guts undigested 0 (the gut's energy is all digested)\n", pre, self.eaten.kj, self.digested));
        t.push_str(&format!("{}  spent by bodies as heat {:.3}\n", pre, self.heat));
        t.push_str(&format!("{}  destroyed by the body's rules: lean built at 13 kJ a gram holding 4 {:.3}; 27% of a surplus laid as fat {:.3}; fat above its cap {:.3}\n", pre, self.build_loss, self.lay_loss, self.cap_loss));
        t.push_str(&format!("{}  removed by decay {:.3}; things that wander gone at the end of their life {:.3}; cleared at the hard season {:.3}; removed by the change {:.3}\n", pre, self.decayed.kj, self.aged.kj, self.cleared.kj, self.removed_change.kj));
        t.push_str(&format!("{}  lost as materials spoil {:.3}\n", pre, self.spoiled.kj));
        t.push_str(&format!("{}  bodies at death: fat and lean the body of flesh does not carry (flesh is no food) {:.3}\n", pre, self.death_kj));
        t.push_str(&format!("{}  stands at the end: {}\n", pre, st(end, true)));
        let grown = self.grown.kj + self.placed.kj;
        t.push_str(&format!("{}  residual (start + grown + placed - spent - destroyed - removed - lost - end) {:.6} kJ; {:.3e} of all energy grown and placed ({:.3})\n", pre, rk, if grown != 0.0 { rk / grown } else { 0.0 }, grown));
        t.push_str(&format!("{}dry matter, g:\n", pre));
        t.push_str(&format!("{}  stood at the start: {}\n", pre, st(&self.start, false)));
        t.push_str(&format!("{}  grown {:.3}; placed by the change {:.3}\n", pre, self.grown.g, self.placed.g));
        t.push_str(&format!("{}  taken in by animals {:.3} (into guts); left guts {:.3} (its energy all digested; no dung exists, so it leaves the world)\n", pre, self.eaten.g, self.gut_out_g));
        t.push_str(&format!("{}  made and destroyed by the body's rules: fat laid {:.3}, fat burned {:.3}, lean built {:.3}, lean burned {:.3}\n", pre, self.fat_laid_g, self.fat_burned_g, self.lean_built_g, self.lean_burned_g));
        t.push_str(&format!("{}  removed by decay {:.3}; things that wander gone at the end of their life {:.3}; cleared at the hard season {:.3}; removed by the change {:.3}\n", pre, self.decayed.g, self.aged.g, self.cleared.g, self.removed_change.g));
        t.push_str(&format!("{}  lost as materials spoil {:.3} (a leaf turning to leaf mould gains: its water share falls to 0)\n", pre, self.spoiled.g));
        t.push_str(&format!("{}  bodies left lying at death {:.3} (moved from the bodies to the dead lying)\n", pre, self.death_g));
        t.push_str(&format!("{}  stands at the end: {}\n", pre, st(end, false)));
        let gg = self.grown.g + self.placed.g;
        t.push_str(&format!("{}  residual (start + grown + placed - left guts + fat laid - fat burned + lean built - lean burned - removed - lost - end) {:.6} g; {:.3e} of all dry matter grown and placed ({:.3})\n", pre, rg, if gg != 0.0 { rg / gg } else { 0.0 }, gg));
        t
    }
}
