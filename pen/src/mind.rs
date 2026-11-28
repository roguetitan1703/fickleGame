//! The mind: needs, sensing, the picture, choosing, learning.

use crate::body::bare_reach;
use crate::rng::{h4, p};
use crate::things::{Place, Thing};
use crate::world::*;
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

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
pub const NN: usize = 7;
/// energy, water, damage, tired, alone, cold, full
// Om, 27 Nov: a full creature should feel full and not want to eat or drink until the need returns. Fullness is
// the seventh need: the gut fills with what is taken in and empties in four hours; above six tenths full it
// is felt, and a full gut takes nothing more (now: dry matter against the room in the gut, docs/BODY.md section 6).
// Before this a sated creature drank nothing 267 times a day.
// (First tried felt only above six tenths full, at weight 1: what a creature learns is an amount added to the
// gap, so "eating fills me by a quarter", learned at a nearly full gut, was expected on an empty one and
// outweighed the food. 101 of 120 starved in the first summer. Fullness is now felt in proportion from empty,
// weakly: a fruit on an empty gut costs 0.006 against a worth of 0.02; the same fruit at six tenths full costs 0.04.)
// (The old WEIGHTS table [1.0, 1.0, 2.0, 0.6, 0.5, 1.5, 1.0] is now six of the table mind's settings below; its damage
// entry 2.0 was never read: damage is felt as dmg_lin x g + dmg_sq x g^2.)

/// The table mind's settings (bred with `evolve --mind table`): every constant that shapes its behaviour, as one flat
/// list. The default is the constants the mind had before they were settings, so a mind with no genome behaves as it
/// always did. Structural sizes (number of needs, acts, grains, memory capacity, sense range, the act lengths) are not
/// settings. A genome read from a file is held to each setting's sane range (`sanitize`); the defaults are not touched.
pub const N_TUNE: usize = 33;
pub const K_W_ENERGY: usize = 0;
pub const K_W_WATER: usize = 1;
pub const K_W_TIRED: usize = 2;
pub const K_W_ALONE: usize = 3;
pub const K_W_COLD: usize = 4;
pub const K_W_FULL: usize = 5;
pub const K_DMG_LIN: usize = 6;
pub const K_DMG_SQ: usize = 7;
pub const K_FULL_ONSET: usize = 8;
pub const K_FULL_SCALE: usize = 9;
pub const K_LOOK_PRIOR: usize = 10;
pub const K_SEEN_WEIGHT: usize = 11;
pub const K_EVICT_DD: usize = 12;
pub const K_SURPRISE_EPS: usize = 13;
pub const K_SURPRISE_CAP: usize = 14;
pub const K_RATE_FLOOR: usize = 15;
pub const K_GAMMA: usize = 16;
pub const K_GOTO_GAMMA: usize = 17;
pub const K_BORN_EAT: usize = 18;
pub const K_BORN_DRINK: usize = 19;
pub const K_BORN_NEAR: usize = 20;
pub const K_BORN_COMPANY: usize = 21;
pub const K_CURIOSITY: usize = 22;
pub const K_EFFORT: usize = 23;
pub const K_SEARCH: usize = 24;
pub const K_WATCH_TRUST: usize = 25;
pub const K_WATCH_RATE: usize = 26;
pub const K_WATCH_ATE: usize = 27;
pub const K_WATCH_HARM_MIN: usize = 28;
pub const K_HOPE_RATE: usize = 29;
pub const K_EASE_RATE: usize = 30;
pub const K_EASE_DECAY: usize = 31;
pub const K_EASE_THRESH: usize = 32;

