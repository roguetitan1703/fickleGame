//! Seed search (spec 8, 9): random recipes grown and tested for making a living. If that is
//! worse than 1 in 100,000, start from single-part things and grow them by the game's own copying
//! errors under selection.

use crate::chem::*;
use crate::recipe::*;
use crate::rng::{p, Draw};
use crate::settings::Settings;
use crate::world::*;

pub const TRIAL_DAYS: u64 = 30;
pub const START_KJ_PER_KG: f64 = 2000.0; // SPEC GAP 41: endowment of a tested thing

#[derive(Clone, Debug, Default)]
pub struct Trial {
    pub alive: bool,
    pub kids: u32,
    pub mass0: f64,
    pub mass1: f64,
    pub light: f64,
    pub food: f64,
    pub e0: f64,
    pub mover: bool,
    pub catcher: bool,
    pub fitness: f64,
    pub cause: usize,
    pub ready: f64,
}

pub fn random_recipe(d: &mut Draw, ch: &Chem, len: usize) -> Recipe {
    let mut r: Recipe = Vec::new();
    let mut marks: Vec<u32> = Vec::new();
    for _ in 0..len {
        let ins = random_ins(d, ch, marks.len().max(1), &marks);
        let m = new_mark(d);
        if matches!(ins, Ins::Part { .. }) {
            marks.push(m);
        }
        r.push(Gene { mark: m, ins });
    }
    r
}

fn young_kg(r: &Recipe) -> f64 {
    for g in r.iter().rev() {
        if let Ins::Brood { young_kg, .. } = g.ins {
            return young_kg.max(1e-4);
        }
    }
    0.005
}

