//! The replay command: run silently to a day, then record every tick into one JSON file.
//! Reads the world after each tick; changes nothing in it.

use crate::mind::{act, gaps, Target};
use crate::things::Place;
use crate::world::*;

fn esc(s: &str) -> String {
    let mut o = String::from("\"");
    for ch in s.chars() {
        match ch {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

/// SPEC GAP 1: things hidden (inside or under something) are listed in things0 with state 3, so that later events
/// about them refer to a known id.
/// SPEC GAP 2: a thing hanging on a plant is state 1 when attached and not fixed; fixed plants and logs are 0.
fn state_of(t: &crate::things::Thing) -> Option<u8> {
    match t.place {
        Place::Gone => None,
        Place::Held(..) => Some(2),
        Place::Inside(_) | Place::Under(_) => Some(3),
        Place::Ground => Some(if t.attached && !t.fixed { 1 } else { 0 }),
    }
}

#[derive(Clone, PartialEq)]
struct Snap {
    label: &'static str,
    x: i32,
    y: i32,
    st: u8,
}

fn snap(w: &World) -> Vec<Option<Snap>> {
    w.things.iter().map(|t| state_of(t).map(|st| Snap { label: t.label, x: t.x, y: t.y, st })).collect()
}

fn r100(v: f64) -> i64 {
    (v * 100.0).round() as i64
}

pub fn replay(seed: u64, table_b: bool, settings: Settings, from_day: i64, days: i64, out: &str) {
    let mut w = World::new(seed, table_b, settings);
    for _ in 0..((from_day - 1).max(0) * DAY) {
        w.tick();
    }
    let ticks = days * DAY;
    let n = w.creatures.len();
    let mut prev = snap(&w);
    let mut things0 = String::from("[");
    let mut n0 = 0;
    for (i, s) in prev.iter().enumerate() {
        if let Some(s) = s {
            if n0 > 0 {
                things0.push(',');
            }
            n0 += 1;
            things0.push_str(&format!("[{},{},{},{},{}]", i, esc(s.label), s.x, s.y, s.st));
        }
    }
    things0.push(']');
    let mut events: Vec<String> = vec![];
    let mut frames: Vec<Vec<String>> = vec![vec![]; n];
    let mut deaths: Vec<String> = vec![];
    let mut diary: Vec<String> = vec![];
    let mut was_alive: Vec<bool> = w.creatures.iter().map(|c| c.alive).collect();
    for t in 0..ticks {
        let dl = w.diary.lines.len();
        w.tick();
        // diary lines written this tick
        for l in w.diary.lines[dl..].iter() {
            // "day D HH:MM, creature N, at X,Y: text"
            let (head, text) = match l.split_once(": ") {
                Some(p) => p,
                None => ("", l.as_str()),
            };
            let cn = head.split("creature ").nth(1).and_then(|r| r.split(',').next()).unwrap_or("");
            // SPEC GAP 3: the "creature N: " prefix is added to every line, as the diary's own stamp always names a creature.
            let full = if cn.is_empty() { text.to_string() } else { format!("creature {}: {}", cn, text) };
            diary.push(format!("[{},{}]", t, esc(&full)));
        }
        // things
        let now = snap(&w);
        for i in 0..now.len() {
            let before = if i < prev.len() { prev[i].as_ref() } else { None };
            match (before, now[i].as_ref()) {
                (None, None) => {}
                (None, Some(s)) => events.push(format!("[{},\"add\",{},{},{},{},{}]", t, i, esc(s.label), s.x, s.y, s.st)),
                (Some(_), None) => events.push(format!("[{},\"del\",{}]", t, i)),
                (Some(b), Some(s)) => {
                    if b.label != s.label {
                        events.push(format!("[{},\"del\",{}]", t, i));
                        events.push(format!("[{},\"add\",{},{},{},{},{}]", t, i, esc(s.label), s.x, s.y, s.st));
                    } else {
                        if b.x != s.x || b.y != s.y {
                            events.push(format!("[{},\"mov\",{},{},{}]", t, i, s.x, s.y));
                        }
                        if b.st != s.st {
                            events.push(format!("[{},\"st\",{},{}]", t, i, s.st));
                        }
                    }
                }
            }
        }
        prev = now;
        // creatures
        for ci in 0..n {
            let c = &w.creatures[ci];
            if was_alive[ci] && !c.alive {
                deaths.push(format!("[{},{},{}]", t, ci + 1, esc(c.death.map_or("", |d| d.1))));
            }
            was_alive[ci] = c.alive;
            let g = gaps(&w, ci);
            let held = c.held.iter().flatten().next().map_or(-1i64, |&h| h as i64);
            let (a, part, tgt) = if !c.alive {
                (-1i64, -1i64, -1i64)
            } else if let Some(pd) = c.pending.as_ref() {
                let o = pd.opt;
                let tg = match o.target {
                    Target::Thing(id) => id as i64,
                    Target::Water(..) => -2,
                    Target::Block(..) => -3,
                    Target::Creature(_) => -4,
                    Target::None => -1,
                };
                (o.act as i64, if o.part == 255 { -1 } else { o.part as i64 }, tg)
            } else {
                // SPEC GAP 4: a living creature with no act pending at the end of a tick should not occur; shown as -1.
                (-1, -1, -1)
            };
            frames[ci].push(format!(
                "[{},{},{},{},{},{},{},{},{},{},{},{}]",
                c.x, c.y, a, part, tgt, r100(g[0]), r100(g[1]), r100(g[2]), r100(g[3]), r100(g[4]), held, r100(g[5])
            ));
        }
    }
    let terrain: Vec<String> = (0..w.gh)
        .map(|y| {
            let row: String = (0..w.gw)
                .map(|x| match w.terr(x, y) {
                    0 => match w.tcover[(y * w.gw + x) as usize] {
                        TERRAIN_OVERHANG => 'o',
                        TERRAIN_THICKET => 't',
                        _ => '.',
                    },
                    1 => '~',
                    _ => '#',
                })
                .collect();
            esc(&row)
        })
        .collect();
    let parts: Vec<String> = w.creatures[0].parts.iter().map(|p| esc(p.name)).collect();
    let acts: Vec<String> = (0..=9u8).map(|a| esc(act::name(a))).collect();
    let mut s = String::new();
    s.push_str(&format!(
        "{{\"meta\":{{\"seed\":{},\"table\":\"{}\",\"fromDay\":{},\"days\":{},\"ticks\":{},\"w\":{},\"h\":{},\"creatures\":{},\"watchTrust\":{},\"world\":\"{}\",\"yearDays\":{}}},",
        seed, if table_b { "B" } else { "A" }, from_day, days, ticks, w.gw, w.gh, n, settings.watch_trust, if settings.big { "big" } else { "small" }, if settings.big { YEAR } else { 0 }
    ));
    s.push_str(&format!("\"terrain\":[{}],", terrain.join(",")));
    s.push_str(&format!("\"parts\":[{}],", parts.join(",")));
    s.push_str(&format!("\"acts\":[{}],", acts.join(",")));
    s.push_str(&format!("\"things0\":{},", things0));
    s.push_str(&format!("\"events\":[{}],", events.join(",")));
    let cs: Vec<String> = (0..n).map(|ci| format!("{{\"id\":{},\"f\":[{}]}}", ci + 1, frames[ci].join(","))).collect();
    s.push_str(&format!("\"creatures\":[{}],", cs.join(",")));
    s.push_str(&format!("\"deaths\":[{}],", deaths.join(",")));
    s.push_str(&format!("\"diary\":[{}]}}", diary.join(",")));
    if let Some(dir) = std::path::Path::new(out).parent() {
        if !dir.as_os_str().is_empty() {
            std::fs::create_dir_all(dir).expect("out dir");
        }
    }
    std::fs::write(out, s.as_bytes()).expect("write");
    println!("things0 {} events {} diary {} deaths {}", n0, events.len(), diary.len(), deaths.len());
}
