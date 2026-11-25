//! Setting up a dish from searched seeds, running it, the yearly table, pictures.

use crate::chem::*;
use crate::mind::*;
use crate::recipe::*;
use crate::rng::{p, Draw};
use crate::seed;
use crate::settings::Settings;
use crate::world::*;

pub const OUT: &str = "/home/user/ficklegame/out/dish5";
pub const START_LF: usize = 300; // SPEC GAP 44: starting numbers
pub const START_MOVER: usize = 30;

// ---------- recipes as text (exact: f64 Debug round-trips) ----------
pub fn recipe_to_text(r: &Recipe) -> String {
    let h = &r.head;
    let mut s = format!("B {:?} {:?} {} {:?} {}\n", h.brood.level, h.brood.young_kg, h.brood.number, h.brood.feed_h, h.brood.mate as u8);
    let nd: Vec<String> = h.needs.iter().map(|(c, w)| format!("{:?},{:?}", c, w)).collect();
    s.push_str(&format!("N {}\n", nd.join(" ")));
    s.push_str(&format!("A {:?} {:?} {} {:?} {}\n", h.habit.lr, h.habit.curiosity, h.habit.budget, h.habit.trust, h.habit.mate));
    for g in &r.genes {
        let line = match &g.ins {
            Ins::Part { parent, mirror, len, wid, thick, edge, joint, tissue, incl_share, start, rate } => {
                let t: Vec<String> = tissue.iter().map(|x| format!("{:?}", x)).collect();
                format!("P {} {} {:?} {:?} {:?} {:?} {:?} {} {:?} {:?} {:?}", parent, *mirror as u8, len, wid, thick, edge, joint, t.join(","), incl_share, start, rate)
            }
            Ins::Repeat { k, n, scale } => format!("R {} {} {:?}", k, n, scale),
            Ins::Helper { kind, target, amount, part } => format!("H {} {} {:?} {}", kind, target, amount, part),
            Ins::Sketch { act, part, target, held, need, value, conf, change } => format!("S {} {} {} {} {} {:?} {:?} {}", act, part, target, held, need, value, conf, change),
        };
        s.push_str(&format!("{} {}\n", g.mark, line));
    }
    s
}

pub fn recipe_from_text(t: &str) -> Recipe {
    let mut genes = Vec::new();
    let mut head = Head { brood: Brood { level: 0.5, young_kg: 0.005, number: 1, feed_h: 0.0, mate: false }, needs: [(0.0, 0.0); NNEED], habit: Habit::default() };
    for line in t.lines() {
        let w: Vec<&str> = line.split_whitespace().collect();
        if w.is_empty() {
            continue;
        }
        let f = |i: usize| -> f64 { w[i].parse().unwrap() };
        let u = |i: usize| -> u64 { w[i].parse().unwrap() };
        match w[0] {
            "B" => head.brood = Brood { level: f(1), young_kg: f(2), number: u(3) as u8, feed_h: f(4), mate: u(5) == 1 },
            "N" => {
                for (k, x) in w[1..].iter().enumerate() {
                    let (a, b) = x.split_once(',').unwrap();
                    head.needs[k] = (a.parse().unwrap(), b.parse().unwrap());
                }
            }
            "A" => head.habit = Habit { lr: f(1), curiosity: f(2), budget: u(3) as u8, trust: f(4), mate: u(5) as u8 },
            _ => {
                if w.len() < 2 {
                    continue;
                }
                let mark: u32 = w[0].parse().unwrap();
                let ins = match w[1] {
                    "P" => {
                        let mut tissue = [0.0; NT];
                        for (k, x) in w[9].split(',').enumerate() {
                            tissue[k] = x.parse().unwrap();
                        }
                        Ins::Part { parent: u(2) as u8, mirror: u(3) == 1, len: f(4), wid: f(5), thick: f(6), edge: f(7), joint: f(8), tissue, incl_share: f(10), start: f(11), rate: f(12) }
                    }
                    "R" => Ins::Repeat { k: u(2) as u8, n: u(3) as u8, scale: f(4) },
                    "H" => Ins::Helper { kind: u(2) as u8, target: u(3) as u16, amount: f(4), part: u(5) as u8 },
                    "S" => Ins::Sketch { act: u(2) as u8, part: u(3) as u32, target: u(4) as u32, held: u(5) as u32, need: u(6) as u8, value: f(7), conf: f(8), change: u(9) as u8 },
                    _ => continue,
                };
                genes.push(Gene { mark, ins });
            }
        }
    }
    Recipe { head, genes }
}