/// Grow one recipe alone in a small sandbox (4x4 cells of the same world) for TRIAL_DAYS.
/// With `food`, lumps of dead living matter (tissue mix `food`) are scattered within 15 m.
pub fn trial(code: u64, s: &Settings, r: &Recipe, food: Option<[f64; NT]>, salt: u64) -> Trial {
    let mut w = World::new_sized(code, s.clone(), 4);
    let rid = w.add_recipe(r.clone());
    let plan = w.recipes[rid].as_ref().unwrap().1.clone();
    if plan.parts.is_empty() {
        return Trial::default();
    }
    // a land cell
    let n = w.f.n;
    let mut cell = 0;
    for c in 0..n * n {
        if !w.f.pond[(c + 5) % (n * n)] {
            cell = (c + 5) % (n * n);
            break;
        }
    }
    let x = ((cell % n) as f64 + 0.5) * 10.0;
    let y = ((cell / n) as f64 + 0.5) * 10.0;
    let yk = young_kg(r);
    let e0 = yk * START_KJ_PER_KG;
    let wat = match w.ch.liquid {
        Some(l) => s.water_cap * yk / w.ch.comp[l].kg_per_mol,
        None => 0.0,
    };
    let id = w.newborn(rid, x, y, yk, e0, wat, 0, 0, 0);
    // SPEC GAP 41: a tested newborn starts like a newborn in the dish: root tissue, energy, liquid,
    // and an empty pool (a first version gave it a pool for doubling; evolution then threw away
    // every helper and lived off that gift).
    if false {
        let j = w.get(id).unwrap();
        let ne = w.ch.ne;
        let mol = yk / w.ch.living_kg_per_mol;
        let living = w.ch.living.clone();
        let l = w.things[j].life.as_mut().unwrap();
        for e in 0..ne {
            l.pool[e] = mol * living[e] as f64;
        }
    }
    // the sandbox books must include what we just added: re-take them
    if let Some(mix) = food {
        let mut d = Draw::new(code, salt, 0, p::SEED * 7);
        for _ in 0..40 {
            let mut t = [0.0; NT];
            for k in 0..NT {
                t[k] = mix[k] * 0.002;
            }
            let fx = (x + d.range(-5.0, 5.0)).max(0.0).min(39.0);
            let fy = (y + d.range(-5.0, 5.0)).max(0.0).min(39.0);
            let th = w.lump(fx, fy, t, vec![], 0.0);
            w.add_thing(th);
        }
    }
    w.books0 = w.books();
    let j0 = w.get(id).unwrap();
    let mass0 = w.things[j0].life.as_ref().unwrap().pr.mass;
    let e0 = w.things[j0].life.as_ref().unwrap().e.min(w.things[j0].life.as_ref().unwrap().pr.ecap);
    let mut out = Trial { mass0, e0, ..Default::default() };
    let dbg = std::env::var("KDEBUG").is_ok();
    let snap = |w: &World, out: &mut Trial| -> bool {
        match w.get(id).and_then(|j| w.things[j].life.as_ref()) {
            Some(l) => {
                out.kids = l.kids;
                out.mass1 = l.pr.mass;
                out.light = l.gained - l.gained_food;
                out.food = l.gained_food;
                out.mover = out.mover || is_mover(&l.pr);
                out.catcher = out.catcher || l.pr.catcher_area > 0.0;
                // readiness to breed: store against level, and the scarcest element against need
                if let Some(b) = &l.plan.brood {
                    if !b.mate {
                        // store share times the mean over living elements of pool against need
                        let re = (l.e / (b.level * l.pr.ecap).max(1e-12)).min(1.0);
                        let need = b.number as f64 * b.young_kg / w.ch.living_kg_per_mol;
                        let (mut sum, mut k) = (0.0f64, 0.0f64);
                        for e in 0..w.ch.ne {
                            if w.ch.living[e] > 0 {
                                sum += (l.pool[e] / (need * w.ch.living[e] as f64).max(1e-12)).min(1.0);
                                k += 1.0;
                            }
                        }
                        out.ready = out.ready.max(re * sum / k.max(1.0));
                    }
                }
                true
            }
            None => false,
        }
    };
    for h in 0..TRIAL_DAYS * 24 {
        if dbg {
            if let Some(j) = w.get(id) {
                if let Some(l) = &w.things[j].life {
                    let lv = l.plan.brood.as_ref().map(|b| b.level).unwrap_or(9.0);
                    let need: Vec<String> = (0..w.ch.ne).filter(|&e| w.ch.living[e] > 0).map(|e| format!("{:.4}/{:.4}", l.pool[e], l.plan.brood.as_ref().map(|b| b.number as f64 * b.young_kg / w.ch.living_kg_per_mol * w.ch.living[e] as f64).unwrap_or(0.0))).collect();
                    println!("   breed: e/level {:.3}/{:.3} pool/need {:?}", l.e, lv * l.pr.ecap, need);
                    println!("h{} x {:.1} y {:.1} seen {} pic {}/{} gained {:.3} light-area {:.6} e {:.3}/{:.3} water {:.4}/{:.4} mass {:.5} tb {:.2} act {:?} pool {:?}", h, w.things[j].x, w.things[j].y, l.seen.len(), l.pic.entries.len(), l.pic.cap, l.gained, l.pr.catcher_area, l.e, l.pr.ecap, l.water, l.pr.wcap, l.pr.mass, l.tb, l.cur.as_ref().map(|c| c.act), l.pool.iter().map(|x| (x * 1000.0).round() / 1000.0).collect::<Vec<_>>());
                }
            }
        }
        if !snap(&w, &mut out) {
            break;
        }
        w.step();
    }
    out.alive = snap(&w, &mut out);
    if dbg {
        println!("deaths {:?}", w.ys.deaths);
    }
    out.fitness = out.light + out.food;
    out.cause = (0..9).max_by_key(|&k| w.ys.deaths[k]).filter(|&k| w.ys.deaths[k] > 0).unwrap_or(99);
    out
}

pub fn workable_lf(t: &Trial) -> bool {
    t.alive && t.catcher && !t.mover && t.kids > 0
}

pub fn workable_mover(t: &Trial) -> bool {
    t.alive && t.mover && t.food > t.e0 && t.kids > 0
}

pub struct Found {
    pub lf: Option<Recipe>,
    pub mover: Option<Recipe>,
    pub lf_samples: u64,
    pub mover_samples: u64,
    pub lf_random_rate: (u64, u64),
    pub mover_random_rate: (u64, u64),
    pub evolved_lf: bool,
    pub evolved_mover: bool,
}

