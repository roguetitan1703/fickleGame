//! The observer of animals: names, and a chronicle of what happened, when and where.
//!
//! Nothing in the rules reads anything here. The observer sorts creatures into two words by their
//! gut (plant-eater under 0.5, hunter from 0.5), names them from a hash of their number, and turns
//! the raw facts the rules leave into plain sentences with a time and a place.

use crate::animals::{self, Cause, Creature, Fact, G_GUT, G_MASS};
use crate::world::World;
use std::collections::{HashMap, VecDeque};

pub const KEEP: usize = 2000;

#[derive(Clone, Copy, PartialEq, Debug)]
#[repr(u8)]
pub enum Kind {
    Born = 0,
    Weaned = 1,
    FirstKill = 2,
    GaveBirth = 3,
    Died = 4,
    Crossing = 5,
    High = 6,
    Low = 7,
    Oldest = 8,
    LineGone = 9,
    Arrived = 10,
}

#[derive(Clone, Debug)]
pub struct Event {
    pub hour: u64,
    pub x: f32,
    pub y: f32,
    pub kind: Kind,
    /// The creature the event is about, and another one involved (0: none).
    pub a: u32,
    pub b: u32,
    /// The first event of its kind in this world.
    pub first: bool,
    pub text: String,
}

#[derive(Clone, Default)]
pub struct Chronicle {
    pub events: VecDeque<Event>,
    pub firsts: Vec<Event>,
    seen: Vec<u32>,
    /// Highest mark (index) each stock has passed, and the mark it stands at now.
    mark_max: [i32; 2],
    mark_now: [i32; 2],
    /// Areas (the books' 8 by 5) each stock has ever been in, and was in yesterday.
    ever: [u64; 2],
    was: [u64; 2],
    lines: HashMap<u32, (u32, u32, u64)>,
    oldest: u32,
    pub total: u64,
}

// ---- names ----

const ON: [&str; 18] = ["t", "m", "k", "r", "s", "v", "l", "n", "d", "b", "p", "g", "h", "f", "z", "j", "th", "sh"];
const VO: [&str; 8] = ["a", "e", "i", "o", "u", "a", "e", "o"];
const CODA: [&str; 8] = ["", "", "", "n", "r", "l", "k", "s"];

pub fn name(id: u32) -> String {
    let mut h = crate::rng::mix64(id as u64 ^ 0x5EED_A11E_u64);
    let mut take = |n: usize| {
        let v = (h % n as u64) as usize;
        h /= n as u64;
        v
    };
    let syl = 2 + (take(4) == 0) as usize;
    let mut s = String::new();
    for k in 0..syl {
        s.push_str(ON[take(ON.len())]);
        s.push_str(VO[take(VO.len())]);
        if k == syl - 1 {
            s.push_str(CODA[take(CODA.len())]);
        }
    }
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => s,
    }
}

pub fn stock_of(g: &[f32; animals::NG]) -> usize {
    (g[G_GUT] >= 0.5) as usize
}
pub fn stock_word(s: usize) -> &'static str {
    ["plant-eater", "hunter"][s]
}

/// A word for its time of life: young, grown, old.
pub fn stage(wd: &World, c: &Creature) -> &'static str {
    let age = c.age_hours(wd.animals.hour) as f32 / 24.0;
    let life = animals::life_days(&wd.set, c.g[G_MASS]);
    if !c.weaned || c.mass < wd.set.mature_share * c.g[G_MASS] || age < 0.12 * life {
        "young"
    } else if age > 0.7 * life {
        "old"
    } else {
        ""
    }
}

fn who(wd: &World, c: &Creature) -> String {
    let st = stage(wd, c);
    let w = stock_word(stock_of(&c.g));
    format!("{}, {} {}{}", name(c.id), if st.is_empty() { "a" } else if st == "old" { "an" } else { "a" }, if st.is_empty() { String::new() } else { format!("{} ", st) }, w)
}

// ---- time and place ----

