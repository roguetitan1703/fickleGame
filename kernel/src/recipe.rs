//! Section 3 with 11.2: a fixed head (brood, needs, habits of mind) and a list of Part, Repeat,
//! Helper and Sketch instructions with ancestry marks; expansion into a plan; copying errors;
//! two-parent copying; random recipes for the seed search.

use crate::chem::{Chem, NT};
use crate::rng::Draw;
use crate::settings::Settings;

pub const NNEED: usize = 9;
pub const NEED_NAMES: [&str; NNEED] = ["energy", "liquid", "cold", "hot", "damage", "tired", "alone", "unfamiliar", "brood"];
pub const N_BROOD: usize = 8;

pub const H_TAKE: u8 = 0;
pub const H_RUN: u8 = 1;
pub const H_DISARM: u8 = 2;
pub const H_KEEP: u8 = 3;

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
        incl_share: f64, // room for inclusions (filled by Keep helpers)
        start: f64,
        rate: f64,
    },
    Repeat { k: u8, n: u8, scale: f64 },
    Helper { kind: u8, target: u16, amount: f64, part: u8 },
    /// An inborn entry: this act, with this part, on a thing like this, holding this, changes
    /// need `need` by `value`, with confidence `conf`, and usually does `change` to the world.
    Sketch { act: u8, part: u32, target: u32, held: u32, need: u8, value: f64, conf: f64, change: u8 },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Gene {
    pub mark: u32,
    pub ins: Ins,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Habit {
    pub lr: f64,
    pub curiosity: f64,
    pub budget: u8, // extra imagined steps per decision (11.3 item 17)
    pub trust: f64,
    pub mate: u8,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Brood {
    pub level: f64,
    pub young_kg: f64,
    pub number: u8,
    pub feed_h: f64,
    pub mate: bool,
}

/// 11.2 item 7: the fixed head. Its numbers vary by copying error; it cannot be lost or doubled.
#[derive(Clone, Debug, PartialEq)]
pub struct Head {
    pub brood: Brood,
    pub needs: [(f64, f64); NNEED],
    pub habit: Habit,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Recipe {
    pub head: Head,
    pub genes: Vec<Gene>,
}

#[derive(Clone, Debug)]
pub struct PartPlan {
    pub mark: u32,
    pub parent: usize,
    pub len: f64,
    pub wid: f64,
    pub thick: f64,
    pub edge: f64,
    pub joint: f64,
    pub tissue: [f64; NT],
    pub incl_share: f64,
    pub start: f64,
    pub rate: f64,
    pub helpers: Vec<(u8, usize, f64)>,
}

#[derive(Clone, Debug)]
pub struct Sketch {
    pub act: u8,
    pub part: u32,
    pub target: u32,
    pub held: u32,
    pub need: u8,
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
    /// Keep helpers: (compound, destination part, amount)
    pub keeps: Vec<(usize, usize, f64)>,
    /// 14.2: full count of bodies per record
    pub full_n: u64,
}

fn clamp(x: f64, lo: f64, hi: f64) -> f64 {
    x.max(lo).min(hi)
}

fn clamp_head(h: &Head) -> Head {
    let b = &h.brood;
    let mut needs = h.needs;
    for n in needs.iter_mut() {
        n.0 = n.0.max(0.0);
        n.1 = n.1.max(0.0);
    }
    Head {
        brood: Brood { level: clamp(b.level, 0.05, 1.0), young_kg: b.young_kg.max(1e-5), number: b.number.max(1), feed_h: b.feed_h.max(0.0), mate: b.mate },
        needs,
        habit: Habit { lr: clamp(h.habit.lr, 0.0, 1.0), curiosity: h.habit.curiosity.max(0.0), budget: h.habit.budget.min(8), trust: clamp(h.habit.trust, 0.0, 1.0), mate: h.habit.mate % 7 },
    }
}

/// Expand a recipe into a plan. Repeat applies to the next k instructions n times; a Repeat
/// inside a repeated block is read as plain (SPEC GAP 10). Mirror makes a second part with the
/// same mark (SPEC GAP 11). Helper.part is an index into the grown parts, modulo their count.
pub fn expand(r: &Recipe, ch: &Chem, s: &Settings) -> Plan {
    let maxp = s.max_parts as usize;
    let g = &r.genes;
    let mut seq: Vec<(usize, f64)> = Vec::new();
    let mut i = 0;
    while i < g.len() {
        if let Ins::Repeat { k, n, scale } = g[i].ins {
            let k = (k as usize).min(g.len() - i - 1);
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
    let head = clamp_head(&r.head);
    let mut parts: Vec<PartPlan> = Vec::new();
    let mut sketches = Vec::new();
    let mut helpers: Vec<(u8, u16, f64, u8)> = Vec::new();
    for (gi, sc) in seq {
        let gene = &g[gi];
        match &gene.ins {
            Ins::Part { parent, mirror, len, wid, thick, edge, joint, tissue, incl_share, start, rate } => {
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
                        mark: gene.mark,
                        parent: par,
                        len: clamp(len * sc, 0.001, 5.0),
                        wid: clamp(wid * sc, 0.001, 5.0),
                        thick: clamp(thick * sc, 0.0005, 5.0),
                        edge: clamp(*edge, 0.0, 1.0),
                        joint: clamp(*joint, 0.0, 1.0),
                        tissue: t,
                        incl_share: clamp(*incl_share, 0.0, 0.9),
                        start: start.max(0.0),
                        rate: clamp(*rate, 0.0001, 1.0),
                        helpers: vec![],
                    });
                }
            }
            Ins::Repeat { .. } => {}
            Ins::Helper { kind, target, amount, part } => helpers.push((*kind % 4, *target, amount.max(0.0), *part)),
            Ins::Sketch { act, part, target, held, need, value, conf, change } => sketches.push(Sketch {
                act: *act,
                part: *part,
                target: *target,
                held: *held,
                need: *need % NNEED as u8,
                value: *value,
                conf: clamp(*conf, 0.0, 1.0),
                change: *change % 7,
            }),
        }
    }
    let nreac = ch.reac.len();
    let mut helper_set = Vec::new();
    let mut keeps = Vec::new();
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
                H_KEEP => target as usize % ch.nc,
                _ => target as usize % (ch.nc + NT),
            };
            if kind == H_KEEP {
                // SPEC GAP 55: a Keep helper acts on what any lined part takes in, and lays the
                // compound down in part P (its part field) up to P's room for inclusions.
                keeps.push((tgt, part as usize % np, amount));
            } else {
                parts[part as usize % np].helpers.push((kind, tgt, amount));
            }
            if amount >= 0.1 * s.helper_half && (kind == H_TAKE || kind == H_RUN) {
                helper_set.push((kind, tgt));
            }
        }
    }
    helper_set.sort();
    helper_set.dedup();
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
    // 14.2: N = max(1, round(cover x cell ground area / adult footprint)). SPEC GAP 78: the
    // footprint is the summed top area (length x width) of the full-grown parts.
    let foot: f64 = parts.iter().map(|p| p.len * p.wid).sum();
    let full_n = if foot > 0.0 { ((s.cover * crate::field::CELL_M * crate::field::CELL_M / foot).round() as u64).max(1) } else { 1 };
    Plan { parts, needs: head.needs, sketches, habit: head.habit.clone(), brood: Some(head.brood.clone()), n_instr: g.len() + 3, cluster_key: key, helper_set, keeps, full_n }
}

