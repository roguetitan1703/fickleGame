//! Section 3: the recipe. Instructions with ancestry marks, expansion into a plan, copying
//! errors, two-parent copying, random recipes for the seed search.

use crate::chem::{Chem, NT};
use crate::rng::Draw;
use crate::settings::Settings;

pub const NNEED: usize = 8;
pub const NEED_NAMES: [&str; NNEED] = ["energy", "liquid", "cold", "hot", "damage", "tired", "alone", "unfamiliar"];
pub const N_ENERGY: usize = 0;

pub const H_TAKE: u8 = 0;
pub const H_RUN: u8 = 1;
pub const H_DISARM: u8 = 2;

#[derive(Clone, Debug, PartialEq)]
pub enum Ins {
    Part {
        parent: u8,
        mirror: bool,
        len: f64,
        wid: f64,
        thick: f64,
        edge: f64,
        joint: f64,
        tissue: [f64; NT],
        incl: u16, // compound index, or u16::MAX for none
        incl_share: f64,
        start: f64, // hours of age
        rate: f64,  // share of target mass per hour
    },
    Repeat { k: u8, n: u8, scale: f64 },
    Helper { kind: u8, target: u16, amount: f64, part: u8 },
    Need { need: u8, comfort: f64, weight: f64 },
    Sketch { act: u8, part: u32, target: u32, held: u32, worst: u8, value: f64, conf: f64, change: u8 },
    Habit { lr: f64, curiosity: f64, depth: u8, trust: f64, mate: u8 },
    Brood { level: f64, young_kg: f64, number: u8, feed_h: f64, mate: bool },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Gene {
    pub mark: u32,
    pub ins: Ins,
}

pub type Recipe = Vec<Gene>;

#[derive(Clone, Debug)]
pub struct PartPlan {
    pub mark: u32,
    pub parent: usize,
    pub len: f64,
    pub wid: f64,
    pub thick: f64,
    pub edge: f64,
    pub joint: f64,
    pub tissue: [f64; NT], // shares, sum 1
    pub incl: Option<usize>,
    pub incl_share: f64,
    pub start: f64,
    pub rate: f64,
    pub helpers: Vec<(u8, usize, f64)>,
}

#[derive(Clone, Debug, Default)]
pub struct Habit {
    pub lr: f64,
    pub curiosity: f64,
    pub depth: u8,
    pub trust: f64,
    pub mate: u8,
}

#[derive(Clone, Debug)]
pub struct Brood {
    pub level: f64,
    pub young_kg: f64,
    pub number: u8,
    pub feed_h: f64,
    pub mate: bool,
}

#[derive(Clone, Debug)]
pub struct Sketch {
    pub act: u8,
    pub part: u32,
    pub target: u32,
    pub held: u32,
    pub worst: u8,
    pub value: f64,
    pub conf: f64,
    pub change: u8,
}

#[derive(Clone, Debug)]
pub struct Plan {
    pub parts: Vec<PartPlan>,
    pub needs: [(f64, f64); NNEED],
    pub sketches: Vec<Sketch>,
    pub habit: Habit,
    pub brood: Option<Brood>,
    pub n_instr: usize,
    pub cluster_key: u64,
    pub helper_set: Vec<(u8, usize)>,
}

fn clamp(x: f64, lo: f64, hi: f64) -> f64 {
    x.max(lo).min(hi)
}

/// Expand a recipe into a plan. Repeat applies to the next k instructions n times; a Repeat
/// inside a repeated block is read as plain (SPEC GAP 10). Mirror makes a second part with the
/// same mark (SPEC GAP 11). Helper.part is an index into the grown parts, modulo their count.
pub fn expand(r: &Recipe, ch: &Chem, s: &Settings) -> Plan {
    let maxp = s.max_parts as usize;
    let mut seq: Vec<(usize, f64)> = Vec::new();
    let mut i = 0;
    while i < r.len() {
        if let Ins::Repeat { k, n, scale } = r[i].ins {
            let k = (k as usize).min(r.len() - i - 1);
            let n = n.max(1) as usize;
            let mut sc = 1.0;
            for _ in 0..n {
                for j in 1..=k {
                    seq.push((i + j, sc));
                }
                sc *= clamp(scale, 0.25, 4.0);
            }
            i += k + 1;
        } else {
            seq.push((i, 1.0));
            i += 1;
        }
    }
    let mut parts: Vec<PartPlan> = Vec::new();
    let mut needs = [(0.0, 0.0); NNEED];
    let mut sketches = Vec::new();
    let mut habit = Habit::default();
    let mut brood = None;
    let mut helpers: Vec<(u8, u16, f64, u8)> = Vec::new();
    for (gi, sc) in seq {
        let g = &r[gi];
        match &g.ins {
            Ins::Part { parent, mirror, len, wid, thick, edge, joint, tissue, incl, incl_share, start, rate } => {
                let copies = if *mirror { 2 } else { 1 };
                for _ in 0..copies {
                    if parts.len() >= maxp {
                        break;
                    }
                    let mut t = [0.0; NT];
                    let tot: f64 = tissue.iter().map(|x| x.max(0.0)).sum();
                    for k in 0..NT {
                        t[k] = if tot > 0.0 { tissue[k].max(0.0) / tot } else { 1.0 / NT as f64 };
                    }
                    let par = if parts.is_empty() { 0 } else { (*parent as usize) % parts.len() };
                    parts.push(PartPlan {
                        mark: g.mark,
                        parent: par,
                        len: clamp(len * sc, 0.001, 5.0),
                        wid: clamp(wid * sc, 0.001, 5.0),
                        thick: clamp(thick * sc, 0.001, 5.0),
                        edge: clamp(*edge, 0.0, 1.0),
                        joint: clamp(*joint, 0.0, 1.0),
                        tissue: t,
                        incl: if (*incl as usize) < ch.nc { Some(*incl as usize) } else { None },
                        incl_share: clamp(*incl_share, 0.0, 0.9),
                        start: start.max(0.0),
                        rate: clamp(*rate, 0.0001, 1.0),
                        helpers: vec![],
                    });
                }
            }
            Ins::Repeat { .. } => {}
            Ins::Helper { kind, target, amount, part } => helpers.push((*kind % 3, *target, amount.max(0.0), *part)),
            Ins::Need { need, comfort, weight } => {
                needs[(*need as usize) % NNEED] = (comfort.max(0.0), weight.max(0.0));
            }
            Ins::Sketch { act, part, target, held, worst, value, conf, change } => sketches.push(Sketch {
                act: *act,
                part: *part,
                target: *target,
                held: *held,
                worst: *worst % NNEED as u8,
                value: *value,
                conf: clamp(*conf, 0.0, 1.0),
                change: *change % 7,
            }),
            Ins::Habit { lr, curiosity, depth, trust, mate } => {
                habit = Habit { lr: clamp(*lr, 0.0, 1.0), curiosity: curiosity.max(0.0), depth: (*depth).min(3), trust: clamp(*trust, 0.0, 1.0), mate: *mate % 7 }
            }
            Ins::Brood { level, young_kg, number, feed_h, mate } => {
                brood = Some(Brood { level: clamp(*level, 0.05, 1.0), young_kg: young_kg.max(1e-5), number: (*number).max(1), feed_h: feed_h.max(0.0), mate: *mate })
            }
        }
    }
    let nreac = ch.reac.len();
    let mut helper_set = Vec::new();
    if !parts.is_empty() {
        let np = parts.len();
        for (kind, target, amount, part) in helpers {
            let tgt = match kind {
                H_RUN => {
                    if nreac == 0 {
                        continue;
                    }
                    target as usize % nreac
                }
                _ => target as usize % (ch.nc + NT),
            };
            parts[part as usize % np].helpers.push((kind, tgt, amount));
            if amount >= 0.1 * s.helper_half && (kind == H_TAKE || kind == H_RUN) {
                helper_set.push((kind, tgt));
            }
        }
    }
    helper_set.sort();
    helper_set.dedup();
    // coarse cluster key: SPEC GAP 12.
    let catcher = parts.iter().any(|p| p.tissue[crate::chem::T_CATCHER] >= 0.05);
    let mover = parts.iter().any(|p| p.tissue[crate::chem::T_MOVER] >= 0.05);
    let pb = match parts.len() {
        0 => 0u64,
        1 => 1,
        2 | 3 => 2,
        _ => 3,
    };
    let mut key = crate::rng::mix(catcher as u64 * 2 + mover as u64 + pb * 4);
    for (k, t) in helper_set.iter() {
        key = crate::rng::mix(key ^ ((*k as u64) << 32 | *t as u64));
    }
    Plan { parts, needs, sketches, habit, brood, n_instr: r.len(), cluster_key: key, helper_set }
}

fn nudge(d: &mut Draw, x: f64) -> f64 {
    x * (1.0 + 0.2 * d.normal())
}

/// One random instruction (seed search and re-aim use the same space).
pub fn random_ins(d: &mut Draw, ch: &Chem, nparts_hint: usize, marks: &[u32]) -> Ins {
    let nsub = (ch.nc + NT) as u16;
    match d.below(7) {
        0 => random_part(d, ch, nparts_hint),
        1 => Ins::Repeat { k: 1 + d.below(3) as u8, n: 1 + d.below(3) as u8, scale: d.range(0.5, 1.5) },
        2 => Ins::Helper {
            kind: d.below(3) as u8,
            target: if d.chance(0.5) || ch.reac.is_empty() { d.below(nsub as usize) as u16 } else { d.below(ch.reac.len()) as u16 },
            amount: d.range(0.1, 3.0),
            part: d.below(nparts_hint.max(1)) as u8,
        },
        3 => Ins::Need { need: d.below(NNEED) as u8, comfort: d.range(0.0, 0.5), weight: d.range(0.0, 2.0) },
        4 => Ins::Sketch {
            act: d.below(9) as u8,
            part: if marks.is_empty() { 0 } else { marks[d.below(marks.len())] },
            target: crate::mind::random_fb(d),
            held: 0,
            worst: d.below(NNEED) as u8,
            value: d.range(-0.05, 0.05),
            conf: d.f(),
            change: d.below(7) as u8,
        },
        5 => Ins::Habit { lr: d.range(0.0, 0.5), curiosity: d.range(0.0, 0.05), depth: d.below(2) as u8, trust: d.f(), mate: d.below(7) as u8 },
        _ => Ins::Brood { level: d.range(0.3, 1.0), young_kg: d.range(0.0005, 0.05), number: 1 + d.below(6) as u8, feed_h: if d.chance(0.5) { 0.0 } else { d.range(0.0, 200.0) }, mate: d.chance(0.2) },
    }
}

pub fn random_part(d: &mut Draw, ch: &Chem, nparts: usize) -> Ins {
    let mut tissue = [0.0; NT];
    for t in tissue.iter_mut() {
        *t = if d.chance(0.4) { d.f() } else { 0.0 };
    }
    let len = d.range(0.005, 0.3);
    Ins::Part {
        parent: d.below(nparts.max(1)) as u8,
        mirror: d.chance(0.3),
        len,
        wid: len * d.range(0.1, 1.0),
        thick: len * d.range(0.02, 1.0),
        edge: d.f() * d.f(),
        joint: d.f(),
        tissue,
        incl: if d.chance(0.2) { d.below(ch.nc) as u16 } else { u16::MAX },
        incl_share: d.range(0.0, 0.5),
        start: if d.chance(0.5) { 0.0 } else { d.range(0.0, 200.0) },
        rate: d.range(0.001, 0.1),
    }
}

pub fn new_mark(d: &mut Draw) -> u32 {
    (d.u() as u32) | 1
}

/// Copying errors (spec 3): nudge (most), shift a timing, re-aim, duplicate a run (new marks),
/// delete. Shares of each kind: SPEC GAP 13.
pub fn copy_with_errors(r: &Recipe, d: &mut Draw, ch: &Chem, s: &Settings) -> (Recipe, u32) {
    let (a, b, _) = copy_with_dups(r, d, ch, s);
    (a, b)
}

/// As `copy_with_errors`, also returning (new mark, original mark) of every duplicated instruction.
pub fn copy_with_dups(r: &Recipe, d: &mut Draw, ch: &Chem, s: &Settings) -> (Recipe, u32, Vec<(u32, u32)>) {
    let mut dups = Vec::new();
    let mut out: Recipe = Vec::with_capacity(r.len() + 2);
    let maxi = s.max_instr as usize;
    let nparts = r.iter().filter(|g| matches!(g.ins, Ins::Part { .. })).count();
    let marks: Vec<u32> = r.iter().filter(|g| matches!(g.ins, Ins::Part { .. })).map(|g| g.mark).collect();
    let mut errors = 0;
    let mut i = 0;
    while i < r.len() {
        if !d.chance(s.err_rate) {
            out.push(r[i].clone());
            i += 1;
            continue;
        }
        errors += 1;
        let kind = d.f();
        if kind < 0.60 {
            let mut g = r[i].clone();
            nudge_ins(&mut g.ins, d);
            out.push(g);
            i += 1;
        } else if kind < 0.70 {
            let mut g = r[i].clone();
            match &mut g.ins {
                Ins::Part { start, .. } => *start = (*start + d.range(-50.0, 50.0)).max(0.0),
                Ins::Brood { feed_h, .. } => *feed_h = (*feed_h + d.range(-50.0, 50.0)).max(0.0),
                _ => nudge_ins(&mut g.ins, d),
            }
            out.push(g);
            i += 1;
        } else if kind < 0.85 {
            let mut g = r[i].clone();
            reaim(&mut g.ins, d, ch, nparts, &marks);
            out.push(g);
            i += 1;
        } else if kind < 0.95 {
            let run = (1 + d.below(3)).min(r.len() - i);
            for j in 0..run {
                out.push(r[i + j].clone());
            }
            if out.len() + run <= maxi {
                for j in 0..run {
                    let m = new_mark(d);
                    dups.push((m, r[i + j].mark));
                    out.push(Gene { mark: m, ins: r[i + j].ins.clone() });
                }
            }
            i += run;
        } else {
            i += 1; // deleted
        }
    }
    out.truncate(maxi);
    (out, errors, dups)
}

fn nudge_ins(ins: &mut Ins, d: &mut Draw) {
    match ins {
        Ins::Part { len, wid, thick, edge, joint, tissue, incl_share, rate, .. } => match d.below(8) {
            0 => *len = nudge(d, *len),
            1 => *wid = nudge(d, *wid),
            2 => *thick = nudge(d, *thick),
            3 => *edge = clamp(*edge + 0.1 * d.normal(), 0.0, 1.0),
            4 => *joint = clamp(*joint + 0.1 * d.normal(), 0.0, 1.0),
            5 => *incl_share = clamp(*incl_share + 0.05 * d.normal(), 0.0, 0.9),
            6 => *rate = nudge(d, *rate),
            _ => {
                let k = d.below(NT);
                tissue[k] = (tissue[k] + 0.1 * d.normal()).max(0.0);
            }
        },
        Ins::Repeat { n, scale, .. } => {
            if d.chance(0.5) {
                *scale = nudge(d, *scale)
            } else {
                *n = ((*n as i32) + if d.chance(0.5) { 1 } else { -1 }).clamp(1, 4) as u8
            }
        }
        Ins::Helper { amount, .. } => *amount = nudge(d, *amount).max(0.0),
        Ins::Need { comfort, weight, .. } => {
            if d.chance(0.5) {
                *comfort = (*comfort + 0.05 * d.normal()).max(0.0)
            } else {
                *weight = nudge(d, *weight).max(0.0)
            }
        }
        Ins::Sketch { value, conf, .. } => {
            if d.chance(0.5) {
                *value += 0.01 * d.normal()
            } else {
                *conf = clamp(*conf + 0.1 * d.normal(), 0.0, 1.0)
            }
        }
        Ins::Habit { lr, curiosity, depth, trust, .. } => match d.below(4) {
            0 => *lr = clamp(*lr + 0.05 * d.normal(), 0.0, 1.0),
            1 => *curiosity = nudge(d, *curiosity).max(0.0),
            2 => *depth = ((*depth as i32) + if d.chance(0.5) { 1 } else { -1 }).clamp(0, 3) as u8,
            _ => *trust = clamp(*trust + 0.1 * d.normal(), 0.0, 1.0),
        },
        Ins::Brood { level, young_kg, number, .. } => match d.below(3) {
            0 => *level = clamp(*level + 0.05 * d.normal(), 0.05, 1.0),
            1 => *young_kg = nudge(d, *young_kg).max(1e-5),
            _ => *number = ((*number as i32) + if d.chance(0.5) { 1 } else { -1 }).clamp(1, 20) as u8,
        },
    }
}

fn reaim(ins: &mut Ins, d: &mut Draw, ch: &Chem, nparts: usize, marks: &[u32]) {
    match ins {
        Ins::Part { parent, incl, .. } => {
            if d.chance(0.5) {
                *parent = d.below(nparts.max(1)) as u8
            } else {
                *incl = if d.chance(0.2) { u16::MAX } else { d.below(ch.nc) as u16 }
            }
        }
        Ins::Helper { kind, target, part, .. } => {
            if d.chance(0.7) {
                *target = if *kind == H_RUN && !ch.reac.is_empty() { d.below(ch.reac.len()) as u16 } else { d.below(ch.nc + NT) as u16 }
            } else {
                *part = d.below(nparts.max(1)) as u8
            }
        }
        Ins::Need { need, .. } => *need = d.below(NNEED) as u8,
        Ins::Sketch { part, target, act, .. } => match d.below(3) {
            0 => *target = crate::mind::reaim_fb(*target, d),
            1 => {
                if !marks.is_empty() {
                    *part = marks[d.below(marks.len())]
                }
            }
            _ => *act = d.below(9) as u8,
        },
        Ins::Habit { mate, .. } => *mate = d.below(7) as u8,
        Ins::Brood { mate, .. } => *mate = !*mate,
        Ins::Repeat { k, .. } => *k = 1 + d.below(4) as u8,
    }
}

/// Two parents: sections matched by ancestry marks, each taken from one or the other.
/// Returns the young's recipe and the share of sections with no match.
/// SPEC GAP 14: unmatched sections of the bearer are kept, of the mate dropped.
pub fn cross(a: &Recipe, b: &Recipe, d: &mut Draw) -> (Recipe, f64) {
    let mut out = Vec::with_capacity(a.len());
    let mut matched = 0usize;
    for g in a {
        if let Some(h) = b.iter().find(|h| h.mark == g.mark) {
            matched += 1;
            out.push(if d.chance(0.5) { g.clone() } else { h.clone() });
        } else {
            out.push(g.clone());
        }
    }
    let union = a.len() + b.len() - matched;
    let unmatched = union - matched;
    (out, if union == 0 { 0.0 } else { unmatched as f64 / union as f64 })
}

pub fn describe(r: &Recipe, ch: &Chem) -> String {
    let mut s = String::new();
    for g in r {
        let line = match &g.ins {
            Ins::Part { parent, mirror, len, wid, thick, tissue, incl, start, .. } => {
                let mut ts = String::new();
                let tot: f64 = tissue.iter().map(|x| x.max(0.0)).sum::<f64>().max(1e-9);
                for k in 0..NT {
                    if tissue[k] / tot >= 0.05 {
                        ts.push_str(&format!("{} {:.0}% ", crate::chem::TISSUE_NAMES[k], 100.0 * tissue[k] / tot));
                    }
                }
                format!(
                    "part on {}{} {:.3}x{:.3}x{:.3} m [{}]{} from age {:.0} h",
                    parent, if *mirror { " mirrored" } else { "" }, len, wid, thick, ts.trim(),
                    if (*incl as usize) < ch.nc { format!(" holding {}", ch.comp_name(*incl as usize)) } else { String::new() }, start
                )
            }
            Ins::Repeat { k, n, scale } => format!("repeat next {} x{} scale {:.2}", k, n, scale),
            Ins::Helper { kind, target, amount, part } => {
                let kn = ["take up", "run", "disarm"][(*kind % 3) as usize];
                let t = *target as usize;
                let tn = if *kind % 3 == H_RUN { format!("reaction {}", t % ch.reac.len().max(1)) } else if t % (ch.nc + NT) < ch.nc { ch.comp_name(t % (ch.nc + NT)) } else { format!("tissue {}", crate::chem::TISSUE_NAMES[t % (ch.nc + NT) - ch.nc]) };
                format!("helper {} {} amount {:.2} in part {}", kn, tn, amount, part)
            }
            Ins::Need { need, comfort, weight } => format!("need {} comfort {:.2} weight {:.2}", NEED_NAMES[*need as usize % NNEED], comfort, weight),
            Ins::Sketch { act, value, conf, .. } => format!("sketch act {} value {:.3} conf {:.2}", act, value, conf),
            Ins::Habit { lr, curiosity, depth, trust, .. } => format!("habit learn {:.2} curiosity {:.3} depth {} trust {:.2}", lr, curiosity, depth, trust),
            Ins::Brood { level, young_kg, number, mate, .. } => format!("brood at {:.2} young {:.4} kg x{}{}", level, young_kg, number, if *mate { " with mate" } else { "" }),
        };
        s.push_str(&format!("  [{:08x}] {}\n", g.mark, line));
    }
    s
}