pub fn when(hour: u64) -> String {
    let day = hour / 24;
    let year = day / 360;
    let season = ["spring", "summer", "autumn", "winter"][((day % 360) / 90) as usize];
    format!("Year {}, {}", year, season)
}

pub fn compass(wd: &World, x: f32, y: f32) -> &'static str {
    let fx = x / (wd.w as f32 * wd.cell_m);
    let fy = y / (wd.h as f32 * wd.cell_m);
    let cx = if fx < 0.36 { 0 } else if fx > 0.64 { 2 } else { 1 };
    let cy = if fy < 0.36 { 0 } else if fy > 0.64 { 2 } else { 1 };
    [["north-west", "north", "north-east"], ["west", "middle", "east"], ["south-west", "south", "south-east"]][cy][cx]
}

/// A short place phrase: "near the east lake", "in the north-west hills".
pub fn place(wd: &World, x: f32, y: f32) -> String {
    let i = animals::cell_of(wd, x, y);
    let (cx, cy) = ((i % wd.w) as i32, (i / wd.w) as i32);
    let (mut lake, mut river, mut sea) = (0, 0, 0);
    for dy in -2..=2 {
        for dx in -2..=2 {
            let (a, b) = (cx + dx, cy + dy);
            if a < 0 || b < 0 || a >= wd.w as i32 || b >= wd.h as i32 {
                continue;
            }
            let j = b as usize * wd.w + a as usize;
            if wd.sea_hold(j) >= 0.5 {
                sea += 1;
            } else if wd.water[j] > 1.0 {
                lake += 1;
            } else if wd.water[j] > 0.08 {
                river += 1;
            }
        }
    }
    let c = compass(wd, x, y);
    let above = wd.height[i] - wd.dials.sea;
    let tall = { let p = wd.plant[i] as usize; p != 0 && wd.species[p].g[crate::plants::HEIGHT] > 0.6 && wd.bio[i] > 5.0 };
    if lake >= 2 {
        format!("near the {} lake", c)
    } else if sea >= 3 {
        format!("on the {} coast", c)
    } else if river >= 1 {
        format!("by a river in the {}", c)
    } else if above > 1400.0 {
        format!("in the {} mountains", c)
    } else if above > 600.0 {
        format!("in the {} hills", c)
    } else if tall {
        format!("in the {} woods", c)
    } else {
        format!("on the {} plains", c)
    }
}

fn push(wd: &mut World, hour: u64, x: f32, y: f32, kind: Kind, key: u32, a: u32, b: u32, body: String) {
    let ch = &mut wd.animals.chron;
    let first = !ch.seen.contains(&key);
    if first {
        ch.seen.push(key);
    }
    let text = format!("{}: {}{}", when(hour), body, if first { " The first in this world." } else { "" });
    let e = Event { hour, x, y, kind, a, b, first, text };
    ch.total += 1;
    if first {
        ch.firsts.push(e.clone());
    }
    ch.events.push_back(e);
    while ch.events.len() > KEEP {
        ch.events.pop_front();
    }
}

fn lookup<'a>(wd: &'a World, id: u32) -> Option<&'a Creature> {
    match wd.animals.list.binary_search_by_key(&id, |c| c.id) {
        Ok(k) => Some(&wd.animals.list[k]),
        Err(_) => wd.animals.dead.iter().rev().find(|c| c.id == id),
    }
}

/// The starting stocks have arrived.
pub fn founded(wd: &mut World) {
    let mut by = [(0u32, 0.0f32, 0.0f32); 2];
    for c in wd.animals.list.iter() {
        let s = stock_of(&c.g);
        by[s].0 += 1;
        by[s].1 += c.x;
        by[s].2 += c.y;
        let e = wd.animals.chron.lines.entry(c.line).or_insert((0, 0, 0));
        e.0 += 1;
        e.1 = e.1.max(e.0);
    }
    for s in 0..2 {
        if by[s].0 == 0 {
            continue;
        }
        let (x, y) = (by[s].1 / by[s].0 as f32, by[s].2 / by[s].0 as f32);
        let body = format!("{} {}s came to the land, most of them {}.", by[s].0, stock_word(s), place(wd, x, y));
        push(wd, 0, x, y, Kind::Arrived, 1000 + s as u32, 0, 0, body);
    }
    daily(wd);
}

