//! The ten proofs (KERNEL.md section 7), measures fixed by the lead.

use crate::chem::*;
use crate::mind::*;
use crate::rng::{p, Draw};
use crate::settings::Settings;
use crate::sim;
use crate::world::*;
use std::collections::{BTreeMap, HashMap, HashSet};

pub const YEAR: u64 = 24 * 64;

/// Pace and numbers (11.4 items 19, 20), printed with every proof.
pub fn pace(w: &World, living_by_year: &[(u64, usize, usize, usize)]) -> String {
    let med = |mv: bool| -> String {
        let mut v: Vec<f32> = w.hooks.gen_len.iter().filter(|x| x.1 == mv).map(|x| x.0).collect();
        if v.is_empty() {
            return "none".into();
        }
        v.sort_by(|a, b| a.partial_cmp(b).unwrap());
        format!("{:.1} d (n {})", v[v.len() / 2], v.len())
    };
    let lv: Vec<String> = living_by_year.iter().map(|x| format!("y{}:{}({}m/{}f)", x.0, x.1, x.2, x.3)).collect();
    format!("    pace: median generation length light-feeders {}, movers {}; living by year {}", med(false), med(true), lv.join(" "))
}

/// (year, bodies, mover bodies, feeder bodies) (14.8: bodies; records are reported apart)
pub fn census_row(w: &World) -> (u64, usize, usize, usize) {
    let (mut n, mut mv, mut fd) = (0usize, 0usize, 0usize);
    for t in &w.things {
        if let Some(l) = &t.life {
            if !t.gone {
                let k = t.n as usize;
                n += k;
                if is_mover(&l.pr) {
                    mv += k;
                } else if l.pr.catcher_area > 0.0 {
                    fd += k;
                }
            }
        }
    }
    (w.tick / YEAR, n, mv, fd)
}

/// Proof 3a (11.4 item 23): meetings are compared only within a like level of discomfort.
pub fn level_bucket(d: f64) -> u8 {
    if d < 0.001 {
        0
    } else if d < 0.01 {
        1
    } else if d < 0.1 {
        2
    } else {
        3
    }
}

/// Run `f` for each code on up to `threads` threads; results in code order.
pub fn par_map<T: Send + 'static>(codes: &[u64], threads: usize, f: impl Fn(u64) -> T + Send + Sync + 'static) -> Vec<T> {
    let f = std::sync::Arc::new(f);
    let codes: Vec<u64> = codes.to_vec();
    let next = std::sync::Arc::new(std::sync::Mutex::new(0usize));
    let out = std::sync::Arc::new(std::sync::Mutex::new(Vec::<(usize, T)>::new()));
    let mut hs = vec![];
    for _ in 0..threads.max(1) {
        let f = f.clone();
        let codes = codes.clone();
        let next = next.clone();
        let out = out.clone();
        hs.push(std::thread::spawn(move || loop {
            let k = {
                let mut n = next.lock().unwrap();
                let k = *n;
                *n += 1;
                k
            };
            if k >= codes.len() {
                break;
            }
            let r = f(codes[k]);
            out.lock().unwrap().push((k, r));
        }));
    }
    for h in hs {
        h.join().unwrap();
    }
    let mut v = std::sync::Arc::try_unwrap(out).ok().unwrap().into_inner().unwrap();
    v.sort_by_key(|x| x.0);
    v.into_iter().map(|x| x.1).collect()
}

/// The first `n` world codes whose seed search finds both ways of life.
pub fn passing_worlds(n: usize, s: &Settings, threads: usize, max_code: u64) -> Vec<u64> {
    let mut good = vec![];
    let mut code = 1u64;
    while good.len() < n && code <= max_code {
        let batch: Vec<u64> = (code..code + threads as u64).collect();
        let s2 = s.clone();
        let res = par_map(&batch, threads, move |c| sim::seeds(c, &s2).is_some());
        for (c, ok) in batch.iter().zip(res) {
            if ok && good.len() < n {
                good.push(*c);
            }
        }
        code += threads as u64;
    }
    good
}

pub fn mean_gen(w: &World) -> f64 {
    let mut n = 0.0;
    let mut g = 0.0;
    for t in &w.things {
        if let Some(l) = &t.life {
            if !t.gone {
                n += 1.0;
                g += l.gen as f64;
            }
        }
    }
    if n > 0.0 { g / n } else { 0.0 }
}

pub fn living(w: &World) -> usize {
    w.things.iter().filter(|t| !t.gone && t.life.is_some()).count()
}

fn entropy(c: &HashMap<(u8, u32, u32), u64>) -> (f64, u64) {
    let n: u64 = c.values().sum();
    if n == 0 {
        return (0.0, 0);
    }
    let mut h = 0.0;
    for &v in c.values() {
        let p = v as f64 / n as f64;
        // log2 by a series is not needed here: this is analysis, not simulation
        h -= p * p.log2();
    }
    // Miller-Madow correction for unequal sample sizes
    (h + (c.len() as f64 - 1.0) / (2.0 * n as f64 * std::f64::consts::LN_2), n)
}

pub struct MainOut {
    pub code: u64,
    pub reached_gen: f64,
    pub years: u64,
    pub p1: Option<([f64; 4], [f64; 4], [f64; 4], [f64; 4])>, // lf early, lf late, mv early, mv late: (n, rate, parts, mass)
    pub p2_groups: Vec<(String, f64)>,
    pub p2_incomes: usize,
    pub p3a: (f64, f64, usize),
    pub p3b: Vec<(u32, u32, f64, u64, u64)>,
    pub p5: ((f64, u64), (f64, u64)),
    pub p9: Vec<(u64, usize, usize)>,
    pub note: String,
    pub late_band: (usize, usize),
    pub early_band: (usize, usize),
    pub pace: String,
}

fn fl(v: &[f64]) -> String {
    v.iter().map(|x| format!("{:?}", x)).collect::<Vec<_>>().join(",")
}
fn pf(s: &str) -> Vec<f64> {
    s.split(',').filter(|x| !x.is_empty()).filter_map(|x| x.parse().ok()).collect()
}

