//! Section 4: features, the picture, others and places.

use crate::rng::Draw;

// ---- feature bundles (4.2) ----
// size 1..5, motion 1..4, colour 1..6, smell 0..7 (0 none), sound 0..8 (0 none), feel 1..3,
// treated 0 unknown, 1 good, 2 bad. 0 in size/motion/colour/feel means not sensed.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Fb {
    pub size: u8,
    pub motion: u8,
    pub colour: u8,
    pub smell: u8,
    pub sound: u8,
    pub feel: u8,
    pub treat: u8,
}

impl Fb {
    pub fn pack(&self) -> u32 {
        (self.size as u32) | (self.motion as u32) << 3 | (self.colour as u32) << 6 | (self.smell as u32) << 9 | (self.sound as u32) << 13 | (self.feel as u32) << 17 | (self.treat as u32) << 19
    }
    pub fn unpack(x: u32) -> Fb {
        Fb {
            size: (x & 7) as u8,
            motion: (x >> 3 & 7) as u8,
            colour: (x >> 6 & 7) as u8,
            smell: (x >> 9 & 15) as u8,
            sound: (x >> 13 & 15) as u8,
            feel: (x >> 17 & 3) as u8,
            treat: (x >> 19 & 3) as u8,
        }
    }
}

pub fn random_fb(d: &mut Draw) -> u32 {
    Fb {
        size: 1 + d.below(5) as u8,
        motion: 1 + d.below(4) as u8,
        colour: 1 + d.below(6) as u8,
        smell: d.below(8) as u8,
        sound: 0,
        feel: d.below(4) as u8,
        treat: 0,
    }
    .pack()
}

pub fn reaim_fb(x: u32, d: &mut Draw) -> u32 {
    let mut f = Fb::unpack(x);
    match d.below(5) {
        0 => f.size = 1 + d.below(5) as u8,
        1 => f.motion = 1 + d.below(4) as u8,
        2 => f.colour = 1 + d.below(6) as u8,
        3 => f.smell = d.below(8) as u8,
        _ => f.sound = d.below(9) as u8,
    }
    f.pack()
}

// ---- acts (KERNEL 3.3, spec 4.4) ----
pub const A_TOWARD: u8 = 0;
pub const A_AWAY: u8 = 1;
pub const A_ALONG: u8 = 2;
pub const A_STRIKE: u8 = 3;
pub const A_GRIP: u8 = 4;
pub const A_RELEASE: u8 = 5;
pub const A_TAKEIN: u8 = 6;
pub const A_REST: u8 = 7;
pub const A_PLACE: u8 = 8;
pub const A_EMIT: u8 = 9; // 9..=32: channel*8 + pattern (sound, colour, smell)
pub const ACT_NAMES: [&str; 10] = ["toward", "away", "along", "strike", "grip", "release", "take-in", "rest", "go-place", "emit"];

pub fn act_name(a: u8) -> &'static str {
    ACT_NAMES[(a as usize).min(9)]
}
pub fn is_meeting(a: u8) -> bool {
    (A_STRIKE..=A_TAKEIN).contains(&a)
}

