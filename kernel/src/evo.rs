//! Section 12 items 4 and 5: the rule-defined first ancestor, the light-feeder search from it, and
//! the mover search from the light-feeder in a living dish. Both by the game's own copying errors
//! under selection (young made, then readiness to breed, then energy gained per weight).

use crate::chem::*;
use crate::recipe::*;
use crate::rng::{p, Draw};
use crate::seed::Trial;
use crate::settings::Settings;
use crate::world::*;

/// 12.4: one small round part with equal shares of every tissue; one Take-up helper for each
/// living element, aimed at the commonest field compound holding it; default head.
/// SPEC GAP 74: "small round" = a 1 cm cube; helper amount = a_half (half effect); the default
/// head is: breed at half the store, one young of the part's own weight, not fed, alone; every
/// need comfortable at 0.2 with weight 1; learning rate 0.2, curiosity 0.01, no look-ahead,
/// trust in watching 0.5, no mate preference. Two elements served by one compound get one helper.
pub fn ancestor(ch: &Chem, s: &Settings) -> Recipe {
    let side = 0.01;
    let mass = side * side * side * ch.living_bulk.density;
    let mut d = Draw::new(0, 0, 0, p::SEED * 101);
    let pm = new_mark(&mut d);
    let mut genes = vec![Gene {
        mark: pm,
        ins: Ins::Part { parent: 0, mirror: false, len: side, wid: side, thick: side, edge: 0.0, joint: 0.5, tissue: [1.0 / NT as f64; NT], incl_share: 0.0, start: 0.0, rate: 0.05 },
    }];
    let mut done: Vec<usize> = vec![];
    for e in 0..ch.ne {
        if ch.living[e] == 0 {
            continue;
        }
        let best = (0..ch.nc).filter(|&c| ch.comp[c].count[e] > 0 && ch.comp[c].start > 0.0).max_by(|&a, &b| ch.comp[a].start.partial_cmp(&ch.comp[b].start).unwrap().then(b.cmp(&a)));
        if let Some(c) = best {
            if !done.contains(&c) {
                done.push(c);
                genes.push(Gene { mark: new_mark(&mut d), ins: Ins::Helper { kind: H_TAKE, target: c as u16, amount: s.helper_half, part: 0 } });
            }
        }
    }
    let head = Head {
        brood: Brood { level: 0.5, young_kg: mass, number: 1, feed_h: 0.0, mate: false },
        needs: [(0.2, 1.0); NNEED],
        habit: Habit { lr: 0.2, curiosity: 0.01, budget: 0, trust: 0.5, mate: 0 },
    };
    Recipe { head, genes }
}

pub struct EvoOut {
    pub found: Option<Recipe>,
    pub samples: u64,
    pub rounds: usize,
    pub secs: f64,
    pub last_causes: [usize; 10],
    pub road: Vec<String>,
    pub best_last: Option<Recipe>,
    pub found_trial: Option<Trial>,
    pub best_last_trial: Option<Trial>,
}

/// SPEC GAP 67: a workable light-feeder is alive after the trial, has made young, and took more
/// than half of its energy from light.
pub fn workable_lf(t: &Trial) -> bool {
    t.alive && t.kids > 0 && t.light > 0.5 * (t.light + t.food)
}

/// 12.5: a line with mover tissue that gains more than half its energy from breaking down
/// tissue it took in (and is alive and has made young after the trial).
pub fn workable_mover(t: &Trial) -> bool {
    t.alive && t.kids > 0 && t.mover_tissue && t.tissue > 0.5 * (t.light + t.food)
}

/// 13.3: a ground-feeder is alive, has made young and takes more than half its energy from
/// reactions it runs on field compounds.
pub fn workable_ground(t: &Trial) -> bool {
    t.alive && t.kids > 0 && t.run > 0.5 * (t.light + t.food)
}

pub fn workable_life(t: &Trial) -> bool {
    workable_lf(t) || workable_ground(t)
}