impl MainOut {
    /// One file per world, so a restart loses little (resumable runs).
    pub fn to_text(&self) -> String {
        let mut t = String::new();
        t.push_str(&format!("code {}\nreached {:?}\nyears {}\nincomes {}\nnote {}\nbands {} {} {} {}\n", self.code, self.reached_gen, self.years, self.p2_incomes, self.note.replace('\n', " "), self.early_band.0, self.early_band.1, self.late_band.0, self.late_band.1));
        if let Some((a, b, c, d)) = &self.p1 {
            t.push_str(&format!("p1 {} {} {} {}\n", fl(a), fl(b), fl(c), fl(d)));
        }
        for (k, v) in &self.p2_groups {
            t.push_str(&format!("p2 {} {:?}\n", if k.is_empty() { "-" } else { k }, v));
        }
        t.push_str(&format!("p3a {:?} {:?} {}\n", self.p3a.0, self.p3a.1, self.p3a.2));
        for x in &self.p3b {
            t.push_str(&format!("p3b {} {} {:?} {} {}\n", x.0, x.1, x.2, x.3, x.4));
        }
        t.push_str(&format!("p5 {:?} {} {:?} {}\n", self.p5.0 .0, self.p5.0 .1, self.p5.1 .0, self.p5.1 .1));
        for x in &self.p9 {
            t.push_str(&format!("p9 {} {} {}\n", x.0, x.1, x.2));
        }
        t.push_str(&format!("pace {}\n", self.pace.replace('\n', " ")));
        t
    }
    pub fn from_text(t: &str) -> MainOut {
        let mut o = MainOut { code: 0, reached_gen: 0.0, years: 0, p1: None, p2_groups: vec![], p2_incomes: 0, p3a: (0.0, 0.0, 0), p3b: vec![], p5: ((0.0, 0), (0.0, 0)), p9: vec![], note: String::new(), late_band: (0, 0), early_band: (0, 0), pace: String::new() };
        for l in t.lines() {
            let (k, rest) = l.split_once(' ').unwrap_or((l, ""));
            let w: Vec<&str> = rest.split_whitespace().collect();
            match k {
                "code" => o.code = rest.trim().parse().unwrap_or(0),
                "reached" => o.reached_gen = rest.trim().parse().unwrap_or(0.0),
                "years" => o.years = rest.trim().parse().unwrap_or(0),
                "incomes" => o.p2_incomes = rest.trim().parse().unwrap_or(0),
                "note" => o.note = rest.to_string(),
                "bands" if w.len() == 4 => {
                    o.early_band = (w[0].parse().unwrap_or(0), w[1].parse().unwrap_or(0));
                    o.late_band = (w[2].parse().unwrap_or(0), w[3].parse().unwrap_or(0));
                }
                "p1" if w.len() == 4 => {
                    let a = |s: &str| -> [f64; 4] {
                        let v = pf(s);
                        [v.first().copied().unwrap_or(0.0), v.get(1).copied().unwrap_or(0.0), v.get(2).copied().unwrap_or(0.0), v.get(3).copied().unwrap_or(0.0)]
                    };
                    o.p1 = Some((a(w[0]), a(w[1]), a(w[2]), a(w[3])));
                }
                "p2" if w.len() == 2 => o.p2_groups.push((if w[0] == "-" { String::new() } else { w[0].to_string() }, w[1].parse().unwrap_or(0.0))),
                "p3a" if w.len() == 3 => o.p3a = (w[0].parse().unwrap_or(0.0), w[1].parse().unwrap_or(0.0), w[2].parse().unwrap_or(0)),
                "p3b" if w.len() == 5 => o.p3b.push((w[0].parse().unwrap_or(0), w[1].parse().unwrap_or(0), w[2].parse().unwrap_or(0.0), w[3].parse().unwrap_or(0), w[4].parse().unwrap_or(0))),
                "p5" if w.len() == 4 => o.p5 = ((w[0].parse().unwrap_or(0.0), w[1].parse().unwrap_or(0)), (w[2].parse().unwrap_or(0.0), w[3].parse().unwrap_or(0))),
                "p9" if w.len() == 3 => o.p9.push((w[0].parse().unwrap_or(0), w[1].parse().unwrap_or(0), w[2].parse().unwrap_or(0))),
                "pace" => o.pace = rest.to_string(),
                _ => {}
            }
        }
        o
    }
}

pub fn pdir() -> String {
    let d = format!("{}/proofs", sim::OUT);
    let _ = std::fs::create_dir_all(&d);
    d
}

/// Run `f` for a world unless its result file exists; the result text is kept in that file.
pub fn cached(name: &str, code: u64, f: impl FnOnce() -> String) -> String {
    let p = format!("{}/{}-world-{}.txt", pdir(), name, code);
    if let Ok(t) = std::fs::read_to_string(&p) {
        if !t.is_empty() {
            return t;
        }
    }
    let t = f();
    let _ = std::fs::write(&p, &t);
    t
}