// ---- world changes (4.3) ----
pub const W_NOTHING: u8 = 0;
pub const W_TAKEN: u8 = 1;
pub const W_OPENED: u8 = 2;
pub const W_MOVED: u8 = 3;
pub const W_HELD: u8 = 4;
pub const W_GONE: u8 = 5;
pub const W_HURT: u8 = 6;
pub const CHANGE_NAMES: [&str; 7] = ["nothing", "taken-in", "broken-open", "moved", "now-held", "gone", "actor-hurt"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Key {
    pub act: u8,
    pub part: u32,
    pub target: u32,
    pub held: u32,
    pub worst: u8,
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub key: Key,
    pub value: f64,
    pub var: f64,
    pub tries: f64,
    pub change: [f32; 7],
    pub revealed: u32,
    pub conf: f64,
    pub last: u64,
    pub watched: bool,
    pub sketch: bool,
}

impl Entry {
    pub fn new(key: Key, tick: u64) -> Entry {
        Entry { key, value: 0.0, var: 0.0, tries: 0.0, change: [0.0; 7], revealed: 0, conf: 0.5, last: tick, watched: false, sketch: false }
    }
    pub fn usual_change(&self) -> u8 {
        let mut best = 0;
        let mut bv = 0.0f32;
        for (i, &v) in self.change.iter().enumerate() {
            if v > bv {
                bv = v;
                best = i;
            }
        }
        best as u8
    }
}

#[derive(Clone, Debug, Default)]
pub struct Picture {
    pub entries: Vec<Entry>,
    pub cap: usize,
}

impl Picture {
    pub fn find(&self, k: &Key) -> Option<usize> {
        self.entries.iter().position(|e| e.key == *k)
    }
    /// Find or make room for an entry. Forgetting: the entry that is weakest, rarest and oldest
    /// goes (lowest conf*(1+tries)/(1+days since used)). SPEC GAP 20 for the combination.
    pub fn slot(&mut self, k: Key, tick: u64) -> Option<usize> {
        if let Some(i) = self.find(&k) {
            return Some(i);
        }
        if self.cap == 0 {
            return None;
        }
        if self.entries.len() >= self.cap {
            let mut worst = 0;
            let mut wv = f64::MAX;
            for (i, e) in self.entries.iter().enumerate() {
                let age_d = (tick.saturating_sub(e.last)) as f64 / 24.0;
                let v = e.conf * (1.0 + e.tries) / (1.0 + age_d);
                if v < wv {
                    wv = v;
                    worst = i;
                }
            }
            self.entries.swap_remove(worst);
        }
        self.entries.push(Entry::new(k, tick));
        Some(self.entries.len() - 1)
    }
}

/// Others (4.5): keyed by an individual's look and smell signature.
#[derive(Clone, Debug, Default)]
pub struct Others {
    pub rows: Vec<(u32, f64, f64, u64)>, // signature, mean dD around it, count, last tick
    pub cap: usize,
}

impl Others {
    pub fn treat(&self, sig: u32) -> u8 {
        match self.rows.iter().find(|r| r.0 == sig) {
            None => 0,
            Some(r) => {
                if r.1 < 0.0 {
                    1
                } else {
                    2
                }
            }
        }
    }
    pub fn note(&mut self, sig: u32, dd: f64, tick: u64) {
        if self.cap == 0 {
            return;
        }
        if let Some(r) = self.rows.iter_mut().find(|r| r.0 == sig) {
            r.2 += 1.0;
            r.1 += (dd - r.1) / r.2.min(20.0);
            r.3 = tick;
            return;
        }
        if self.rows.len() >= self.cap {
            let i = (0..self.rows.len()).min_by_key(|&i| self.rows[i].3).unwrap();
            self.rows.swap_remove(i);
        }
        self.rows.push((sig, dd, 1.0, tick));
    }
}

/// Places (4.5): coarse places (8x8 cells), what was found there and how D changed.
#[derive(Clone, Debug, Default)]
pub struct Places {
    pub rows: Vec<(u16, f64, f64, u32, u64)>, // place, mean dD, count, best found fb, last tick
    pub cap: usize,
}

impl Places {
    pub fn note(&mut self, place: u16, dd: f64, found: u32, tick: u64) {
        if self.cap == 0 {
            return;
        }
        if let Some(r) = self.rows.iter_mut().find(|r| r.0 == place) {
            r.2 += 1.0;
            r.1 += (dd - r.1) / r.2.min(20.0);
            if dd < 0.0 && found != 0 {
                r.3 = found;
            }
            r.4 = tick;
            return;
        }
        if self.rows.len() >= self.cap {
            let i = (0..self.rows.len()).min_by_key(|&i| self.rows[i].4).unwrap();
            self.rows.swap_remove(i);
        }
        self.rows.push((place, dd, 1.0, if dd < 0.0 { found } else { 0 }, tick));
    }
}