/// Keep records of the dead, and note lines that have died out.
pub fn bury(wd: &mut World, dead: Vec<Creature>) {
    for c in dead {
        let line = c.line;
        let gone = {
            let e = wd.animals.chron.lines.entry(line).or_insert((1, 1, 0));
            e.0 = e.0.saturating_sub(1);
            e.0 == 0 && e.1 >= 5
        };
        if gone {
            let fname = name(line);
            let years = wd.animals.hour / (24 * 360);
            let (x, y) = (c.x, c.y);
            let body = format!("The line of {}, a founding {}, died out when {} died{}; it lasted {} years.", fname, stock_word(stock_of(&c.g)), name(c.id), if c.id == line { "" } else { "" }, years);
            push(wd, wd.animals.hour, x, y, Kind::LineGone, 900, line, c.id, body);
        }
        wd.animals.dead.push(c);
    }
    let n = wd.animals.dead.len();
    if n > 4000 {
        wd.animals.dead.drain(0..n - 3000);
    }
}

/// Turn the hour's facts into events; once a day, look at counts, places and the oldest.
pub fn after_hour(wd: &mut World) {
    let facts = std::mem::take(&mut wd.animals.facts);
    for (hour, f, x, y) in facts {
        let pl = place(wd, x, y);
        match f {
            Fact::Born { id, mother } => {
                if let Some(c) = lookup(wd, id) {
                    let line = c.line;
                    let body = format!("{}, a {}, was born to {} {}.", name(id), stock_word(stock_of(&c.g)), name(mother), pl);
                    let e = wd.animals.chron.lines.entry(line).or_insert((0, 0, hour));
                    e.0 += 1;
                    e.1 = e.1.max(e.0);
                    push(wd, hour, x, y, Kind::Born, 1, id, mother, body);
                }
            }
            Fact::Weaned { id } => {
                if let Some(c) = lookup(wd, id) {
                    let body = format!("{}, a young {}, was weaned {}.", name(id), stock_word(stock_of(&c.g)), pl);
                    push(wd, hour, x, y, Kind::Weaned, 2, id, 0, body);
                }
            }
            Fact::Kill { hunter, prey } => {
                let (Some(h), Some(p)) = (lookup(wd, hunter), lookup(wd, prey)) else { continue };
                if h.kills == 1 {
                    let body = format!("{}, made a first kill {}: {}.", who(wd, h), pl, who(wd, p));
                    push(wd, hour, x, y, Kind::FirstKill, 3, hunter, prey, body);
                }
            }
            Fact::GaveBirth { mother, n } => {
                if let Some(c) = lookup(wd, mother) {
                    let body = format!("{}, gave birth to {} {}{}.", who(wd, c), if n == 1 { "one young".to_string() } else { format!("{} young", n) }, pl, if c.litters == 1 { ", her first" } else { "" });
                    push(wd, hour, x, y, Kind::GaveBirth, 4, mother, 0, body);
                }
            }
            Fact::Died { id, cause, by } => {
                let Some(c) = lookup(wd, id) else { continue };
                let how = match cause {
                    Cause::Hunger => "died of hunger".to_string(),
                    Cause::Thirst => "died of thirst".to_string(),
                    Cause::Cold => "died of cold".to_string(),
                    Cause::Heat => "died of heat".to_string(),
                    Cause::Age => "died of old age".to_string(),
                    Cause::Wounds => if by != 0 { format!("died of wounds from {}", name(by)) } else { "died of wounds".to_string() },
                    Cause::Killed => format!("was killed by {}", name(by)),
                };
                let age = c.age_hours(hour) as f32 / (24.0 * 360.0);
                let body = format!("{}, {} {}{}.", who(wd, c), how, pl, if age >= 1.0 { format!(", aged {:.0}", age) } else { String::new() });
                push(wd, hour, x, y, Kind::Died, 10 + cause as u32, id, by, body);
            }
        }
    }
    if wd.animals.hour % 24 == 0 {
        daily(wd);
    }
}

