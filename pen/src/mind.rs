//! The mind: needs, sensing, the picture, choosing, learning.

use crate::body::bare_reach;
use crate::rng::{h4, p};
use crate::things::{Place, Thing};
use crate::world::*;
use std::collections::BTreeMap;

pub mod act {
    pub const APPROACH: u8 = 0;
    pub const RETREAT: u8 = 1;
    pub const MOVEON: u8 = 2;
    pub const REST: u8 = 3;
    pub const STRIKE: u8 = 4;
    pub const PUSH: u8 = 5;
    pub const GRIP: u8 = 6;
    pub const TAKEIN: u8 = 7;
    pub const RELEASE: u8 = 8;
    pub const GOTO: u8 = 9;
    pub fn name(a: u8) -> &'static str {
        match a {
            0 => "approach",
            1 => "retreat from",
            2 => "move on",
            3 => "rest",
            4 => "strike",
            5 => "push",
            6 => "grip",
            7 => "take in",
            8 => "release",
            _ => "go to remembered place",
        }
    }
    pub fn meeting(a: u8) -> bool {
        a >= STRIKE && a <= RELEASE
    }
}

pub const NONE32: u32 = u32::MAX;
pub const NN: usize = 5;
/// energy, water, damage, tired, alone
pub const WEIGHTS: [f64; 5] = [1.0, 1.0, 2.0, 0.6, 0.5];
pub const CR_BASE: u32 = 1_000_000_000;
/// The alone gap rises by 1 in this many ticks while no creature is within sense range (12 hours).
pub const ALONE_RISE_TICKS: f64 = 720.0;
pub const COMFORT: f64 = 0.7;
// Lead, 27 Nov: 400 was never worked out. A creature meets about 2,800 entries' worth in 30 days (measured with
// an unlimited memory); 1,200 holds about four tenths of that.
pub const MAX_ENTRIES: usize = 1200;