/// The shared long run for proofs 1, 2, 3, 5 and 9.
pub fn main_run(code: u64, s: &Settings, target_gen: f64, max_years: u64, p9: bool) -> MainOut {
    let mut out = MainOut { code, reached_gen: 0.0, years: 0, p1: None, p2_groups: vec![], p2_incomes: 0, p3a: (0.0, 0.0, 0), p3b: vec![], p5: ((0.0, 0), (0.0, 0)), p9: vec![], note: String::new(), late_band: (80, 100), early_band: (1, 20), pace: String::new() };
    let mut w = match sim::build(code, s) {
        Some(w) => w,
        None => {
            out.note = "no seeds".into();
            return out;
        }
    };
    let (t, r) = w.ch.incomes();
    out.p2_incomes = t.len() + r.len();
    w.hooks.keep_gen_stats = true;
    w.hooks.keep_meetings = true;
    w.hooks.track_dups = true;
    w.hooks.keep_dead = true;
    let mut calm: HashMap<(u8, u32, u32), u64> = HashMap::new();
    let mut need: HashMap<(u8, u32, u32), u64> = HashMap::new();
    // proof 3b: usage of duplicated part marks and their originals, 50+ generations after
    let mut usage: HashMap<u32, HashMap<(u8, u32), u64>> = HashMap::new();
    // proof 9
    let mut seen_seq: HashSet<u64> = HashSet::new();
    let mut win_seq: HashMap<u64, Vec<u64>> = HashMap::new();
    let mut last_tok: HashMap<u64, (u64, u64)> = HashMap::new();
    let mut seen_clusters: HashSet<u32> = HashSet::new();
    let mut win_clusters = 0usize;
    let mut window = 0u64;
    let mut lv3 = [[0.0f64; 4]; 4];
    let mut movers3a = 0usize;
    let mut snapshot_done = false;
    let mut lby: Vec<(u64, usize, usize, usize)> = vec![];
    let calm_thr = s.calm_scale;
    for year in 0..max_years {
        for _ in 0..YEAR {
            w.step();
        }
        w.check_books();
        out.years = year + 1;
        lby.push(census_row(&w));
        // drain meetings
        let recs = std::mem::take(&mut w.hooks.meetings);
        for m in recs.iter() {
            if m.mover {
                let k = (m.mode, m.part, m.tfb);
                if m.worst_w < calm_thr {
                    *calm.entry(k).or_insert(0) += 1;
                } else {
                    *need.entry(k).or_insert(0) += 1;
                }
            }
            if let Some(&(_, _, g)) = w.hooks.dup_origin.get(&m.part) {
                if m.gen >= g + 50 {
                    *usage.entry(m.part).or_default().entry((m.mode, m.tfb)).or_insert(0) += 1;
                }
            }
            if w.hooks.dup_origin.values().any(|x| x.0 == m.part) {
                *usage.entry(m.part).or_default().entry((m.mode, m.tfb)).or_insert(0) += 1;
            }
            if p9 {
                let tok = crate::rng::mix(((m.mode as u64) << 32) | m.tfb as u64);
                let e = last_tok.entry(m.actor).or_insert((0, 0));
                let seqs = [if e.1 != 0 { Some(crate::rng::mix(e.1 ^ tok)) } else { None }, if e.0 != 0 && e.1 != 0 { Some(crate::rng::mix(crate::rng::mix(e.0 ^ e.1) ^ tok)) } else { None }];
                *e = (e.1, tok);
                for sq in seqs.iter().flatten() {
                    let v = win_seq.entry(*sq).or_default();
                    if v.len() < 5 && !v.contains(&m.actor) {
                        v.push(m.actor);
                    }
                }
            }
        }
        // dead records: proof 3a (11.4 item 23: within like levels of discomfort)
        for d in std::mem::take(&mut w.hooks.dead) {
            if d.mover && d.meet_fell.len() >= 10 {
                let life = (d.death - d.birth) as f32;
                movers3a += 1;
                for &(age, fell, b) in &d.meet_fell {
                    let b = b as usize;
                    if age < 0.1 * life {
                        lv3[b][0] += 1.0;
                        if fell {
                            lv3[b][1] += 1.0;
                        }
                    } else if age >= 0.9 * life {
                        lv3[b][2] += 1.0;
                        if fell {
                            lv3[b][3] += 1.0;
                        }
                    }
                }
            }
        }
        let g = mean_gen(&w);
        out.reached_gen = g;
        // proof 9 windows of 25 generations
        if p9 {
            for (&c, _) in w.clusters.iter() {
                let _ = c;
            }
            let cl_now: HashSet<u32> = w.clusters.values().cloned().collect();
            for c in cl_now {
                if seen_clusters.insert(c) {
                    win_clusters += 1;
                }
            }
            if g >= (window + 1) as f64 * 25.0 || living(&w) == 0 {
                let mut new_seq = 0;
                for (sq, actors) in win_seq.drain() {
                    if actors.len() >= 5 && seen_seq.insert(sq) {
                        new_seq += 1;
                    }
                }
                out.p9.push((window * 25, win_clusters, new_seq));
                win_clusters = 0;
                window += 1;
            }
        }
        if !snapshot_done && (g >= target_gen.min(100.0) || living(&w) == 0 || year + 1 == max_years) {
            snapshot_done = true;
            let mut sets: BTreeMap<String, usize> = BTreeMap::new();
            let mut n = 0;
            for t in &w.things {
                if let Some(l) = &t.life {
                    if !t.gone {
                        n += 1;
                        let key: Vec<String> = l.plan.helper_set.iter().map(|(k, x)| format!("{}{}", if *k == 0 { "T" } else { "R" }, x)).collect();
                        *sets.entry(key.join("+")).or_insert(0) += 1;
                    }
                }
            }
            out.p2_groups = sets.into_iter().map(|(k, v)| (k, v as f64 / n.max(1) as f64)).filter(|x| x.1 >= 0.1).collect();
        }
        if living(&w) == 0 {
            out.note = format!("everything died in year {}", year + 1);
            break;
        }
        if g >= target_gen {
            break;
        }
    }
    // proof 1
    let gs = &w.hooks.gen_stats;
    let agg = |lo: usize, hi: usize, lf: bool| -> [f64; 4] {
        let mut a = [0.0; 4];
        for g in lo..=hi.min(gs.len().saturating_sub(1)) {
            if g >= gs.len() {
                break;
            }
            let r = &gs[g];
            let (n, rate, parts, mass) = if lf { (r[0], r[1], r[4], r[5]) } else { (r[2], r[3], r[6], r[7]) };
            a[0] += n;
            a[1] += rate;
            a[2] += parts;
            a[3] += mass;
        }
        if a[0] > 0.0 {
            a[1] /= a[0];
            a[2] /= a[0];
            a[3] /= a[0];
        }
        a
    };
    // when generation 280 was not reached in the years allowed, the late band is the last 21
    // generations with deaths recorded (reported as such)
    let top = gs.len().saturating_sub(1);
    let (e0, e1, lo, hi) = if top >= 100 { (1, 20, 80, 100) } else if top >= 41 { (1, 20, top - 20, top) } else { (1, (top / 2).max(1), top / 2 + 1, top) };
    out.late_band = (lo, hi);
    out.early_band = (e0, e1);
    out.p1 = Some((agg(e0, e1, true), agg(lo, hi, true), agg(e0, e1, false), agg(lo, hi, false)));
    // 3a: per level bucket with 10+ meetings early and late, weighted by the smaller count
    let (mut we, mut wl, mut wt) = (0.0, 0.0, 0.0);
    for b in 0..4 {
        let r = lv3[b];
        if r[0] >= 10.0 && r[2] >= 10.0 {
            let wgt = r[0].min(r[2]);
            we += wgt * r[1] / r[0];
            wl += wgt * r[3] / r[2];
            wt += wgt;
        }
    }
    if wt > 0.0 {
        out.p3a = (we / wt, wl / wt, movers3a);
    }
    // 3b: total variation distance between duplicate and original usage
    for (&nm, &(om, _, _)) in w.hooks.dup_origin.iter() {
        if let (Some(a), Some(b)) = (usage.get(&nm), usage.get(&om)) {
            let na: u64 = a.values().sum();
            let nb: u64 = b.values().sum();
            if na >= 20 && nb >= 20 {
                let keys: HashSet<&(u8, u32)> = a.keys().chain(b.keys()).collect();
                let mut tv = 0.0;
                for k in keys {
                    let pa = *a.get(k).unwrap_or(&0) as f64 / na as f64;
                    let pb = *b.get(k).unwrap_or(&0) as f64 / nb as f64;
                    tv += (pa - pb).abs();
                }
                out.p3b.push((nm, om, 0.5 * tv, na, nb));
            }
        }
    }
    out.p5 = (entropy(&calm), entropy(&need));
    out.pace = pace(&w, &lby);
    out
}

pub fn print_expect(n: usize, text: &str) {
    println!("\n=== Proof {} ===\nLead's expectation: {}", n, text);
}

/// Sealed food and loose hard things (proofs 6, 7, 8). Returns (case thickness, stone dims, notes).
pub struct Prep {
    pub case_c: usize,
    pub stone_c: usize,
    pub case_side: f64,
    pub case_thick: f64,
    pub stone_len: f64,
    pub stone_w: f64,
    pub bare_depth: f64,
    pub stone_depth: f64,
    pub grip_ok: bool,
    pub note: String,
}