/// Seeds for a world, from the cache or by searching (and then cached).
pub fn seeds(code: u64, s: &Settings) -> Option<(Recipe, Recipe, u64, u64)> {
    // 12.4-12.5: the light-feeder and the mover found by lf-search and mover-search
    let tag = settings_tag(s);
    {
        let lf = std::fs::read_to_string(format!("{}/seeds/world-{}{}-lf.txt", OUT, code, tag));
        let mv = std::fs::read_to_string(format!("{}/seeds/world-{}{}-mover.txt", OUT, code, tag));
        return match (lf, mv) {
            (Ok(a), Ok(b)) => Some((recipe_from_text(&a), recipe_from_text(&b), 0, 0)),
            _ => None,
        };
    }
    #[allow(unreachable_code)]
    let dir = format!("{}/seeds", OUT);
    let _ = std::fs::create_dir_all(&dir);
    let path = format!("{}/world-{}{}.txt", dir, code, tag);
    if let Ok(t) = std::fs::read_to_string(&path) {
        if t.starts_with("NONE") {
            return None;
        }
        let parts: Vec<&str> = t.split("----\n").collect();
        if parts.len() >= 3 {
            let hdr: Vec<u64> = parts[0].split_whitespace().filter_map(|x| x.parse().ok()).collect();
            return Some((recipe_from_text(parts[1]), recipe_from_text(parts[2]), hdr.first().copied().unwrap_or(0), hdr.get(1).copied().unwrap_or(0)));
        }
    }
    if std::env::var("KCACHED").is_ok() {
        return None; // only worlds already searched
    }
    let t0 = std::time::Instant::now();
    let f = seed::search(code, s, 0, false);
    let secs = t0.elapsed().as_secs();
    match (f.lf, f.mover) {
        (Some(a), Some(b)) => {
            let txt = format!("{} {} {}\n----\n{}----\n{}", f.lf_samples, f.mover_samples, secs, recipe_to_text(&a), recipe_to_text(&b));
            let _ = std::fs::write(&path, txt);
            Some((a, b, f.lf_samples, f.mover_samples))
        }
        (a, b) => {
            let _ = std::fs::write(&path, format!("NONE lf {} mover {} samples {} {} seconds {}\n", a.is_some(), b.is_some(), f.lf_samples, f.mover_samples, secs));
            None
        }
    }
}

/// Settings that change the seed search get their own cache file.
pub fn settings_tag(s: &Settings) -> String {
    let d = Settings::default();
    let mut tag = String::new();
    for (a, b) in s.rows().iter().zip(d.rows().iter()) {
        if a.1 != b.1 {
            tag.push_str(&format!("-{}={}", a.0, a.1));
        }
    }
    tag
}

pub fn young_kg(r: &Recipe) -> f64 {
    r.head.brood.young_kg.max(1e-5)
}

/// A newborn like the seed-search ones (endowment and pool: SPEC GAP 41).
pub fn place_seed(w: &mut World, rid: usize, x: f64, y: f64, lineage: u64) -> u64 {
    let r = w.recipe(rid).clone();
    let yk = young_kg(&r);
    let wat = match w.ch.liquid {
        Some(l) => w.s.water_cap * yk / w.ch.comp[l].kg_per_mol,
        None => 0.0,
    };
    let id = w.newborn(rid, x, y, yk, yk * seed::START_KJ_PER_KG, wat, 0, 0, lineage);
    let j = w.get(id).unwrap();
    // 14.6: laid by hand with the full count of its recipe
    w.things[j].n = w.recipes[rid].as_ref().unwrap().1.full_n.max(1);
    if lineage == 0 {
        w.things[j].life.as_mut().unwrap().lineage = id;
    }
    id
}

/// 15.6: a starting population given as a number of bodies and a number of cells: the cells are
/// drawn from the world's hash (distinct, any cell; SPEC GAP 91), the bodies shared evenly between
/// them (the first cells take one more each for the remainder), and each cell's bodies cut into
/// records of N, the last holding the rest, each record at a drawn spot in its cell. Returns the
/// number of records laid.
pub fn lay_by_hand(w: &mut World, rid: usize, bodies: u64, cells: usize) -> usize {
    let n = w.f.n;
    let total = n * n;
    let cells = cells.min(total).max(1);
    let mut d = Draw::new(w.code, 0, 0, p::SEED * 31);
    let mut order: Vec<usize> = (0..total).collect();
    for k in 0..cells {
        let j = k + d.below(total - k);
        order.swap(k, j);
    }
    let nfull = w.recipes[rid].as_ref().unwrap().1.full_n.max(1);
    let mut recs = 0;
    for k in 0..cells {
        let c = order[k];
        let mut left = bodies / cells as u64 + if (k as u64) < bodies % cells as u64 { 1 } else { 0 };
        while left > 0 {
            let m = nfull.min(left);
            left -= m;
            let x = (c % n) as f64 * crate::field::CELL_M + d.range(0.0, crate::field::CELL_M - 0.001);
            let y = (c / n) as f64 * crate::field::CELL_M + d.range(0.0, crate::field::CELL_M - 0.001);
            let id = place_seed(w, rid, x, y, 0);
            if let Some(j) = w.get(id) {
                w.things[j].n = m;
            }
            recs += 1;
        }
    }
    recs
}