fn nudge(d: &mut Draw, x: f64) -> f64 {
    x * (1.0 + 0.2 * d.normal())
}

pub fn random_head(d: &mut Draw) -> Head {
    let mut needs = [(0.0, 0.0); NNEED];
    for n in needs.iter_mut() {
        *n = (d.range(0.0, 0.5), d.range(0.0, 2.0));
    }
    Head {
        brood: Brood { level: d.range(0.3, 1.0), young_kg: d.range(0.0005, 0.05), number: 1 + d.below(6) as u8, feed_h: if d.chance(0.5) { 0.0 } else { d.range(0.0, 200.0) }, mate: d.chance(0.2) },
        needs,
        habit: Habit { lr: d.range(0.0, 0.5), curiosity: d.range(0.0, 0.05), budget: d.below(2) as u8, trust: d.f(), mate: d.below(7) as u8 },
    }
}

/// One random list instruction (seed search, re-aim and the new-instruction error).
pub fn random_ins(d: &mut Draw, ch: &Chem, nparts_hint: usize, marks: &[u32]) -> Ins {
    let nsub = (ch.nc + NT) as u16;
    match d.below(4) {
        0 => random_part(d, ch, nparts_hint),
        1 => Ins::Repeat { k: 1 + d.below(3) as u8, n: 1 + d.below(3) as u8, scale: d.range(0.5, 1.5) },
        2 => {
            let kind = d.below(4) as u8;
            Ins::Helper {
                kind,
                target: if kind == H_RUN && !ch.reac.is_empty() { d.below(ch.reac.len()) as u16 } else if kind == H_KEEP { d.below(ch.nc) as u16 } else { d.below(nsub as usize) as u16 },
                amount: d.range(0.1, 3.0),
                part: d.below(nparts_hint.max(1)) as u8,
            }
        }
        _ => Ins::Sketch {
            act: d.below(10) as u8,
            part: if marks.is_empty() { 0 } else { marks[d.below(marks.len())] },
            target: crate::mind::random_fb(d),
            held: 0,
            need: d.below(NNEED) as u8,
            value: d.range(-0.05, 0.05),
            conf: d.f(),
            change: d.below(7) as u8,
        },
    }
}