/// Work out sizes from the starting mover's grown parts so that a bare strike cannot open a case
/// and a strike holding a stone can (when the body allows at all). SPEC GAP 45.
pub fn prep_sizes(w: &World) -> Prep {
    let ch = &w.ch;
    let mut by_hard: Vec<usize> = (0..ch.nc).collect();
    by_hard.sort_by(|&a, &b| ch.comp[b].bulk.hardness.partial_cmp(&ch.comp[a].bulk.hardness).unwrap());
    let case_c = by_hard[0];
    let stone_c = by_hard[1.min(by_hard.len() - 1)];
    // the starting mover, grown to recipe size
    let mut pr = Prep { case_c, stone_c, case_side: 0.05, case_thick: 0.01, stone_len: 0.05, stone_w: 0.005, bare_depth: 0.0, stone_depth: 0.0, grip_ok: false, note: String::new() };
    let mover = w.things.iter().find(|t| t.life.as_ref().map(|l| is_mover(&l.pr)).unwrap_or(false));
    let t = match mover {
        Some(t) => t,
        None => {
            pr.note = "no mover".into();
            return pr;
        }
    };
    let l = t.life.as_ref().unwrap();
    let dens = ch.living_bulk.density;
    let mut best_push: f64 = 0.0;
    let mut best_len: f64 = 0.0;
    let mut best_edge = 0.0;
    let mut best_area = 1.0;
    let mut grip: f64 = 0.0;
    let s = &w.s;
    for pp in l.plan.parts.iter() {
        let tk = pp.tissue[T_MOVER];
        let push = tk * pp.wid * pp.thick * s.push_per_m2;
        let e = push * pp.len;
        let depth_bare = e * (1.0 + pp.edge) / (ch.comp[case_c].bulk.hardness * pp.wid * pp.thick);
        if depth_bare > pr.bare_depth {
            pr.bare_depth = depth_bare;
            best_push = push;
            best_len = pp.len;
            best_edge = pp.edge;
            best_area = pp.wid * pp.thick;
        }
        grip = grip.max(push * pp.joint);
        let _ = dens;
    }
    let _ = (best_edge, best_area);
    // stone: long and narrow, keen, light enough to grip
    pr.stone_len = 3.0 * best_len.max(0.01);
    pr.stone_w = (best_len * 0.1).max(0.001);
    let stone_mass = pr.stone_len * pr.stone_w * pr.stone_w * ch.comp[stone_c].bulk.density;
    pr.grip_ok = grip >= stone_mass * s.pull;
    let e = best_push * (best_len + pr.stone_len);
    pr.stone_depth = e * (1.0 + 0.8) / (ch.comp[case_c].bulk.hardness * pr.stone_w * pr.stone_w);
    // the case thickness sits between the two depths (geometric middle)
    pr.case_thick = (pr.bare_depth.max(1e-9) * pr.stone_depth.max(1e-9)).sqrt();
    if pr.stone_depth <= pr.bare_depth * 1.01 {
        pr.case_thick = pr.bare_depth * 1.5;
        pr.note = "a held stone does not strike deeper than a bare part; the case is thicker than both".into();
    }
    pr.case_side = 0.1f64.max(4.0 * pr.case_thick);
    pr
}

pub fn scatter(w: &mut World, pr: &Prep, n_cases: usize, n_stones: usize, salt: u64) {
    let size = w.size_m();
    let mut d = Draw::new(w.code, salt, w.tick, p::PREP);
    let ch = w.ch.clone();
    for _ in 0..n_cases {
        let x = d.range(0.0, size - 0.01);
        let y = d.range(0.0, size - 0.01);
        // the inside: store-rich matter, 5 g
        let mut tis = [0.0; NT];
        tis[T_STORE] = 0.004;
        tis[T_FRAME] = 0.001;
        let inner = w.lump(x, y, tis, vec![], 0.0);
        let vol = pr.case_side * pr.case_side * pr.case_thick;
        let mol = vol * ch.comp[pr.case_c].bulk.density / ch.comp[pr.case_c].kg_per_mol;
        let mut t = World::new_dead(x, y, vec![Part { mark: 0, parent: 0, len: pr.case_side, wid: pr.case_side, thick: pr.case_thick, edge: 0.0, joint: 0.0, tissue: [0.0; NT], comp: vec![(pr.case_c, mol)], damage: 0.0, extra_e: 0.0 }]);
        t.inside.push(inner);
        w.add_thing(t);
    }
    for _ in 0..n_stones {
        let x = d.range(0.0, size - 0.01);
        let y = d.range(0.0, size - 0.01);
        let vol = pr.stone_len * pr.stone_w * pr.stone_w;
        let mol = vol * ch.comp[pr.stone_c].bulk.density / ch.comp[pr.stone_c].kg_per_mol;
        let t = World::new_dead(x, y, vec![Part { mark: 0, parent: 0, len: pr.stone_len, wid: pr.stone_w, thick: pr.stone_w, edge: 0.8, joint: 0.0, tissue: [0.0; NT], comp: vec![(pr.stone_c, mol)], damage: 0.0, extra_e: 0.0 }]);
        w.add_thing(t);
    }
    // matter was brought in from outside the dish: a declared source in the books
    w.books0 = w.books();
    w.light_in = 0.0;
    w.source_en = 0.0;
    for x in w.source_el.iter_mut() { *x = 0.0; }
    w.heat_out = 0.0;
}

pub fn fb_of_look(w: &World, viewer_mass: f64, l: &Look) -> u32 {
    let ratio = l.mass / viewer_mass.max(1e-12);
    let size = if ratio < 0.1 { 1 } else if ratio < 0.5 { 2 } else if ratio < 2.0 { 3 } else if ratio < 10.0 { 4 } else { 5 };
    Fb { size, motion: 1, colour: hue_class(&l.colour), smell: l.smell, sound: 0, feel: w.feel_class(l.hard), treat: 0 }.pack()
}