pub fn default_food() -> [f64; NT] {
    let mut f = [0.0; NT];
    f[T_FRAME] = 0.3;
    f[T_CATCHER] = 0.3;
    f[T_LINING] = 0.2;
    f[T_STORE] = 0.2;
    f
}

/// Food for the mover test: the found light-feeder's tissue mix, else a default mix.
pub fn food_of(r: Option<&Recipe>, code: u64, s: &Settings) -> [f64; NT] {
    if let Some(r) = r {
        let ch = Chem::roll(code, s);
        let plan = expand(r, &ch, s);
        let mut f = [0.0; NT];
        let mut tot = 0.0;
        for pp in &plan.parts {
            let v = pp.len * pp.wid * pp.thick;
            for t in 0..NT {
                f[t] += v * pp.tissue[t];
            }
            tot += v;
        }
        if tot > 0.0 {
            for t in 0..NT {
                f[t] /= tot;
            }
            return f;
        }
    }
    default_food()
}

/// Search: `random_budget` random recipes per kind first; then evolution from single parts.
pub fn search(code: u64, s: &Settings, random_budget: u64, verbose: bool) -> Found {
    let ch = Chem::roll(code, s);
    let mut found = Found { lf: None, mover: None, lf_samples: 0, mover_samples: 0, lf_random_rate: (0, 0), mover_random_rate: (0, 0), evolved_lf: false, evolved_mover: false };
    // random recipes
    let mut lf_hits = 0;
    let mut mv_hits = 0;
    let mut first_lf: Option<Recipe> = None;
    let mut first_mv: Option<Recipe> = None;
    for k in 0..random_budget {
        let mut d = Draw::new(code, k, 0, p::SEED);
        let len = 1 + d.below(24);
        let r = random_recipe(&mut d, &ch, len);
        let pl = expand(&r, &ch, s);
        if pl.parts.is_empty() {
            continue;
        }
        let has_catch = pl.parts.iter().any(|p| p.tissue[T_CATCHER] > 0.0);
        let has_mover = pl.parts.iter().any(|p| p.tissue[T_MOVER] > 0.0);
        if has_catch {
            let t = trial(code, s, &r, None, k);
            if workable_lf(&t) {
                lf_hits += 1;
                if first_lf.is_none() {
                    first_lf = Some(r.clone());
                }
            }
        }
        if has_mover {
            let t = trial(code, s, &r, Some(default_food()), k);
            if workable_mover(&t) {
                mv_hits += 1;
                if first_mv.is_none() {
                    first_mv = Some(r.clone());
                }
            }
        }
    }
    found.lf_random_rate = (lf_hits, random_budget);
    found.mover_random_rate = (mv_hits, random_budget);
    if verbose {
        println!("  random recipes: {} workable light-feeders, {} workable movers in {} samples", lf_hits, mv_hits, random_budget);
    }
    found.lf_samples = random_budget;
    found.mover_samples = random_budget;
    found.lf = first_lf;
    found.mover = first_mv;
    if found.lf.is_none() {
        let (r, n) = evolve(code, s, &ch, false, None, verbose);
        found.lf_samples += n;
        found.lf = r;
        found.evolved_lf = true;
    }
    if found.mover.is_none() {
        let food = food_of(found.lf.as_ref(), code, s);
        let (r, n) = evolve(code, s, &ch, true, Some(food), verbose);
        found.mover_samples += n;
        found.mover = r;
        found.evolved_mover = true;
    }
    found
}