pub fn disc(g: &[f64; 5]) -> f64 {
    let mut d = 0.0;
    for i in 0..NN {
        if i == 2 {
            // Lead, 27 Nov: a wound hurts by its size, not by the square of the total. With the square, a first
            // wound cost a healthy creature almost nothing, so it ate poison as food with a small price
            // (six or seven caps each in 30 days, in every version). Weight 0.5 per unit of damage, worked by
            // hand: one bare strike (0.01) must cost no more than curiosity pays (0.005) or nothing is ever
            // tried with a bare limb; a cap (0.30) then costs 0.15, ten times what a meal eases.
            d += 0.5 * g[i];
        } else {
            d += WEIGHTS[i] * g[i] * g[i];
        }
    }
    d
}
pub fn clampg(g: [f64; 5]) -> [f64; 5] {
    let mut o = g;
    for v in o.iter_mut() {
        if *v < 0.0 {
            *v = 0.0
        }
        if *v > 1.0 {
            *v = 1.0
        }
    }
    o
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Bundle {
    pub size: u8,
    pub motion: u8,
    pub colour: u8,
    pub smell: u8,
    pub feel: u8,
    pub height: u8,
}
impl Bundle {
    pub fn pack(&self) -> u32 {
        (self.size as u32)
            | (self.motion as u32) << 3
            | (self.colour as u32) << 5
            | (self.smell as u32) << 9
            | (self.feel as u32) << 13
            | (self.height as u32) << 15
    }
    /// size and feel, 0..20
    pub fn sf(&self) -> u32 {
        self.size as u32 * 4 + self.feel as u32
    }
}

pub fn size_class(len: f64, trunk: f64) -> u8 {
    let r = len / trunk;
    if r < 1.0 / 16.0 {
        0
    } else if r < 0.25 {
        1
    } else if r < 1.0 {
        2
    } else if r < 4.0 {
        3
    } else {
        4
    }
}
pub fn feel_class(h: f64) -> u8 {
    if h < 1.0 {
        1
    } else if h < 5.0 {
        2
    } else {
        3
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    None,
    Thing(u32),
    Creature(usize),
    Water(i32, i32),
    Block(i32, i32),
}

#[derive(Clone, Copy, Debug)]
pub struct Opt {
    pub act: u8,
    pub part: u8, // body part instance, 255 = none
    pub mark: u8,
    pub target: Target,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Key {
    pub grain: u8,
    pub act: u8,
    pub mark: u8,
    pub tgt: u32,
    pub held: u16,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct After {
    pub target: u32,
    pub new: u32,
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub tried: u32,
    /// Times this was only watched (step 2). Counts like `tried` for what the picture predicts, not for curiosity.
    pub seen: u32,
    pub own: [f64; 5],
    pub eventual: [f64; 5],
    pub dd: f64,
    pub spread: f64,
    pub last_day: i64,
    pub after: Vec<(After, u32)>,
}
impl Entry {
    fn new(day: i64) -> Entry {
        Entry { tried: 0, seen: 0, own: [0.0; 5], eventual: [0.0; 5], dd: 0.0, spread: 0.0, last_day: day, after: vec![] }
    }
}

pub struct Picture {
    pub map: BTreeMap<Key, Entry>,
}

pub struct Look {
    pub own: [f64; 5],
    pub eventual: [f64; 5],
    pub fine_tried: u32,
}

impl Picture {
    pub fn new() -> Picture {
        Picture { map: BTreeMap::new() }
    }
    /// Born knowing: three entries entered as tried 3 times. SPEC GAP 1: "a thing smelling 2" is held as a wildcard
    /// entry (grain 4) keyed by act, part mark and smell; the water entry is an exact-bundle entry.
    pub fn born(&mut self, water: Bundle) {
        let mk = |own: [f64; 5], ev: [f64; 5]| Entry { tried: 3, seen: 0, own, eventual: ev, dd: 0.0, spread: 0.0, last_day: 0, after: vec![] };
        self.map.insert(
            Key { grain: 4, act: act::TAKEIN, mark: 2, tgt: 2, held: 0 },
            mk([-0.05, 0.0, 0.0, 0.0, 0.0], [-0.05, 0.0, 0.0, 0.0, 0.0]),
        );
        self.map.insert(
            Key { grain: 0, act: act::TAKEIN, mark: 2, tgt: water.pack(), held: 255 },
            mk([0.0, -0.13, 0.0, 0.0, 0.0], [0.0, -0.13, 0.0, 0.0, 0.0]),
        );
        self.map.insert(
            Key { grain: 4, act: act::APPROACH, mark: 0, tgt: 2, held: 0 },
            mk([0.0; 5], [-0.03, 0.0, 0.0, 0.0, 0.0]),
        );
        // Step 2: approaching a thing smelling 1 (another creature) eases the alone gap by 0.05.
        self.map.insert(
            Key { grain: 4, act: act::APPROACH, mark: 0, tgt: 1, held: 0 },
            mk([0.0; 5], [0.0, 0.0, 0.0, 0.0, -0.05]),
        );
    }

    pub fn lookup(&self, keys: &[Key; 5]) -> Look {
        let es: Vec<Option<&Entry>> = keys.iter().map(|k| self.map.get(k)).collect();
        // Lead, 27 Nov: what counts as "new" is a new use of a part on a new sort of thing (act, part, the
        // thing's size and feel, holding or not), not the same stone seen moving, or before it was touched.
        // Counting newness at the finest grain left a creature something untried at every moment of its life.
        let fine_tried = es[2].map_or(0, |e| e.tried);
        // SPEC GAP 1: the step 2 text says watching does not raise `tried`, but an entry that was only seen is
        // never read by this lookup (it needs tried >= 1), so watching could change nothing. `eff` counts a
        // watched entry like a tried one here; `fine_tried` (curiosity) still counts only own tries.
        // Lead, 27 Nov: grains are mixed by how much evidence each holds, from the finest down. An entry with n
        // tries takes n / (n + 2) of the say that is left (a thing only watched counts as half a try); the
        // coarser grains share the rest, and what nobody knows counts as nothing. The old rule ignored an exact
        // entry until it had 3 tries, so "eating is good" overrode a poisoning until the third poisoning.
        {
            let (mut own, mut ev) = ([0.0; 5], [0.0; 5]);
            let mut left = 1.0;
            for e in es.iter().flatten() {
                let n = e.tried as f64 + 0.5 * e.seen as f64;
                if n <= 0.0 {
                    continue;
                }
                let wgt = left * n / (n + 2.0);
                for k in 0..NN {
                    own[k] += wgt * e.own[k];
                    ev[k] += wgt * e.eventual[k];
                }
                left -= wgt;
            }
            return Look { own, eventual: ev, fine_tried };
        }
        #[allow(unreachable_code)]
        let eff = |e: &Entry| e.tried.max(e.seen);
        let mut first3 = None;
        for (i, e) in es.iter().enumerate() {
            if let Some(e) = e {
                if eff(e) >= 3 {
                    first3 = Some(i);
                    break;
                }
            }
        }
        if let Some(i) = first3 {
            let f = es[i].unwrap();
            let mut coarser = None;
            // Lead, 26 Nov: a born-knowing entry (index 1) is a first guess only. Once the creature has tried
            // this exact thing 3 times, its own experience is not mixed with the instinct.
            let from = if i == 0 { 2 } else { i + 1 };
            for j in from..5 {
                if let Some(e) = es[j] {
                    if eff(e) >= 1 {
                        coarser = Some(e);
                        break;
                    }
                }
            }
            let (mut own, mut ev) = ([0.0; 5], [0.0; 5]);
            for k in 0..NN {
                match coarser {
                    Some(c) => {
                        own[k] = 0.7 * f.own[k] + 0.3 * c.own[k];
                        ev[k] = 0.7 * f.eventual[k] + 0.3 * c.eventual[k];
                    }
                    None => {
                        own[k] = f.own[k];
                        ev[k] = f.eventual[k];
                    }
                }
            }
            return Look { own, eventual: ev, fine_tried };
        }
        for e in es.iter().flatten() {
            if eff(e) >= 1 {
                let mut own = [0.0; 5];
                let mut ev = [0.0; 5];
                for k in 0..NN {
                    own[k] = 0.5 * e.own[k];
                    ev[k] = 0.5 * e.eventual[k];
                }
                return Look { own, eventual: ev, fine_tried };
            }
        }
        Look { own: [0.0; 5], eventual: [0.0; 5], fine_tried }
    }

    fn entry(&mut self, key: Key, day: i64) -> &mut Entry {
        if !self.map.contains_key(&key) && self.map.len() >= MAX_ENTRIES {
            let mut victim = None;
            let mut best = f64::INFINITY;
            for (k, e) in self.map.iter() {
                let since = (day - e.last_day).max(0) as f64;
                // Lead, 27 Nov: what mattered is kept longer. A poisoning met once was the first thing forgotten
                // (rare and old), so it was eaten again. An entry's usual change in D now counts like tries:
                // 0.02 of D is worth one try.
                let v = (1.0 + e.tried as f64 + 50.0 * e.dd.abs()) / (1.0 + since);
                if v < best {
                    best = v;
                    victim = Some(*k);
                }
            }
            if let Some(k) = victim {
                self.map.remove(&k);
            }
        }
        self.map.entry(key).or_insert_with(|| Entry::new(day))
    }

    /// One experience updates four entries (grains 0..3).
    pub fn learn(&mut self, keys: &[Key; 5], gaps0: &[f64; 5], actual: [f64; 5], dd: f64, next_ev: [f64; 5], after: After, day: i64) {
        for &gi in &[0usize, 1, 2, 3, 4] {
            let key = keys[gi];
            // Lead, 26 Nov: an instinct (index 1) is corrected by experience where it exists; none is created.
            if gi == 1 && !self.map.contains_key(&key) {
                continue;
            }
            let e = self.entry(key, day);
            let tried = e.tried as f64;
            let predicted = if e.tried == 0 {
                0.0
            } else {
                let mut g = *gaps0;
                for k in 0..NN {
                    g[k] += e.own[k];
                }
                disc(&clampg(g)) - disc(gaps0)
            };
            let mut surprise = (dd - predicted).abs() / (e.spread + 0.01);
            if surprise > 3.0 {
                surprise = 3.0;
            }
            let mut rate = (1.0 / (tried + 1.0)).max(0.15) * (1.0 + surprise);
            if rate > 1.0 {
                rate = 1.0;
            }
            for k in 0..NN {
                e.own[k] += rate * (actual[k] - e.own[k]);
                let target = actual[k] + 0.8 * next_ev[k];
                e.eventual[k] += rate * (target - e.eventual[k]);
            }
            let dev = (dd - e.dd).abs();
            e.dd += rate * (dd - e.dd);
            e.spread += rate * (dev - e.spread);
            e.tried += 1;
            e.last_day = day;
            e.note_after(after);
        }
    }

    /// Step 2: this creature saw another do the act. Every grain `learn` would touch moves toward what was
    /// inferred at `rate` (0.3 x trust); `eventual` also takes 0.8 x `best`. `tried` is not raised.
    pub fn watch(&mut self, keys: &[Key; 5], inferred: [f64; 5], best: [f64; 5], after: After, rate: f64, day: i64) {
        for &gi in &[0usize, 1, 2, 3, 4] {
            let key = keys[gi];
            if gi == 1 && !self.map.contains_key(&key) {
                continue;
            }
            let e = self.entry(key, day);
            for k in 0..NN {
                e.own[k] += rate * (inferred[k] - e.own[k]);
                let target = inferred[k] + 0.8 * best[k];
                e.eventual[k] += rate * (target - e.eventual[k]);
            }
            e.seen += 1;
            e.note_after(after);
        }
    }

    /// The best `eventual` W knows (by worth at its present gaps `g`) for things of this bundle, over every act
    /// and part mark; nothing if none is worth anything. SPEC GAP 2: only exact-bundle (grain 0) entries are
    /// read, whatever is held.
    pub fn best_known(&self, bundle: u32, g: &[f64; 5]) -> [f64; 5] {
        let d0 = disc(g);
        let mut best = (0.0, [0.0; 5]);
        for (k, e) in self.map.iter() {
            if k.grain != 0 || k.tgt != bundle || (e.tried == 0 && e.seen == 0) {
                continue;
            }
            let mut g2 = *g;
            for i in 0..NN {
                g2[i] += e.eventual[i];
            }
            let worth = -(disc(&clampg(g2)) - d0);
            if worth > best.0 {
                best = (worth, e.eventual);
            }
        }
        best.1
    }
}

impl Entry {
    fn note_after(&mut self, after: After) {
        let e = self;
        if let Some(a) = e.after.iter_mut().find(|a| a.0 == after) {
            a.1 += 1;
        } else if e.after.len() < 6 {
            e.after.push((after, 1));
        } else {
            let mut mi = 0;
            for i in 1..e.after.len() {
                if e.after[i].1 < e.after[mi].1 {
                    mi = i;
                }
            }
            e.after[mi] = (after, 1);
        }
    }
}

// ---------- sensing ----------

pub struct Sensed {
    pub target: Target,
    pub bundle: Bundle,
    pub dist2: i32,
    pub cheb: i32,
    pub x: i32,
    pub y: i32,
}

pub fn bundle_of(w: &World, ci: usize, t: &Thing) -> Bundle {
    let c = &w.creatures[ci];
    let m = &w.tables.mats[t.mat];
    let feel = if c.touched.contains(&t.id) { feel_class(w.hard(t)) } else { 0 };
    Bundle {
        size: size_class(t.len, c.parts[0].len),
        motion: if w.tick - t.moved < 10 { 1 } else { 0 },
        colour: m.colour,
        smell: m.smell,
        feel,
        height: if t.height <= bare_reach(&c.parts) { 0 } else { 1 },
    }
}

pub fn water_bundle(w: &World) -> Bundle {
    let m = &w.tables.mats[w.water_mat];
    Bundle { size: 4, motion: 0, colour: m.colour, smell: m.smell, feel: 1, height: 0 }
}

pub fn bundle_of_creature(w: &World, ci: usize, cj: usize) -> Bundle {
    let c = &w.creatures[ci];
    let o = &w.creatures[cj];
    let m = &w.tables.mats[w.flesh_mat];
    Bundle {
        size: size_class(o.parts[0].len, c.parts[0].len),
        motion: if w.tick - o.moved < 10 { 1 } else { 0 },
        colour: m.colour,
        smell: m.smell,
        feel: if c.touched_cr.contains(&(cj as u32)) { feel_class(m.hardness) } else { 0 },
        height: 0,
    }
}

/// The 8 nearest things and living creatures within sense range: (distance squared, id), creatures as CR_BASE + index.
pub fn nearest(w: &World, ci: usize) -> Vec<(i32, u32)> {
    let c = &w.creatures[ci];
    let r2 = if is_day(w.tick) { 144 } else { 9 };
    let mut v: Vec<(i32, u32)> = vec![];
    for t in w.things.iter() {
        if t.place != Place::Ground {
            continue;
        }
        let dx = t.x - c.x;
        let dy = t.y - c.y;
        let d2 = dx * dx + dy * dy;
        if d2 <= r2 {
            v.push((d2, t.id));
        }
    }
    for (j, o) in w.creatures.iter().enumerate() {
        if j == ci || !o.alive {
            continue;
        }
        let dx = o.x - c.x;
        let dy = o.y - c.y;
        let d2 = dx * dx + dy * dy;
        if d2 <= r2 {
            v.push((d2, CR_BASE + j as u32));
        }
    }
    v.sort();
    v.truncate(8);
    v
}

/// Does creature `wi` have creature `x` among the things it senses now?
pub fn sees(w: &World, wi: usize, x: usize) -> bool {
    let (a, b) = (&w.creatures[wi], &w.creatures[x]);
    let r2 = if is_day(w.tick) { 144 } else { 9 };
    let (dx, dy) = (a.x - b.x, a.y - b.y);
    if dx * dx + dy * dy > r2 {
        return false;
    }
    nearest(w, wi).iter().any(|&(_, id)| id == CR_BASE + x as u32)
}

pub fn sense(w: &World, ci: usize) -> Vec<Sensed> {
    let c = &w.creatures[ci];
    let r2 = if is_day(w.tick) { 144 } else { 9 };
    let mut out = vec![];
    for (d2, id) in nearest(w, ci) {
        if id >= CR_BASE {
            let j = (id - CR_BASE) as usize;
            let o = &w.creatures[j];
            out.push(Sensed {
                target: Target::Creature(j),
                bundle: bundle_of_creature(w, ci, j),
                dist2: d2,
                cheb: (o.x - c.x).abs().max((o.y - c.y).abs()),
                x: o.x,
                y: o.y,
            });
            continue;
        }
        let t = &w.things[id as usize];
        out.push(Sensed {
            target: Target::Thing(id),
            bundle: bundle_of(w, ci, t),
            dist2: d2,
            cheb: (t.x - c.x).abs().max((t.y - c.y).abs()),
            x: t.x,
            y: t.y,
        });
    }
    // nearest water cell in range (the cell underfoot counts when it is water)
    let rad = if is_day(w.tick) { 12 } else { 3 };
    let mut best: Option<(i32, i32, i32)> = None;
    for y in (c.y - rad).max(0)..=(c.y + rad).min(H - 1) {
        for x in (c.x - rad).max(0)..=(c.x + rad).min(W - 1) {
            if w.terr(x, y) == 0 {
                continue;
            }
            let d2 = (x - c.x) * (x - c.x) + (y - c.y) * (y - c.y);
            if d2 <= r2 && best.map_or(true, |b| d2 < b.0) {
                best = Some((d2, x, y));
            }
        }
    }
    if let Some((d2, x, y)) = best {
        out.push(Sensed {
            target: Target::Water(x, y),
            bundle: water_bundle(w),
            dist2: d2,
            cheb: (x - c.x).abs().max((y - c.y).abs()),
            x,
            y,
        });
    }
    out
}

pub fn held_sf(w: &World, ci: usize, part: usize) -> Option<u32> {
    let c = &w.creatures[ci];
    c.held[part].map(|h| {
        let t = &w.things[h as usize];
        size_class(t.len, c.parts[0].len) as u32 * 4 + feel_class(w.hard(t)) as u32
    })
}

fn first_held(w: &World, ci: usize) -> Option<u32> {
    let c = &w.creatures[ci];
    for i in 0..c.parts.len() {
        if let Some(s) = held_sf(w, ci, i) {
            return Some(s);
        }
    }
    None
}

pub fn keys_for(w: &World, ci: usize, o: &Opt, bundle: Option<Bundle>) -> [Key; 5] {
    let held = if o.part != 255 { held_sf(w, ci, o.part as usize) } else { first_held(w, ci) };
    let holding = held.is_some() as u16;
    let (t_full, t_sf, t_smell) = match bundle {
        Some(b) => (b.pack(), b.sf(), b.smell as u32),
        None => (NONE32, 255, 255),
    };
    [
        Key { grain: 0, act: o.act, mark: o.mark, tgt: t_full, held: held.map_or(255, |h| h as u16) },
        Key { grain: 4, act: o.act, mark: o.mark, tgt: t_smell, held: 0 },
        Key { grain: 1, act: o.act, mark: o.mark, tgt: t_sf, held: holding },
        Key { grain: 2, act: o.act, mark: o.mark, tgt: 0, held: holding },
        Key { grain: 3, act: o.act, mark: 0, tgt: 0, held: 0 },
    ]
}

// ---------- options ----------

pub struct Cand {
    pub opt: Opt,
    pub bundle: Option<Bundle>,
    pub keys: [Key; 5],
    pub look: Look,
    pub score: f64,
}

pub fn enumerate(w: &World, ci: usize, sensed: &[Sensed]) -> Vec<(Opt, Option<Bundle>)> {
    let c = &w.creatures[ci];
    let mut v: Vec<(Opt, Option<Bundle>)> = vec![];
    v.push((Opt { act: act::REST, part: 255, mark: 0, target: Target::None }, None));
    v.push((Opt { act: act::MOVEON, part: 255, mark: 0, target: Target::None }, None));
    // marks in order of first appearance
    let mut marks: Vec<u8> = vec![];
    for pt in c.parts.iter() {
        if !marks.contains(&pt.mark) {
            marks.push(pt.mark);
        }
    }
    // instance for a mark: for strike/push the instance holding something, else first; for grip the first empty
    let inst_use = |mark: u8| -> Option<usize> {
        let mut first = None;
        for (i, pt) in c.parts.iter().enumerate() {
            if pt.mark == mark {
                if c.held[i].is_some() {
                    return Some(i);
                }
                if first.is_none() {
                    first = Some(i);
                }
            }
        }
        first
    };
    let inst_empty = |mark: u8| -> Option<usize> {
        (0..c.parts.len()).find(|&i| c.parts[i].mark == mark && c.held[i].is_none())
    };
    let inst_holding = |mark: u8| -> Option<usize> {
        (0..c.parts.len()).find(|&i| c.parts[i].mark == mark && c.held[i].is_some())
    };
    // release with no target
    for &mk in &marks {
        if let Some(i) = inst_holding(mk) {
            v.push((Opt { act: act::RELEASE, part: i as u8, mark: mk, target: Target::None }, None));
        }
    }
    for s in sensed {
        let is_thing = matches!(s.target, Target::Thing(_) | Target::Creature(_));
        if s.cheb > 1 {
            v.push((Opt { act: act::APPROACH, part: 255, mark: 0, target: s.target }, Some(s.bundle)));
        }
        if is_thing {
            v.push((Opt { act: act::RETREAT, part: 255, mark: 0, target: s.target }, Some(s.bundle)));
        }
        if s.cheb <= 1 {
            for &mk in &marks {
                let pt0 = c.parts.iter().find(|p| p.mark == mk).unwrap();
                if is_thing && pt0.mover > 0.0 {
                    if let Some(i) = inst_use(mk) {
                        v.push((Opt { act: act::STRIKE, part: i as u8, mark: mk, target: s.target }, Some(s.bundle)));
                        v.push((Opt { act: act::PUSH, part: i as u8, mark: mk, target: s.target }, Some(s.bundle)));
                    }
                    if let Some(i) = inst_empty(mk) {
                        v.push((Opt { act: act::GRIP, part: i as u8, mark: mk, target: s.target }, Some(s.bundle)));
                    }
                }
                if pt0.lined {
                    if let Some(i) = inst_empty(mk) {
                        v.push((Opt { act: act::TAKEIN, part: i as u8, mark: mk, target: s.target }, Some(s.bundle)));
                    }
                }
                if let Some(i) = inst_holding(mk) {
                    v.push((Opt { act: act::RELEASE, part: i as u8, mark: mk, target: s.target }, Some(s.bundle)));
                }
            }
        }
    }
    v
}

pub fn gaps(w: &World, ci: usize) -> [f64; 5] {
    let c = &w.creatures[ci];
    let ge = ((COMFORT - c.energy / ENERGY_FULL) / COMFORT).max(0.0).min(1.0);
    let gw = ((COMFORT - c.water / WATER_FULL) / COMFORT).max(0.0).min(1.0);
    [ge, gw, c.damage.max(0.0).min(1.0), c.tired.max(0.0).min(1.0), c.alone.max(0.0).min(1.0)]
}

/// Energy and water gaps not cut off at comfort: below zero when the store is above its comfortable level.
pub fn raw_gaps(w: &World, ci: usize) -> [f64; 2] {
    let c = &w.creatures[ci];
    [(COMFORT - c.energy / ENERGY_FULL) / COMFORT, (COMFORT - c.water / WATER_FULL) / COMFORT]
}

/// What the alone gap would do each tick if the creature stayed where it is.
pub fn alone_rate(w: &World, ci: usize) -> f64 {
    let r2 = if is_day(w.tick) { 144 } else { 9 };
    let c = &w.creatures[ci];
    let (mut near, mut close) = (false, false);
    for (j, o) in w.creatures.iter().enumerate() {
        if j == ci || !o.alive {
            continue;
        }
        let d2 = (o.x - c.x) * (o.x - c.x) + (o.y - c.y) * (o.y - c.y);
        if d2 <= r2 {
            near = true;
        }
        if d2 <= 36 {
            close = true;
        }
    }
    if close {
        -1.0 / 60.0
    } else if !near {
        1.0 / ALONE_RISE_TICKS
    } else {
        0.0
    }
}

pub fn largest(g: &[f64; 5]) -> f64 {
    let mut m = 0.0;
    for &v in g {
        if v > m {
            m = v;
        }
    }
    m
}

pub fn decide(w: &mut World, ci: usize) {
    let g = gaps(w, ci);
    let d0 = disc(&g);
    let sensed = sense(w, ci);
    let opts = enumerate(w, ci, &sensed);
    let curiosity = w.settings.curiosity;
    let mut cands: Vec<Cand> = Vec::with_capacity(opts.len());
    for (opt, bundle) in opts {
        let keys = keys_for(w, ci, &opt, bundle);
        let look = w.creatures[ci].pic.lookup(&keys);
        let mut g2 = g;
        for k in 0..NN {
            g2[k] += look.eventual[k];
        }
        let worth = -(disc(&clampg(g2)) - d0);
        let score = worth + curiosity / (1.0 + look.fine_tried as f64);
        cands.push(Cand { opt, bundle, keys, look, score });
    }
    // remembered places: one option per other block with any remembered discomfort
    {
        let c = &w.creatures[ci];
        let (mx, my) = (c.x / BLOCK, c.y / BLOCK);
        let mut extra: Vec<Cand> = vec![];
        for by in 0..NB {
            for bx in 0..NB {
                if bx == mx && by == my {
                    continue;
                }
                let ease = c.ease[(by * NB + bx) as usize];
                if !ease.iter().any(|&e| e < -0.005) {
                    continue;
                }
                if block_goal(w, bx, by).is_none() {
                    continue;
                }
                let mut ev = [0.0; 5];
                for k in 0..NN {
                    ev[k] = 0.8 * ease[k];
                }
                let mut g2 = g;
                for k in 0..NN {
                    g2[k] += ev[k];
                }
                let worth = -(disc(&clampg(g2)) - d0);
                let opt = Opt { act: act::GOTO, part: 255, mark: 0, target: Target::Block(bx, by) };
                let keys = keys_for(w, ci, &opt, None);
                extra.push(Cand { opt, bundle: None, keys, look: Look { own: [0.0; 5], eventual: ev, fine_tried: 0 }, score: worth });
            }
        }
        cands.extend(extra);
    }
    // Lead, 27 Nov: effort is felt. Discomfort is the square of each gap, so to a fed creature a wasted act
    // cost nothing and it poked at things all day. Each option now pays for the work it takes beyond resting
    // for the same time (kJ, estimated from the act and the distance), at `effort` per kJ.
    {
        let (cx, cy) = (w.creatures[ci].x, w.creatures[ci].y);
        let effort = w.settings.effort;
        let walk = crate::world::MOVE_COST - crate::world::REST_COST;
        for cd in cands.iter_mut() {
            let ticks_to = |x: i32, y: i32| -> f64 {
                let d = (x - cx).abs().max((y - cy).abs()) as f64;
                let t = d / 3.0;
                if t > 10.0 { 10.0 } else { t }
            };
            let kj = match cd.opt.act {
                act::REST => 0.0,
                act::APPROACH => match cd.opt.target {
                    Target::Thing(id) => {
                        let t = &w.things[id as usize];
                        walk * ticks_to(t.x, t.y)
                    }
                    Target::Creature(j) => walk * ticks_to(w.creatures[j].x, w.creatures[j].y),
                    Target::Water(x, y) => walk * ticks_to(x, y),
                    _ => walk * 10.0,
                },
                act::RETREAT => walk * 5.0,
                act::MOVEON | act::GOTO => walk * 10.0,
                _ => crate::world::REST_COST,
            };
            cd.score -= effort * kj;
        }
    }
    // choose: highest score, ties by hash
    let tick = w.tick as u64;
    let seed = w.seed;
    let mut order: Vec<(f64, u64, usize)> = cands
        .iter()
        .enumerate()
        .map(|(i, c)| (c.score, h4(seed, ci as u64, tick, p::TIE * 1000 + i as u64), i))
        .collect();
    order.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap().then(b.1.cmp(&a.1)));
    let best = order[0].2;
    let next_ev = cands[best].look.eventual;

    // learn from the act that just ended
    let day = w.tick / DAY;
    if let Some(pend) = w.creatures[ci].pending.take() {
        finish_act(w, ci, pend, g, d0, next_ev, day);
    }

    // trace header
    let tr = w.trace_on(ci);
    let mut text = None;
    if tr {
        let mut s = String::new();
        s.push_str(&format!(
            "{} c{} needs[energy {:.3} water {:.3} damage {:.3} tired {:.3} alone {:.3}] D {:.4} | options:",
            clock(w.tick),
            ci + 1,
            g[0],
            g[1],
            g[2],
            g[3],
            g[4],
            d0
        ));
        for k in 0..order.len().min(3) {
            let cd = &cands[order[k].2];
            s.push_str(&format!(" {}) {} score {:.4};", k + 1, opt_text(w, ci, &cd.opt), cd.score));
        }
        s.push_str(&format!(" | act: {}", opt_text(w, ci, &cands[best].opt)));
        text = Some(s);
    }

    let cd = cands.swap_remove(best);
    let o = cd.opt;
    // snapshot for "after"
    let mut ids_before = vec![];
    let mut tpos = (0, 0);
    let mut held_label = "";
    if let Target::Creature(j) = o.target {
        tpos = (w.creatures[j].x, w.creatures[j].y);
        for th in w.things.iter() {
            if th.place == Place::Ground && th.x == tpos.0 && th.y == tpos.1 {
                ids_before.push(th.id);
            }
        }
    }
    if let Target::Thing(id) = o.target {
        let t = &w.things[id as usize];
        tpos = (t.x, t.y);
        for th in w.things.iter() {
            if th.place == Place::Ground && th.x == tpos.0 && th.y == tpos.1 {
                ids_before.push(th.id);
            }
        }
    }
    if o.part != 255 {
        if let Some(h) = w.creatures[ci].held[o.part as usize] {
            held_label = w.things[h as usize].label;
        }
    }
    let held_b = if o.part != 255 { held_sf(w, ci, o.part as usize) } else { None };
    let (tlabel, twet, theight) = match o.target {
        Target::Thing(id) => {
            let t = &w.things[id as usize];
            (t.label, w.terr(t.x, t.y) > 0 && !t.attached, t.height)
        }
        Target::Creature(_) => ("creature", false, 0.0),
        Target::Water(..) => ("water", true, 0.0),
        Target::None | Target::Block(..) => ("", false, 0.0),
    };
    let pend = Pending {
        opt: o,
        tick0: w.tick,
        gaps0: g,
        raw0: raw_gaps(w, ci),
        d0,
        keys: cd.keys,
        bundle: cd.bundle,
        held_b,
        ids_before,
        tpos,
        text,
        tlabel,
        twet,
        theight,
        hlabel: held_label,
        outcome: crate::meet::Outcome::default(),
        gapmax: largest(&g),
        alone_rate: alone_rate(w, ci),
    };
    let c = &mut w.creatures[ci];
    let left = match o.act {
        act::APPROACH | act::MOVEON | act::REST => 10,
        act::RETREAT => 5,
        act::GOTO => 10,
        _ => 1,
    };
    c.doing = Some(Doing { opt: o, left });
    c.pending = Some(pend);
    w.decisions += 1;
    // all-acts record for expectation 5
    let sf = cd.bundle.map_or(255u32, |b| b.sf());
    w.plays.push(PlayRec { ci: ci as u8, day: day as u16, act: o.act, mark: o.mark, sf: sf as u16, gapmax: largest(&g) as f32 });
}

pub fn opt_text(w: &World, ci: usize, o: &Opt) -> String {
    let mut s = String::from(act::name(o.act));
    if o.part != 255 {
        s.push_str(&format!(" with {}", w.creatures[ci].parts[o.part as usize].name));
    }
    match o.target {
        Target::Thing(id) => {
            let t = &w.things[id as usize];
            s.push_str(&format!(" #{} ({} at {},{})", id, t.label, t.x, t.y));
        }
        Target::Creature(j) => s.push_str(&format!(" creature {} at {},{}", j + 1, w.creatures[j].x, w.creatures[j].y)),
        Target::Water(x, y) => s.push_str(&format!(" water at {},{}", x, y)),
        Target::Block(bx, by) => s.push_str(&format!(" ({},{})", bx, by)),
        Target::None => {}
    }
    s
}

pub fn clock(tick: i64) -> String {
    let d = tick / DAY + 1;
    let m = tick % DAY;
    format!("day {} {:02}:{:02}", d, m / 60, m % 60)
}

fn finish_act(w: &mut World, ci: usize, pend: Pending, g1: [f64; 5], d1: f64, next_ev: [f64; 5], day: i64) {
    let mut actual = [0.0; 5];
    for k in 0..NN {
        actual[k] = g1[k] - pend.gaps0[k];
    }
    // Lead, 26 Nov: an act is judged against doing nothing for the same time. The hunger and thirst that
    // resting would have brought anyway are not blamed on the act.
    let dur = (w.tick - pend.tick0).max(1) as f64;
    let rest_e = crate::world::REST_COST * dur / (COMFORT * crate::world::ENERGY_FULL);
    let rest_w = crate::world::WATER_LOSS * dur / (COMFORT * crate::world::WATER_FULL);
    // Lead, 27 Nov: what is learned is the change in the store itself, not in the gap cut off at comfort.
    // A creature that ate while full was learning that food does nothing, and a kick that brought fruit
    // down while it was full taught it nothing.
    let raw1 = raw_gaps(w, ci);
    actual[0] = raw1[0] - pend.raw0[0] - rest_e;
    actual[1] = raw1[1] - pend.raw0[1] - rest_w;
    // Lead, 26 Nov: the same for healing. A wound mends by itself; that is not the act's doing.
    actual[2] += (crate::world::HEAL * dur).min(pend.gaps0[2]);
    // Step 2: the alone gap's natural change is not the act's doing either. SPEC GAP 3: the text names only the
    // rise (1 per 12 hours with no one in range); the same principle ("what would have happened anyway") is
    // applied to the fall (1 per hour with company within 6 m): what staying put would have done is taken off,
    // within the room left between 0 and 1.
    let base = pend.alone_rate * dur;
    actual[4] -= if base > 0.0 { base.min(1.0 - pend.gaps0[4]) } else { base.max(-pend.gaps0[4]) };
    let _ = d1;
    if act::meeting(pend.opt.act) && actual.iter().any(|&a| a < -0.005) {
        let c = &mut w.creatures[ci];
        let bi = ((c.y / BLOCK) * NB + c.x / BLOCK) as usize;
        for k in 0..NN {
            c.ease[bi][k] += 0.3 * (actual[k].min(0.0) - c.ease[bi][k]);
        }
    }
    let mut g_rel = pend.gaps0;
    for k in 0..NN {
        g_rel[k] += actual[k];
    }
    let dd = disc(&clampg(g_rel)) - pend.d0;
    // after: what the target became, and the most salient new thing at that place
    let mut a_target = NONE32;
    let mut a_new = NONE32;
    let mut tb_after = NONE32;
    match pend.opt.target {
        Target::Thing(id) => {
            let t = &w.things[id as usize];
            if t.place == Place::Ground {
                let b = bundle_of(w, ci, t);
                a_target = b.pack();
                tb_after = a_target;
            }
            let mut best: Option<(u8, u8, u32)> = None;
            for th in w.things.iter() {
                if th.place == Place::Ground && th.x == pend.tpos.0 && th.y == pend.tpos.1 && !pend.ids_before.contains(&th.id) {
                    let b = bundle_of(w, ci, th);
                    let key = (b.size, b.smell, th.id);
                    if best.map_or(true, |bb| (key.0, key.1) > (bb.0, bb.1)) {
                        best = Some(key);
                    }
                }
            }
            if let Some((_, _, id2)) = best {
                a_new = bundle_of(w, ci, &w.things[id2 as usize]).pack();
            }
        }
        Target::Creature(j) => {
            if w.creatures[j].alive {
                a_target = bundle_of_creature(w, ci, j).pack();
            }
            let mut best: Option<(u8, u8, u32)> = None;
            for th in w.things.iter() {
                if th.place == Place::Ground && th.x == pend.tpos.0 && th.y == pend.tpos.1 && !pend.ids_before.contains(&th.id) {
                    let b = bundle_of(w, ci, th);
                    let key = (b.size, b.smell, th.id);
                    if best.map_or(true, |bb| (key.0, key.1) > (bb.0, bb.1)) {
                        best = Some(key);
                    }
                }
            }
            if let Some((_, _, id2)) = best {
                a_new = bundle_of(w, ci, &w.things[id2 as usize]).pack();
            }
        }
        Target::Water(..) => {
            a_target = pend.bundle.map_or(NONE32, |b| b.pack());
        }
        Target::None | Target::Block(..) => {}
    }
    let _ = tb_after;
    let after = After { target: a_target, new: a_new };
    if pend.opt.act == act::GOTO {
        if let Target::Block(bx, by) = pend.opt.target {
            let c = &mut w.creatures[ci];
            if c.x / BLOCK == bx && c.y / BLOCK == by {
                let bi = (by * NB + bx) as usize;
                for k in 0..NN {
                    c.ease[bi][k] *= 0.7;
                }
            }
        }
    } else {
        w.creatures[ci].pic.learn(&pend.keys, &pend.gaps0, actual, dd, next_ev, after, day);
    }
    if let Some(mut text) = pend.text.clone() {
        text.push_str(&format!(
            " | result: {} | dD {:+.4} dneeds[{:+.4} {:+.4} {:+.4} {:+.4} {:+.4}]",
            if pend.outcome.text.is_empty() { "done" } else { &pend.outcome.text },
            dd,
            actual[0],
            actual[1],
            actual[2],
            actual[3],
            actual[4]
        ));
        w.trace_lines.push(text);
    }
    if act::meeting(pend.opt.act) {
        let o = &pend.outcome;
        w.acts.push(ActRecord {
            ci: ci as u8,
            tick: pend.tick0,
            act: pend.opt.act,
            mark: pend.opt.mark,
            tlabel: pend.tlabel,
            twet: pend.twet,
            theight: pend.theight,
            hlabel: pend.hlabel,
            took: o.took_label,
            dd,
            broke: o.broke,
            changed: o.changed,
            energy_in: o.energy_in,
            part: if pend.opt.part != 255 { w.creatures[ci].parts[pend.opt.part as usize].name } else { "" },
            dmg: o.harm,
            dmg_src: o.harm_src,
        });
        let combo = crate::diary::Combo {
            act: pend.opt.act,
            mark: pend.opt.mark,
            target: pend.bundle.map_or(NONE32, |b| b.pack()),
            held: pend.held_b.map_or(255, |h| h as u16),
            after_t: a_target,
            after_n: a_new,
        };
        let before = pend.bundle.map_or(NONE32, |b| b.pack());
        let target_id = if let Target::Thing(id) = pend.opt.target { Some(id) } else { None };
        let mut link_ids: Vec<u32> = vec![];
        if target_id.is_some() {
            for th in w.things.iter() {
                if th.place == Place::Ground && th.x == pend.tpos.0 && th.y == pend.tpos.1 && !pend.ids_before.contains(&th.id) {
                    link_ids.push(th.id);
                }
            }
        }
        for h in w.creatures[ci].held.iter().flatten() {
            link_ids.push(*h);
        }
        let holds_target = target_id.map_or(false, |t| w.creatures[ci].held.iter().any(|h| *h == Some(t)));
        let world_changed = pend.opt.target != Target::None && (a_target == NONE32 || a_target != before || a_new != NONE32 || holds_target);
        let info = crate::diary::Info {
            ci: ci as u8,
            tick: pend.tick0,
            x: w.creatures[ci].x,
            y: w.creatures[ci].y,
            act: pend.opt.act,
            mark: pend.opt.mark,
            part_name: if pend.opt.part != 255 { w.creatures[ci].parts[pend.opt.part as usize].name } else { "" },
            tlabel: pend.tlabel,
            twet: pend.twet,
            theight: pend.theight,
            hlabel: pend.hlabel,
            broke: o.broke || o.changed,
            bundle: pend.bundle,
            held_b: pend.held_b,
            after_gone: a_target == NONE32,
            after_new: a_new,
            world_changed,
            target_id,
            link_ids,
        };
        w.diary.record(combo, info, dd < -0.001);
        // watching: every living creature that senses this one now learns from the act
        if w.settings.watch_trust > 0.0 {
            // SPEC GAP 7: "took something in" is read as took a thing in, not a drink of water. Read literally
            // (water too), every creature at the pond saw the others drink, inferred that drinking eased energy,
            // and sat drinking until it starved (batch seeds 1..3: most creatures dead by day 5).
            let took = o.ate;
            let result = if a_new != NONE32 { a_new } else { a_target };
            let kind = crate::diary::kind_of(pend.opt.act, pend.opt.mark, pend.bundle, pend.held_b, a_target == NONE32, a_new != NONE32);
            for wi in 0..w.creatures.len() {
                if wi == ci || !w.creatures[wi].alive || !sees(w, wi, ci) {
                    continue;
                }
                let mut inferred = [0.0; 5];
                if took {
                    inferred[0] = -0.03;
                }
                if o.harm >= 0.005 {
                    inferred[2] = o.harm;
                }
                let g = gaps(w, wi);
                let best = if result == NONE32 { [0.0; 5] } else { w.creatures[wi].pic.best_known(result, &g) };
                let rate = 0.3 * w.settings.watch_trust;
                w.creatures[wi].pic.watch(&pend.keys, inferred, best, after, rate, day);
                w.diary.watched.insert((wi as u8, kind), (w.tick, ci as u8));
            }
        }
    }
}