// ---------------- proof 4: one lesson ----------------
pub fn proof4(code: u64, s: &Settings, settle_years: u64, years: u64) -> String {
    let mut w = match sim::build(code, s) {
        Some(w) => w,
        None => return format!("world {}: no seeds", code),
    };
    for _ in 0..settle_years * YEAR {
        w.step();
    }
    let ch = w.ch.clone();
    // the starting movers' disarm helpers
    let mut disarmed: HashSet<usize> = HashSet::new();
    let mut lining_thick: f64 = 0.0;
    for t in &w.things {
        if let Some(l) = &t.life {
            if is_mover(&l.pr) {
                for pp in &l.plan.parts {
                    for h in &pp.helpers {
                        if h.0 == crate::recipe::H_DISARM {
                            disarmed.insert(h.1);
                        }
                    }
                    if pp.tissue[T_LINING] > 0.0 {
                        lining_thick = lining_thick.max(pp.thick);
                    }
                }
            }
        }
    }
    let mut cands: Vec<usize> = (0..ch.nc).filter(|c| !disarmed.contains(c) && ch.comp[*c].bulk.harsh > 0.0).collect();
    cands.sort_by(|&a, &b| ch.comp[b].bulk.harsh.partial_cmp(&ch.comp[a].bulk.harsh).unwrap());
    let x = match cands.first() {
        Some(&x) => x,
        None => return format!("world {}: every harsh compound is disarmed by the starting movers", code),
    };
    let airy = ch.comp[x].bulk.volatile >= s.volatile_air;
    let mut smelly: Vec<usize> = (0..ch.nc).filter(|&c| ch.comp[c].bulk.volatile >= s.volatile_air).collect();
    smelly.sort_by(|&a, &b| ch.comp[b].start.partial_cmp(&ch.comp[a].start).unwrap());
    let y = if airy { None } else { smelly.first().copied() };
    // harsh dose: half the thickness of the thickest lined part (SPEC GAP 46)
    // (a first version dosed for half the lining's thickness: 10 mol, a lump too big for any mouth;
    // the dose is now what fits: 2 g of the compound)
    let dose = (0.5 * lining_thick.max(0.001) / (ch.comp[x].bulk.harsh * s.harsh_damage).max(1e-12)).min(0.002 / ch.comp[x].kg_per_mol);
    let mut lumps = 0;
    let place = |w: &mut World, n: usize, salt: u64| {
        let size = w.size_m();
        let mut d = Draw::new(code, salt, w.tick, p::PREP);
        for _ in 0..n {
            let mut tis = [0.0; NT];
            tis[T_STORE] = 0.001;
            tis[T_FRAME] = 0.001;
            let mut comp = vec![(x, dose)];
            if let Some(y) = y {
                comp.push((y, 0.01));
            }
            let t = w.lump(d.range(0.0, size - 0.01), d.range(0.0, size - 0.01), tis, comp, 0.0);
            w.add_thing(t);
        }
        w.books0 = w.books();
        w.light_in = 0.0;
        w.source_en = 0.0;
        for x in w.source_el.iter_mut() { *x = 0.0; }
        w.heat_out = 0.0;
    };
    place(&mut w, 300, 1);
    lumps += 300;
    let smell = {
        let t = w.things.last().unwrap();
        w.compute_look(t).smell
    };
    w.hooks.keep_dead = true;
    let mut lby4: Vec<(u64, usize, usize, usize)> = vec![];
    let mut recs: Vec<(u64, u64, u64, Vec<(u64, u8)>, Vec<(u64, u8)>, u64)> = vec![]; // id, lineage, birth, harsh, takes, end
    for k in 0..years * 4 {
        for _ in 0..YEAR / 4 {
            w.step();
        }
        place(&mut w, 75, 10 + k);
        lumps += 75;
        lby4.push(census_row(&w));
        for d in std::mem::take(&mut w.hooks.dead) {
            if d.mover {
                recs.push((d.id, d.lineage, d.birth, d.harsh_meals, d.takes_by_smell, d.death));
            }
        }
        if living(&w) == 0 {
            break;
        }
    }
    for t in &w.things {
        if let Some(l) = &t.life {
            if is_mover(&l.pr) {
                recs.push((t.id, l.lineage, l.birth, l.harsh_meals.clone(), l.takes_by_smell.clone(), w.tick));
            }
        }
    }
    let rate = |takes: &Vec<(u64, u8)>, from: u64, to: u64| -> f64 {
        let n = takes.iter().filter(|x| x.0 > from && x.0 <= to && x.1 == smell).count() as f64;
        n / ((to - from) as f64 / 24.0).max(1.0)
    };
    let mut case_rates = vec![];
    let mut kin_rates = vec![];
    let total_harsh = recs.iter().filter(|r| r.3.iter().any(|x| x.1 == smell)).count();
    let total_takes: usize = recs.iter().map(|r| r.4.iter().filter(|x| x.1 == smell).count()).sum();
    for r in recs.iter() {
        let first = r.3.iter().find(|x| x.1 == smell).map(|x| x.0);
        if let Some(t0) = first {
            if r.5 > t0 + 5 * 24 {
                case_rates.push(rate(&r.4, t0, r.5));
                let age0 = t0 - r.2;
                for k in recs.iter() {
                    if k.0 != r.0 && k.1 == r.1 && k.3.iter().all(|x| x.1 != smell) && (k.2 as i64 - r.2 as i64).abs() <= 48 {
                        let from = k.2 + age0;
                        if k.5 > from + 5 * 24 {
                            kin_rates.push(rate(&k.4, from, k.5));
                        }
                    }
                }
            }
        }
    }
    let mean = |v: &Vec<f64>| if v.is_empty() { f64::NAN } else { v.iter().sum::<f64>() / v.len() as f64 };
    let (a, b) = (mean(&case_rates), mean(&kin_rates));
    let pc = pace(&w, &lby4);
    format!(
        "world {}: harsh compound {} (harshness {:.2}){}, smell class {} (0 = no smell: the roll has no airy compound), dose {:.4} mol doing {:.2e} m of damage undisarmed against a lining {:.3} m thick, {} lumps placed; movers ever harmed by one: {}, takes of that smell in all: {}; harmed and lived 5+ days: {}, their later rate of taking that smell {:.4}/day; same-age kin never harmed: {} with rate {:.4}/day; ratio {:.2} -> {}",
        code, ch.comp_name(x), ch.comp[x].bulk.harsh, if let Some(y) = y { format!(" with airy {} for smell", ch.comp_name(y)) } else { String::new() }, smell, dose, dose * ch.comp[x].bulk.harsh * s.harsh_damage, lining_thick, lumps,
        total_harsh, total_takes, case_rates.len(), a, kin_rates.len(), b, a / b, if a / b < 1.0 / 3.0 { "PASS" } else { "MISMATCH" }
    ) + "\n" + &pc
}

// ---------------- proof 8: things ----------------
pub fn proof8(code: u64, s: &Settings, target_gen: f64, max_years: u64) -> String {
    let mut w = match sim::build(code, s) {
        Some(w) => w,
        None => return format!("world {}: no seeds", code),
    };
    for _ in 0..YEAR / 4 {
        w.step();
    }
    let pr = prep_sizes(&w);
    scatter(&mut w, &pr, 150, 300, 1);
    let mut years = 0;
    let mut lby8: Vec<(u64, usize, usize, usize)> = vec![];
    for y in 0..max_years {
        for _ in 0..YEAR {
            w.step();
        }
        w.check_books();
        years = y + 1;
        // the dish is resupplied with cases and stones each year
        scatter(&mut w, &pr, 50, 50, 100 + y);
        lby8.push(census_row(&w));
        if living(&w) == 0 || mean_gen(&w) >= target_gen {
            break;
        }
    }
    let opens = &w.hooks.strike_open_with_held;
    let first = opens.iter().map(|x| x.1).min();
    let far = opens.iter().filter(|x| x.2 > 30.0).count();
    let pc = pace(&w, &lby8);
    format!(
        "world {}: {} years, mean generation {:.0}; cases opened by a strike with a held thing: {} (first generation {:?}); of those, held thing carried more than 3 cells: {}; joined things used in a meeting: {}  [case {:.4} m thick of {}, stone {:.3}x{:.4} m of {}, bare strike depth {:.2e} m, with stone {:.2e} m, grip enough: {}{}]",
        code, years, mean_gen(&w), opens.len(), first, far, w.hooks.joined_used, pr.case_thick, w.ch.comp_name(pr.case_c), pr.stone_len, pr.stone_w, w.ch.comp_name(pr.stone_c), pr.bare_depth, pr.stone_depth, pr.grip_ok, if pr.note.is_empty() { String::new() } else { format!("; {}", pr.note) }
    ) + "\n" + &pc
}