/// 11.2 item 8: a new instruction with small random values.
fn small_new(d: &mut Draw, ch: &Chem, nparts: usize, marks: &[u32]) -> Ins {
    let mut ins = random_ins(d, ch, nparts, marks);
    match &mut ins {
        Ins::Part { len, wid, thick, rate, .. } => {
            *len *= 0.2;
            *wid *= 0.2;
            *thick *= 0.2;
            *rate *= 0.5;
        }
        Ins::Helper { amount, .. } => *amount = d.range(0.01, 0.2),
        Ins::Sketch { value, conf, .. } => {
            *value *= 0.2;
            *conf *= 0.2;
        }
        Ins::Repeat { n, .. } => *n = 1,
    }
    ins
}

pub fn random_part(d: &mut Draw, _ch: &Chem, nparts: usize) -> Ins {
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
        incl_share: if d.chance(0.3) { d.range(0.0, 0.5) } else { 0.0 },
        start: if d.chance(0.5) { 0.0 } else { d.range(0.0, 200.0) },
        rate: d.range(0.001, 0.1),
    }
}

pub fn new_mark(d: &mut Draw) -> u32 {
    (d.u() as u32) | 1
}

fn nudge_head(h: &mut Head, d: &mut Draw, s: &Settings) -> u32 {
    let mut errs = 0;
    if d.chance(s.err_rate) {
        errs += 1;
        let b = &mut h.brood;
        match d.below(5) {
            0 => b.level = clamp(b.level + 0.05 * d.normal(), 0.05, 1.0),
            1 => b.young_kg = nudge(d, b.young_kg).max(1e-5),
            2 => b.number = ((b.number as i32) + if d.chance(0.5) { 1 } else { -1 }).clamp(1, 20) as u8,
            3 => b.feed_h = (b.feed_h + d.range(-50.0, 50.0)).max(0.0),
            _ => {
                if d.chance(0.1) {
                    b.mate = !b.mate
                } else {
                    b.level = clamp(b.level + 0.05 * d.normal(), 0.05, 1.0)
                }
            }
        }
    }
    for k in 0..NNEED {
        if d.chance(s.err_rate) {
            errs += 1;
            if d.chance(0.5) {
                h.needs[k].0 = (h.needs[k].0 + 0.05 * d.normal()).max(0.0);
            } else {
                h.needs[k].1 = nudge(d, h.needs[k].1).max(0.0);
            }
        }
    }
    if d.chance(s.err_rate) {
        errs += 1;
        let a = &mut h.habit;
        match d.below(5) {
            0 => a.lr = clamp(a.lr + 0.05 * d.normal(), 0.0, 1.0),
            1 => a.curiosity = nudge(d, a.curiosity).max(0.0),
            2 => a.budget = ((a.budget as i32) + if d.chance(0.5) { 1 } else { -1 }).clamp(0, 8) as u8,
            3 => a.trust = clamp(a.trust + 0.1 * d.normal(), 0.0, 1.0),
            _ => a.mate = d.below(7) as u8,
        }
    }
    errs
}