/// Single-part things grown by the game's own copying errors under selection.
/// SPEC GAP 42: population 60, best 12 kept, 400 rounds at most.
pub fn evolve(code: u64, s: &Settings, ch: &Chem, mover: bool, food: Option<[f64; NT]>, verbose: bool) -> (Option<Recipe>, u64) {
    let pop = 60;
    let keep = 12;
    let rounds = 400;
    let mut samples = 0u64;
    let mut popv: Vec<Recipe> = Vec::new();
    for k in 0..pop {
        let mut d = Draw::new(code, 1_000_000 + k as u64 + if mover { 500_000 } else { 0 }, 0, p::SEED);
        // a single part plus one instruction of each other kind that says how to live
        // (need, habit, brood) and a few random helpers and sketches. SPEC GAP 42: copying errors
        // cannot add a kind of instruction a recipe lacks, so every starting candidate carries one
        // of each; their contents are random.
        let mut r: Recipe = vec![Gene { mark: new_mark(&mut d), ins: random_part(&mut d, ch, 1) }];
        let mut want: Vec<usize> = vec![3, 5, 6]; // need, habit, brood
        for _ in 0..(2 + d.below(4)) {
            want.push(2); // helper
        }
        for _ in 0..d.below(3) {
            want.push(4); // sketch
        }
        for k in want {
            loop {
                let ins = random_ins(&mut d, ch, 1, &[r[0].mark]);
                let kind = match ins {
                    Ins::Need { .. } => 3,
                    Ins::Habit { .. } => 5,
                    Ins::Brood { .. } => 6,
                    Ins::Helper { .. } => 2,
                    Ins::Sketch { .. } => 4,
                    _ => 99,
                };
                if kind == k {
                    r.push(Gene { mark: new_mark(&mut d), ins });
                    break;
                }
            }
        }
        popv.push(r);
    }
    for round in 0..rounds {
        let mut scored: Vec<(f64, usize, Trial)> = Vec::new();
        for (k, r) in popv.iter().enumerate() {
            let t = trial(code, s, r, food, (round * 1000 + k) as u64);
            samples += 1;
            let ok = if mover { workable_mover(&t) } else { workable_lf(&t) };
            if ok {
                if verbose {
                    println!("  evolution found a workable {} in round {} ({} samples)", if mover { "mover" } else { "light-feeder" }, round, samples);
                }
                return (Some(r.clone()), samples);
            }
            // selection on what the trial measured: energy gathered, kept alive longer
            // SPEC GAP 42: selection first on young made, then on readiness to breed (store against
            // level, scarcest element against need), then on energy gathered per kg of starting
            // body (food for movers; light and food for light-feeders); being a mover / having
            // catcher and staying alive break ties. Per kg, because selecting on energy alone grew
            // ever larger newborns living off their endowment.
            let shaped = if mover {
                (if t.mover { 1e12 * t.kids as f64 + 1e9 * t.ready + t.food / t.mass0.max(1e-9) + 1e-3 } else { 0.0 }) + 1e-4 * (t.alive as u8 as f64)
            } else {
                1e12 * t.kids as f64 + 1e9 * t.ready + (t.light + t.food) / t.mass0.max(1e-9) * (0.5 + 0.5 * t.alive as u8 as f64) + 1e-3 * (t.catcher as u8 as f64)
            };
            scored.push((shaped, k, t));
        }
        scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap().then(a.1.cmp(&b.1)));
        if verbose && (round % 5 == 0 || round == rounds - 1) {
            let alive = scored.iter().filter(|x| x.2.alive).count();
            let mut causes = [0usize; 10];
            for x in scored.iter() {
                causes[x.2.cause.min(9)] += 1;
            }
            let b = &scored[0].2;
            println!("    round {:2}: alive {:2}/{}  best: alive {} light {:.2} food {:.2} mass {:.5}->{:.5} kids {} ready {:.3} mover {} catcher {} causes {:?}", round, alive, pop, b.alive, b.light, b.food, b.mass0, b.mass1, b.kids, b.ready, b.mover, b.catcher, causes);
        }
        let parents: Vec<Recipe> = scored.iter().take(keep).map(|x| popv[x.1].clone()).collect();
        if verbose && round % 50 == 49 {
            println!("{}", describe(&parents[0], ch));
            let _ = std::fs::write(format!("/tmp/claude-0/-home-user/faa15cf0-270d-50e9-a0b6-1f82953bdaac/scratchpad/k/best-{}-{}.txt", code, mover as u8), crate::sim::recipe_to_text(&parents[0]));
        }
        let mut next: Vec<Recipe> = parents.clone();
        let mut k = 0u64;
        while next.len() < pop {
            let par = &parents[(k as usize) % parents.len()];
            let mut d = Draw::new(code, 2_000_000 + round as u64 * 1000 + k, 0, p::COPY);
            let (c, _) = copy_with_errors(par, &mut d, ch, s);
            next.push(if c.is_empty() { par.clone() } else { c });
            k += 1;
        }
        popv = next;
    }
    (None, samples)
}