pub fn rank(t: &Trial) -> f64 {
    1e12 * t.kids as f64 + 1e9 * t.ready + (t.light + t.food) / t.mass0.max(1e-9) * (0.5 + 0.5 * t.alive as u8 as f64)
}

fn diff(a: &Recipe, b: &Recipe, ch: &Chem) -> Vec<String> {
    let mut out = vec![];
    for g in &b.genes {
        match a.genes.iter().find(|x| x.mark == g.mark) {
            None => out.push(format!("+ {}", describe(&Recipe { head: b.head.clone(), genes: vec![g.clone()] }, ch).lines().last().unwrap_or("").trim().to_string())),
            Some(x) if x.ins != g.ins => out.push(format!("~ {}", describe(&Recipe { head: b.head.clone(), genes: vec![g.clone()] }, ch).lines().last().unwrap_or("").trim().to_string())),
            _ => {}
        }
    }
    for g in &a.genes {
        if !b.genes.iter().any(|x| x.mark == g.mark) {
            out.push(format!("- {}", describe(&Recipe { head: a.head.clone(), genes: vec![g.clone()] }, ch).lines().last().unwrap_or("").trim().to_string()));
        }
    }
    if a.head != b.head {
        out.push("~ head".into());
    }
    out
}

/// Population 60, best 12 kept, up to `rounds` rounds or `limit_secs` seconds.
pub fn evolve_from(code: u64, s: &Settings, ch: &Chem, start: &Recipe, salt: u64, rounds: usize, limit_secs: u64, mut trial: impl FnMut(&Recipe, u64) -> Trial, workable: impl Fn(&Trial) -> bool) -> EvoOut {
    let pop = 60;
    let keep = 12;
    let t0 = std::time::Instant::now();
    // history of (recipe, parent index in the previous round)
    let mut hist: Vec<Vec<(Recipe, usize)>> = vec![];
    let mut popv: Vec<(Recipe, usize)> = vec![(start.clone(), 0)];
    let mut k = 0u64;
    while popv.len() < pop {
        let mut d = Draw::new(code, salt + k, 0, p::COPY);
        let (c, _) = copy_with_errors(start, &mut d, ch, s);
        popv.push((c, 0));
        k += 1;
    }
    let mut out = EvoOut { found: None, samples: 0, rounds: 0, secs: 0.0, last_causes: [0; 10], road: vec![], best_last: None, found_trial: None, best_last_trial: None };
    for round in 0..rounds {
        if t0.elapsed().as_secs() > limit_secs {
            break;
        }
        out.rounds = round + 1;
        let mut scored: Vec<(f64, usize, Trial)> = Vec::new();
        let mut hit: Option<usize> = None;
        for (i, (r, _)) in popv.iter().enumerate() {
            let t = trial(r, salt + (round * 1000 + i) as u64);
            out.samples += 1;
            if workable(&t) {
                hit = Some(i);
                out.found_trial = Some(t.clone());
                break;
            }
            scored.push((rank(&t), i, t));
        }
        // the road is kept only for searches that report it (memory: a long search otherwise
        // holds every recipe of every round)
        if std::env::var("KROAD").is_ok() {
            hist.push(popv.clone());
        }
        if let Some(i) = hit {
            out.found = Some(popv[i].0.clone());
            // the road: walk back through parents and list the changes per round
            if hist.len() != round + 1 {
                hist.clear();
            }
            let mut path = vec![(round, i)];
            let (mut rr, mut ii) = (round, i);
            while rr > 0 && !hist.is_empty() {
                ii = hist[rr][ii].1;
                rr -= 1;
                path.push((rr, ii));
            }
            path.reverse();
            let mut prev = start.clone();
            for (rr, ii) in path {
                if hist.is_empty() {
                    break;
                }
                let cur = &hist[rr][ii].0;
                let dd = diff(&prev, cur, ch);
                if !dd.is_empty() {
                    out.road.push(format!("round {}: {}", rr, dd.join("; ")));
                }
                prev = cur.clone();
            }
            break;
        }
        scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap().then(a.1.cmp(&b.1)));
        out.last_causes = [0; 10];
        for x in scored.iter() {
            out.last_causes[x.2.cause.min(9)] += 1;
        }
        let parents: Vec<usize> = scored.iter().take(keep).map(|x| x.1).collect();
        out.best_last = Some(popv[parents[0]].0.clone());
        out.best_last_trial = Some(scored[0].2.clone());
        let mut next: Vec<(Recipe, usize)> = parents.iter().map(|&pi| (popv[pi].0.clone(), pi)).collect();
        let mut k = 0u64;
        while next.len() < pop {
            let pi = parents[(k as usize) % parents.len()];
            let mut d = Draw::new(code, salt + 2_000_000 + round as u64 * 1000 + k, 0, p::COPY);
            let (c, _) = copy_with_errors(&popv[pi].0, &mut d, ch, s);
            next.push((if c.genes.is_empty() { popv[pi].0.clone() } else { c }, pi));
            k += 1;
        }
        popv = next;
    }
    out.secs = t0.elapsed().as_secs_f64();
    out
}