pub fn copy_with_errors(r: &Recipe, d: &mut Draw, ch: &Chem, s: &Settings) -> (Recipe, u32) {
    let (a, b, _) = copy_with_dups(r, d, ch, s);
    (a, b)
}

/// Copying errors (spec 3 with 11.2): on the head, nudges only; on the list, nudge (most),
/// shift a timing, re-aim, duplicate a run (new marks), delete, and rarest a new instruction.
/// Shares: SPEC GAP 13. Returns (new mark, original mark) of every duplicated instruction.
pub fn copy_with_dups(r: &Recipe, d: &mut Draw, ch: &Chem, s: &Settings) -> (Recipe, u32, Vec<(u32, u32)>) {
    let mut dups = Vec::new();
    let mut head = r.head.clone();
    let mut errors = nudge_head(&mut head, d, s);
    let g = &r.genes;
    let mut out: Vec<Gene> = Vec::with_capacity(g.len() + 2);
    let maxi = s.max_instr as usize;
    let nparts = g.iter().filter(|x| matches!(x.ins, Ins::Part { .. })).count();
    let marks: Vec<u32> = g.iter().filter(|x| matches!(x.ins, Ins::Part { .. })).map(|x| x.mark).collect();
    let mut i = 0;
    while i < g.len() {
        if !d.chance(s.err_rate) {
            out.push(g[i].clone());
            i += 1;
            continue;
        }
        errors += 1;
        let kind = d.f();
        if kind < 0.60 {
            let mut x = g[i].clone();
            nudge_ins(&mut x.ins, d);
            out.push(x);
            i += 1;
        } else if kind < 0.70 {
            let mut x = g[i].clone();
            match &mut x.ins {
                Ins::Part { start, .. } => *start = (*start + d.range(-50.0, 50.0)).max(0.0),
                _ => nudge_ins(&mut x.ins, d),
            }
            out.push(x);
            i += 1;
        } else if kind < 0.84 {
            let mut x = g[i].clone();
            reaim(&mut x.ins, d, ch, nparts, &marks);
            out.push(x);
            i += 1;
        } else if kind < 0.93 {
            let run = (1 + d.below(3)).min(g.len() - i);
            for j in 0..run {
                out.push(g[i + j].clone());
            }
            if out.len() + run <= maxi {
                for j in 0..run {
                    let m = new_mark(d);
                    dups.push((m, g[i + j].mark));
                    out.push(Gene { mark: m, ins: g[i + j].ins.clone() });
                }
            }
            i += run;
        } else if kind < 0.98 {
            i += 1; // deleted
        } else {
            out.push(g[i].clone());
            if out.len() < maxi {
                let ins = small_new(d, ch, nparts, &marks);
                out.push(Gene { mark: new_mark(d), ins });
            }
            i += 1;
        }
    }
    out.truncate(maxi);
    (Recipe { head, genes: out }, errors, dups)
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
        Ins::Sketch { value, conf, .. } => {
            if d.chance(0.5) {
                *value += 0.01 * d.normal()
            } else {
                *conf = clamp(*conf + 0.1 * d.normal(), 0.0, 1.0)
            }
        }
    }
}

fn reaim(ins: &mut Ins, d: &mut Draw, ch: &Chem, nparts: usize, marks: &[u32]) {
    match ins {
        Ins::Part { parent, .. } => *parent = d.below(nparts.max(1)) as u8,
        Ins::Helper { kind, target, part, .. } => {
            if d.chance(0.7) {
                *target = if *kind == H_RUN && !ch.reac.is_empty() { d.below(ch.reac.len()) as u16 } else if *kind == H_KEEP { d.below(ch.nc) as u16 } else { d.below(ch.nc + NT) as u16 }
            } else {
                *part = d.below(nparts.max(1)) as u8
            }
        }
        Ins::Sketch { part, target, act, need, .. } => match d.below(4) {
            0 => *target = crate::mind::reaim_fb(*target, d),
            1 => {
                if !marks.is_empty() {
                    *part = marks[d.below(marks.len())]
                }
            }
            2 => *need = d.below(NNEED) as u8,
            _ => *act = d.below(10) as u8,
        },
        Ins::Repeat { k, .. } => *k = 1 + d.below(4) as u8,
    }
}