pub const TUNE_NAMES: [&str; N_TUNE] = [
    "w_energy", "w_water", "w_tired", "w_alone", "w_cold", "w_full", "dmg_lin", "dmg_sq", "full_onset", "full_scale", "look_prior", "seen_weight",
    "evict_dd", "surprise_eps", "surprise_cap", "rate_floor", "gamma", "goto_gamma", "born_eat", "born_drink", "born_near", "born_company", "curiosity",
    "effort", "search", "watch_trust", "watch_rate", "watch_ate", "watch_harm_min", "hope_rate", "ease_rate", "ease_decay", "ease_thresh",
];
/// The constants the mind had (curiosity, effort, search and watch_trust are the world Settings' defaults, which a run
/// with no genome still takes from its Settings, as before).
pub const TUNE_DEFAULT: [f64; N_TUNE] = [
    1.0, 1.0, 0.6, 0.5, 1.5, 1.0, 0.5, 1.0, 0.5, 2.0, 2.0, 0.5, 50.0, 0.01, 3.0, 0.15, 0.8, 0.8, -0.05, -0.13, -0.03, -0.05, 0.005, 0.0003, 0.1, 0.5, 0.3, -0.03,
    0.005, 0.2, 0.3, 0.7, -0.005,
];
const POS: (f64, f64) = (1e-9, 1e9);
const FRAC: (f64, f64) = (1e-9, 1.0);
const NEG: (f64, f64) = (-1e9, -1e-9);
const TUNE_RANGE: [(f64, f64); N_TUNE] = [
    POS, POS, POS, POS, POS, POS, POS, POS, (0.01, 0.95), POS, POS, FRAC, POS, POS, POS, FRAC, FRAC, FRAC, NEG, NEG, NEG, NEG, POS, POS, POS, FRAC, FRAC, NEG, POS,
    FRAC, FRAC, FRAC, NEG,
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tune {
    pub v: [f64; N_TUNE],
}

impl Tune {
    /// The defaults, with the four world Settings that are also mind settings taken from `s`.
    pub fn default_for(s: &Settings) -> Tune {
        let mut v = TUNE_DEFAULT;
        v[K_CURIOSITY] = s.curiosity;
        v[K_EFFORT] = s.effort;
        v[K_SEARCH] = s.search;
        v[K_WATCH_TRUST] = s.watch_trust;
        Tune { v }
    }
    pub fn default_vec() -> Vec<f64> {
        TUNE_DEFAULT.to_vec()
    }
    /// From a genome, each number held inside its setting's range (non-numbers take the default).
    pub fn from_slice(g: &[f64]) -> Tune {
        assert_eq!(g.len(), N_TUNE, "a table genome has {} settings", N_TUNE);
        let mut v = [0.0; N_TUNE];
        for i in 0..N_TUNE {
            let x = if g[i].is_finite() { g[i] } else { TUNE_DEFAULT[i] };
            v[i] = x.max(TUNE_RANGE[i].0).min(TUNE_RANGE[i].1);
        }
        Tune { v }
    }
    #[inline]
    fn weight(&self, need: usize) -> f64 {
        match need {
            0 => self.v[K_W_ENERGY],
            1 => self.v[K_W_WATER],
            3 => self.v[K_W_TIRED],
            4 => self.v[K_W_ALONE],
            5 => self.v[K_W_COLD],
            _ => self.v[K_W_FULL],
        }
    }
}

/// The settings every fresh world of this run gives its table-mind creatures (from `--genome FILE` with `--mind table`).
static GENOME: std::sync::OnceLock<Tune> = std::sync::OnceLock::new();
thread_local! {
    /// Set by `evolve` on a worker thread for the life it is scoring (animals differ, threads share the process).
    static THREAD_GENOME: std::cell::RefCell<Option<Tune>> = std::cell::RefCell::new(None);
}

pub fn set_genome(w: Vec<f64>) -> Result<(), String> {
    if w.len() != N_TUNE {
        return Err(format!("a table genome has {} numbers; got {}", N_TUNE, w.len()));
    }
    GENOME.set(Tune::from_slice(&w)).map_err(|_| "the table genome is already set".to_string())
}

/// For `evolve`: the table settings of every world made on this thread from now on (none: back to the run's own).
pub fn set_thread_genome(g: Option<&[f64]>) {
    THREAD_GENOME.with(|c| *c.borrow_mut() = g.map(Tune::from_slice));
}

/// The table settings a new world gets: this thread's (evolve), else the run's genome, else the defaults.
pub fn tune_for(s: &Settings) -> Tune {
    if let Some(t) = THREAD_GENOME.with(|c| *c.borrow()) {
        return t;
    }
    GENOME.get().copied().unwrap_or_else(|| Tune::default_for(s))
}

pub const CR_BASE: u32 = 1_000_000_000;
/// The alone gap rises by 1 in this many ticks while no creature is within sense range (12 hours).
pub const ALONE_RISE_TICKS: f64 = 720.0;
// Lead, 27 Nov: 400 was never worked out. A creature meets about 2,800 entries' worth in 30 days (measured with
// an unlimited memory); 1,200 holds about four tenths of that.
pub const MAX_ENTRIES: usize = 1200;

pub fn disc(g: &[f64; NN], t: &Tune) -> f64 {
    let mut d = 0.0;
    for i in 0..NN {
        if i == 2 {
            // Lead, 27 Nov: a wound hurts by its size, not by the square of the total. With the square, a first
            // wound cost a healthy creature almost nothing, so it ate poison as food with a small price
            // (six or seven caps each in 30 days, in every version). Weight 0.5 per unit of damage, worked by
            // hand: one bare strike (0.01) must cost no more than curiosity pays (0.005) or nothing is ever
            // tried with a bare limb; a cap (0.30) then costs 0.15, ten times what a meal eases.
            // Lead, 27 Nov, second pass: and more as wounds pile up. At 0.5 a unit flat, the strike that took a creature
            // from 0.6 to 0.61 felt no worse than its first, and starving creatures struck hard things with
            // bare limbs until they died of it (30 of 115 deaths). A strike now costs 0.005 when whole and
            // 0.017 at 0.6.
            d += t.v[K_DMG_LIN] * g[i] + t.v[K_DMG_SQ] * (g[i] * g[i]);
        } else if i == 6 {
            // Lead, 27 Nov, third pass: a gut is not felt until it is half full, then steeply (1 when full). Felt in
            // proportion from empty, one drink (a fifth of the gut) made a fruit cost 0.018 against a worth
            // of 0.021: a hungry creature (seed 1, creature 3, day 20) pushed three fruit about and left
            // them, and summer fattening fell from 630 to 160 kJ a day. The gap itself stays the plain share,
            // so what an act is learned to add is the same at any fill; only the feeling bends.
            let over = ((g[i] - t.v[K_FULL_ONSET]) * t.v[K_FULL_SCALE]).max(0.0);
            d += t.weight(i) * over * over;
        } else {
            d += t.weight(i) * g[i] * g[i];
        }
    }
    d
}
pub fn clampg(g: [f64; NN]) -> [f64; NN] {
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

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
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
    pub own: [f64; NN],
    pub eventual: [f64; NN],
    pub dd: f64,
    pub spread: f64,
    pub last_day: i64,
    pub after: Vec<(After, u32)>,
}
impl Entry {
    fn new(day: i64) -> Entry {
        Entry { tried: 0, seen: 0, own: [0.0; NN], eventual: [0.0; NN], dd: 0.0, spread: 0.0, last_day: day, after: vec![] }
    }
}

/// A fixed, seedless hasher for point lookups (the maps below are never walked in hash order).
#[derive(Default)]
pub struct KeyHasher(u64);
impl KeyHasher {
    #[inline]
    fn add(&mut self, v: u64) {
        self.0 = (self.0.rotate_left(5) ^ v).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
}
impl Hasher for KeyHasher {
    #[inline]
    fn finish(&self) -> u64 {
        crate::rng::mix(self.0)
    }
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.add(b as u64);
        }
    }
    #[inline]
    fn write_u8(&mut self, i: u8) {
        self.add(i as u64);
    }
    #[inline]
    fn write_u16(&mut self, i: u16) {
        self.add(i as u64);
    }
    #[inline]
    fn write_u32(&mut self, i: u32) {
        self.add(i as u64);
    }
}
type FastMap<K, V> = HashMap<K, V, BuildHasherDefault<KeyHasher>>;

/// What a creature has learned: entries by key. Held in slots with a hash index for lookups; anything that
/// needs an order (the state hash, ties between equal entries) orders by Key explicitly, so the results are
/// those of an ordered map.
pub struct Picture {
    entries: FastMap<Key, Entry>,
    /// grain 0 keys by their exact target bundle
    by_bundle: FastMap<u32, Vec<Key>>,
}

pub struct Look {
    pub eventual: [f64; NN],
    pub fine_tried: u32,
}