const MARK0: f32 = 25.0;

fn daily(wd: &mut World) {
    let hour = wd.animals.hour;
    let mut n = [0u32; 2];
    let mut area = [[0u32; crate::engine::NA]; 2];
    let mut ax = [[0.0f32; crate::engine::NA]; 2];
    let mut ay = [[0.0f32; crate::engine::NA]; 2];
    let mut oldest: Option<(u64, u32, f32, f32)> = None;
    for c in wd.animals.list.iter().filter(|c| c.alive) {
        let s = stock_of(&c.g);
        n[s] += 1;
        let a = wd.book.area_of[animals::cell_of(wd, c.x, c.y)] as usize;
        area[s][a] += 1;
        ax[s][a] += c.x;
        ay[s][a] += c.y;
        let age = c.age_hours(hour);
        if oldest.map_or(true, |o| age > o.0) {
            oldest = Some((age, c.id, c.x, c.y));
        }
    }
    for s in 0..2 {
        // marks: 25, 50, 100, 200 ... crossed upward for the first time, or fallen below
        let mut m = -1i32;
        while (n[s] as f32) >= MARK0 * (1u64 << (m + 1)) as f32 {
            m += 1;
        }
        let ch = &mut wd.animals.chron;
        if hour > 0 && m > ch.mark_max[s] {
            ch.mark_max[s] = m;
            ch.mark_now[s] = m;
            let v = (MARK0 * (1u32 << m) as f32) as u32;
            let body = format!("{}s passed {} for the first time ({} alive).", cap(stock_word(s)), v, n[s]);
            push(wd, hour, 0.0, 0.0, Kind::High, 20 + s as u32, 0, 0, body);
        } else if hour == 0 {
            ch.mark_max[s] = m;
            ch.mark_now[s] = m;
        } else if (n[s] as f32) < 0.9 * MARK0 * (1u64 << ch.mark_now[s].max(0)) as f32 && ch.mark_now[s] >= 0 {
            let v = (MARK0 * (1u32 << ch.mark_now[s]) as f32) as u32;
            ch.mark_now[s] -= 1;
            let body = if n[s] == 0 { format!("The last {} is gone.", stock_word(s)) } else { format!("{}s fell below {} ({} alive).", cap(stock_word(s)), v, n[s]) };
            push(wd, hour, 0.0, 0.0, Kind::Low, 22 + s as u32, 0, 0, body);
        } else if n[s] as f32 >= MARK0 * (1u64 << (ch.mark_now[s] + 1).max(0)) as f32 {
            ch.mark_now[s] = m;
        }
        // groups reaching a part of the map their kind has never been in, or has left
        for a in 0..crate::engine::NA {
            let here = area[s][a] >= 3;
            let bit = 1u64 << a;
            let (was, ever) = (wd.animals.chron.was[s] & bit != 0, wd.animals.chron.ever[s] & bit != 0);
            if here && !was && hour > 0 {
                let (x, y) = (ax[s][a] / area[s][a] as f32, ay[s][a] / area[s][a] as f32);
                let body = format!("A group of {} {}s {} {}.", area[s][a], stock_word(s), if ever { "came back to the land" } else { "reached new land" }, place(wd, x, y));
                push(wd, hour, x, y, Kind::Crossing, 30 + s as u32, 0, 0, body);
            }
            if area[s][a] > 0 {
                wd.animals.chron.ever[s] |= bit;
            }
            if here {
                wd.animals.chron.was[s] |= bit;
            } else if area[s][a] == 0 {
                wd.animals.chron.was[s] &= !bit;
            }
        }
    }
    // the oldest alive, noted when it changes, at most once a month
    if hour % (24 * 30) == 0 {
        if let Some((age, id, x, y)) = oldest {
            if id != wd.animals.chron.oldest && hour > 0 {
                wd.animals.chron.oldest = id;
                if let Some(c) = lookup(wd, id) {
                    let body = format!("{}, is now the oldest alive, at {:.0} years.", who(wd, c), age as f32 / (24.0 * 360.0));
                    push(wd, hour, x, y, Kind::Oldest, 40, id, 0, body);
                }
            } else if hour == 0 {
                wd.animals.chron.oldest = id;
            }
        }
    }
}

