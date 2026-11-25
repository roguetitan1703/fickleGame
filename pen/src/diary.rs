//! The diary: firsts and habits, in plain words built from the features.

use crate::mind::{act, Bundle};
use std::collections::BTreeMap;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Combo {
    pub act: u8,
    pub mark: u8,
    pub target: u32,
    pub held: u16,
    pub after_t: u32,
    pub after_n: u32,
}

#[derive(Clone, Debug)]
pub struct Info {
    pub ci: u8,
    pub tick: i64,
    pub x: i32,
    pub y: i32,
    pub act: u8,
    pub mark: u8,
    pub part_name: &'static str,
    pub tlabel: &'static str,
    pub twet: bool,
    pub theight: f64,
    pub hlabel: &'static str,
    pub broke: bool,
    pub bundle: Option<Bundle>,
    pub held_b: Option<u32>,
    pub after_gone: bool,
    pub after_new: u32,
    pub world_changed: bool,
}

#[derive(Clone)]
struct Rec {
    combo: Combo,
    info: Info,
    left: u32,
}

struct State {
    per: BTreeMap<u8, u32>,
}

pub struct First {
    pub item: Option<usize>,
    pub ci: u8,
    pub tick: i64,
}

pub struct Diary {
    ring: Vec<Vec<Rec>>,
    seen: BTreeMap<Combo, State>,
    pub lines: Vec<String>,
    pub firsts: Vec<First>,
    /// (creature, item, combo) for each habit
    pub habits: Vec<(u8, Option<usize>, Combo, i64, String)>,
}

pub const ITEMS: [&str; 8] = [
    "kicking a stem for fruit",
    "a stone opening a nut",
    "pushing a flat stone for a grub",
    "biting a log open",
    "cracking a pond nut with the jaw",
    "a stick knocking down high fruit",
    "nut struck on a stone",
    "carrying a nut to water and coming back for it",
];

pub fn classify(i: &Info) -> Option<usize> {
    if i.act == act::STRIKE && i.mark == 4 && i.hlabel.is_empty() && i.tlabel == "tree" {
        return Some(0);
    }
    if i.act == act::STRIKE && i.hlabel.contains("stone") && i.tlabel == "nut" {
        return Some(1);
    }
    if i.act == act::PUSH && i.tlabel == "flat stone" {
        return Some(2);
    }
    if i.act == act::STRIKE && i.mark == 2 && i.tlabel == "log" {
        return Some(3);
    }
    if i.act == act::STRIKE && i.mark == 2 && i.tlabel == "nut" && i.twet {
        return Some(4);
    }
    if i.act == act::STRIKE && i.hlabel == "stick" && i.tlabel == "fruit" && i.theight > 0.7 {
        return Some(5);
    }
    if i.act == act::STRIKE && i.hlabel == "nut" && i.tlabel.contains("stone") {
        return Some(6);
    }
    None
}

const SIZES: [&str; 5] = ["tiny", "small", "hand-sized", "body-sized", "large"];
const FEELS: [&str; 4] = ["unknown feel", "soft", "firm", "hard"];

pub fn bundle_words(b: &Bundle) -> String {
    format!(
        "a {} {} thing, colour {}, smell {}, {}",
        SIZES[b.size as usize],
        if b.motion == 0 { "still" } else { "moving" },
        b.colour,
        b.smell,
        FEELS[b.feel as usize]
    )
}

fn words(i: &Info) -> String {
    let mut s = format!("{}", act::name(i.act));
    if !i.part_name.is_empty() {
        s.push_str(&format!(" with its {}", i.part_name));
    }
    if let Some(b) = &i.bundle {
        s.push_str(&format!(" on {} [{}]", bundle_words(b), i.tlabel));
    }
    if !i.hlabel.is_empty() {
        s.push_str(&format!(", holding a {}", i.hlabel));
    }
    if i.broke {
        s.push_str(", it gave way");
    }
    if i.after_gone {
        s.push_str(", the target was gone");
    }
    if i.after_new != u32::MAX {
        s.push_str(", something new was there");
    }
    s
}

fn stamp(i: &Info) -> String {
    let d = i.tick / 1440 + 1;
    let m = i.tick % 1440;
    format!("day {} {:02}:{:02}, creature {}, at {},{}", d, m / 60, m % 60, i.ci + 1, i.x, i.y)
}

impl Diary {
    pub fn new(n: usize) -> Diary {
        Diary { ring: vec![vec![]; n], seen: BTreeMap::new(), lines: vec![], firsts: vec![], habits: vec![] }
    }

    /// A meeting act counts if its own corrected change in D fell below -0.001 (`fell`), or if it changed the
    /// world and a fall of that kind came in one of the same creature's next 5 meeting acts.
    /// SPEC GAP 2: "its next 5 acts" is read as its next 5 meeting acts (the diary only sees those).
    pub fn record(&mut self, combo: Combo, info: Info, fell: bool) {
        let ci = info.ci as usize;
        if fell {
            let pend = std::mem::take(&mut self.ring[ci]);
            for r in pend {
                self.note(r.combo, r.info);
            }
            self.note(combo, info);
            return;
        }
        let mut keep = vec![];
        for mut r in std::mem::take(&mut self.ring[ci]) {
            r.left -= 1;
            if r.left > 0 {
                keep.push(r);
            }
        }
        if info.world_changed {
            keep.push(Rec { combo, info, left: 5 });
        }
        self.ring[ci] = keep;
    }

    fn note(&mut self, combo: Combo, info: Info) {
        let ci = info.ci;
        let existed = self.seen.contains_key(&combo);
        let st = self.seen.entry(combo).or_insert(State { per: BTreeMap::new() });
        let n = st.per.entry(ci).or_insert(0);
        *n += 1;
        let n = *n;
        let first_for_creature = n == 1;
        let item = classify(&info);
        if !existed {
            self.lines.push(format!("{}: first, {}", stamp(&info), words(&info)));
            self.firsts.push(First { item, ci, tick: info.tick });
        } else if first_for_creature {
            self.lines.push(format!("{}: creature {} does the same for the first time: {}", stamp(&info), ci + 1, words(&info)));
        }
        if n == 5 {
            self.lines.push(format!("{}: now a habit of creature {}: {}", stamp(&info), ci + 1, words(&info)));
            self.habits.push((ci, item, combo, info.tick, words(&info)));
        }
    }
}