impl Picture {
    pub fn new() -> Picture {
        Picture { entries: FastMap::default(), by_bundle: FastMap::default() }
    }
    pub fn len(&self) -> usize {
        self.entries.len()
    }
    #[inline]
    pub fn get(&self, k: &Key) -> Option<&Entry> {
        self.entries.get(k)
    }
    fn put(&mut self, key: Key, e: Entry) {
        self.entries.insert(key, e);
        if key.grain == 0 {
            self.by_bundle.entry(key.tgt).or_default().push(key);
        }
    }
    fn remove(&mut self, key: &Key) {
        if self.entries.remove(key).is_some() && key.grain == 0 {
            if let Some(l) = self.by_bundle.get_mut(&key.tgt) {
                if let Some(p) = l.iter().position(|v| v == key) {
                    l.swap_remove(p);
                }
            }
        }
    }
    /// Entries in key order.
    pub fn sorted(&self) -> Vec<(Key, &Entry)> {
        let mut v: Vec<(Key, &Entry)> = self.entries.iter().map(|(k, e)| (*k, e)).collect();
        v.sort_by(|a, b| a.0.cmp(&b.0));
        v
    }
    /// Born knowing: three entries entered as tried 3 times. SPEC GAP 1: "a thing smelling 2" is held as a wildcard
    /// entry (grain 4) keyed by act, part mark and smell; the water entry is an exact-bundle entry.
    pub fn born(&mut self, water: Bundle, t: &Tune) {
        let (eat, drink, near, company) = (t.v[K_BORN_EAT], t.v[K_BORN_DRINK], t.v[K_BORN_NEAR], t.v[K_BORN_COMPANY]);
        let mk = |own: [f64; NN], ev: [f64; NN]| Entry { tried: 3, seen: 0, own, eventual: ev, dd: 0.0, spread: 0.0, last_day: 0, after: vec![] };
        self.put(
            Key { grain: 4, act: act::TAKEIN, mark: 2, tgt: 2, held: 0 },
            mk([eat, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], [eat, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
        );
        self.put(
            Key { grain: 0, act: act::TAKEIN, mark: 2, tgt: water.pack(), held: 255 },
            mk([0.0, drink, 0.0, 0.0, 0.0, 0.0, 0.0], [0.0, drink, 0.0, 0.0, 0.0, 0.0, 0.0]),
        );
        self.put(
            Key { grain: 4, act: act::APPROACH, mark: 0, tgt: 2, held: 0 },
            mk([0.0; NN], [near, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
        );
        // Step 2: approaching a thing smelling 1 (another creature) eases the alone gap by 0.05.
        self.put(
            Key { grain: 4, act: act::APPROACH, mark: 0, tgt: 1, held: 0 },
            mk([0.0; NN], [0.0, 0.0, 0.0, 0.0, company, 0.0, 0.0]),
        );
    }

    pub fn lookup(&self, keys: &[Key; 5], t: &Tune) -> Look {
        let es: [Option<&Entry>; 5] = [self.get(&keys[0]), self.get(&keys[1]), self.get(&keys[2]), self.get(&keys[3]), self.get(&keys[4])];
        // Lead, 27 Nov: what counts as "new" is a new use of a part on a new sort of thing (act, part, the
        // thing's size and feel, holding or not), not the same stone seen moving, or before it was touched.
        // Counting newness at the finest grain left a creature something untried at every moment of its life.
        let fine_tried = es[2].map_or(0, |e| e.tried);
        // SPEC GAP 1: the step 2 text says watching does not raise `tried`, but an entry that was only seen is
        // never read by a lookup that needs tried >= 1, so watching could change nothing. A watched entry counts
        // as half a try here; `fine_tried` (curiosity) still counts only own tries.
        // Lead, 27 Nov: grains are mixed by how much evidence each holds, from the finest down. An entry with n
        // tries takes n / (n + 2) of the say that is left (a thing only watched counts as half a try); the
        // coarser grains share the rest, and what nobody knows counts as nothing. The old rule ignored an exact
        // entry until it had 3 tries, so "eating is good" overrode a poisoning until the third poisoning.
        // (Only what the deciding reads is mixed: the expected change over time. The old rule's own-change mix and
        // its unreachable older versions are gone; nothing read them.)
        let mut ev = [0.0; NN];
        let mut left = 1.0;
        for e in es.iter().flatten() {
            let n = e.tried as f64 + t.v[K_SEEN_WEIGHT] * e.seen as f64;
            if n <= 0.0 {
                continue;
            }
            let wgt = left * n / (n + t.v[K_LOOK_PRIOR]);
            for k in 0..NN {
                ev[k] += wgt * e.eventual[k];
            }
            left -= wgt;
        }
        Look { eventual: ev, fine_tried }
    }

    fn entry(&mut self, key: Key, day: i64, t: &Tune) -> &mut Entry {
        if self.entries.contains_key(&key) {
            return self.entries.get_mut(&key).unwrap();
        }
        if self.entries.len() >= MAX_ENTRIES {
            let mut victim: Option<Key> = None;
            let mut best = f64::INFINITY;
            for (k, e) in self.entries.iter() {
                let since = (day - e.last_day).max(0) as f64;
                // Lead, 27 Nov: what mattered is kept longer. A poisoning met once was the first thing forgotten
                // (rare and old), so it was eaten again. An entry's usual change in D now counts like tries:
                // 0.02 of D is worth one try.
                let v = (1.0 + e.tried as f64 + t.v[K_EVICT_DD] * e.dd.abs()) / (1.0 + since);
                // the lowest key among equals, as a walk in key order with a strict test gave
                if v < best || (v == best && victim.map_or(false, |vk| *k < vk)) {
                    best = v;
                    victim = Some(*k);
                }
            }
            if let Some(k) = victim {
                self.remove(&k);
            }
        }
        self.put(key, Entry::new(day));
        self.entries.get_mut(&key).unwrap()
    }

    /// One experience updates four entries (grains 0..3).
    /// `room` is how much of each need there was to ease when the act began.
    pub fn learn(&mut self, keys: &[Key; 5], gaps0: &[f64; NN], room: &[f64; NN], actual: [f64; NN], dd: f64, next_ev: [f64; NN], after: After, day: i64, t: &Tune) {
        for &gi in &[0usize, 1, 2, 3, 4] {
            let key = keys[gi];
            // Lead, 26 Nov: an instinct (index 1) is corrected by experience where it exists; none is created.
            if gi == 1 && !self.entries.contains_key(&key) {
                continue;
            }
            let e = self.entry(key, day, t);
            let tried = e.tried as f64;
            let predicted = if e.tried == 0 {
                0.0
            } else {
                let mut g = *gaps0;
                for k in 0..NN {
                    g[k] += e.own[k];
                }
                disc(&clampg(g), t) - disc(gaps0, t)
            };
            let mut surprise = (dd - predicted).abs() / (e.spread + t.v[K_SURPRISE_EPS]);
            if surprise > t.v[K_SURPRISE_CAP] {
                surprise = t.v[K_SURPRISE_CAP];
            }
            let mut rate = (1.0 / (tried + 1.0)).max(t.v[K_RATE_FLOOR]) * (1.0 + surprise);
            if rate > 1.0 {
                rate = 1.0;
            }
            for k in 0..NN {
                // Lead, 27 Nov, second pass: an act cannot show that it fails to ease a need that is not there. A creature that
                // drank when full saw no change and so unlearned, drink by drink, that water eases thirst; it
                // then died of thirst beside the pond (35 of 120). When an act eased all there was to ease
                // (which may be nothing) and the entry expects more ease than that, the entry is left as it is.
                if actual[k] <= -room[k] + 1e-6 && e.own[k] < actual[k] {
                    continue;
                }
                e.own[k] += rate * (actual[k] - e.own[k]);
                let target = actual[k] + t.v[K_GAMMA] * next_ev[k];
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
    pub fn watch(&mut self, keys: &[Key; 5], inferred: [f64; NN], best: [f64; NN], after: After, rate: f64, day: i64, t: &Tune) {
        for &gi in &[0usize, 1, 2, 3, 4] {
            let key = keys[gi];
            if gi == 1 && !self.entries.contains_key(&key) {
                continue;
            }
            let e = self.entry(key, day, t);
            for k in 0..NN {
                e.own[k] += rate * (inferred[k] - e.own[k]);
                let target = inferred[k] + t.v[K_GAMMA] * best[k];
                e.eventual[k] += rate * (target - e.eventual[k]);
            }
            e.seen += 1;
            e.note_after(after);
        }
    }

    /// The best `eventual` W knows (by worth at its present gaps `g`) for things of this bundle, over every act
    /// and part mark; nothing if none is worth anything. SPEC GAP 2: only exact-bundle (grain 0) entries are
    /// read, whatever is held.
    pub fn best_known(&self, bundle: u32, g: &[f64; NN], t: &Tune) -> [f64; NN] {
        let d0 = disc(g, t);
        let mut best = (0.0, [0.0; NN]);
        let mut best_key: Option<Key> = None;
        if let Some(list) = self.by_bundle.get(&bundle) {
            for k in list.iter() {
                let e = match self.entries.get(k) {
                    Some(e) => e,
                    None => continue,
                };
                if e.tried == 0 && e.seen == 0 {
                    continue;
                }
                let mut g2 = *g;
                for i in 0..NN {
                    g2[i] += e.eventual[i];
                }
                let worth = -(disc(&clampg(g2), t) - d0);
                // the first in key order among the best, as a walk in key order with a strict test gave
                if worth > best.0 || (worth == best.0 && best_key.map_or(false, |bk| *k < bk)) {
                    best = (worth, e.eventual);
                    best_key = Some(*k);
                }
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
/// With the world's reach on (docs/LOG.md E13): every one within reach (at most 1 cell away each way), nearest first, up
/// to the cap; then the `beyond` nearest of the rest in sense range (all of these are farther than any within reach).
pub fn nearest(w: &World, ci: usize) -> Vec<(i32, u32)> {
    let c = &w.creatures[ci];
    let day = is_day(w.tick);
    let r2 = if day { 144 } else { 9 };
    let rad = if day { 12 } else { 3 };
    let reach = w.settings.reach;
    let mut v: Vec<(i32, u32)> = vec![];
    // within reach (used only with reach on)
    let mut near: Vec<(i32, u32)> = vec![];
    // only the 8 m blocks the range touches; the sort below makes the order independent of how the lists are kept
    for by in ((c.y - rad).max(0) / BLOCK)..=((c.y + rad).min(w.gh - 1) / BLOCK) {
        for bx in ((c.x - rad).max(0) / BLOCK)..=((c.x + rad).min(w.gw - 1) / BLOCK) {
            let bi = (by * w.nb + bx) as usize;
            for &id in w.blocks[bi].iter() {
                let t = &w.things[id as usize];
                let dx = t.x - c.x;
                let dy = t.y - c.y;
                let d2 = dx * dx + dy * dy;
                if d2 <= r2 {
                    if reach.on && dx.abs().max(dy.abs()) <= 1 {
                        near.push((d2, id));
                    } else {
                        v.push((d2, id));
                    }
                }
            }
            for &j in w.cblocks[bi].iter() {
                if j as usize == ci {
                    continue;
                }
                let o = &w.creatures[j as usize];
                let dx = o.x - c.x;
                let dy = o.y - c.y;
                let d2 = dx * dx + dy * dy;
                if d2 <= r2 {
                    if reach.on && dx.abs().max(dy.abs()) <= 1 {
                        near.push((d2, CR_BASE + j));
                    } else {
                        v.push((d2, CR_BASE + j));
                    }
                }
            }
        }
    }
    // review four A5: under contract 2 ties in distance are broken by this creature's token for the thing, not its id
    // (`--contract-off order`, diagnosis only: by number as under contract 1)
    let c2 = w.settings.c2(OFF_ORDER);
    let by_token = |v: &mut Vec<(i32, u32)>| v.sort_by_key(|&(d2, id)| (d2, crate::boundary::token_of(w, ci, id as u64), id));
    if c2 {
        by_token(&mut v);
    } else {
        v.sort();
    }
    if !reach.on {
        v.truncate(8);
        return v;
    }
    v.truncate(reach.beyond);
    if c2 {
        by_token(&mut near);
    } else {
        near.sort();
    }
    near.truncate(reach.cap);
    near.extend(v);
    near
}

/// Living creatures other than `ci` within sense range of it, ascending.
pub fn creatures_near(w: &World, ci: usize) -> Vec<usize> {
    let c = &w.creatures[ci];
    let day = is_day(w.tick);
    let r2 = if day { 144 } else { 9 };
    let rad = if day { 12 } else { 3 };
    let mut v: Vec<usize> = vec![];
    for by in ((c.y - rad).max(0) / BLOCK)..=((c.y + rad).min(w.gh - 1) / BLOCK) {
        for bx in ((c.x - rad).max(0) / BLOCK)..=((c.x + rad).min(w.gw - 1) / BLOCK) {
            for &j in w.cblocks[(by * w.nb + bx) as usize].iter() {
                let o = &w.creatures[j as usize];
                if j as usize != ci && (o.x - c.x) * (o.x - c.x) + (o.y - c.y) * (o.y - c.y) <= r2 {
                    v.push(j as usize);
                }
            }
        }
    }
    v.sort();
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
    // with reach on (docs/LOG.md E13), or contract 2 (ties broken by token), what `nearest` gives
    if w.settings.reach.on || w.settings.contract == 2 {
        return nearest(w, wi).iter().any(|e| e.1 == CR_BASE + x as u32);
    }
    // is it among the 8 nearest? it is if fewer than 8 senses rank before it (distance, then id)
    let c = a;
    let key = (dx * dx + dy * dy, CR_BASE + x as u32);
    let rad = if is_day(w.tick) { 12 } else { 3 };
    let mut ahead = 0;
    for by in ((c.y - rad).max(0) / BLOCK)..=((c.y + rad).min(w.gh - 1) / BLOCK) {
        for bx in ((c.x - rad).max(0) / BLOCK)..=((c.x + rad).min(w.gw - 1) / BLOCK) {
            let bi = (by * w.nb + bx) as usize;
            for &id in w.blocks[bi].iter() {
                let t = &w.things[id as usize];
                let (tx, ty) = (t.x - c.x, t.y - c.y);
                let d2 = tx * tx + ty * ty;
                if d2 <= r2 && (d2, id) < key {
                    ahead += 1;
                    if ahead >= 8 {
                        return false;
                    }
                }
            }
            for &j in w.cblocks[bi].iter() {
                if j as usize == wi {
                    continue;
                }
                let o = &w.creatures[j as usize];
                let (tx, ty) = (o.x - c.x, o.y - c.y);
                let d2 = tx * tx + ty * ty;
                if d2 <= r2 && (d2, CR_BASE + j) < key {
                    ahead += 1;
                    if ahead >= 8 {
                        return false;
                    }
                }
            }
        }
    }
    true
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
    // water cells by block; the nearest, ties to the lowest y then x (what a row by row scan gave)
    for by in ((c.y - rad).max(0) / BLOCK)..=((c.y + rad).min(w.gh - 1) / BLOCK) {
        for bx in ((c.x - rad).max(0) / BLOCK)..=((c.x + rad).min(w.gw - 1) / BLOCK) {
            for &(x, y) in w.water_blocks[(by * w.nb + bx) as usize].iter() {
                if (y - c.y).abs() > rad || (x - c.x).abs() > rad {
                    continue;
                }
                let d2 = (x - c.x) * (x - c.x) + (y - c.y) * (y - c.y);
                if d2 <= r2 && best.map_or(true, |b| (d2, y, x) < (b.0, b.2, b.1)) {
                    best = Some((d2, x, y));
                }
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
    // taking in is always done with an emptied part (it lets go first), so what the part held is not part of the key
    let held = if o.act == act::TAKEIN {
        None
    } else if o.part != 255 {
        held_sf(w, ci, o.part as usize)
    } else {
        first_held(w, ci)
    };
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
    let mut v: Vec<(Opt, Option<Bundle>)> = Vec::with_capacity(96);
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
                    // an empty one if there is one; else the first, which lets go of what it holds (see meet)
                    if let Some(i) = inst_empty(mk).or_else(|| (0..c.parts.len()).find(|&i| c.parts[i].mark == mk)) {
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

pub fn gaps(w: &World, ci: usize) -> [f64; NN] {
    let c = &w.creatures[ci];
    // docs/BODY.md: the needs are the body's own (energy against the fat target, water deficit, cold, full)
    let b = &c.body;
    [b.energy_need(), b.water_need(), c.damage.max(0.0).min(1.0), c.tired.max(0.0).min(1.0), c.alone.max(0.0).min(1.0), c.cold.max(0.0).min(1.0), b.full_need()]
}

/// Energy and water needs not cut off above one: negative when the animal is fatter than its target.
pub fn raw_gaps(w: &World, ci: usize) -> [f64; 2] {
    let b = &w.creatures[ci].body;
    [b.energy_need_raw(), b.water_need_raw()]
}

/// What the alone gap would do each tick if the creature stayed where it is.
pub fn alone_rate(w: &World, ci: usize) -> f64 {
    // held at 0, it does nothing (docs/TESTS.md section 18)
    if w.alone_off {
        return 0.0;
    }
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

pub fn largest(g: &[f64; NN]) -> f64 {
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
    let tt = w.tt;
    let tt = &tt;
    let d0 = disc(&g, tt);
    let ease_thresh = tt.v[K_EASE_THRESH];
    // what the act that just ended did; and what this spot has eased: forgotten when the creature leaves the
    // spot, noted when an act eases a need (known before choosing, so it is not driven off the spot it just reached)
    let early: Option<[f64; NN]> = w.creatures[ci].pending.as_ref().map(|p| act_effects(w, ci, p, &g));
    if let Some(actual) = early {
        let pos0 = w.creatures[ci].pending.as_ref().unwrap().pos0;
        let c = &mut w.creatures[ci];
        if (c.x, c.y) != pos0 {
            c.relief = [false; NN];
        }
        for k in 0..NN {
            if actual[k] < ease_thresh {
                c.relief[k] = true;
            }
        }
    }
    let sensed = sense(w, ci);
    // what is sensed, as one number (lazy rest compares it between decisions)
    let sig = sensed.iter().fold(0u64, |h, s| {
        let id = match s.target {
            Target::Thing(id) => id as u64,
            Target::Creature(j) => CR_BASE as u64 + j as u64,
            Target::Water(x, y) => 2_000_000_000 + (y * 1000 + x) as u64,
            _ => 0,
        };
        crate::rng::mix(h ^ id)
    });
    // --lazy-rest: a creature that was resting, with the same things in sense and no need but tiredness having
    // moved by 0.02, rests again without weighing anything else. (Can change results; off by default.)
    let lazy = w.settings.lazy_rest
        && match w.creatures[ci].pending.as_ref() {
            Some(pd) => pd.opt.act == act::REST && pd.sig == sig && (0..NN).all(|k| k == 3 || (g[k] - pd.gaps0[k]).abs() < 0.02),
            None => false,
        };
    let opts = if lazy { vec![(Opt { act: act::REST, part: 255, mark: 0, target: Target::None }, None)] } else { enumerate(w, ci, &sensed) };
    let curiosity = tt.v[K_CURIOSITY];
    // The net mind (docs/CANDIDATES.md section 37): every belief read here asks the network. Its picture holds only the
    // inborn entries, so the lookup below is the inborn belief and the network's answer is added to it. The bonus for
    // trying is curiosity x scale x the act's running error instead of curiosity over the squared tries.
    let is_net = w.creatures[ci].net.is_some();
    let inner_now = if w.any_net { Some(crate::boundary::inner(w, ci, w.creatures[ci].born)) } else { None };
    let mut rows: Vec<crate::net::Row> = vec![];
    let mut cands: Vec<Cand> = Vec::with_capacity(opts.len());
    for (opt, bundle) in opts {
        let keys = keys_for(w, ci, &opt, bundle);
        let mut look = w.creatures[ci].pic.lookup(&keys, tt);
        if is_net {
            let r = crate::net::row(w, ci, &opt, &g, inner_now.as_ref().unwrap());
            let out = w.creatures[ci].net.as_ref().unwrap().ask(&r);
            for k in 0..NN {
                look.eventual[k] += out[k];
            }
            rows.push(r);
        }
        let mut g2 = g;
        for k in 0..NN {
            g2[k] += look.eventual[k];
        }
        let worth = -(disc(&clampg(g2), tt) - d0);
        // Lead, 27 Nov, second pass: moving on is not scored from the picture. What it leads to depends on the place, which
        // the picture does not hold, so its entry was an average of every place ever left (colder, lonelier)
        // and kept a starving creature sitting by the pond. Its worth is the search term below, and its effort.
        // Lead, 27 Nov, fourth pass: what is left to find out about an act falls with the square of the times tried.
        // Falling only as one over the tries, the fourth try of anything still paid 0.001, more than rest pays
        // a creature that is not tired: on a winter night at cold 0.8 (seed 5, creature 2, day 33) it gripped,
        // let go and pushed nuts 700 times and never lay still long enough to rest deeply.
        let tries = 1.0 + look.fine_tried as f64;
        let score = if opt.act == act::MOVEON {
            0.0
        } else if is_net {
            worth + curiosity * w.nt[crate::net::X_BONUS] * w.creatures[ci].net.as_ref().unwrap().err[(opt.act as usize).min(9)]
        } else {
            worth + curiosity / (tries * tries)
        };
        cands.push(Cand { opt, bundle, keys, look, score });
    }
    // remembered places: one option per other block with any remembered discomfort
    if !lazy {
        let c = &w.creatures[ci];
        let (mx, my) = (c.x / BLOCK, c.y / BLOCK);
        let mut extra: Vec<Cand> = vec![];
        // only blocks where anything was ever remembered (ascending, as a scan by rows gave)
        for &bi in c.ease_hot.iter() {
            {
                let (by, bx) = (bi as i32 / w.nb, bi as i32 % w.nb);
                if bx == mx && by == my {
                    continue;
                }
                let ease = c.ease[bi as usize];
                if !ease.iter().any(|&e| e < ease_thresh) {
                    continue;
                }
                if block_goal(w, bx, by).is_none() {
                    continue;
                }
                let mut ev = [0.0; NN];
                for k in 0..NN {
                    ev[k] = tt.v[K_GOTO_GAMMA] * ease[k];
                }
                let mut g2 = g;
                for k in 0..NN {
                    g2[k] += ev[k];
                }
                let worth = -(disc(&clampg(g2), tt) - d0);
                let opt = Opt { act: act::GOTO, part: 255, mark: 0, target: Target::Block(bx, by) };
                let keys = keys_for(w, ci, &opt, None);
                extra.push(Cand { opt, bundle: None, keys, look: Look { eventual: ev, fine_tried: 0 }, score: worth });
            }
        }
        cands.extend(extra);
    }
    // Lead, 27 Nov: effort is felt. Discomfort is the square of each gap, so to a fed creature a wasted act
    // cost nothing and it poked at things all day. Each option now pays for the work it takes beyond resting
    // for the same time (kJ, estimated from the act and the distance), at `effort` per kJ.
    {
        let (cx, cy) = (w.creatures[ci].x, w.creatures[ci].y);
        let effort = tt.v[K_EFFORT];
        // kJ a minute of moving beyond resting (3 times basal less once), and of resting (basal)
        let rest_min = w.creatures[ci].body.b / 1440.0;
        let walk = 2.0 * rest_min;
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
                _ => rest_min,
            };
            cd.score -= effort * kj;
        }
    }
    // Lead, 27 Nov, second pass: discomfort that nothing here eases makes elsewhere worth trying. A creature dying of thirst
    // that had never met water rested and poked at a tree for two days, because no act it knew eased thirst and
    // moving on had no worth at all. Moving on is now worth `search` for each unit of discomfort left after the
    // best other thing it could do here.
    // (First tried on all the discomfort left after the best other option: a hungry creature then walked past
    // food, because the pull grew with the square of its hunger and a fruit's worth only with the hunger.)
    // A need is answered if something on offer here is expected to ease it, or if this spot has eased it since
    // the creature arrived (it stays under the tree that warmed it). Only unanswered needs pull it onward.
    let mut answered = [false; NN];
    let mut unmet = [false; NN];
    if !lazy {
        // each unanswered need pulls by its discomfort times its hope (see finish_act)
        let mut pull = 0.0;
        for k in 0..NN {
            answered[k] = cands.iter().any(|cd| cd.opt.act != act::MOVEON && cd.score > 0.0 && cd.look.eventual[k] < ease_thresh);
            // tiredness and fullness are answered by staying, not by going
            if answered[k] || w.creatures[ci].relief[k] || k == 3 || k == 6 {
                continue;
            }
            unmet[k] = true;
            let mut one = [0.0; NN];
            one[k] = g[k];
            pull += disc(&one, tt) * w.creatures[ci].hope[is_day(w.tick) as usize][k];
        }
        let search = tt.v[K_SEARCH];
        for cd in cands.iter_mut() {
            if cd.opt.act == act::MOVEON {
                cd.score += search * pull;
            }
        }
    }
    // choose: highest score, ties by hash
    let tick = w.tick as u64;
    let seed = w.seed;
    let tie = |i: usize| h4(seed, ci as u64, tick, p::TIE * 1000 + i as u64);
    // the best is the first of the highest scores, ties by the larger hash (what sorting gave); only the three
    // best need to be ranked, and only when tracing
    let mut best = 0usize;
    for i in 1..cands.len() {
        let (sa, sb) = (cands[i].score, cands[best].score);
        if sa > sb || (sa == sb && tie(i) > tie(best)) {
            best = i;
        }
    }
    let order: Vec<(f64, u64, usize)> = if w.trace_on(ci) {
        let mut o: Vec<(f64, u64, usize)> = cands.iter().enumerate().map(|(i, c)| (c.score, tie(i), i)).collect();
        o.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap().then(b.1.cmp(&a.1)));
        o
    } else {
        vec![]
    };
    let next_ev = cands[best].look.eventual;
    // the chosen act's input row, for the net mind's own learning and for any net mind that watches (going to a
    // remembered place is not learned from and has none)
    let net_row: Option<Box<crate::net::Row>> = if !w.any_net || cands[best].opt.act == act::GOTO {
        None
    } else if best < rows.len() {
        Some(Box::new(rows[best]))
    } else {
        Some(Box::new(crate::net::row(w, ci, &cands[best].opt, &g, inner_now.as_ref().unwrap())))
    };
    // (a thing seen moving and the same thing seen still are one offer: the motion bits are left out)
    let still = |k: Key| if k.tgt != NONE32 { Key { tgt: k.tgt & !(3u32 << 3), ..k } } else { k };
    let next_key = still(cands[best].keys[0]);
    let offer: Vec<Key> = cands.iter().map(|c| still(c.keys[0])).collect();

    // learn from the act that just ended
    let day = w.tick / DAY;
    if let Some(pend) = w.creatures[ci].pending.take() {
        finish_act(w, ci, pend, early.unwrap_or([0.0; NN]), answered, next_ev, next_key, day);
    }
    // the net mind: at each decision a few pairs from its store, picked by the mind's seeded draws, are learned again
    if is_net {
        let d = crate::boundary::Draws::new(w.seed, ci, w.tick);
        let lr = w.nt[crate::net::X_STEP] * w.nt[crate::net::X_SHARE];
        w.creatures[ci].net.as_mut().unwrap().replay(&d, lr);
    }

    // trace header
    let tr = w.trace_on(ci);
    let mut text = None;
    if tr {
        let mut s = String::new();
        s.push_str(&format!(
            "{} c{} needs[energy {:.3} water {:.3} damage {:.3} tired {:.3} alone {:.3}{}] D {:.4} | options:",
            clock(w.tick),
            ci + 1,
            g[0],
            g[1],
            g[2],
            g[3],
            g[4],
            if w.big { format!(" cold {:.3}", g[5]) } else { String::new() },
            d0
        ));
        for k in 0..order.len().min(3) {
            let cd = &cands[order[k].2];
            s.push_str(&format!(" {}) {} score {:.4};", k + 1, opt_text(w, ci, &cd.opt), cd.score));
        }
        // rest and moving on are always shown, with what the picture expects of rest
        for cd in cands.iter() {
            if cd.opt.act == act::REST {
                let e = cd.look.eventual;
                s.push_str(&format!(" rest {:.4} expects[{:+.4} {:+.4} {:+.4} {:+.4} {:+.4} {:+.4}];", cd.score, e[0], e[1], e[2], e[3], e[4], e[5]));
            }
            if cd.opt.act == act::MOVEON {
                s.push_str(&format!(" move on {:.4};", cd.score));
            }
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
        ids_before = w.things_at(tpos.0, tpos.1);
    }
    if let Target::Thing(id) = o.target {
        let t = &w.things[id as usize];
        tpos = (t.x, t.y);
        ids_before = w.things_at(tpos.0, tpos.1);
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
    // what resting where it stands would spend a minute, heat included
    let rest_kj = {
        let c = &w.creatures[ci];
        w.resting_at(ci, c.x, c.y, w.tick <= c.wet_until).1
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
        sig,
        rest_kj,
        pos0: (w.creatures[ci].x, w.creatures[ci].y),
        wet0: w.creatures[ci].wet_until,
        gut0: w.creatures[ci].body.g,
        tau0: w.creatures[ci].body.tau,
        unmet,
        offer,
        belief: next_ev,
        net_row,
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

/// The net mind's `best_known`: the best belief (by worth at its gaps `g`) over every act and part mark it could
/// turn on `target`, the inborn entries plus the network; nothing if none is worth anything. The table read only its
/// exact-bundle entries of that thing; the network is asked about every act it could do to it, as `enumerate` would
/// offer them next to it (approach and retreat, and per part mark strike, push, grip, take in and release).
fn net_best_known(w: &World, wi: usize, target: Target, g: &[f64; NN], tt: &Tune) -> [f64; NN] {
    let c = &w.creatures[wi];
    let net = match c.net.as_ref() {
        Some(n) => n,
        None => return [0.0; NN],
    };
    let (bundle, is_thing) = match target {
        Target::Thing(id) => (bundle_of(w, wi, &w.things[id as usize]), true),
        Target::Creature(j) => (bundle_of_creature(w, wi, j), true),
        Target::Water(..) => (water_bundle(w), false),
        Target::None | Target::Block(..) => return [0.0; NN],
    };
    let mut opts: Vec<Opt> = vec![Opt { act: act::APPROACH, part: 255, mark: 0, target }];
    if is_thing {
        opts.push(Opt { act: act::RETREAT, part: 255, mark: 0, target });
    }
    let mut marks: Vec<u8> = vec![];
    for pt in c.parts.iter() {
        if !marks.contains(&pt.mark) {
            marks.push(pt.mark);
        }
    }
    for &mk in &marks {
        let pt0 = c.parts.iter().find(|p| p.mark == mk).unwrap();
        let first = (0..c.parts.len()).find(|&i| c.parts[i].mark == mk);
        let holding = (0..c.parts.len()).find(|&i| c.parts[i].mark == mk && c.held[i].is_some());
        let empty = (0..c.parts.len()).find(|&i| c.parts[i].mark == mk && c.held[i].is_none());
        if is_thing && pt0.mover > 0.0 {
            if let Some(i) = holding.or(first) {
                opts.push(Opt { act: act::STRIKE, part: i as u8, mark: mk, target });
                opts.push(Opt { act: act::PUSH, part: i as u8, mark: mk, target });
            }
            if let Some(i) = empty {
                opts.push(Opt { act: act::GRIP, part: i as u8, mark: mk, target });
            }
        }
        if pt0.lined {
            if let Some(i) = empty.or(first) {
                opts.push(Opt { act: act::TAKEIN, part: i as u8, mark: mk, target });
            }
        }
        if let Some(i) = holding {
            opts.push(Opt { act: act::RELEASE, part: i as u8, mark: mk, target });
        }
    }
    let inner = crate::boundary::inner(w, wi, c.born);
    let d0 = disc(g, tt);
    let mut best = (0.0, [0.0; NN]);
    for o in opts.iter() {
        let keys = keys_for(w, wi, o, Some(bundle));
        let mut belief = c.pic.lookup(&keys, tt).eventual;
        let out = net.ask(&crate::net::row(w, wi, o, g, &inner));
        let mut g2 = *g;
        for k in 0..NN {
            belief[k] += out[k];
            g2[k] += belief[k];
        }
        let worth = -(disc(&clampg(g2), tt) - d0);
        // the first among the best, as the table's walk with a strict test gave
        if worth > best.0 {
            best = (worth, belief);
        }
    }
    best.1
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

/// What the act that just ended did to each need, judged against staying where it began for the same time.
fn act_effects(w: &World, ci: usize, pend: &Pending, g1: &[f64; NN]) -> [f64; NN] {
    let mut actual = [0.0; NN];
    for k in 0..NN {
        actual[k] = g1[k] - pend.gaps0[k];
    }
    // Lead, 26 Nov: an act is judged against doing nothing for the same time. The hunger and thirst that
    // resting would have brought anyway are not blamed on the act.
    let dur = (w.tick - pend.tick0).max(1) as f64;
    // docs/BODY.md: resting here would have spent the resting rate (heat included) and made the water that goes
    // with spending
    let (rest_e, rest_w) = {
        let b = &w.creatures[ci].body;
        (
            pend.rest_kj * dur * b.energy_need_per_kj(),
            (crate::body::WATER_PER_KJ - crate::body::WATER_FROM_FUEL) * pend.rest_kj * dur / (crate::body::WATER_NEED_SHARE * b.m_ref),
        )
    };
    // Lead, 27 Nov: what is learned is the change in the store itself, not in the gap cut off at comfort.
    // A creature that ate while full was learning that food does nothing, and a kick that brought fruit
    // down while it was full taught it nothing.
    let raw1 = raw_gaps(w, ci);
    actual[0] = raw1[0] - pend.raw0[0] - rest_e;
    actual[1] = raw1[1] - pend.raw0[1] - rest_w;
    // Lead, 26 Nov: the same for healing. A wound mends by itself; that is not the act's doing.
    // Lead, 27 Nov, second pass: and an act is blamed only for the harm it did itself (a limb hurt by its own
    // strike, a poison taken in). The change in the body's damage over the act also held what others did to it:
    // a creature struck by another while it rested learned that resting wounds (+0.04), never rested again and
    // so could never unlearn it, and poked at a bush for nine hours a day instead.
    actual[2] = pend.outcome.harm;
    // Step 2: the alone gap's natural change is not the act's doing either. SPEC GAP 3: the text names only the
    // rise (1 per 12 hours with no one in range); the same principle ("what would have happened anyway") is
    // applied to the fall (1 per hour with company within 6 m): what staying put would have done is taken off,
    // within the room left between 0 and 1.
    let base = pend.alone_rate * dur;
    actual[4] -= if base > 0.0 { base.min(1.0 - pend.gaps0[4]) } else { base.max(-pend.gaps0[4]) };
    // Big pen: the same for the cold gap. What resting in the same cell would have done is taken off, so moving
    // to a warmer cell shows as cold eased.
    // Lead, 27 Nov, second pass: "would have done" is worked out now, at the place it started from: the cold it would feel
    // there at this minute, wet only if it was already wet. The weather's change is then nobody's doing (a
    // rest in a warming morning used to be credited with easing cold), and walking into water is the act's.
    if w.big {
        // Lead, 27 Nov, fifth pass: and wet if rain would have wetted it there. Rain that began during a rest
        // was blamed on the rest (+0.18 cold: seed 1, creature 2, day 25, rest scored -0.44), so a cold
        // creature would not lie down and paced and fiddled through the night instead.
        let wet = pend.wet0 >= w.tick
            || w.terr(pend.pos0.0, pend.pos0.1) > 0
            || (w.rain_now && w.cell_cover(pend.pos0.0, pend.pos0.1) < crate::world::RAIN_COVER);
        let stay = w.resting_at(ci, pend.pos0.0, pend.pos0.1, wet).0;
        let c = &w.creatures[ci];
        actual[5] = w.resting_at(ci, c.x, c.y, w.tick <= c.wet_until).0 - stay;
    }
    // the gut empties by itself: what it would hold now had nothing been taken in
    // (the share 1 / tau of the dry matter leaves each minute)
    let mut g_left = pend.gut0;
    if pend.tau0 > 1.0 {
        for _ in 0..(dur as i64) {
            g_left -= g_left / pend.tau0;
        }
    } else {
        g_left = 0.0;
    }
    actual[6] = g1[6] - w.creatures[ci].body.full_of(g_left.max(0.0));
    // an act that does not move the creature is not blamed for where another creature pushed it: a creature
    // shoved out of its shelter while resting learned that resting makes it cold (+0.16)
    let mover = matches!(pend.opt.act, act::APPROACH | act::RETREAT | act::MOVEON | act::GOTO);
    if !mover && (w.creatures[ci].x, w.creatures[ci].y) != pend.pos0 {
        actual[4] = 0.0;
        actual[5] = 0.0;
    }
    // and an act that does not move it changes nothing about how cold its spot is: whatever the cold did
    // meanwhile (rain starting or stopping, a neighbour coming or going) is not the act's doing
    if !mover && w.big {
        actual[5] = 0.0;
    }
    actual
}

fn finish_act(w: &mut World, ci: usize, pend: Pending, actual: [f64; NN], answered: [bool; NN], next_ev: [f64; NN], next_key: Key, day: i64) {
    let nb = w.nb;
    let tt = w.tt;
    let tt = &tt;
    let ease_thresh = tt.v[K_EASE_THRESH];
    // Lead, 27 Nov, second pass: the promise of what can be done next is judged like everything else, against what could be
    // done anyway. An act used to be credited with 0.8 of the best thing on offer after it, whether or not it
    // had brought that about, so a jaw closed on something too wide, or a grip and release, inherited most of
    // the worth of the place it was done in and was repeated hundreds of times a night. An act now earns the
    // promise of the act that follows it only if that act was not already on offer before it. (Taking the
    // difference from the best other offer was tried first: the best of many now against the second best
    // before is above zero on average, and a sated creature still poked a tree 470 times a day.)
    // Hope, one for each need: after moving on because a need had no answer, is there an answer to it here?
    // That need's hope moves a fifth of the way to 1 or to 0 (and creeps back toward 1 over a day, in the
    // tick). A creature that finds food by walking keeps walking when hungry; one that never finds warmth by
    // walking stops pacing in the cold.
    if pend.opt.act == act::MOVEON {
        let c = &mut w.creatures[ci];
        for k in 0..NN {
            if pend.unmet[k] {
                let found = if answered[k] { 1.0 } else { 0.0 };
                // (filed under day or night by when the walk began)
                let dn = is_day(pend.tick0) as usize;
                c.hope[dn][k] += tt.v[K_HOPE_RATE] * (found - c.hope[dn][k]);
            }
        }
    }
    let next_ev = if pend.offer.contains(&next_key) { [0.0; NN] } else { next_ev };
    if act::meeting(pend.opt.act) && actual.iter().any(|&a| a < ease_thresh) {
        let c = &mut w.creatures[ci];
        let bi = ((c.y / BLOCK) * nb + c.x / BLOCK) as usize;
        for k in 0..NN {
            c.ease[bi][k] += tt.v[K_EASE_RATE] * (actual[k].min(0.0) - c.ease[bi][k]);
        }
        if let Err(p) = c.ease_hot.binary_search(&(bi as u16)) {
            c.ease_hot.insert(p, bi as u16);
        }
    }
    let mut g_rel = pend.gaps0;
    for k in 0..NN {
        g_rel[k] += actual[k];
    }
    let dd = disc(&clampg(g_rel), tt) - pend.d0;
    // after: what the target became, and the most salient new thing at that place
    let mut a_target = NONE32;
    let mut a_new = NONE32;
    let mut tb_after = NONE32;
    // the same two as targets, for a net mind that watches (it asks its network about the result, not a table)
    let mut t_target: Option<Target> = None;
    let mut t_new: Option<Target> = None;
    match pend.opt.target {
        Target::Thing(id) => {
            let t = &w.things[id as usize];
            if t.place == Place::Ground {
                let b = bundle_of(w, ci, t);
                a_target = b.pack();
                tb_after = a_target;
                t_target = Some(Target::Thing(id));
            }
            let mut best: Option<(u8, u8, u32)> = None;
            for id in w.things_at(pend.tpos.0, pend.tpos.1) {
                let th = &w.things[id as usize];
                if !pend.ids_before.contains(&th.id) {
                    let b = bundle_of(w, ci, th);
                    let key = (b.size, b.smell, th.id);
                    if best.map_or(true, |bb| (key.0, key.1) > (bb.0, bb.1)) {
                        best = Some(key);
                    }
                }
            }
            if let Some((_, _, id2)) = best {
                a_new = bundle_of(w, ci, &w.things[id2 as usize]).pack();
                t_new = Some(Target::Thing(id2));
            }
        }
        Target::Creature(j) => {
            if w.creatures[j].alive {
                a_target = bundle_of_creature(w, ci, j).pack();
                t_target = Some(Target::Creature(j));
            }
            let mut best: Option<(u8, u8, u32)> = None;
            for id in w.things_at(pend.tpos.0, pend.tpos.1) {
                let th = &w.things[id as usize];
                if !pend.ids_before.contains(&th.id) {
                    let b = bundle_of(w, ci, th);
                    let key = (b.size, b.smell, th.id);
                    if best.map_or(true, |bb| (key.0, key.1) > (bb.0, bb.1)) {
                        best = Some(key);
                    }
                }
            }
            if let Some((_, _, id2)) = best {
                a_new = bundle_of(w, ci, &w.things[id2 as usize]).pack();
                t_new = Some(Target::Thing(id2));
            }
        }
        Target::Water(..) => {
            a_target = pend.bundle.map_or(NONE32, |b| b.pack());
            if a_target != NONE32 {
                t_target = Some(pend.opt.target);
            }
        }
        Target::None | Target::Block(..) => {}
    }
    let _ = tb_after;
    let t_result = if a_new != NONE32 { t_new } else { t_target };
    let after = After { target: a_target, new: a_new };
    if pend.opt.act == act::GOTO {
        if let Target::Block(bx, by) = pend.opt.target {
            let c = &mut w.creatures[ci];
            if c.x / BLOCK == bx && c.y / BLOCK == by {
                let bi = (by * nb + bx) as usize;
                for k in 0..NN {
                    c.ease[bi][k] *= tt.v[K_EASE_DECAY];
                }
            }
        }
    } else {
        // room to ease: the gap itself; for the two stores, how far the store was below full
        let mut room = pend.gaps0;
        // the energy need at the fat cap; the water need when fully watered is zero
        let e_floor = w.creatures[ci].body.energy_need_at_cap();
        room[0] = pend.raw0[0] - e_floor;
        room[1] = pend.raw0[1];
        // for reports only (the act log, when kept): the quantity the learning step below is aimed at, the same sum the
        // table's `learn` and the network's target form; written into this act's row, never read by the world
        if w.act_log.is_some() && (w.creatures[ci].net.is_none() || pend.net_row.is_some()) {
            let mut aim = [0.0; NN];
            for k in 0..NN {
                aim[k] = actual[k] + tt.v[K_GAMMA] * next_ev[k];
            }
            if let Some(log) = w.act_log.as_mut() {
                if let Some(r) = log.iter_mut().rev().find(|r| r.ci == ci) {
                    if r.tick0 == pend.tick0 {
                        r.learn_target = Some(aim);
                    }
                }
            }
        }
        if w.creatures[ci].net.is_some() {
            // the net mind: where the table learned, one step toward the same target the table's expected change took
            // (what the act did plus gamma x what the next act was believed to bring), with the table's room rule
            if let Some(row) = pend.net_row.as_ref() {
                let inborn = w.creatures[ci].pic.lookup(&pend.keys, tt).eventual;
                let mut target = [0.0; NN];
                let mut at_room = [false; NN];
                for k in 0..NN {
                    target[k] = actual[k] + tt.v[K_GAMMA] * next_ev[k];
                    at_room[k] = actual[k] <= -room[k] + 1e-6;
                }
                let p = crate::net::Pair { row: **row, inborn, target, actual, at_room };
                let lr = w.nt[crate::net::X_STEP];
                w.creatures[ci].net.as_mut().unwrap().learn_own(pend.opt.act, p, lr);
            }
        } else {
            w.creatures[ci].pic.learn(&pend.keys, &pend.gaps0, &room, actual, dd, next_ev, after, day, tt);
        }
    }
    if let Some(mut text) = pend.text.clone() {
        text.push_str(&format!(
            " | result: {} | dD {:+.4} dneeds[{:+.4} {:+.4} {:+.4} {:+.4} {:+.4}{}]",
            if pend.outcome.text.is_empty() { "done" } else { &pend.outcome.text },
            dd,
            actual[0],
            actual[1],
            actual[2],
            actual[3],
            actual[4],
            if w.big { format!(" {:+.4}", actual[5]) } else { String::new() }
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
            for id in w.things_at(pend.tpos.0, pend.tpos.1) {
                if !pend.ids_before.contains(&id) {
                    link_ids.push(id);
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
        if tt.v[K_WATCH_TRUST] > 0.0 {
            // SPEC GAP 7: "took something in" is read as took a thing in, not a drink of water. Read literally
            // (water too), every creature at the pond saw the others drink, inferred that drinking eased energy,
            // and sat drinking until it starved (batch seeds 1..3: most creatures dead by day 5).
            let took = o.ate;
            let result = if a_new != NONE32 { a_new } else { a_target };
            let kind = crate::diary::kind_of(pend.opt.act, pend.opt.mark, pend.bundle, pend.held_b, a_target == NONE32, a_new != NONE32);
            // only creatures within sense range can see it: look in the blocks near, in creature order
            let watchers: Vec<usize> = creatures_near(w, ci);
            for wi in watchers {
                if !sees(w, wi, ci) {
                    continue;
                }
                let mut inferred = [0.0; NN];
                if took {
                    inferred[0] = tt.v[K_WATCH_ATE];
                }
                if o.harm >= tt.v[K_WATCH_HARM_MIN] {
                    inferred[2] = o.harm;
                }
                let g = gaps(w, wi);
                if w.creatures[wi].net.is_some() {
                    // a net mind watching: the best it believes of the result is asked of its network, and the act (as the
                    // actor's input row) is learned the same way as its own, the step times the trust in watching
                    let best = match t_result {
                        Some(t) if result != NONE32 => net_best_known(w, wi, t, &g, tt),
                        _ => [0.0; NN],
                    };
                    if let Some(row) = pend.net_row.as_ref() {
                        let inborn = w.creatures[wi].pic.lookup(&pend.keys, tt).eventual;
                        let mut target = [0.0; NN];
                        for k in 0..NN {
                            target[k] = inferred[k] + tt.v[K_GAMMA] * best[k];
                        }
                        let lr = w.nt[crate::net::X_STEP] * tt.v[K_WATCH_TRUST];
                        w.creatures[wi].net.as_mut().unwrap().watch(row, &inborn, &target, lr);
                    }
                    w.diary.watched.insert((wi as u8, kind), (w.tick, ci as u8));
                    continue;
                }
                let best = if result == NONE32 { [0.0; NN] } else { w.creatures[wi].pic.best_known(result, &g, tt) };
                let rate = tt.v[K_WATCH_RATE] * tt.v[K_WATCH_TRUST];
                w.creatures[wi].pic.watch(&pend.keys, inferred, best, after, rate, day, tt);
                w.diary.watched.insert((wi as u8, kind), (w.tick, ci as u8));
            }
        }
    }
}