fn cap(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

/// Every event kept, oldest first: the firsts that have dropped off the recent list, then the recent list.
pub fn all(wd: &World) -> Vec<&Event> {
    let ch = &wd.animals.chron;
    let start = ch.events.front().map(|e| e.hour).unwrap_or(u64::MAX);
    let mut v: Vec<&Event> = ch.firsts.iter().filter(|e| e.hour < start || !ch.events.iter().any(|q| q.hour == e.hour && q.text == e.text)).collect();
    v.extend(ch.events.iter());
    v.sort_by_key(|e| e.hour);
    v
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// One event as JSON; the place is in cells (x across, y down), -1 where it has none.
pub fn event_json(e: &Event, cell_m: f32) -> String {
    let (x, y) = if e.x == 0.0 && e.y == 0.0 { (-1.0, -1.0) } else { (e.x / cell_m, e.y / cell_m) };
    format!(
        "{{\"hour\":{},\"x\":{:.2},\"y\":{:.2},\"kind\":{},\"a\":{},\"b\":{},\"first\":{},\"text\":\"{}\"}}",
        e.hour, x, y, e.kind as u8, e.a, e.b, e.first, esc(&e.text)
    )
}

/// The chronicle as JSON, newest first, at most `max` events.
pub fn export(wd: &World, max: usize) -> String {
    let v = all(wd);
    let items: Vec<String> = v.iter().rev().take(max).map(|e| event_json(e, wd.cell_m)).collect();
    format!("[{}]", items.join(","))
}

// ---- the card of one creature ----

/// What it is doing and the need behind it, in plain words: "heading to water: very thirsty".
pub fn doing(wd: &World, c: &Creature) -> String {
    use animals::{Act, Need};
    if !c.alive {
        return "dead".to_string();
    }
    let still = c.x == c.px && c.y == c.py;
    let night = animals::light_at(wd.animals.hour.saturating_sub(1)) < 0.5;
    let act = match c.act {
        Act::Rest => if c.tired > 0.4 || night { "sleeping" } else { "resting" },
        Act::Drink => if still { "drinking" } else { "heading to water" },
        Act::Graze => if still { "grazing" } else { "moving to better grazing" },
        Act::Scavenge => if still { "eating a carcass" } else { "heading to a carcass" },
        Act::Hunt => "hunting",
        Act::Flee => "running from danger",
        Act::Mate => "looking for a mate",
        Act::Herd => "keeping up with others like it",
        Act::Kin => if c.weaned { "going back to its mother" } else { "following its mother" },
        Act::Wander => "wandering",
    };
    let v = c.need_v;
    let how = if v < 0.45 { "a little " } else if v > 1.5 { "very " } else { "" };
    let need = match c.need {
        Need::Tired => format!("{}tired", how),
        Need::Thirst => format!("{}thirsty", how),
        Need::Hunger => format!("{}hungry", how),
        Need::Fear => format!("{}afraid", how),
        Need::Breed => "ready to breed".to_string(),
        Need::Company => "too far from the others".to_string(),
        Need::Kin => "too far from its mother".to_string(),
        Need::Restless => "nothing pressing".to_string(),
        Need::Night => if c.g[animals::G_NIGHT] > 0.5 { "it rests by day".to_string() } else { "it rests by night".to_string() },
    };
    format!("{}: {}", act, need)
}

fn kin_json(wd: &World, id: u32) -> String {
    if id == 0 {
        return "null".to_string();
    }
    let alive = animals::find(wd, id).is_some();
    format!("{{\"id\":{},\"name\":\"{}\",\"alive\":{}}}", id, name(id), alive)
}

/// The nearest living kin of a creature: its young, then its parents, then its mother's other
/// young, then anyone of its mother's line; nearest first within each.
pub fn nearest_kin(wd: &World, c: &Creature) -> Option<u32> {
    let mut best: Option<(u32, f32)> = None;
    for o in wd.animals.list.iter().filter(|o| o.alive && o.id != c.id) {
        let rank = if o.mother == c.id || o.father == c.id {
            0.0
        } else if o.id == c.mother || o.id == c.father {
            1.0
        } else if c.mother != 0 && o.mother == c.mother {
            2.0
        } else if o.line == c.line {
            3.0
        } else {
            continue;
        };
        let d = rank * 1e9 + (o.x - c.x).abs() + (o.y - c.y).abs();
        if best.map_or(true, |b| d < b.1) {
            best = Some((o.id, d));
        }
    }
    best.map(|b| b.0)
}

/// Everything the page shows on a creature's card, as JSON.
pub fn card(wd: &World, id: u32) -> String {
    let Some(c) = lookup(wd, id) else { return "{}".to_string() };
    let now = wd.animals.hour;
    let age = c.age_hours(now) as f32 / (24.0 * 360.0);
    let young: Vec<String> = wd.animals.list.iter().filter(|o| o.alive && (o.mother == id || o.father == id)).map(|o| kin_json(wd, o.id)).collect();
    let evs: Vec<String> = all(wd).into_iter().filter(|e| e.a == id || e.b == id).map(|e| event_json(e, wd.cell_m)).collect();
    let death = if c.alive {
        "null".to_string()
    } else {
        all(wd).into_iter().rev().find(|e| e.kind == Kind::Died && e.a == id).map(|e| format!("\"{}\"", esc(e.text.split_once(": ").map(|p| p.1).unwrap_or(&e.text)))).unwrap_or("\"It died.\"".to_string())
    };
    let kin = if c.alive { "null".to_string() } else { nearest_kin(wd, c).map(|k| kin_json(wd, k)).unwrap_or("null".to_string()) };
    let genes: Vec<String> = c.g.iter().map(|v| format!("{:.3}", v)).collect();
    format!(
        "{{\"id\":{},\"name\":\"{}\",\"alive\":{},\"stock\":\"{}\",\"stage\":\"{}\",\"age\":{:.2},\"sex\":\"{}\",\"mass\":{:.1},\"adult\":{:.1},\"doing\":\"{}\",\"x\":{:.2},\"y\":{:.2},\"energy\":{:.2},\"water\":{:.2},\"tired\":{:.2},\"pregnant\":{},\"kills\":{},\"litters\":{},\"mother\":{},\"father\":{},\"young\":[{}],\"events\":[{}],\"death\":{},\"kin\":{},\"genes\":[{}]}}",
        id,
        name(id),
        c.alive,
        stock_word(stock_of(&c.g)),
        stage(wd, c),
        age,
        if c.sex == 0 { "female" } else { "male" },
        c.mass,
        c.g[G_MASS],
        esc(&doing(wd, c)),
        c.x / wd.cell_m,
        c.y / wd.cell_m,
        (c.energy / (wd.set.fat_store * c.mass)).clamp(0.0, 1.0),
        (c.water / (wd.set.water_store * c.mass) as f64).clamp(0.0, 1.0),
        c.tired.min(1.0),
        c.preg > 0,
        c.kills,
        c.litters,
        kin_json(wd, c.mother),
        kin_json(wd, c.father),
        young.join(","),
        evs.join(","),
        death,
        kin,
        genes.join(",")
    )
}