/// SPEC GAP 68: the "living dish" for mover trials is the 4x4-cell block of the filled dish with
/// the most living light-feeders, cut out with its field and things (the air box at its share).
pub fn window(big: &World) -> World {
    let n = big.f.n;
    let mut best = (0usize, 0usize, 0usize);
    for by in 0..n / 4 {
        for bx in 0..n / 4 {
            let mut c = 0;
            for t in &big.things {
                if t.gone || t.life.is_none() {
                    continue;
                }
                let cx = (t.x / crate::field::CELL_M) as usize;
                let cy = (t.y / crate::field::CELL_M) as usize;
                if cx / 4 == bx && cy / 4 == by {
                    c += 1;
                }
            }
            if c > best.2 {
                best = (bx, by, c);
            }
        }
    }
    let (bx, by) = (best.0, best.1);
    let mut w = World::new_sized(big.code, (*big.s).clone(), 4);
    let nc = big.ch.nc;
    let ne = big.ch.ne;
    for y in 0..4 {
        for x in 0..4 {
            let i = y * 4 + x;
            let j = (by * 4 + y) * n + bx * 4 + x;
            w.f.pond[i] = big.f.pond[j];
            for c in 0..nc {
                w.f.ground[i * nc + c] = big.f.ground[j * nc + c];
                w.f.liquid[i * nc + c] = big.f.liquid[j * nc + c];
            }
            for e in 0..ne {
                w.f.loose[i * ne + e] = big.f.loose[j * ne + e];
            }
            w.f.loose_e[i] = big.f.loose_e[j];
        }
    }
    for c in 0..nc {
        w.f.air[c] = big.f.air[c] * 16.0 / (n * n) as f64;
    }
    w.vent_cells.clear();
    for &vc in &big.vent_cells {
        let (vx, vy) = (vc % n, vc / n);
        if vx / 4 == bx && vy / 4 == by {
            w.vent_cells.push((vy - by * 4) * 4 + (vx - bx * 4));
        }
    }
    w.recipes = big.recipes.clone();
    w.free_recipes = big.free_recipes.clone();
    w.clusters = big.clusters.clone();
    w.cluster_first = big.cluster_first.clone();
    w.tick = big.tick;
    w.next_id = big.next_id;
    w.living = 0;
    let ox = (bx * 4) as f64 * crate::field::CELL_M;
    let oy = (by * 4) as f64 * crate::field::CELL_M;
    for t in &big.things {
        if t.gone || t.held_by != 0 {
            continue;
        }
        let cx = (t.x / crate::field::CELL_M) as usize;
        let cy = (t.y / crate::field::CELL_M) as usize;
        if cx / 4 == bx && cy / 4 == by {
            let mut c = t.clone();
            c.x -= ox;
            c.y -= oy;
            if let Some(l) = c.life.as_mut() {
                l.held = 0;
                l.young.clear();
                w.living += 1;
            }
            w.index.insert(c.id, w.things.len());
            w.things.push(c);
        }
    }
    w.books0 = w.books();
    w.light_in = 0.0;
    w.heat_out = 0.0;
    w
}