/// Two parents: head blocks from one or the other; list sections matched by ancestry marks.
/// Returns the young's recipe and the share of list sections with no match.
/// SPEC GAP 14: unmatched sections of the bearer are kept, of the mate dropped.
pub fn cross(a: &Recipe, b: &Recipe, d: &mut Draw) -> (Recipe, f64) {
    let head = Head {
        brood: if d.chance(0.5) { a.head.brood.clone() } else { b.head.brood.clone() },
        needs: if d.chance(0.5) { a.head.needs } else { b.head.needs },
        habit: if d.chance(0.5) { a.head.habit.clone() } else { b.head.habit.clone() },
    };
    let mut out = Vec::with_capacity(a.genes.len());
    let mut matched = 0usize;
    for g in &a.genes {
        if let Some(h) = b.genes.iter().find(|h| h.mark == g.mark) {
            matched += 1;
            out.push(if d.chance(0.5) { g.clone() } else { h.clone() });
        } else {
            out.push(g.clone());
        }
    }
    let union = a.genes.len() + b.genes.len() - matched;
    let unmatched = union - matched;
    (Recipe { head, genes: out }, if union == 0 { 0.0 } else { unmatched as f64 / union as f64 })
}

pub fn describe(r: &Recipe, ch: &Chem) -> String {
    let h = &r.head;
    let mut s = format!(
        "  head: brood at {:.2} young {:.4} kg x{}{} fed {:.0} h; habit learn {:.2} curiosity {:.3} look-ahead budget {} trust {:.2}\n  needs:",
        h.brood.level, h.brood.young_kg, h.brood.number, if h.brood.mate { " with mate" } else { "" }, h.brood.feed_h, h.habit.lr, h.habit.curiosity, h.habit.budget, h.habit.trust
    );
    for k in 0..NNEED {
        s.push_str(&format!(" {} {:.2}/{:.2}", NEED_NAMES[k], h.needs[k].0, h.needs[k].1));
    }
    s.push('\n');
    for g in &r.genes {
        let line = match &g.ins {
            Ins::Part { parent, mirror, len, wid, thick, tissue, incl_share, start, .. } => {
                let mut ts = String::new();
                let tot: f64 = tissue.iter().map(|x| x.max(0.0)).sum::<f64>().max(1e-9);
                for k in 0..NT {
                    if tissue[k] / tot >= 0.05 {
                        ts.push_str(&format!("{} {:.0}% ", crate::chem::TISSUE_NAMES[k], 100.0 * tissue[k] / tot));
                    }
                }
                format!("part on {}{} {:.3}x{:.3}x{:.4} m [{}] room {:.0}% from age {:.0} h", parent, if *mirror { " mirrored" } else { "" }, len, wid, thick, ts.trim(), 100.0 * incl_share, start)
            }
            Ins::Repeat { k, n, scale } => format!("repeat next {} x{} scale {:.2}", k, n, scale),
            Ins::Helper { kind, target, amount, part } => {
                let kn = ["take up", "run", "disarm", "keep"][(*kind % 4) as usize];
                let t = *target as usize;
                let tn = if *kind % 4 == H_RUN {
                    format!("reaction {}", t % ch.reac.len().max(1))
                } else if *kind % 4 == H_KEEP {
                    ch.comp_name(t % ch.nc)
                } else if t % (ch.nc + NT) < ch.nc {
                    ch.comp_name(t % (ch.nc + NT))
                } else {
                    format!("tissue {}", crate::chem::TISSUE_NAMES[t % (ch.nc + NT) - ch.nc])
                };
                format!("helper {} {} amount {:.2} {} part {}", kn, tn, amount, if *kind % 4 == H_KEEP { "into" } else { "in" }, part)
            }
            Ins::Sketch { act, need, value, conf, .. } => format!("sketch act {} need {} {:+.3} conf {:.2}", act, NEED_NAMES[*need as usize % NNEED], value, conf),
        };
        s.push_str(&format!("  [{:08x}] {}\n", g.mark, line));
    }
    s
}