// ---------------- proof 6 and 7: custom ----------------
fn pearson(x: &[f64], y: &[f64]) -> f64 {
    let n = x.len() as f64;
    if n < 2.0 {
        return f64::NAN;
    }
    let mx = x.iter().sum::<f64>() / n;
    let my = y.iter().sum::<f64>() / n;
    let (mut sxy, mut sxx, mut syy) = (0.0, 0.0, 0.0);
    for i in 0..x.len() {
        sxy += (x[i] - mx) * (y[i] - my);
        sxx += (x[i] - mx) * (x[i] - mx);
        syy += (y[i] - my) * (y[i] - my);
    }
    sxy / (sxx * syy).sqrt()
}

pub fn proof67(code: u64, s: &Settings, control: bool) -> String {
    let mut w = match sim::build(code, s) {
        Some(w) => w,
        None => return format!("world {}: no seeds", code),
    };
    for _ in 0..YEAR / 4 {
        w.step();
    }
    let pr = prep_sizes(&w);
    scatter(&mut w, &pr, 200, 400, 1);
    w.hooks.force_trust_zero = control;
    w.hooks.keep_parents = true;
    let mut best: Option<usize> = None;
    for (i, t) in w.things.iter().enumerate() {
        if let Some(l) = &t.life {
            if is_mover(&l.pr) && l.pic.cap >= 3 && best.map(|b| w.things[b].life.as_ref().unwrap().pic.cap < l.pic.cap).unwrap_or(true) {
                best = Some(i);
            }
        }
    }
    let bi = match best {
        Some(b) => b,
        None => return format!("world {}{}: no mover has room for three picture entries (nerve too small)", code, if control { " CONTROL" } else { "" }),
    };
    let seeded = w.things[bi].id;
    let my_mass = w.things[bi].life.as_ref().unwrap().pr.mass;
    let stone = w.things.iter().rev().find(|t| t.life.is_none() && t.inside.is_empty() && t.parts.len() == 1 && t.parts[0].comp.first().map(|c| c.0) == Some(pr.stone_c)).unwrap().clone();
    let case = w.things.iter().find(|t| !t.inside.is_empty()).unwrap().clone();
    let stone_fb = fb_of_look(&w, my_mass, &w.compute_look(&stone));
    let case_fb = fb_of_look(&w, my_mass, &w.compute_look(&case));
    let inner_fb = fb_of_look(&w, my_mass, &w.compute_look(&case.inside[0]));
    let (gp, lp) = {
        let l = w.things[bi].life.as_ref().unwrap();
        let gp = (0..l.pr.parts.len()).max_by(|&a, &b| l.pr.parts[a].grip.partial_cmp(&l.pr.parts[b].grip).unwrap()).unwrap();
        let lp = (0..l.pr.parts.len()).max_by(|&a, &b| l.pr.parts[a].lining_vol.partial_cmp(&l.pr.parts[b].lining_vol).unwrap()).unwrap();
        (gp, lp)
    };
    let gm = w.things[bi].parts[gp].mark;
    let lm = w.things[bi].parts[lp].mark;
    let tick = w.tick;
    {
        let l = w.things[bi].life.as_mut().unwrap();
        let mut put = |key: Key, value: f64, change: u8, revealed: u32| {
            if let Some(i) = l.pic.slot(key, tick) {
                let e = &mut l.pic.entries[i];
                e.dl = [0.0; NN];
                e.dl[0] = value as f32; // change in the energy need's level
                e.tries = 5.0;
                e.conf = 1.0;
                e.change = [0.0; 7];
                e.change[change as usize] = 5.0;
                e.revealed = revealed;
            }
        };
        // 11.4: the three entries at the finest grain. SPEC GAP 47: eating what was inside is
        // written as lowering the energy need's level by 0.2; the first two links change no need.
        put(Key { act: A_GRIP, part: gm, target: stone_fb, held: 0, grain: 0 }, 0.0, W_HELD, 0);
        put(Key { act: A_STRIKE, part: gm, target: case_fb, held: stone_fb, grain: 0 }, 0.0, W_OPENED, inner_fb);
        put(Key { act: A_TAKEIN, part: lm, target: inner_fb, held: 0, grain: 0 }, -0.2, W_TAKEN, 0);
    }
    let (depth, grip, push) = {
        let l = w.things[bi].life.as_ref().unwrap();
        (l.plan.habit.budget, l.pr.parts[gp].grip, l.pr.parts[gp].push)
    };
    let gen0 = mean_gen(&w);
    let mut lby6: Vec<(u64, usize, usize, usize)> = vec![];
    let mut performers: HashSet<u64> = HashSet::new();
    let mut hours_near: HashMap<u64, f64> = HashMap::new();
    let mut seeded_died_tick: Option<u64> = None;
    let mut perf_after_death = 0usize;
    let mut years = 0.0;
    let max_h = 3 * YEAR;
    let mut h = 0;
    while h < max_h {
        for _ in 0..6 {
            w.step();
        }
        h += 6;
        for id in std::mem::take(&mut w.hooks.opener_ids) {
            if performers.insert(id) && seeded_died_tick.is_some() {
                perf_after_death += 1;
            }
        }
        if seeded_died_tick.is_none() && w.get(seeded).map(|j| w.things[j].life.is_none()).unwrap_or(true) {
            seeded_died_tick = Some(w.tick);
        }
        let perf_pos: Vec<(f64, f64)> = w.things.iter().filter(|t| !t.gone && t.life.is_some() && performers.contains(&t.id)).map(|t| (t.x, t.y)).collect();
        if !perf_pos.is_empty() {
            for t in w.things.iter() {
                if let Some(l) = &t.life {
                    if !t.gone && is_mover(&l.pr) && !performers.contains(&t.id) {
                        let r = l.pr.sense[0];
                        if perf_pos.iter().any(|&(x, y)| (x - t.x) * (x - t.x) + (y - t.y) * (y - t.y) <= r * r) {
                            *hours_near.entry(t.id).or_insert(0.0) += 6.0;
                        }
                    }
                }
            }
        }
        years = h as f64 / YEAR as f64;
        if h % (YEAR / 4) == 0 {
            lby6.push(census_row(&w));
        }
        if mean_gen(&w) >= gen0 + 1.0 || living(&w) == 0 {
            break;
        }
    }
    let in_range: Vec<u64> = hours_near.keys().cloned().collect();
    let adopted = in_range.iter().filter(|id| performers.contains(id)).count();
    let mut ids: Vec<u64> = in_range.clone();
    for p in &performers {
        if *p != seeded && !ids.contains(p) {
            ids.push(*p);
        }
    }
    ids.sort();
    let kin = |id: u64| -> f64 {
        let mut x = id;
        for _ in 0..1000 {
            if x == seeded {
                return 1.0;
            }
            match w.hooks.parents.get(&x) {
                Some(&p) => x = p,
                None => return 0.0,
            }
        }
        0.0
    };
    let adopt: Vec<f64> = ids.iter().map(|id| performers.contains(id) as u8 as f64).collect();
    let near: Vec<f64> = ids.iter().map(|id| *hours_near.get(id).unwrap_or(&0.0)).collect();
    let kinv: Vec<f64> = ids.iter().map(|&id| kin(id)).collect();
    let share = if in_range.is_empty() { f64::NAN } else { adopted as f64 / in_range.len() as f64 };
    let mut txt = format!(
        "world {}{}: seeded mover (picture {} entries, look-ahead budget {}, grip {:.3} N, push {:.3} N, stone weighs {:.3} N); performers {} (seeded one performed: {}); movers in range of a performer {}, of whom performed {} ({:.0}%); corr(adoption, hours in range) {:.2}, corr(adoption, descent from the seeded one) {:.2}; seeded one died: {}; new performers after its death {}; ran {:.2} years",
        code, if control { " CONTROL (trust 0)" } else { "" }, w.get(seeded).and_then(|j| w.things[j].life.as_ref().map(|l| l.pic.cap)).unwrap_or(0), depth, grip, push,
        stone.parts[0].mass(&w.ch) * w.s.pull, performers.len(), performers.contains(&seeded), in_range.len(), adopted, 100.0 * share, pearson(&adopt, &near), pearson(&adopt, &kinv), seeded_died_tick.is_some(), perf_after_death, years
    );
    txt.push_str(&format!("\n{}", pace(&w, &lby6)));
    if !control && performers.len() >= 3 {
        for i in 0..w.things.len() {
            if performers.contains(&w.things[i].id) && w.things[i].life.is_some() && !w.things[i].gone {
                w.kill(i, 8);
                w.dissolve_thing(i);
            }
        }
        w.books0 = w.books();
        w.light_in = 0.0;
        w.source_en = 0.0;
        for x in w.source_el.iter_mut() { *x = 0.0; }
        w.heat_out = 0.0;
        let g0 = mean_gen(&w);
        let mut next_gen = 0;
        let mut reinvent: Option<f64> = None;
        let mut hh = 0;
        while hh < 40 * YEAR {
            for _ in 0..24 {
                w.step();
            }
            hh += 24;
            let ids = std::mem::take(&mut w.hooks.opener_ids);
            let g = mean_gen(&w);
            if !ids.is_empty() {
                if g < g0 + 1.0 {
                    next_gen += ids.len();
                } else if reinvent.is_none() {
                    reinvent = Some(g - g0);
                }
            }
            if g >= g0 + 20.0 || living(&w) == 0 {
                break;
            }
        }
        txt.push_str(&format!("\n  proof 7 (world {}): after removing every performer, performances in the next generation: {}; reinvented within 20 generations: {}", code, next_gen, match reinvent { Some(g) => format!("yes, after {:.1} generations", g), None => "no".into() }));
    } else if !control {
        txt.push_str(&format!("\n  proof 7 (world {}): not run, the chain never became common (performers {})", code, performers.len()));
    }
    txt
}