pub fn build(code: u64, s: &Settings) -> Option<World> {
    let (lf, mv, _, _) = seeds(code, s)?;
    let mut w = World::new(code, s.clone());
    w.hooks.keep_dead = false;
    let lrid = w.add_recipe(lf);
    let mrid = w.add_recipe(mv);
    let mut d = Draw::new(code, 0, 0, p::SEED * 31);
    let size = w.size_m();
    for k in 0..(START_LF + START_MOVER) {
        let x = d.range(0.0, size - 0.01);
        let y = d.range(0.0, size - 0.01);
        let rid = if k < START_LF { lrid } else { mrid };
        place_seed(&mut w, rid, x, y, 0);
    }
    w.books0 = w.books();
    w.light_in = 0.0;
    w.source_en = 0.0;
    for x in w.source_el.iter_mut() { *x = 0.0; }
    w.heat_out = 0.0;
    Some(w)
}

pub struct YearRow {
    pub year: u64,
    pub living: usize,
    pub movers: usize,
    pub feeders: usize,
    pub clusters: Vec<(u32, usize)>,
    pub ys: YearStats,
    pub mean_parts: f64,
    pub mean_nerve: f64,
    pub mean_pic: f64,
    pub max_gen: u32,
    pub dead_things: usize,
    pub books: (f64, f64),
}

pub fn census(w: &World) -> (usize, usize, usize, Vec<(u32, usize)>, f64, f64, f64, u32, usize) {
    let mut cl: std::collections::BTreeMap<u32, usize> = Default::default();
    let (mut n, mut mv, mut fd, mut parts, mut nerve, mut pic, mut mg, mut dead) = (0, 0, 0, 0.0, 0.0, 0.0, 0u32, 0);
    for t in &w.things {
        if t.gone {
            continue;
        }
        match &t.life {
            Some(l) => {
                n += 1;
                if is_mover(&l.pr) {
                    mv += 1;
                } else if l.pr.catcher_area > 0.0 {
                    fd += 1;
                }
                *cl.entry(w.cluster_of_plan(l)).or_insert(0) += 1;
                parts += l.pr.parts.iter().filter(|p| p.present).count() as f64;
                let tk: f64 = t.parts.iter().map(|p| p.tissue_kg()).sum();
                if tk > 0.0 {
                    nerve += l.pr.nerve_kg / tk;
                }
                pic += l.pic.entries.len() as f64;
                mg = mg.max(l.gen);
            }
            None => dead += 1,
        }
    }
    let mut v: Vec<(u32, usize)> = cl.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let nf = (n as f64).max(1.0);
    (n, mv, fd, v, parts / nf, nerve / nf, pic / nf, mg, dead)
}

pub fn run_years(w: &mut World, years: u64, mut each: impl FnMut(&mut World, &YearRow)) {
    let per = 24 * 64;
    for _ in 0..years {
        w.ys = YearStats::default();
        for _ in 0..per {
            w.step();
        }
        let books = w.check_books();
        let (n, mv, fd, cl, parts, nerve, pic, mg, dead) = census(w);
        let row = YearRow { year: w.tick / per, living: n, movers: mv, feeders: fd, clusters: cl, ys: w.ys.clone(), mean_parts: parts, mean_nerve: nerve, mean_pic: pic, max_gen: mg, dead_things: dead, books };
        each(w, &row);
        if n == 0 {
            break;
        }
    }
}

pub fn print_header() {
    println!("year living movers feeders | top clusters (id:count) | births deaths(starved,wear,thirst,heat,struck,harsh,eaten) | parts nerve% pic | acts(toward,away,along,strike,grip,release,take-in,rest,place,move-on,emit) | maxgen | books(el,en)");
}

