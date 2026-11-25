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
    pub target_id: Option<u32>,
    pub link_ids: Vec<u32>,
}

/// A kind of habit: the combination with motion, feel and creature ignored.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Kind {
    pub act: u8,
    pub mark: u8,
    pub size: u8,
    pub colour: u8,
    pub smell: u8,
    pub held: u8,
    pub gone: bool,
    pub new: bool,
}

pub struct KindRec {
    /// creature -> tick at which it took the habit up
    pub creatures: BTreeMap<u8, i64>,
    pub first_tick: i64,
    pub text: String,
    pub on_list: bool,
    pub item: Option<usize>,
}

/// The old counting rule, kept only so the state hash (which includes a line count) stays what it was.
struct Legacy {
    ring: Vec<Vec<(Combo, u32)>>,
    seen: BTreeMap<Combo, BTreeMap<u8, u32>>,
    lines: u64,
}
impl Legacy {
    fn note(&mut self, combo: Combo, ci: u8) {
        let existed = self.seen.contains_key(&combo);
        let n = self.seen.entry(combo).or_default().entry(ci).or_insert(0);
        *n += 1;
        let n = *n;
        if !existed || n == 1 {
            self.lines += 1;
        }
        if n == 5 {
            self.lines += 1;
        }
    }
    fn record(&mut self, combo: Combo, ci: u8, world_changed: bool, fell: bool) {
        let c = ci as usize;
        if fell {
            for (cb, _) in std::mem::take(&mut self.ring[c]) {
                self.note(cb, ci);
            }
            self.note(combo, ci);
            return;
        }
        let mut keep = vec![];
        for (cb, l) in std::mem::take(&mut self.ring[c]) {
            if l > 1 {
                keep.push((cb, l - 1));
            }
        }
        if world_changed {
            keep.push((combo, 5));
        }
        self.ring[c] = keep;
    }
}

#[derive(Clone)]
struct Rec {
    combo: Combo,
    info: Info,
    left: u32,
    link: Vec<u32>,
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
    pub kinds: BTreeMap<Kind, KindRec>,
    /// (watcher, kind) -> (tick it last watched it, who it watched)
    pub watched: BTreeMap<(u8, Kind), (i64, u8)>,
    legacy: Legacy,
}

pub const ITEMS: [&str; 10] = [
    "kicking a stem for fruit",
    "a stone opening a nut",
    "pushing a flat stone for a grub",
    "biting a log open",
    "cracking a pond nut with the jaw",
    "a stick knocking down high fruit",
    "nut struck on a stone",
    "carrying a nut to water and coming back for it",
    "striking another creature",
    "following another creature",
];

/// Item numbers (0-based) the program cannot detect from meeting acts alone.
pub fn undetected(i: usize) -> bool {
    i == 7 || i == 9
}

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
    if i.act == act::STRIKE && i.tlabel == "creature" {
        return Some(8);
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

pub fn kind_of(act: u8, mark: u8, bundle: Option<Bundle>, held_b: Option<u32>, gone: bool, new: bool) -> Kind {
    let (size, colour, smell) = bundle.map_or((255, 255, 255), |b| (b.size, b.colour, b.smell));
    let held = held_b.map_or(255, |h| (h / 4) as u8);
    Kind { act, mark, size, colour, smell, held, gone, new }
}

fn kind_words(k: &Kind, part: &str) -> String {
    let mut s = format!("{}", act::name(k.act));
    if !part.is_empty() {
        s.push_str(&format!(" with its {} (mark {})", part, k.mark));
    }
    if k.size != 255 {
        s.push_str(&format!(" on a {} thing, colour {}, smell {}", SIZES[k.size as usize], k.colour, k.smell));
    }
    if k.held != 255 {
        s.push_str(&format!(", holding a {} thing", SIZES[(k.held as usize).min(4)]));
    }
    if k.gone {
        s.push_str(", the target was gone");
    }
    if k.new {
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
        Diary { ring: vec![vec![]; n], seen: BTreeMap::new(), lines: vec![], firsts: vec![], habits: vec![], kinds: BTreeMap::new(), watched: BTreeMap::new(), legacy: Legacy { ring: vec![vec![]; n], seen: BTreeMap::new(), lines: 0 } }
    }

    /// Line count under the old rule (for the state hash only).
    pub fn legacy_lines(&self) -> u64 {
        self.legacy.lines
    }

    /// A meeting act counts if its own corrected change in D fell below -0.001 (`fell`), or if it changed the
    /// world and, within the same creature's next 10 meeting acts, an act that fell had as its target a thing
    /// this act targeted, revealed, produced or left held (one link deep).
    /// SPEC GAP 1: "next 10 acts" is read as the next 10 meeting acts (the diary only sees those).
    pub fn record(&mut self, combo: Combo, info: Info, fell: bool) {
        self.legacy.record(combo, info.ci, info.world_changed, fell);
        let ci = info.ci as usize;
        let pend = std::mem::take(&mut self.ring[ci]);
        let mut keep = vec![];
        let mut counted = vec![];
        for mut r in pend {
            let linked = fell && info.target_id.map_or(false, |t| r.link.contains(&t));
            if linked {
                counted.push(r);
                continue;
            }
            r.left -= 1;
            if r.left > 0 {
                keep.push(r);
            }
        }
        self.ring[ci] = keep;
        for r in counted {
            self.note(r.combo, r.info);
        }
        if fell {
            self.note(combo, info);
        } else if info.world_changed {
            let mut link = info.link_ids.clone();
            if let Some(t) = info.target_id {
                link.push(t);
            }
            self.ring[ci].push(Rec { combo, info, left: 10, link });
        }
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
        let kind = kind_of(info.act, info.mark, info.bundle, info.held_b, info.after_gone, info.after_new != u32::MAX);
        if !existed {
            self.lines.push(format!("{}: first, {}", stamp(&info), words(&info)));
            self.firsts.push(First { item, ci, tick: info.tick });
        } else if first_for_creature {
            self.lines.push(format!("{}: creature {} does the same for the first time: {}", stamp(&info), ci + 1, words(&info)));
        }
        if first_for_creature {
            // SPEC GAP 5: "the same combination" as the one watched is matched on the kind (motion, feel and creature ignored)
            if let Some(&(wt, y)) = self.watched.get(&(ci, kind)) {
                if info.tick >= wt && info.tick - wt <= 2 * 1440 {
                    self.lines.push(format!("{}: creature {} first did {} after seeing creature {} do it", stamp(&info), ci + 1, words(&info), y + 1));
                }
            }
        }
        if n == 5 {
            self.lines.push(format!("{}: now a habit of creature {}: {}", stamp(&info), ci + 1, words(&info)));
            self.habits.push((ci, item, combo, info.tick, words(&info)));
            let text = kind_words(&kind, info.part_name);
            let rec = self.kinds.entry(kind).or_insert(KindRec { creatures: BTreeMap::new(), first_tick: info.tick, text, on_list: false, item: None });
            rec.creatures.entry(ci).or_insert(info.tick);
            rec.first_tick = rec.first_tick.min(info.tick);
            if item.is_some() {
                rec.on_list = true;
                if rec.item.is_none() {
                    rec.item = item;
                }
            }
        }
    }
}