// ---------------- proof 10: cost ----------------
pub fn proof10(code: u64, s: &Settings) -> String {
    // no cap any more (11.4 item 19): time each simulated day and file it by the number living
    let mut w = match sim::build(code, s) {
        Some(w) => w,
        None => return format!("world {}: no seeds", code),
    };
    let bins = [200.0f64, 1000.0, 2000.0, 5000.0, 10000.0];
    let mut acc = vec![(0.0f64, 0.0f64); bins.len()];
    let mut all = (0.0, 0.0);
    let mut bytes = 0usize;
    let mut nb = 0usize;
    for _day in 0..(4 * 64) {
        let n0 = living(&w) as f64;
        let t0 = std::time::Instant::now();
        for _ in 0..24 {
            w.step();
        }
        let ns = t0.elapsed().as_nanos() as f64;
        let n = 0.5 * (n0 + living(&w) as f64);
        all.0 += ns;
        all.1 += n * 24.0;
        for (k, &b) in bins.iter().enumerate() {
            if n > 0.8 * b && n < 1.25 * b {
                acc[k].0 += ns;
                acc[k].1 += n * 24.0;
            }
        }
        if living(&w) == 0 {
            break;
        }
    }
    for t in &w.things {
        if let Some(l) = &t.life {
            nb += 1;
            bytes += std::mem::size_of::<Thing>() + std::mem::size_of::<Life>() + t.parts.capacity() * std::mem::size_of::<Part>() + l.pic.entries.capacity() * std::mem::size_of::<Entry>() + l.seen.capacity() * std::mem::size_of::<Seen>() + l.pr.parts.capacity() * std::mem::size_of::<PartProps>() + l.meet_fell.capacity() * 12 + l.takes_by_smell.capacity() * 16 + l.pool.capacity() * 8 + l.others.rows.capacity() * 32 + l.places.rows.capacity() * 40;
        }
    }
    let mut out = format!("  world {} over 4 years: {:.0} ns per living thing per simulated hour on average; {} bytes per individual at the end ({} living)\n", code, all.0 / all.1.max(1.0), if nb > 0 { bytes / nb } else { 0 }, nb);
    for (k, &b) in bins.iter().enumerate() {
        if acc[k].1 > 0.0 {
            out.push_str(&format!("  near {} living: {:.0} ns per living thing per hour\n", b, acc[k].0 / acc[k].1));
        } else {
            out.push_str(&format!("  near {} living: not reached\n", b));
        }
    }
    out
}

