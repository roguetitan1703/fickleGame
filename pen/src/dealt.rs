//! `dealt --seeds A..B --out FILE`: what world A deals per world (docs/LOG.md E19, E20), read from the world as set up
//! with sizes and the ground dealt and 6 animals; nothing is run. Per world: each kind's mass factor, the things of each
//! kind on the ground at the start (count, lowest and highest weight), the ponds' centres, the founders' pond and the
//! founders' farthest distance from its centre.

use crate::things::Place;
use crate::world::*;

pub fn command(rest: &[String]) -> Result<(), String> {
    let usage = "dealt --seeds A..B --out FILE";
    let (mut seeds, mut out) = (None, String::new());
    let mut i = 0;
    while i < rest.len() {
        let v = rest.get(i + 1).cloned().ok_or(format!("{} needs a value; {}", rest[i], usage))?;
        match rest[i].as_str() {
            "--seeds" => {
                let (a, b) = v.split_once("..").ok_or(format!("--seeds A..B, got {}", v))?;
                let a: u64 = a.parse().map_err(|_| format!("--seeds A..B, got {}", v))?;
                let b: u64 = b.parse().map_err(|_| format!("--seeds A..B, got {}", v))?;
                seeds = Some((a, b));
            }
            "--out" => out = v,
            f => return Err(format!("unknown flag {}; {}", f, usage)),
        }
        i += 2;
    }
    let (lo, hi) = seeds.ok_or(usage.to_string())?;
    if out.is_empty() || lo > hi {
        return Err(usage.to_string());
    }
    if crate::judge::touches_sealed(lo, hi) {
        return Err(format!("seeds {}..{} include the sealed worlds 101..130", lo, hi));
    }
    let mut s = format!("dealt: world A (decay on, food by rate, 6 animals) set up with sizes and the ground dealt, worlds {}..{}\n", lo, hi);
    for seed in lo..=hi {
        let mut st = crate::situations::settings_a_food(true, true);
        st.creatures = 6;
        st.sizes_dealt = true;
        st.ground_dealt = true;
        let w = World::new_with(seed, false, st, &[]);
        s.push_str(&format!("world {}:\n  kind factors:", seed));
        for (k, p) in w.protos.iter().enumerate() {
            s.push_str(&format!(" {} {:.3};", p.label, w.kind_factor(k)));
        }
        s.push('\n');
        s.push_str("  at the start, by kind (count, weight kg lowest-highest, length m lowest-highest):");
        for p in w.protos.iter() {
            let v: Vec<&crate::things::Thing> = w.things.iter().filter(|t| t.place != Place::Gone && t.label == p.label).collect();
            if v.is_empty() {
                continue;
            }
            let (mut wl, mut wh, mut ll, mut lh) = (f64::INFINITY, 0.0f64, f64::INFINITY, 0.0f64);
            for t in v.iter() {
                wl = wl.min(t.weight);
                wh = wh.max(t.weight);
                ll = ll.min(t.len);
                lh = lh.max(t.len);
            }
            s.push_str(&format!(" {} {} ({:.4}-{:.4}, {:.4}-{:.4});", p.label, v.len(), wl, wh, ll, lh));
        }
        s.push('\n');
        let (px, py) = w.ponds[w.founder_pond];
        let far = w.creatures.iter().map(|c| (((c.x - px) * (c.x - px) + (c.y - py) * (c.y - py)) as f64).sqrt()).fold(0.0, f64::max);
        let pl: Vec<String> = w.ponds.iter().map(|&(x, y)| format!("({}, {})", x, y)).collect();
        s.push_str(&format!("  ponds at {}; founders' pond {} at ({}, {}); founders' farthest from its centre {:.1} m\n", pl.join(" and "), w.founder_pond + 1, px, py, far));
    }
    if let Some(dir) = std::path::Path::new(&out).parent() {
        if !dir.as_os_str().is_empty() {
            std::fs::create_dir_all(dir).map_err(|e| format!("{}: {}", out, e))?;
        }
    }
    std::fs::write(&out, s.as_bytes()).map_err(|e| format!("{}: {}", out, e))?;
    Ok(())
}