pub fn print_row(r: &YearRow) {
    let cl: Vec<String> = r.clusters.iter().take(5).map(|(c, n)| format!("{}:{}", c, n)).collect();
    let d = &r.ys.deaths;
    println!(
        "{:4} {:6} {:6} {:7} | {:28} | {:6} {:?} | {:.1} {:.2} {:.1} | {:?} | {} | {:.0e},{:.0e}",
        r.year, r.living, r.movers, r.feeders, cl.join(" "), r.ys.births, &d[..7], r.mean_parts, 100.0 * r.mean_nerve, r.mean_pic, r.ys.acts, r.max_gen, r.books.0, r.books.1
    );
}

/// A hash of the whole state, for the bit-identical check.
pub fn state_hash(w: &World) -> u64 {
    let mut h = 0u64;
    let mut add = |x: u64| h = crate::rng::mix(h ^ x);
    for v in w.f.ground.iter().chain(w.f.liquid.iter()).chain(w.f.air.iter()).chain(w.f.loose.iter()) {
        add(v.to_bits());
    }
    for t in &w.things {
        if t.gone {
            continue;
        }
        add(t.id);
        add(t.x.to_bits());
        add(t.y.to_bits());
        for p in &t.parts {
            for x in p.tissue.iter() {
                add(x.to_bits());
            }
            add(p.damage.to_bits());
        }
        if let Some(l) = &t.life {
            add(l.e.to_bits());
            add(l.pic.entries.len() as u64);
            for e in &l.pic.entries {
                add(e.dl[0].to_bits() as u64);
                add(e.onward.to_bits() as u64);
            }
        }
    }
    add(w.light_in.to_bits());
    add(w.heat_out.to_bits());
    h
}

pub fn cluster_colour(c: u32) -> [u8; 3] {
    let h = crate::rng::mix(c as u64 + 7);
    [(64 + (h & 0xBF)) as u8, (64 + ((h >> 8) & 0xBF)) as u8, (64 + ((h >> 16) & 0xBF)) as u8]
}

pub fn picture(w: &World, path: &str) {
    let px = 8usize;
    let n = w.f.n;
    let size = n * px;
    let mut img = vec![0u8; size * size * 3];
    let maxc = w.f.compaction.iter().cloned().fold(1e-9f32, f32::max);
    for cy in 0..n {
        for cx in 0..n {
            let c = cy * n + cx;
            let col: [u8; 3] = if w.f.pond[c] {
                [40, 70, 130]
            } else {
                let k = (w.f.compaction[c] / maxc).min(1.0);
                [(150.0 - 50.0 * k) as u8, (140.0 - 50.0 * k) as u8, (110.0 - 40.0 * k) as u8]
            };
            for y in 0..px {
                for x in 0..px {
                    let i = ((cy * px + y) * size + cx * px + x) * 3;
                    img[i..i + 3].copy_from_slice(&col);
                }
            }
        }
    }
    let scale = px as f64 / crate::field::CELL_M;
    for t in &w.things {
        if t.gone || t.held_by != 0 {
            continue;
        }
        let mass: f64 = t.parts.iter().map(|p| p.mass(&w.ch)).sum();
        let r = (crate::rng::cbrt(mass.max(1e-9)) * 30.0).max(0.6).min(6.0);
        let col = match &t.life {
            Some(l) => cluster_colour(w.cluster_of_plan(l)),
            None => [60, 55, 50],
        };
        let (fx, fy) = (t.x * scale, t.y * scale);
        let ri = r.ceil() as i64;
        for dy in -ri..=ri {
            for dx in -ri..=ri {
                if (dx * dx + dy * dy) as f64 > r * r {
                    continue;
                }
                let x = fx as i64 + dx;
                let y = fy as i64 + dy;
                if x < 0 || y < 0 || x >= size as i64 || y >= size as i64 {
                    continue;
                }
                let i = (y as usize * size + x as usize) * 3;
                img[i..i + 3].copy_from_slice(&col);
            }
        }
    }
    crate::png::write_png(path, size, size, &img).expect("png");
}

pub fn describe_world_life(w: &World) -> String {
    let mut s = String::new();
    let (n, mv, fd, cl, parts, nerve, pic, mg, _) = census(w);
    s.push_str(&format!("living {} movers {} feeders {} mean parts {:.2} nerve {:.2}% picture {:.1} max generation {}\n", n, mv, fd, parts, 100.0 * nerve, pic, mg));
    for (c, k) in cl.iter().take(5) {
        // a representative
        if let Some(t) = w.things.iter().find(|t| !t.gone && t.life.as_ref().map(|l| w.cluster_of_plan(l) == *c).unwrap_or(false)) {
            let l = t.life.as_ref().unwrap();
            s.push_str(&format!("cluster {} ({} living): helpers {:?}\n{}", c, k, l.plan.helper_set, describe(w.recipe(l.rid), &w.ch)));
        }
    }
    let _ = A_REST;
    s
}