// ---------------- the proofs command ----------------
pub fn run_all(s: &Settings, which: &[u32], nworlds: usize, threads: usize, max_years: u64, max_code: u64) {
    println!("Finding {} world codes that pass the seed search...", nworlds);
    let codes = passing_worlds(nworlds, s, threads, max_code);
    println!("World codes: {:?}", codes);
    if codes.is_empty() {
        println!("No world passed the seed search; no proof can run.");
        return;
    }
    let want = |k: u32| which.is_empty() || which.contains(&k);
    if want(1) || want(2) || want(3) || want(5) || want(9) {
        let s2 = s.clone();
        let p9_codes: Vec<u64> = codes.iter().take(3).cloned().collect();
        let p9c = p9_codes.clone();
        let target_hi = if want(9) { 300.0 } else { 100.0 };
        let mut res: Vec<MainOut> = par_map(&codes, threads, move |c| {
            let tg = if p9c.contains(&c) { target_hi } else { 100.0 };
            cached("main", c, || main_run(c, &s2, tg, max_years, p9c.contains(&c)).to_text())
        })
        .iter()
        .map(|t| MainOut::from_text(t))
        .collect();
        res.sort_by_key(|r| r.code);
        if want(1) {
            print_expect(1, "mean energy gained per individual per day rises by at least 30% from generations 1-20 to 80-100 (11.4 item 23), light-feeders and movers separately, in at least 6 of 10 worlds; part count and weight reported at both ends.");
            let mut pass = 0;
            for r in &res {
                if let Some((a, b, c, d)) = r.p1 {
                    let lf_up = if a[0] > 0.0 && b[0] > 0.0 { b[1] / a[1] - 1.0 } else { f64::NAN };
                    let mv_up = if c[0] > 0.0 && d[0] > 0.0 { d[1] / c[1] - 1.0 } else { f64::NAN };
                    let ok = lf_up >= 0.3 && mv_up >= 0.3;
                    if ok {
                        pass += 1;
                    }
                    println!(
                        "world {}: reached mean generation {:.0} in {} years{}. light-feeders gen{}-{}: n {} {:.3} kJ/day parts {:.2} weight {:.4} kg; gen{}-{}: n {} {:.3} kJ/day parts {:.2} weight {:.4} kg; change {:+.0}%. movers early band: n {} {:.3} kJ/day parts {:.2} weight {:.4}; late band: n {} {:.3} parts {:.2} weight {:.4}; change {:+.0}% -> {}",
                        r.code, r.reached_gen, r.years, if r.note.is_empty() { String::new() } else { format!(" ({})", r.note) }, r.early_band.0, r.early_band.1, a[0], a[1], a[2], a[3], r.late_band.0, r.late_band.1, b[0], b[1], b[2], b[3], 100.0 * lf_up, c[0], c[1], c[2], c[3], d[0], d[1], d[2], d[3], 100.0 * mv_up, if ok { "PASS" } else { "MISMATCH" }
                    );
                }
            }
            for r in &res {
                println!("world {}:\n{}", r.code, r.pace);
            }
            println!("Proof 1: {} of {} worlds rose 30% or more in both -> {}", pass, res.len(), if pass >= 6 { "PASS" } else { "MISMATCH" });
        }
        if want(2) {
            print_expect(2, "in worlds whose roll offers at least two distinct energy incomes usable by the starting stocks, at generation 100 (11.4 item 23) two recipe clusters that differ in which Take-up or Run helpers they carry each hold at least 10% of individuals; in at least 3 of 10.");
            let mut pass = 0;
            for r in &res {
                let ok = r.p2_incomes >= 2 && r.p2_groups.len() >= 2;
                if ok {
                    pass += 1;
                }
                println!("world {}: incomes on offer {}; helper sets holding 10%+ at the snapshot: {} {:?} -> {}", r.code, r.p2_incomes, r.p2_groups.len(), r.p2_groups.iter().map(|(k, v)| format!("[{}] {:.0}%", k, 100.0 * v)).collect::<Vec<_>>(), if ok { "PASS" } else { "MISMATCH" });
            }
            println!("Proof 2: {} of {} -> {}", pass, res.len(), if pass >= 3 { "PASS" } else { "MISMATCH" });
        }
        if want(3) {
            print_expect(3, "(a) share of a mover's meetings after which its discomfort fell, compared only within like levels of discomfort (four bands), is higher in the last tenth of life than the first, in at least 8 of 10 worlds. (b) a duplicated part's use over (mode, target features), 50+ generations after duplication, differs clearly from its original's (total variation distance >= 0.5, at least 20 meetings each) in at least one lineage in at least 3 worlds.");
            let (mut pa, mut pb) = (0, 0);
            for r in &res {
                let oka = r.p3a.2 > 0 && r.p3a.1 > r.p3a.0;
                let maxtv = r.p3b.iter().map(|x| x.2).fold(0.0, f64::max);
                let okb = maxtv >= 0.5;
                pa += oka as usize;
                pb += okb as usize;
                println!("world {}: (a) movers with 10+ meetings {}: share fell early {:.3}, late {:.3} -> {}; (b) duplicate/original pairs with 20+ meetings each: {}, largest distance {:.2} -> {}", r.code, r.p3a.2, r.p3a.0, r.p3a.1, if oka { "PASS" } else { "MISMATCH" }, r.p3b.len(), maxtv, if okb { "PASS" } else { "MISMATCH" });
            }
            println!("Proof 3: (a) {} of {} -> {}; (b) {} of {} -> {}", pa, res.len(), if pa >= 8 { "PASS" } else { "MISMATCH" }, pb, res.len(), if pb >= 3 { "PASS" } else { "MISMATCH" });
        }
        if want(5) {
            print_expect(5, "variety of meetings (entropy over mode, own part, target features; Miller-Madow corrected) is higher for movers whose worst need is below the calm threshold than for those above it, in at least 8 of 10 worlds.");
            let mut pass = 0;
            for r in &res {
                let ((hc, nc), (hn, nn)) = r.p5;
                let ok = nc > 0 && nn > 0 && hc > hn;
                pass += ok as usize;
                println!("world {}: calm: {} meetings, entropy {:.2} bits; in need: {} meetings, entropy {:.2} bits -> {}", r.code, nc, hc, nn, hn, if ok { "PASS" } else { "MISMATCH" });
            }
            println!("Proof 5: {} of {} -> {}", pass, res.len(), if pass >= 8 { "PASS" } else { "MISMATCH" });
        }
        if want(9) {
            print_expect(9, "no expectation fixed; per 25 generations over 300 generations (11.4 item 23) in 3 worlds: new recipe clusters, new recurring meeting sequences (2-3 meetings by one individual seen in 5+ individuals, not seen before). Reported whatever it shows.");
            for r in res.iter().filter(|r| p9_codes.contains(&r.code)) {
                println!("world {} (reached mean generation {:.0} in {} years): window-start-generation:new-clusters:new-sequences {:?}", r.code, r.reached_gen, r.years, r.p9.iter().map(|x| format!("{}:{}:{}", x.0, x.1, x.2)).collect::<Vec<_>>());
            }
        }
    }
    if want(4) {
        print_expect(4, "movers that took in a harsh thing once and lived later take in things with that smell at under one third of the rate of same-age kin that never did.");
        let s2 = s.clone();
        let res = par_map(&codes, threads, move |c| cached("p4", c, || proof4(c, &s2, 1, 2)));
        let mut pass = 0;
        for r in &res {
            println!("{}", r);
            if r.ends_with("PASS") {
                pass += 1;
            }
        }
        println!("Proof 4: {} of {} worlds", pass, res.len());
    }
    if want(6) || want(7) {
        print_expect(6, "within one generation over 30% of movers that spent time in sensing range of a performer perform the chain; adoption correlates more with time in range than with descent. Control (trust in watching 0): no performers after the seeded individual dies.");
        print_expect(7, "after every performer is removed, no performers in the next generation; reinvention within 20 generations reported.");
        let s2 = s.clone();
        let res = par_map(&codes, threads, move |c| cached("p67", c, || format!("{}\n  {}", proof67(c, &s2, false), proof67(c, &s2, true))));
        for r in &res {
            println!("{}", r);
        }
    }
    if want(8) {
        print_expect(8, "no expectation; report in how many worlds any mover opens a case by striking it with a held thing, the first generation, whether held things are carried more than 3 cells to a case, and whether any joined thing was used in a meeting.");
        let s2 = s.clone();
        let res = par_map(&codes, threads, move |c| cached("p8", c, || proof8(c, &s2, 300.0, max_years)));
        for r in &res {
            println!("{}", r);
        }
    }
    if want(10) {
        print_expect(10, "none fixed; nanoseconds per living thing per simulated hour at 200, 1000 and 2000, and bytes per individual.");
        println!("{}", cached("p10", codes[0], || proof10(codes[0], s)));
    }
}
