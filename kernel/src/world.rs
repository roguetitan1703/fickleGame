//! Things, bodies, the hourly step, growth, breeding, death and the books.

use crate::chem::*;
use crate::field::{Field, CELL_M};
use crate::mind::*;
use crate::recipe::*;
use crate::rng::{cbrt, h4, p, p075, Draw};
use crate::settings::Settings;
use std::collections::HashMap;
use std::rc::Rc;

pub const NOPART: usize = usize::MAX;

#[derive(Clone, Debug)]
pub struct Part {
    pub mark: u32,
    pub parent: usize,
    pub len: f64,
    pub wid: f64,
    pub thick: f64,
    pub edge: f64,
    pub joint: f64,
    pub tissue: [f64; NT], // kg
    pub comp: Vec<(usize, f64)>, // mol
    pub damage: f64,
    pub extra_e: f64, // kJ held in a dead body's store
}

impl Part {
    pub fn tissue_kg(&self) -> f64 {
        self.tissue.iter().sum()
    }
    pub fn mass(&self, ch: &Chem) -> f64 {
        self.tissue_kg() + self.comp.iter().map(|&(c, m)| m * ch.comp[c].kg_per_mol).sum::<f64>()
    }
    pub fn hardness(&self, ch: &Chem) -> f64 {
        // SPEC GAP 15: a part's hardness is the mass-weighted mean of its makeup.
        let tk = self.tissue_kg();
        let mut m = tk;
        let mut h = tk * ch.living_bulk.hardness;
        for &(c, mol) in &self.comp {
            let k = mol * ch.comp[c].kg_per_mol;
            m += k;
            h += k * ch.comp[c].bulk.hardness;
        }
        if m > 0.0 { h / m } else { ch.living_bulk.hardness }
    }
    pub fn sticky(&self, ch: &Chem) -> f64 {
        let tk = self.tissue_kg();
        let mut m = tk;
        let mut h = tk * ch.living_bulk.sticky;
        for &(c, mol) in &self.comp {
            let k = mol * ch.comp[c].kg_per_mol;
            m += k;
            h += k * ch.comp[c].bulk.sticky;
        }
        if m > 0.0 { h / m } else { 0.0 }
    }
    pub fn add_comp(&mut self, c: usize, mol: f64) {
        if let Some(x) = self.comp.iter_mut().find(|x| x.0 == c) {
            x.1 += mol;
        } else {
            self.comp.push((c, mol));
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Look {
    pub mass: f64,
    pub colour: [f64; 3],
    pub smell: u8,
    pub hard: f64,
    pub maxdim: f64,
    pub radius: f64,
}

#[derive(Clone, Debug, Default)]
pub struct PartProps {
    pub mass: f64,
    pub reach: f64,
    pub push: f64,
    pub grip: f64,
    pub hard: f64,
    pub area: f64,
    pub lining_vol: f64,
    pub lining_area: f64,
    pub present: bool,
    pub similar: Vec<usize>, // other parts, most similar first
}

#[derive(Clone, Debug, Default)]
pub struct Props {
    pub mass: f64,
    pub ecap: f64,
    pub wcap: f64,
    pub surface: f64,
    pub cover_th: f64,
    pub catcher_area: f64,
    pub nerve_kg: f64,
    pub mover_kg: f64,
    pub soundmaker: f64,
    pub power: f64,
    pub v_ground: f64,
    pub v_liquid: f64,
    pub v_air: f64,
    pub sinks: bool,
    pub drag: f64,
    pub sense: [f64; 4],
    pub parts: Vec<PartProps>,
    pub rest_w: f64,
    pub upkeep_w: f64,
    /// per part: take-up strength for each compound and tissue, disarm strength per compound
    pub take: Vec<Vec<f64>>,
    pub dis: Vec<Vec<f64>>,
    pub pic_cap: usize,
    /// worked-out top above the ground (SPEC GAP 75: the root lies on the ground, its thickness
    /// up; every other part stands up along its length, so the top is the root's thickness plus
    /// the longest chain of lengths from the root)
    pub height: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tgt {
    None,
    Thing(u64),
    Cell(usize),
    Place(u16),
}

#[derive(Clone, Debug)]
pub struct Cur {
    pub act: u8,
    pub part: usize,
    pub tgt: Tgt,
    pub key: Key,
    pub d_before: f64,
    pub lv_before: [f64; NNEED],
    pub pred_dd: f64,
    pub hours_left: f64,
    pub interrupted: bool,
    pub change: u8,
    pub revealed: u32,
    pub tfb: u32,
}

#[derive(Clone, Debug)]
pub struct Seen {
    pub tgt: Tgt,
    pub fb: u32,
    pub dist: f64,
    pub sal: f64,
    pub living_like: bool,
    pub sig: u32,
}

#[derive(Clone, Debug)]
pub struct Life {
    pub rid: usize,
    pub plan: Rc<Plan>,
    pub age: f64,
    pub gen: u32,
    pub parent: u64,
    pub lineage: u64,
    pub birth: u64,
    pub e: f64,
    pub pool: Vec<f64>,
    pub water: f64,
    pub tb: f64,
    pub tired: f64,
    pub alone: f64,
    pub unfam: f64,
    pub out_h: f64,
    pub last_harsh: bool,
    pub pr: Props,
    pub dirty: bool,
    pub pic: Picture,
    pub others: Others,
    pub places: Places,
    pub held: u64,
    pub cur: Option<Cur>,
    pub pending_onward: Option<([Key; 4], f64)>,
    pub brood_p: f64,
    pub heading: (f64, f64),
    pub young: Vec<(u64, u64)>,
    pub seen: Vec<Seen>,
    pub hurt_now: bool,
    // statistics
    pub gained: f64,
    pub gained_food: f64,
    pub gained_tissue: f64,
    pub meets: u32,
    pub meet_fell: Vec<(f32, bool, u8)>,
    pub harsh_meals: Vec<(u64, u8)>, // tick, smell class of a harsh thing taken in
    pub takes_by_smell: Vec<(u64, u8)>,
    pub kids: u32,
    pub recent_meets: Vec<u64>, // packed sequence tokens for proof 9
}

#[derive(Clone, Debug)]
pub struct Thing {
    pub id: u64,
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub parts: Vec<Part>,
    pub inside: Vec<Thing>,
    pub life: Option<Box<Life>>,
    pub held_by: u64,
    pub gone: bool,
    pub signal: (u8, u8, u64),
    pub look: Look,
    pub look_dirty: bool,
    pub joined: bool,
    pub made: u64,
    /// 14.1: the number of identical bodies this record stands for
    pub n: u64,
    /// 15.3: the plan of the living record a dead record came from (dead records of one recipe join)
    pub of_plan: Option<Rc<Plan>>,
}

#[derive(Clone, Debug, Default)]
pub struct YearStats {
    pub births: u64,
    pub birth_records: u64,
    pub death_bodies: [u64; 9],
    pub births_failed_full: u64,
    pub deaths: [u64; 9],
    pub acts: [u64; 11],
    pub light_in: f64,
    pub food_in: f64,
}
pub const DEATH_NAMES: [&str; 9] = ["starved", "wear", "thirst", "heat/cold", "struck", "harsh", "eaten", "broke", "other"];

pub struct World {
    pub code: u64,
    pub s: Rc<Settings>,
    pub ch: Chem,
    pub f: Field,
    pub things: Vec<Thing>,
    pub index: HashMap<u64, usize>,
    pub recipes: Vec<Option<(Rc<Recipe>, Rc<Plan>, u32, u32)>>, // recipe, plan, cluster id, users
    pub free_recipes: Vec<usize>,
    pub clusters: HashMap<u64, u32>,
    pub cluster_first: Vec<u64>,
    pub tick: u64,
    pub next_id: u64,
    pub books0: (Vec<f64>, f64),
    pub light_in: f64,
    pub heat_out: f64,
    pub grid: Vec<Vec<u32>>,
    pub ys: YearStats,
    pub hooks: Hooks,
    pub living: usize,
    pub vent_cells: Vec<usize>,
    pub source_el: Vec<f64>,
    pub source_en: f64,
    /// living things that can learn by watching (picture room and trust), counted each day
    pub watchers: usize,
    pub light_a: Vec<f64>,
    pub light_s: Vec<f64>,
    /// 13.4: in a search trial, passing 50,000 fails the candidate instead of stopping
    pub soft_stop: bool,
    pub overflow: bool,
    /// 14.4: pairs meeting in the current meeting
    pub pairs: u64,
    /// 15.3: joins made so far
    pub joins: u64,
    /// 15.2: bodies of the record living this hour that die of hunger or thirst at its end, by cause
    pub thin: [u64; 9],
}

/// Recording hooks for the meeting log and the proofs.
#[derive(Default)]
pub struct Hooks {
    pub log: Option<std::io::BufWriter<std::fs::File>>,
    pub meetings: Vec<MeetRec>,
    pub keep_meetings: bool,
    pub dead: Vec<DeadRec>,
    pub keep_dead: bool,
    pub force_trust_zero: bool,
    pub joined_used: u64,
    pub strike_open_with_held: Vec<(u64, u32, f64)>, // tick, gen, carried distance
    pub held_since: HashMap<u64, (f64, f64)>,
    pub track_dups: bool,
    pub dup_origin: HashMap<u32, (u32, u64, u32)>, // new part mark -> (original mark, tick, generation)
    pub gen_stats: Vec<[f64; 8]>,
    pub keep_gen_stats: bool,
    pub parents: HashMap<u64, u64>,
    pub keep_parents: bool,
    pub opener_ids: Vec<u64>,
    pub gen_len: Vec<(f32, bool)>, // parent's age in days at each birth, parent a mover
    /// 15.5: records of one body laid with a changed recipe: (its id = its line, tick laid)
    pub err_lines: Vec<(u64, u64)>,
    /// ground-feeder trace (14): mol drawn per (source, compound) and runs per reaction
    pub trace_on: bool,
    pub trace_in: std::collections::BTreeMap<(u8, usize), f64>,
    pub trace_run: std::collections::BTreeMap<usize, (f64, f64)>,
}

#[derive(Clone, Debug)]
pub struct MeetRec {
    pub tick: u64,
    pub actor: u64,
    pub gen: u32,
    pub lineage: u64,
    pub cluster: u32,
    pub mover: bool,
    pub cell: u16,
    pub part: u32,
    pub mode: u8,
    pub tfb: u32,
    pub held: u32,
    pub change: u8,
    pub dd: f64,
    pub worst_w: f64,
    pub watched_by: u16,
}

#[derive(Clone, Debug)]
pub struct DeadRec {
    pub id: u64,
    pub gen: u32,
    pub lineage: u64,
    pub parent: u64,
    pub cluster: u32,
    pub mover: bool,
    pub feeder: bool,
    pub birth: u64,
    pub death: u64,
    pub gained: f64,
    pub gained_food: f64,
    pub parts: usize,
    pub mass: f64,
    pub nerve_share: f64,
    pub meet_fell: Vec<(f32, bool, u8)>,
    pub harsh_meals: Vec<(u64, u8)>,
    pub takes_by_smell: Vec<(u64, u8)>,
    pub kids: u32,
    pub cause: usize,
    pub helper_set: Vec<(u8, usize)>,
}

pub fn build_cost(s: &Settings, t: usize) -> f64 {
    match t {
        T_FRAME => s.build_frame,
        T_MOVER => s.build_mover,
        T_NERVE => s.build_nerve,
        T_STORE => s.build_store,
        _ => s.build_other,
    }
}

pub fn upkeep(s: &Settings, t: usize) -> f64 {
    match t {
        T_NERVE => s.upkeep_nerve,
        T_MOVER => s.upkeep_mover,
        T_FRAME | T_STORE => s.upkeep_cheap,
        _ => s.upkeep_other,
    }
}

pub fn hue_class(c: &[f64; 3]) -> u8 {
    let (r, g, b) = (c[0], c[1], c[2]);
    if r >= g && r >= b {
        if g >= b { 1 } else { 6 }
    } else if g >= r && g >= b {
        if r >= b { 2 } else { 3 }
    } else if g >= r {
        4
    } else {
        5
    }
}

impl World {
    /// 14.4: move `m` of record j's bodies into a new identical record (same state); returns its
    /// index. SPEC GAP 84: the new record is not held, has no young to feed, and a case's
    /// contents are split between the two in proportion.
    pub fn split_off(&mut self, j: usize, m: u64) -> usize {
        let nj = self.things[j].n;

        let m = m.min(nj.saturating_sub(1));
        if m == 0 {
            return j;
        }
        let mut t = self.things[j].clone();
        t.n = m;
        t.held_by = 0;
        for c in t.inside.iter_mut() {
            c.n = ((c.n as f64 * m as f64 / nj as f64).round() as u64).max(1);
        }
        let moved: Vec<u64> = t.inside.iter().map(|c| c.n).collect();
        for (k, c) in self.things[j].inside.iter_mut().enumerate() {
            c.n = c.n.saturating_sub(moved[k]).max(1);
        }
        if let Some(l) = t.life.as_mut() {
            l.held = 0;
            l.young.clear();
            let rid = l.rid;
            self.use_recipe(rid, 1);
        }
        self.things[j].n = nj - m;
        let id = self.add_thing(t);
        let k = self.index[&id];
        let c = self.f.idx(self.things[k].x, self.things[k].y);
        self.grid[c].push(k as u32);
        k
    }

    /// A copy for trials (hooks are not copied).
    pub fn copy(&self) -> World {
        World {
            code: self.code,
            s: self.s.clone(),
            ch: self.ch.clone(),
            f: self.f.clone(),
            things: self.things.clone(),
            index: self.index.clone(),
            recipes: self.recipes.clone(),
            free_recipes: self.free_recipes.clone(),
            clusters: self.clusters.clone(),
            cluster_first: self.cluster_first.clone(),
            tick: self.tick,
            next_id: self.next_id,
            books0: self.books0.clone(),
            light_in: self.light_in,
            heat_out: self.heat_out,
            grid: self.grid.clone(),
            ys: self.ys.clone(),
            hooks: Hooks::default(),
            living: self.living,
            vent_cells: self.vent_cells.clone(),
            source_el: self.source_el.clone(),
            source_en: self.source_en,
            watchers: self.watchers,
            light_a: self.light_a.clone(),
            light_s: self.light_s.clone(),
            soft_stop: self.soft_stop,
            overflow: self.overflow,
            pairs: 1,
            joins: 0,
            thin: [0; 9],
        }
    }

    pub fn new(code: u64, s: Settings) -> World {
        Self::new_sized(code, s, 64)
    }

    pub fn new_sized(code: u64, s: Settings, n: usize) -> World {
        let ch = Chem::roll(code, &s);
        let f = Field::new(code, &ch, &s, n);
        let mut w = World {
            code,
            s: Rc::new(s),
            ch,
            f,
            things: vec![],
            index: HashMap::new(),
            recipes: vec![],
            free_recipes: vec![],
            clusters: HashMap::new(),
            cluster_first: vec![],
            tick: 0,
            next_id: 1,
            books0: (vec![], 0.0),
            light_in: 0.0,
            heat_out: 0.0,
            grid: vec![Vec::new(); n * n],
            ys: YearStats::default(),
            hooks: Hooks::default(),
            living: 0,
            vent_cells: vec![],
            source_el: vec![],
            source_en: 0.0,
            watchers: usize::MAX,
            light_a: vec![0.0; n * n],
            light_s: vec![0.0; n * n],
            soft_stop: false,
            overflow: false,
            pairs: 1,
            joins: 0,
            thin: [0; 9],
        };
        // two vent cells on ground (11.1 item 4)
        if w.ch.vent.is_some() {
            let mut d = Draw::new(code, 0, 0, p::MAP * 77);
            let cells = n * n;
            let mut tries = 0;
            while w.vent_cells.len() < 2 && tries < 10000 {
                tries += 1;
                let c = d.below(cells);
                if !w.f.pond[c] && !w.vent_cells.contains(&c) {
                    w.vent_cells.push(c);
                }
            }
        }
        w.source_el = vec![0.0; w.ch.ne];
        w.books0 = w.books();
        w
    }

    pub fn size_m(&self) -> f64 {
        self.f.n as f64 * CELL_M
    }

    // ---------- recipes ----------
    pub fn add_recipe(&mut self, r: Recipe) -> usize {
        let mut plan = expand(&r, &self.ch, &self.s);
        plan.full_n = self.count_by_energy(&plan);
        let next = self.clusters.len() as u32;
        let cid = *self.clusters.entry(plan.cluster_key).or_insert(next);
        if cid == next {
            self.cluster_first.push(self.tick);
        }
        let entry = Some((Rc::new(r), Rc::new(plan), cid, 0));
        if let Some(i) = self.free_recipes.pop() {
            self.recipes[i] = entry;
            i
        } else {
            self.recipes.push(entry);
            self.recipes.len() - 1
        }
    }
    /// 15.1: the year's mean light power on one cell's ground times the catch share (W)
    pub fn p_cell(&self) -> f64 {
        let y = crate::proofs::YEAR;
        let mut sum = 0.0;
        for t in 0..y {
            sum += Field::light(&self.s, t);
        }
        sum / y as f64 * crate::field::CELL_M * crate::field::CELL_M * self.s.catch_share
    }
    /// 15.1: the adult body's resting cost plus upkeep (W). SPEC GAP 86: the adult is every
    /// part at its full size with the recipe's tissue shares, no inclusions, no wear.
    pub fn p_body(&self, plan: &Plan) -> f64 {
        let dens = self.ch.living_bulk.density;
        let mut parts = Vec::with_capacity(plan.parts.len());
        for pp in plan.parts.iter() {
            let target = pp.len * pp.wid * pp.thick * dens * (1.0 - pp.incl_share);
            let mut tissue = [0.0; NT];
            for t in 0..NT {
                tissue[t] = target * pp.tissue[t];
            }
            parts.push(Part { mark: pp.mark, parent: pp.parent, len: 0.0, wid: 0.0, thick: 0.0, edge: pp.edge, joint: pp.joint, tissue, comp: vec![], damage: 0.0, extra_e: 0.0 });
        }
        self.reshape(plan, &mut parts);
        let pr = self.props(&parts, plan);
        pr.rest_w + pr.upkeep_w
    }
    /// 15.1: N = max(1, round(cover x P_cell / P_body))
    pub fn count_by_energy(&self, plan: &Plan) -> u64 {
        let pb = self.p_body(plan);
        if plan.parts.is_empty() || pb <= 0.0 {
            return 1;
        }
        ((self.s.cover * self.p_cell() / pb).round() as u64).max(1)
    }
    fn use_recipe(&mut self, rid: usize, d: i32) {
        let free = {
            let r = self.recipes[rid].as_mut().unwrap();
            r.3 = (r.3 as i32 + d) as u32;
            r.3 == 0
        };
        if free {
            self.recipes[rid] = None;
            self.free_recipes.push(rid);
        }
    }
    pub fn recipe(&self, rid: usize) -> &Rc<Recipe> {
        &self.recipes[rid].as_ref().unwrap().0
    }
    pub fn cluster_of(&self, rid: usize) -> u32 {
        self.recipes[rid].as_ref().unwrap().2
    }

    // ---------- things ----------
    pub fn add_thing(&mut self, mut t: Thing) -> u64 {
        t.id = self.next_id;
        self.next_id += 1;
        t.look_dirty = true;
        if t.life.is_some() {
            self.living += 1;
        }
        self.index.insert(t.id, self.things.len());
        let id = t.id;
        self.things.push(t);
        id
    }

    pub fn get(&self, id: u64) -> Option<usize> {
        self.index.get(&id).copied().filter(|&i| !self.things[i].gone)
    }

    pub fn new_dead(x: f64, y: f64, parts: Vec<Part>) -> Thing {
        Thing { id: 0, x, y, vx: 0.0, vy: 0.0, parts, inside: vec![], life: None, held_by: 0, gone: false, signal: (0, 0, 0), look: Look::default(), look_dirty: true, joined: false, made: 0, n: 1, of_plan: None }
    }

    /// A lump of matter as a one-part dead thing, cube-ish.
    pub fn lump(&self, x: f64, y: f64, tissue: [f64; NT], comp: Vec<(usize, f64)>, extra_e: f64) -> Thing {
        let mut p = Part { mark: 0, parent: 0, len: 0.0, wid: 0.0, thick: 0.0, edge: 0.0, joint: 0.0, tissue, comp, damage: 0.0, extra_e };
        let m = p.mass(&self.ch);
        let dens = self.ch.living_bulk.density.max(100.0);
        let side = cbrt(m / dens);
        p.len = side;
        p.wid = side;
        p.thick = side;
        World::new_dead(x, y, vec![p])
    }

    pub fn look(&mut self, i: usize) -> &Look {
        if self.things[i].look_dirty {
            let l = self.compute_look(&self.things[i]);
            self.things[i].look = l;
            self.things[i].look_dirty = false;
        }
        &self.things[i].look
    }

    pub fn compute_look(&self, t: &Thing) -> Look {
        let ch = &self.ch;
        let mut l = Look::default();
        let mut col = [0.0; 3];
        let mut best_smell = 0.0;
        let mut maxlen: f64 = 0.0;
        let mut root_hard = 0.0;
        for (k, p) in t.parts.iter().enumerate() {
            let tk = p.tissue_kg();
            if tk + p.comp.len() as f64 == 0.0 {
                continue;
            }
            for i in 0..3 {
                col[i] += tk * ch.living_bulk.colour[i];
            }
            // 11.1 item 5: tissue goes into the air a little, so living matter smells of itself
            if tk * self.s.tissue_airy > best_smell {
                best_smell = tk * self.s.tissue_airy;
                l.smell = ch.living_smell;
            }
            for &(c, mol) in &p.comp {
                let kg = mol * ch.comp[c].kg_per_mol;
                for i in 0..3 {
                    col[i] += kg * ch.comp[c].bulk.colour[i];
                }
                if ch.comp[c].bulk.volatile >= self.s.volatile_air && kg * ch.comp[c].bulk.volatile > best_smell {
                    best_smell = kg * ch.comp[c].bulk.volatile;
                    l.smell = ch.comp[c].smell;
                }
            }
            l.mass += p.mass(ch);
            maxlen = maxlen.max(p.len).max(p.wid).max(p.thick);
            if k == 0 {
                root_hard = p.hardness(ch);
            }
        }
        for c in t.inside.iter() {
            l.mass += c.parts.iter().map(|p| p.mass(ch)).sum::<f64>();
        }
        if l.mass > 0.0 {
            for i in 0..3 {
                l.colour[i] = col[i] / l.mass.max(1e-12);
            }
        }
        l.hard = root_hard;
        l.maxdim = maxlen;
        l.radius = 0.5 * maxlen;
        l
    }

    // ---------- bodies ----------
    pub fn props(&self, parts: &[Part], plan: &Plan) -> Props {
        let s = &self.s;
        let ch = &self.ch;
        let mut pr = Props::default();
        let np = parts.len();
        let mut tis = [0.0; NT];
        let mut cover_th_sum = 0.0;
        let mut cover_w = 0.0;
        let mut sense_area = [0.0; 4];
        let mut leg = 0.0f64;
        let mut leg_support = 0.0;
        let mut paddle = 0.0;
        let mut wing = 0.0;
        let root_len = parts.first().map(|p| p.len).unwrap_or(0.0);
        for (k, p) in parts.iter().enumerate() {
            let m = p.mass(ch);
            let tk = p.tissue_kg();
            let mut pp = PartProps { mass: m, present: tk > 1e-9, ..Default::default() };
            pr.mass += m;
            let surf = 2.0 * (p.len * p.wid + p.len * p.thick + p.wid * p.thick);
            if pp.present {
                pr.surface += surf;
            }
            let sh = |t: usize| if tk > 0.0 { p.tissue[t] / tk } else { 0.0 };
            for t in 0..NT {
                tis[t] += p.tissue[t];
            }
            let cross = p.wid * p.thick;
            // SPEC GAP 53: breaking strength (frame share x cross-section x hardness) has no reader in
            // section 5, which breaks parts by depth against thickness; it is not computed.
            pp.push = sh(T_MOVER) * cross * s.push_per_m2;
            pp.grip = pp.push * p.joint;
            pp.hard = p.hardness(ch);
            pp.area = cross;
            pp.lining_vol = sh(T_LINING) * p.len * p.wid * p.thick;
            pp.lining_area = sh(T_LINING) * surf;
            // reach: length along the chain to the body
            let mut r = 0.0;
            let mut j = k;
            let mut guard = 0;
            while j != 0 && guard < 16 {
                r += parts[j].len;
                j = parts[j].parent;
                guard += 1;
            }
            pp.reach = if k == 0 { 0.5 * p.len } else { r };
            if pp.present {
                cover_th_sum += sh(T_COVER) * p.thick * surf;
                cover_w += surf;
                pr.catcher_area += sh(T_CATCHER) * p.len * p.wid;
                sense_area[0] += sh(T_SLIGHT) * surf;
                sense_area[1] += sh(T_SSOUND) * surf;
                sense_area[2] += sh(T_SSMELL) * surf;
                sense_area[3] += sh(T_STOUCH) * surf;
                // legs: long framed parts below the body (non-root, longer than wide)
                if k != 0 && sh(T_FRAME) >= 0.3 && p.len > 2.0 * p.wid {
                    leg = leg.max(p.len);
                    leg_support += sh(T_FRAME) * p.len;
                }
                if sh(T_MOVER) > 0.0 && p.thick > 0.0 && p.wid / p.thick >= 3.0 {
                    paddle += p.len * p.wid;
                }
                if p.thick > 0.0 && p.wid / p.thick >= 5.0 {
                    wing += p.len * p.wid;
                }
            }
            pr.parts.push(pp);
        }
        // similarity of parts (shape and tissue), for borrowing and watching
        for k in 0..np {
            let mut v: Vec<(f64, usize)> = (0..np).filter(|&j| j != k && pr.parts[j].present).map(|j| (part_distance(&parts[k], &parts[j]), j)).collect();
            v.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap().then(a.1.cmp(&b.1)));
            pr.parts[k].similar = v.into_iter().map(|x| x.1).collect();
        }
        pr.nerve_kg = tis[T_NERVE];
        pr.mover_kg = tis[T_MOVER];
        pr.soundmaker = tis[T_SOUNDMAKER];
        pr.cover_th = if cover_w > 0.0 { cover_th_sum / cover_w } else { 0.0 };
        // SPEC GAP 51: free energy is one number per body, held up to store tissue x store_density
        // + weight x store_base; tissue holds the energy spent building it (eaten back by take-up).
        pr.ecap = tis[T_STORE] * s.store_density + pr.mass * s.store_base;
        // 11.2 item 11: a liquid store in proportion to volume
        let vol: f64 = parts.iter().filter(|p| p.tissue_kg() > 0.0).map(|p| p.len * p.wid * p.thick).sum();
        pr.wcap = match ch.liquid {
            Some(l) => s.water_cap * vol * ch.comp[l].bulk.density / ch.comp[l].kg_per_mol,
            None => 0.0,
        };
        for k in 0..4 {
            pr.sense[k] = s.sense_k * sense_area[k].sqrt();
        }
        pr.power = pr.mover_kg * s.power_per_kg;
        // ground: drag low with long framed parts under the body, high with none. SPEC GAP 16.
        let support = if root_len > 0.0 { (leg_support / root_len).min(1.0) } else { 0.0 };
        pr.drag = s.drag_high + (s.drag_low - s.drag_high) * support;
        let wg = pr.mass * s.pull;
        let stride = if leg > 0.0 { leg } else { 0.3 * root_len } * s.step_rate;
        pr.v_ground = if wg > 0.0 && pr.power > 0.0 { (pr.power / (pr.drag * wg)).min(stride) } else { 0.0 };
        // liquid: thrust needs flat driven area. SPEC GAP 17 for share = paddle/(paddle+front).
        let front = parts.first().map(|p| p.wid * p.thick).unwrap_or(0.0);
        if let Some(l) = ch.liquid {
            let dens = ch.comp[l].bulk.density;
            let share = if paddle + front > 0.0 { paddle / (paddle + front) } else { 0.0 };
            pr.v_liquid = if front > 0.0 { cbrt(2.0 * pr.power * share / (dens * front)) } else { 0.0 };
            let body_vol: f64 = parts.iter().map(|p| p.len * p.wid * p.thick).sum();
            pr.sinks = body_vol > 0.0 && pr.mass / body_vol > dens;
        }
        // air: staying up needs P >= W*sqrt(W/(2*rho*A)).
        if wing > 0.0 && wg > 0.0 {
            let need = wg * (wg / (2.0 * s.air_density * wing)).sqrt();
            if pr.power >= need && front > 0.0 {
                // SPEC GAP 18: flying speed by the liquid formula with air density.
                pr.v_air = cbrt(2.0 * (pr.power - need) / (s.air_density * front));
            }
        }
        // resting cost
        let mut up = 0.0;
        for t in 0..NT {
            up += tis[t] * upkeep(s, t);
        }
        // 11.2 item 10: a helper amount equal to a_half costs 5% of the upkeep of its part's lining
        for (k, p) in plan.parts.iter().enumerate() {
            if k < np && pr.parts[k].present {
                let lining_w = parts[k].tissue[T_LINING] * upkeep(s, T_LINING);
                for &(_, _, a) in &p.helpers {
                    up += a / s.helper_half * 0.05 * lining_w;
                }
            }
        }
        for &(_, part, a) in &plan.keeps {
            if part < np && pr.parts[part].present {
                up += a / s.helper_half * 0.05 * parts[part].tissue[T_LINING] * upkeep(s, T_LINING);
            }
        }
        // helper strengths cached per part (a/(a+a_half), summed amounts)
        let nsub = ch.nc + NT;
        for (k, pp) in plan.parts.iter().enumerate() {
            let mut t = vec![];
            let mut dv = vec![];
            for &(kind, tgt, a) in &pp.helpers {
                if kind == crate::recipe::H_TAKE {
                    if t.is_empty() {
                        t = vec![0.0; nsub];
                    }
                    t[tgt] += a;
                } else if kind == crate::recipe::H_DISARM {
                    if dv.is_empty() {
                        dv = vec![0.0; ch.nc];
                    }
                    if tgt < ch.nc {
                        dv[tgt] += a;
                    }
                }
            }
            for x in t.iter_mut().chain(dv.iter_mut()) {
                *x = *x / (*x + s.helper_half);
            }
            let _ = k;
            pr.take.push(t);
            pr.dis.push(dv);
        }
        pr.rest_w = s.rest_b * p075(pr.mass);
        pr.upkeep_w = up;
        pr.pic_cap = ((s.picture_per_kg * pr.nerve_kg).floor() as usize).min(s.picture_max as usize);
        let root_th = parts.first().map(|p| p.thick).unwrap_or(0.0);
        let chain = (1..np).filter(|&k| pr.parts[k].present).map(|k| pr.parts[k].reach).fold(0.0, f64::max);
        pr.height = root_th + chain;
        pr
    }

    /// Strength of a helper of `kind` aimed at `target` in part k: a/(a+a_half), only where
    /// the part has lining. SPEC GAP 19: amounts in one part add; no lining, no effect.
    pub fn helper(&self, plan: &Plan, parts: &[Part], k: usize, kind: u8, target: usize) -> f64 {
        if k >= plan.parts.len() || parts[k].tissue[T_LINING] <= 0.0 {
            return 0.0;
        }
        let a: f64 = plan.parts[k].helpers.iter().filter(|h| h.0 == kind && h.1 == target).map(|h| h.2).sum();
        a / (a + self.s.helper_half)
    }

    pub fn needs(&self, life: &Life) -> [f64; NNEED] {
        let pr = &life.pr;
        let th = self.ch.warmth;
        let mut lv = [0.0; NNEED];
        lv[0] = if pr.ecap > 0.0 { (1.0 - life.e / pr.ecap).max(0.0) } else { 1.0 };
        lv[1] = if pr.wcap > 0.0 { (1.0 - life.water / pr.wcap).max(0.0) } else { 0.0 };
        lv[2] = ((th - life.tb) / th).max(0.0);
        lv[3] = ((life.tb - th) / th).max(0.0);
        lv[4] = 0.0;
        lv[5] = life.tired.max(0.0);
        lv[6] = life.alone.max(0.0);
        lv[7] = life.unfam.max(0.0);
        lv[8] = life.brood_p.max(0.0);
        lv
    }

    /// Discomfort D = Σ weight·gap², and the worst need.
    pub fn discomfort(&self, life: &Life, parts: &[Part]) -> (f64, u8, f64) {
        let mut lv = self.needs(life);
        let mut dmg: f64 = 0.0;
        for p in parts {
            if p.thick > 0.0 && p.tissue_kg() > 0.0 {
                dmg = dmg.max(p.damage / p.thick);
            }
        }
        lv[4] = dmg;
        let mut d = 0.0;
        let mut worst = 0u8;
        let mut wv = -1.0;
        for k in 0..NNEED {
            let (comfort, weight) = life.plan.needs[k];
            let g = (lv[k] - comfort).max(0.0);
            let v = weight * g * g;
            d += v;
            if v > wv {
                wv = v;
                worst = k as u8;
            }
        }
        (d, worst, wv)
    }

    /// Make a newborn: root part at `young_kg`, other parts empty.
    pub fn newborn(&mut self, rid: usize, x: f64, y: f64, young_kg: f64, e: f64, water: f64, gen: u32, parent: u64, lineage: u64) -> u64 {
        let plan = self.recipes[rid].as_ref().unwrap().1.clone();
        self.use_recipe(rid, 1);
        let mut parts = Vec::with_capacity(plan.parts.len());
        for (k, pp) in plan.parts.iter().enumerate() {
            let mut tissue = [0.0; NT];
            if k == 0 {
                for t in 0..NT {
                    tissue[t] = young_kg * pp.tissue[t];
                }
            }
            parts.push(Part { mark: pp.mark, parent: pp.parent, len: 0.0, wid: 0.0, thick: 0.0, edge: pp.edge, joint: pp.joint, tissue, comp: vec![], damage: 0.0, extra_e: 0.0 });
        }
        self.reshape(&plan, &mut parts);
        let s = &self.s;
        let mut life = Life {
            rid,
            plan: plan.clone(),
            age: 0.0,
            gen,
            parent,
            lineage,
            birth: self.tick,
            e,
            pool: vec![0.0; self.ch.ne],
            water,
            tb: self.ch.warmth,
            tired: 0.0,
            alone: 0.0,
            unfam: 0.0,
            out_h: 0.0,
            last_harsh: false,
            pr: Props::default(),
            dirty: true,
            pic: Picture::default(),
            others: Others { rows: vec![], cap: s.others_size as usize },
            places: Places { rows: vec![], cap: s.places_size as usize },
            held: 0,
            cur: None,
            pending_onward: None,
            brood_p: 0.0,
            heading: (0.0, 0.0),
            young: vec![],
            seen: vec![],
            hurt_now: false,
            gained: 0.0,
            gained_food: 0.0,
            gained_tissue: 0.0,
            meets: 0,
            meet_fell: vec![],
            harsh_meals: vec![],
            takes_by_smell: vec![],
            kids: 0,
            recent_meets: vec![],
        };
        life.pr = self.props(&parts, &plan);
        life.pic.cap = life.pr.pic_cap;
        // instinct: sketches fill entries at birth with their confidence (tries = 5*conf, SPEC GAP 21)
        for sk in plan.sketches.iter() {
            let key = Key { act: sk.act, part: if is_meeting(sk.act) { sk.part } else { 0 }, target: sk.target, held: sk.held, grain: 0 };
            if let Some(i) = life.pic.slot(key, self.tick) {
                let en = &mut life.pic.entries[i];
                en.dl[sk.need as usize % NNEED] = sk.value as f32;
                en.conf = sk.conf as f32;
                en.tries = (5.0 * sk.conf) as f32;
                en.change[sk.change as usize] += 1.0;
                en.sketch = true;
            }
        }
        let t = Thing { id: 0, x, y, vx: 0.0, vy: 0.0, parts, inside: vec![], life: Some(Box::new(life)), held_by: 0, gone: false, signal: (0, 0, 0), look: Look::default(), look_dirty: true, joined: false, made: self.tick, n: 1, of_plan: None };
        self.add_thing(t)
    }

    /// Set current part sizes from their tissue mass against the plan.
    pub fn reshape(&self, plan: &Plan, parts: &mut [Part]) {
        let dens = self.ch.living_bulk.density;
        for (k, pp) in plan.parts.iter().enumerate() {
            if k >= parts.len() {
                break;
            }
            let target = pp.len * pp.wid * pp.thick * dens * (1.0 - pp.incl_share);
            let m = parts[k].tissue_kg();
            let f = if target > 0.0 { cbrt((m / target).max(0.0)) } else { 0.0 };
            parts[k].len = pp.len * f;
            parts[k].wid = pp.wid * f;
            parts[k].thick = pp.thick * f;
        }
    }

    pub fn place_of(&self, x: f64, y: f64) -> u16 {
        let px = ((x / CELL_M) as usize / 8).min(7);
        let py = ((y / CELL_M) as usize / 8).min(7);
        (py * 8 + px) as u16
    }

    // ---------- the hourly step ----------
    pub fn step(&mut self) {
        let n = self.f.n;
        for g in self.grid.iter_mut() {
            g.clear();
        }
        for (i, t) in self.things.iter().enumerate() {
            if !t.gone && t.held_by == 0 {
                let c = self.f.idx(t.x, t.y);
                self.grid[c].push(i as u32);
            }
        }
        let _ = n;
        // 13.1: summed catcher area A and sum of a*(h+h0) per cell, refreshed once an hour
        for v in self.light_a.iter_mut() {
            *v = 0.0;
        }
        for v in self.light_s.iter_mut() {
            *v = 0.0;
        }
        for t in self.things.iter() {
            if t.gone {
                continue;
            }
            if let Some(l) = &t.life {
                let a = l.pr.catcher_area;
                if a > 0.0 {
                    // 14.1: crowding sums use a x n
                    let c = self.f.idx(t.x, t.y);
                    let an = a * t.n as f64;
                    self.light_a[c] += an;
                    self.light_s[c] += an * (l.pr.height + 0.01);
                }
            }
        }
        let count = self.things.len();
        for i in 0..count {
            if self.things[i].gone || self.things[i].life.is_none() {
                continue;
            }
            self.live_hour(i);
        }
        // held things follow their holders
        for i in 0..self.things.len() {
            let hb = self.things[i].held_by;
            if hb != 0 && !self.things[i].gone {
                match self.get(hb) {
                    Some(h) if self.things[h].life.as_ref().map(|l| l.held == self.things[i].id).unwrap_or(false) => {
                        self.things[i].x = self.things[h].x;
                        self.things[i].y = self.things[h].y;
                    }
                    _ => self.things[i].held_by = 0,
                }
            }
        }
        // 15.3: like joins like, once an hour per cell
        self.join_like();
        static HOURLY: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        if *HOURLY.get_or_init(|| std::env::var("KBOOKS_HOURLY").is_ok()) {
            let (el, _) = self.books();
            let worst = (0..el.len()).map(|e| (el[e] - self.books0.0[e] - self.source_el[e]).abs() / self.books0.0[e].abs().max(1.0)).fold(0.0, f64::max);
            if worst > 1e-9 {
                println!("ELEMENT DRIFT {:.3e} at tick {}", worst, self.tick);
                std::process::exit(0);
            }
        }
        if self.tick % 24 == 23 {
            let t0 = std::time::Instant::now();
            self.day();
            if crate::rng::prof::on() {
                crate::rng::prof::add(5, t0);
            }
        }
        self.tick += 1;
        if self.tick % (24 * 64) == 0 {
            self.check_books();
        }
    }

    /// 15.3: two living records in one cell with the same recipe, whose bodies' weights are
    /// within `join_weight`, become one when their counts together do not pass N. Dead records of
    /// the same recipe in one cell join the same way without the weight test.
    /// SPEC GAP 88: records held, holding, or carrying things inside do not join; records whose
    /// part lists differ (a dead part fell off) do not join; within a cell the records are taken
    /// in their order in the world, each joining the first earlier one it fits; the joined record
    /// keeps the place, mind, line and history of the one with more bodies (the earlier on a tie);
    /// young being fed by either are fed on by the joined record's parent as before.
    pub fn join_like(&mut self) {
        let mut keys: Vec<(usize, u8, usize, usize)> = Vec::new(); // cell, dead?, recipe key, index
        for (i, t) in self.things.iter().enumerate() {
            if t.gone || t.held_by != 0 || !t.inside.is_empty() {
                continue;
            }
            let key = match (&t.life, &t.of_plan) {
                (Some(l), _) => {
                    if l.held != 0 {
                        continue;
                    }
                    (0u8, l.rid)
                }
                (None, Some(p)) => (1u8, Rc::as_ptr(p) as usize),
                _ => continue,
            };
            keys.push((self.f.idx(t.x, t.y), key.0, key.1, i));
        }
        keys.sort_unstable();
        let mut g = 0;
        while g < keys.len() {
            let mut h = g;
            while h < keys.len() && keys[h].0 == keys[g].0 && keys[h].1 == keys[g].1 && keys[h].2 == keys[g].2 {
                h += 1;
            }
            if h - g >= 2 {
                let mut kept: Vec<usize> = Vec::new();
                for q in g..h {
                    let b = keys[q].3;
                    let mut joined = false;
                    for slot in 0..kept.len() {
                        let a = kept[slot];
                        if self.can_join(a, b) {
                            let keep = self.join_pair(a, b);
                            kept[slot] = keep;
                            joined = true;
                            break;
                        }
                    }
                    if !joined {
                        kept.push(b);
                    }
                }
            }
            g = h;
        }
    }

    fn can_join(&self, a: usize, b: usize) -> bool {
        let (ta, tb) = (&self.things[a], &self.things[b]);
        if ta.gone || tb.gone || ta.parts.len() != tb.parts.len() {
            return false;
        }
        if ta.parts.iter().zip(tb.parts.iter()).any(|(p, q)| p.mark != q.mark) {
            return false;
        }
        let full = match (&ta.life, &tb.life) {
            (Some(la), Some(lb)) => {
                let (ma, mb) = (la.pr.mass, lb.pr.mass);
                if !(ma > 0.0 && mb > 0.0) || ma.max(mb) > self.s.join_weight * ma.min(mb) {
                    return false;
                }
                la.plan.full_n
            }
            (None, None) => match &ta.of_plan {
                Some(p) => p.full_n,
                None => return false,
            },
            _ => return false,
        };
        ta.n + tb.n <= full.max(1)
    }

    /// Join records a and b; returns the index of the record kept. Every per-body amount becomes
    /// the count-weighted mean, so the totals (and the books) stay as they were.
    fn join_pair(&mut self, a: usize, b: usize) -> usize {
        let (keep, drop) = if self.things[b].n > self.things[a].n { (b, a) } else { (a, b) };
        let (nk, nd) = (self.things[keep].n as f64, self.things[drop].n as f64);
        let wk = nk / (nk + nd);
        let wd = nd / (nk + nd);
        let dropped = std::mem::replace(&mut self.things[drop].parts, vec![]);
        for (p, q) in self.things[keep].parts.iter_mut().zip(dropped.iter()) {
            for t in 0..NT {
                p.tissue[t] = p.tissue[t] * wk + q.tissue[t] * wd;
            }
            let mut comp: Vec<(usize, f64)> = p.comp.iter().map(|&(c, m)| (c, m * wk)).collect();
            for &(c, m) in &q.comp {
                match comp.iter_mut().find(|x| x.0 == c) {
                    Some(x) => x.1 += m * wd,
                    None => comp.push((c, m * wd)),
                }
            }
            p.comp = comp;
            p.damage = p.damage * wk + q.damage * wd;
            p.extra_e = p.extra_e * wk + q.extra_e * wd;
            p.len = p.len * wk + q.len * wd;
            p.wid = p.wid * wk + q.wid * wd;
            p.thick = p.thick * wk + q.thick * wd;
        }
        let dl = self.things[drop].life.take();
        if let Some(ld) = dl {
            let mut lk = self.things[keep].life.take().unwrap();
            lk.e = lk.e * wk + ld.e * wd;
            for e in 0..lk.pool.len() {
                lk.pool[e] = lk.pool[e] * wk + ld.pool[e] * wd;
            }
            lk.water = lk.water * wk + ld.water * wd;
            lk.tb = lk.tb * wk + ld.tb * wd;
            lk.age = lk.age * wk + ld.age * wd;
            lk.tired = lk.tired * wk + ld.tired * wd;
            lk.alone = lk.alone * wk + ld.alone * wd;
            lk.unfam = lk.unfam * wk + ld.unfam * wd;
            lk.out_h = lk.out_h * wk + ld.out_h * wd;
            lk.brood_p = lk.brood_p * wk + ld.brood_p * wd;
            for y in ld.young.iter() {
                lk.young.push(*y);
            }
            lk.dirty = true;
            let plan = lk.plan.clone();
            let mut parts = std::mem::take(&mut self.things[keep].parts);
            self.reshape(&plan, &mut parts);
            self.things[keep].parts = parts;
            self.things[keep].life = Some(lk);
            self.living -= 1;
            self.use_recipe(ld.rid, -1);
        }
        self.things[keep].n += self.things[drop].n;
        self.things[keep].look_dirty = true;
        self.things[drop].n = 0;
        self.things[drop].gone = true;
        self.joins += 1;
        keep
    }

    fn day(&mut self) {
        self.watchers = self.things.iter().filter(|t| !t.gone && t.life.as_ref().map(|l| l.pic.cap > 0 && l.plan.habit.trust > 0.0).unwrap_or(false)).count();
        let heat = self.f.day(&self.ch, &self.s, self.tick);
        self.heat_out += heat;
        // vents: a declared source of matter and energy
        if let Some(v) = self.ch.vent {
            let left = self.ch.reac[v].left.clone();
            for vc in self.vent_cells.clone() {
                for &c in &left {
                    let mol = self.s.vent_rate;
                    self.comp_to_cell(vc, c, mol);
                    for e in 0..self.ch.ne {
                        self.source_el[e] += mol * self.ch.comp[c].count[e] as f64;
                    }
                    self.source_en += mol * self.ch.comp[c].h;
                }
            }
        }
        // rot dead tissue (SPEC GAP 7: one rate, not the world's reactions)
        let rot = self.s.rot;
        let kpm = self.ch.living_kg_per_mol;
        for i in 0..self.things.len() {
            if self.things[i].gone || self.things[i].life.is_some() {
                continue;
            }
            let cell = self.f.idx(self.things[i].x, self.things[i].y);
            let mut el = vec![0.0; self.ch.ne];
            let mut en = 0.0;
            let mut heat = 0.0;
            for p in self.things[i].parts.iter_mut() {
                for t in 0..NT {
                    let kg = p.tissue[t] * rot;
                    if kg <= 0.0 {
                        continue;
                    }
                    p.tissue[t] -= kg;
                    let mol = kg / kpm;
                    for e in 0..self.ch.ne {
                        el[e] += mol * self.ch.living[e] as f64;
                    }
                    en += mol * self.ch.living_ref;
                    heat += kg * build_cost(&self.s, t);
                }
                heat += p.extra_e * rot;
                p.extra_e -= p.extra_e * rot;
            }
            let nn = self.things[i].n as f64;
            for x in el.iter_mut() {
                *x *= nn;
            }
            self.f.add_loose(cell, &el, en * nn);
            self.heat_out += heat * nn;
            let total: f64 = self.things[i].parts.iter().map(|p| p.mass(&self.ch)).sum();
            let has_inside = !self.things[i].inside.is_empty();
            if total < 1e-7 && !has_inside {
                self.dissolve_thing(i);
            } else {
                self.things[i].look_dirty = true;
            }
        }
        // compact
        if self.things.iter().filter(|t| t.gone).count() > 0 {
            self.things.retain(|t| !t.gone);
            self.index.clear();
            for (i, t) in self.things.iter().enumerate() {
                self.index.insert(t.id, i);
            }
        }
        for c in self.f.compaction.iter_mut() {
            *c *= 0.99;
        }
    }

    /// Return all of a dead thing's matter to the field and remove it.
    pub fn dissolve_thing(&mut self, i: usize) {
        let cell = self.f.idx(self.things[i].x, self.things[i].y);
        let parts = std::mem::take(&mut self.things[i].parts);
        let nn = self.things[i].n as f64;
        for p in parts {
            let mut t = p.tissue;
            for x in t.iter_mut() {
                *x *= nn;
            }
            let c: Vec<(usize, f64)> = p.comp.iter().map(|&(c, m)| (c, m * nn)).collect();
            self.matter_to_field(cell, &t, &c, p.extra_e * nn);
        }
        let inside = std::mem::take(&mut self.things[i].inside);
        for mut t in inside {
            t.x = self.things[i].x;
            t.y = self.things[i].y;
            self.add_thing(t);
        }
        self.things[i].gone = true;
    }

    pub fn matter_to_field(&mut self, cell: usize, tissue: &[f64; NT], comp: &[(usize, f64)], extra_e: f64) {
        let kpm = self.ch.living_kg_per_mol;
        let mut el = vec![0.0; self.ch.ne];
        let mut en = 0.0;
        for t in 0..NT {
            if tissue[t] <= 0.0 {
                continue;
            }
            let mol = tissue[t] / kpm;
            for e in 0..self.ch.ne {
                el[e] += mol * self.ch.living[e] as f64;
            }
            en += mol * self.ch.living_ref;
            self.heat_out += tissue[t] * build_cost(&self.s, t);
        }
        self.heat_out += extra_e;
        self.f.add_loose(cell, &el, en);
        for &(c, mol) in comp {
            self.comp_to_cell(cell, c, mol);
        }
    }

    pub fn comp_to_cell(&mut self, cell: usize, c: usize, mol: f64) {
        if mol <= 0.0 {
            return;
        }
        let nc = self.ch.nc;
        if self.ch.comp[c].bulk.volatile >= self.s.volatile_air {
            self.f.air[c] += mol;
        } else if self.f.pond[cell] {
            self.f.liquid[cell * nc + c] += mol;
        } else {
            self.f.ground[cell * nc + c] += mol;
        }
    }

    fn live_hour(&mut self, i: usize) {
        static DBG: std::sync::OnceLock<Option<u64>> = std::sync::OnceLock::new();
        let dbg = *DBG.get_or_init(|| std::env::var("KBOOKS_TICK").ok().and_then(|x| x.parse::<u64>().ok()));
        if dbg.map(|t| self.tick >= t).unwrap_or(false) {
            let (el0, _) = self.books();
            let n0 = self.things[i].n;
            self.live_hour_inner(i);
            let (el1, _) = self.books();
            let d: f64 = (0..el0.len()).map(|e| (el1[e] - el0[e] - 0.0).abs()).sum();
            if d > 1e-3 {
                println!("  ELEMENT JUMP {:.6} tick {} thing {} n {} -> {} living {} act {:?}", d, self.tick, i, n0, self.things[i].n, self.things[i].life.is_some(), self.things[i].life.as_ref().and_then(|l| l.cur.as_ref().map(|c| c.act)));
            }
        } else {
            self.live_hour_inner(i);
        }
    }

    fn live_hour_inner(&mut self, i: usize) {
        let mut life = self.things[i].life.take().unwrap();
        self.thin = [0; 9];
        let pf = crate::rng::prof::on();
        let t0 = std::time::Instant::now();
        let alive = self.physiology(i, &mut life);
        if pf {
            crate::rng::prof::add(0, t0);
            let simple = life.pr.mover_kg <= 0.0 && life.pr.nerve_kg <= 0.0;
            crate::rng::prof::T[if simple { 8 } else { 9 }].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
        if !alive.0 {
            self.things[i].life = Some(life);
            self.kill(i, alive.1);
            return;
        }
        let t1 = std::time::Instant::now();
        self.mind_hour(i, &mut life);
        if pf {
            let simple = life.pr.mover_kg <= 0.0 && life.pr.nerve_kg <= 0.0;
            crate::rng::prof::add(if simple { 6 } else { 7 }, t1);
        }
        if self.things[i].gone {
            // could not happen to self, but keep the life consistent
            self.things[i].life = Some(life);
            return;
        }
        self.things[i].life = Some(life);
        // 15.2: the bodies that went hungry or thirsty this hour die as a dead record of that count
        let thin = std::mem::replace(&mut self.thin, [0; 9]);
        for (cause, &k) in thin.iter().enumerate() {
            if k > 0 && k < self.things[i].n {
                let j = self.split_off(i, k);
                self.kill(j, cause);
            }
        }
        // death by damage after the act
        let root_dead = {
            let p = &self.things[i].parts[0];
            p.thick > 0.0 && p.damage > p.thick
        };
        if root_dead {
            let harsh = self.things[i].life.as_ref().unwrap().last_harsh;
            self.kill(i, if harsh { 5 } else { 4 });
        }
    }

    /// Returns (alive, cause).
    fn physiology(&mut self, i: usize, life: &mut Life) -> (bool, usize) {
        let s = self.s.clone();
        // 14.1: everything is worked out for one body; what passes to or from the field is x n
        let nn = self.things[i].n as f64;
        life.age += 1.0;
        if life.dirty {
            let tp = std::time::Instant::now();
            life.pr = self.props(&self.things[i].parts, &life.plan);
            if crate::rng::prof::on() {
                crate::rng::prof::add(2, tp);
            }
            life.pic.cap = life.pr.pic_cap;
            while life.pic.entries.len() > life.pic.cap {
                // shrinking nerve forgets
                let k = life.pic.entries.len() - 1;
                life.pic.remove(k.min(life.pic.entries.len() - 1));
            }
            life.dirty = false;
            self.things[i].look_dirty = true;
        }
        let light = Field::light(&s, self.tick);
        // 13.1: light is shared within a cell
        let a = life.pr.catcher_area;
        let gain = if a > 0.0 {
            let cell = self.f.idx(self.things[i].x, self.things[i].y);
            let ga = crate::field::CELL_M * crate::field::CELL_M;
            let at = self.light_a[cell].max(a);
            let c = at / (at + ga);
            let h0 = 0.01;
            let hm = if self.light_a[cell] > 0.0 { self.light_s[cell] / self.light_a[cell] } else { life.pr.height + h0 };
            a * light * s.catch_share * 3.6 * (1.0 - c) * ((1.0 - c) + c * (life.pr.height + h0) / hm.max(1e-9))
        } else {
            0.0
        };
        life.e += gain;
        self.light_in += gain * nn;
        self.ys.light_in += gain * nn;
        life.gained += gain;
        let wearf = 1.0 + s.wear * life.age;
        let cost_w = life.pr.rest_w + life.pr.upkeep_w * wearf;
        let cost = cost_w * 3.6;
        if cost >= life.e {
            let cause = if wearf > 2.0 { 1 } else { 0 };
            // 15.2: hunger thins a record. The share of the cost left unpaid is the share of the
            // bodies that die this hour (at least one); what there is pays for the rest.
            // SPEC GAP 87: the count is rounded to the nearest; the dying pay nothing this hour and
            // keep the record's state until its end, when they are split off dead.
            let unpaid = if cost > 0.0 { (cost - life.e.max(0.0)) / cost } else { 1.0 };
            let k = ((nn * unpaid).round() as u64).max(1);
            self.heat_out += life.e.max(0.0) * nn;
            life.e = 0.0;
            if k >= self.things[i].n {
                // cannot pay the hour's upkeep: what there is is spent, and the body dies
                return (false, cause);
            }
            self.thin[cause] += k;
        } else {
            life.e -= cost;
            self.heat_out += cost * nn;
        }
        let cell = self.f.idx(self.things[i].x, self.things[i].y);
        let in_liquid = self.f.pond[cell];
        // liquid lost through the surface out of the liquid
        if let Some(l) = self.ch.liquid {
            if !in_liquid {
                // lost through the surface and by use (SPEC GAP 59: use = water_use kg per kJ spent)
                let want = (s.water_loss * life.pr.surface + s.water_use * cost) / self.ch.comp[l].kg_per_mol;
                let mol = want.min(life.water.max(0.0));
                life.water -= mol;
                self.comp_to_cell(cell, l, mol * nn);
                if want > mol {
                    // 15.2: thirst thins a record the same way (SPEC GAP 87)
                    let k = ((nn * (want - mol) / want).round() as u64).max(1);
                    let pending: u64 = self.thin.iter().sum();
                    if k + pending >= self.things[i].n {
                        return (false, 2);
                    }
                    self.thin[2] += k;
                }
            }
        }
        // 13.2: the world's liquid soaks in through the lining without a helper, into the store
        if let Some(l) = self.ch.liquid {
            if life.water < life.pr.wcap {
                let lining: f64 = life.pr.parts.iter().filter(|p| p.present).map(|p| p.lining_area).sum();
                let nc = self.ch.nc;
                let wet = if in_liquid {
                    1.0
                } else {
                    // SPEC GAP 76: share by mass of the cell's ground compounds
                    let mut tot = 0.0;
                    for c in 0..nc {
                        tot += self.f.ground[cell * nc + c] * self.ch.comp[c].kg_per_mol;
                    }
                    if tot > 0.0 { self.f.ground[cell * nc + l] * self.ch.comp[l].kg_per_mol / tot } else { 0.0 }
                };
                let want = s.soak * lining * wet / self.ch.comp[l].kg_per_mol; // mol per hour
                let have = if in_liquid { self.f.liquid[cell * nc + l] } else { self.f.ground[cell * nc + l] };
                let take = want.min(life.pr.wcap - life.water).min(have / nn).max(0.0);
                if take > 0.0 {
                    if in_liquid {
                        self.f.liquid[cell * nc + l] -= take * nn;
                    } else {
                        self.f.ground[cell * nc + l] -= take * nn;
                    }
                    life.water += take;
                }
            }
        }
        // body warmth (implicit step). SPEC GAP 52: resting and working costs become body heat; heat
        // leaves by 2.2's formula; cold and hot needs are the gap from the world's usual warmth.
        let theta = Field::warmth(&self.ch, &s, self.tick);
        let cap = (life.pr.mass * s.heat_cap * 1000.0).max(1e-9); // J per unit
        let medium = if in_liquid { s.liquid_heat } else { 1.0 };
        let a = life.pr.surface * s.heat_k * medium / (1.0 + life.pr.cover_th * 100.0) / cap * 3600.0;
        life.tb = (life.tb + 3600.0 * cost_w / cap + a * theta) / (1.0 + a);
        if (life.tb - self.ch.warmth).abs() > s.lethal_band * self.ch.warmth {
            life.out_h += 1.0;
        } else {
            life.out_h = (life.out_h - 1.0).max(0.0);
        }
        life.unfam = (life.unfam + s.unfam_rise).min(1.0);
        // healing
        let dens = self.ch.living_bulk.density;
        for p in self.things[i].parts.iter_mut() {
            if p.damage > 0.0 && p.tissue_kg() > 0.0 {
                let h = s.heal.min(p.damage);
                let c = h * p.len * p.wid * dens * s.build_frame;
                if life.e > c {
                    p.damage -= h;
                    life.e -= c;
                    self.heat_out += c * nn;
                }
            }
        }
        if life.e > life.pr.ecap {
            self.heat_out += (life.e - life.pr.ecap) * nn;
            life.e = life.pr.ecap;
        }
        if life.water > life.pr.wcap {
            let l = self.ch.liquid.unwrap();
            let extra = life.water - life.pr.wcap;
            life.water = life.pr.wcap;
            self.comp_to_cell(cell, l, extra * nn);
        }
        // SPEC GAP 22b: breeding is tried before growing, so that a body still growing can breed
        // once its store passes the level (growth first starved breeding of building blocks).
        // 11.3 item 12: brood pressure rises while the store is above the breeding level
        if let Some(b) = &life.plan.brood {
            if life.e >= b.level * life.pr.ecap && life.pr.ecap > 0.0 {
                life.brood_p = (life.brood_p + s.brood_rise).min(1.0);
            }
        }
        let tg = std::time::Instant::now();
        self.breed_alone(i, life);
        self.grow(i, life);
        if crate::rng::prof::on() {
            crate::rng::prof::add(3, tg);
        }
        self.feed_young(i, life);
        // a gripped living thing may break free by its own push
        if self.things[i].held_by != 0 {
            let mypush = life.pr.parts.iter().map(|p| p.push).fold(0.0, f64::max);
            if let Some(h) = self.get(self.things[i].held_by) {
                let grip = self.things[h].life.as_ref().map(|l| l.pr.parts.iter().map(|p| p.grip).fold(0.0, f64::max)).unwrap_or(0.0);
                if mypush > grip {
                    if let Some(l) = self.things[h].life.as_mut() {
                        l.held = 0;
                    }
                    self.things[i].held_by = 0;
                }
            }
        }
        if life.out_h > s.lethal_hours {
            return (false, 3);
        }
        (true, 0)
    }

    fn grow(&mut self, i: usize, life: &mut Life) {
        let s = &self.s;
        let ch = &self.ch;
        let plan = life.plan.clone();
        let kpm = ch.living_kg_per_mol;
        let dens = ch.living_bulk.density;
        let reserve = 0.3 * life.pr.ecap; // SPEC GAP 22: growth spends only energy above 30% of capacity
        let mut changed = false;
        for (k, pp) in plan.parts.iter().enumerate() {
            if life.age < pp.start {
                continue;
            }
            if k > 0 && self.things[i].parts[pp.parent].tissue_kg() <= 0.0 {
                continue;
            }
            let target = pp.len * pp.wid * pp.thick * dens * (1.0 - pp.incl_share);
            let m = self.things[i].parts[k].tissue_kg();
            if m >= target {
                continue;
            }
            let mut dm = (pp.rate * target).min(target - m);
            // pool limit. SPEC GAP 22c: growth leaves in the pool what one brood needs.
            let brood_mol = plan.brood.as_ref().map(|b| b.number as f64 * b.young_kg / kpm).unwrap_or(0.0);
            for e in 0..ch.ne {
                let c = ch.living[e] as f64;
                if c > 0.0 {
                    dm = dm.min(((life.pool[e] - brood_mol * c).max(0.0)) / c * kpm);
                }
            }
            let cost_per_kg: f64 = (0..NT).map(|t| pp.tissue[t] * build_cost(s, t)).sum();
            let spare = life.e - reserve;
            if spare <= 0.0 {
                break;
            }
            if cost_per_kg > 0.0 {
                dm = dm.min(spare / cost_per_kg);
            }
            if dm <= 1e-12 {
                continue;
            }
            let mol = dm / kpm;
            for e in 0..ch.ne {
                life.pool[e] -= mol * ch.living[e] as f64;
            }
            life.e -= dm * cost_per_kg;
            for t in 0..NT {
                self.things[i].parts[k].tissue[t] += dm * pp.tissue[t];
            }
            changed = true;
        }
        if changed {
            let mut parts = std::mem::take(&mut self.things[i].parts);
            self.reshape(&plan, &mut parts);
            let m: f64 = parts.iter().map(|p| p.mass(&self.ch)).sum();
            self.things[i].parts = parts;
            // worked-out properties are redone when the body has grown by 2% (an age band)
            if (m - life.pr.mass).abs() > 0.02 * life.pr.mass.max(1e-12) || life.pr.mass <= 0.0 {
                life.dirty = true;
            }
        }
    }

    fn breed_alone(&mut self, i: usize, life: &mut Life) {
        let b = match &life.plan.brood {
            Some(b) if !b.mate => b.clone(),
            _ => return,
        };
        if life.e < b.level * life.pr.ecap || life.pr.ecap <= 0.0 {
            return;
        }
        let rid = life.rid;
        let n = self.things[i].n;
        self.bear(i, life, rid, None, &b, n);
    }

    /// Make young. SPEC GAP 23: each young gets young_kg of root tissue built from the parent's
    /// pool, and half of the parent's energy above half its breeding level, split evenly.
    /// 14.3: `parents` bodies of this record breed (all n alone; the paired ones with a mate);
    /// each makes `number` young, so parents x number young bodies, laid down as records of the
    /// young recipe's full count N, the last one holding the remainder. Copying errors are drawn
    /// per young record. All costs are per parent body, for every parent body.
    pub fn bear(&mut self, i: usize, life: &mut Life, rid: usize, mate_rid: Option<usize>, b: &Brood, parents: u64) {
        let kpm = self.ch.living_kg_per_mol;
        let k = b.number as usize;
        let mol_each = b.young_kg / kpm;
        for e in 0..self.ch.ne {
            if life.pool[e] < k as f64 * mol_each * self.ch.living[e] as f64 {
                return;
            }
        }
        let root_cost: f64 = (0..NT).map(|t| life.plan.parts.first().map(|p| p.tissue[t]).unwrap_or(0.0) * build_cost(&self.s, t)).sum();
        let build = k as f64 * (b.young_kg * root_cost + self.s.instr_cost * life.plan.n_instr as f64);
        let give = 0.5 * (life.e - 0.5 * b.level * life.pr.ecap - build);
        if give <= 0.0 || parents == 0 {
            return;
        }
        let pn = parents as f64;
        let chc = self.ch.clone();
        let ch = &chc;
        let wshare = if let Some(l) = ch.liquid { (self.s.water_cap * b.young_kg / ch.comp[l].kg_per_mol).min(life.water.max(0.0) * 0.5 / k as f64) } else { 0.0 };
        // per parent body: k young bodies' matter, energy and liquid leave it
        life.e -= build + give;
        for e in 0..ch.ne {
            life.pool[e] -= k as f64 * mol_each * ch.living[e] as f64;
        }
        life.water -= k as f64 * wshare;
        self.heat_out += pn * k as f64 * self.s.instr_cost * life.plan.n_instr as f64;
        // a parent record breeding with fewer than all its bodies: the others pay nothing. The
        // record is one state (14.1), so SPEC GAP 79: when only some bodies of a record breed
        // (pairs with a mate), the costs are taken from all bodies' shared state in proportion
        // parents/n, and the rest of what was taken above is given back.
        let nself = self.things[i].n as f64;
        if pn < nself {
            let back = 1.0 - pn / nself;
            life.e += (build + give) * back;
            for e in 0..ch.ne {
                life.pool[e] += back * k as f64 * mol_each * ch.living[e] as f64;
            }
            life.water += back * k as f64 * wshare;
        }
        let e_young = give / k as f64;
        let (px, py) = (self.things[i].x, self.things[i].y);
        let pid = self.things[i].id;
        let total: u64 = parents * k as u64;
        let mut rec = 0u64;
        let cell = self.f.idx(px, py);
        let young_matter_out = |w: &mut World, m: u64| {
            let mut el = vec![0.0; ch.ne];
            for e in 0..ch.ne {
                el[e] = m as f64 * mol_each * ch.living[e] as f64;
            }
            w.f.add_loose(cell, &el, m as f64 * mol_each * ch.living_ref);
            w.heat_out += m as f64 * (b.young_kg * root_cost + e_young);
        };
        let parent_r = self.recipe(rid).clone();
        // 15.5: copying errors come singly. The chance that one young's copy holds an error is
        // 1 - (1 - err_rate)^(draws of one copy); with chance min(1, m x that) one record of one
        // body is laid with a changed recipe, its matter taken from the laying (SPEC GAP 89: it is
        // one of the m bodies; the copy is redrawn until it holds an error, at most 100 times; a
        // changed recipe that grows no part fails and its matter returns).
        let copy_draws = 2 + NNEED + parent_r.genes.len();
        let mut clean = 1.0;
        for _ in 0..copy_draws {
            clean *= 1.0 - self.s.err_rate;
        }
        let p_young = 1.0 - clean;
        let mut de = Draw::new(self.code, pid, self.tick, p::BIRTH * 1000 + 999_999);
        let mut remaining = total;
        if total >= 1 && de.chance((total as f64 * p_young).min(1.0)) {
            let mut changed = None;
            for _ in 0..100 {
                let (r, errs, _) = copy_with_dups(&parent_r, &mut de, &self.ch, &self.s);
                if errs > 0 {
                    changed = Some(r);
                    break;
                }
            }
            if let Some(r) = changed {
                remaining -= 1;
                let plan_r = expand(&r, &self.ch, &self.s);
                if plan_r.parts.is_empty() || (self.living + 1 > 50_000 && self.soft_stop) {
                    young_matter_out(self, 1);
                } else {
                    if self.living + 1 > 50_000 {
                        panic!("more than 50,000 living records at tick {}: light, vents and elements are not limiting life", self.tick);
                    }
                    let rc_young: f64 = (0..NT).map(|t| plan_r.parts.first().map(|p| p.tissue[t]).unwrap_or(0.0) * build_cost(&self.s, t)).sum();
                    life.e -= b.young_kg * (rc_young - root_cost) / nself;
                    let crid = self.add_recipe(r);
                    let x = (px + de.range(-2.0, 2.0)).max(0.0).min(self.size_m() - 0.01);
                    let y = (py + de.range(-2.0, 2.0)).max(0.0).min(self.size_m() - 0.01);
                    let id = self.newborn(crid, x, y, b.young_kg, e_young, wshare, life.gen + 1, pid, 0);
                    if let Some(j) = self.get(id) {
                        self.things[j].n = 1;
                        self.things[j].life.as_mut().unwrap().lineage = id;
                    }
                    self.hooks.err_lines.push((id, self.tick));
                    if b.feed_h > 0.0 {
                        life.young.push((id, self.tick + b.feed_h as u64));
                    }
                    self.ys.births += 1;
                    self.ys.birth_records += 1;
                }
            }
        }
        // 15.4: young spread from a carpet. A record of more than one body lies evenly over its
        // cell; over each of the four edges goes the share throw / (2 x cell side), at most a
        // quarter, laid as records in the neighbouring cell; the rest stay in the cell. SPEC GAP
        // 90: throw = 1 m, the mean distance along one axis of the present landing (uniform within
        // 2 m); counts are rounded by chance (floor, plus one with the chance of the fraction); an
        // edge of the dish has no neighbour and its share stays; a record that stays lands as now
        // but inside its cell; one laid over an edge lands anywhere in the neighbouring cell.
        let nside = self.f.n;
        let (cx, cy) = (cell % nside, cell / nside);
        let mut groups: Vec<(Option<usize>, u64)> = Vec::new();
        if self.things[i].n > 1 {
            let share = (1.0 / (2.0 * CELL_M)).min(0.25);
            let mut home = remaining;
            let nb = [(cx > 0, -1i64, 0i64), (cx + 1 < nside, 1, 0), (cy > 0, 0, -1), (cy + 1 < nside, 0, 1)];
            for &(ok, dx, dy) in nb.iter() {
                let want = remaining as f64 * share;
                let mut c = want.floor() as u64;
                if de.chance(want - c as f64) {
                    c += 1;
                }
                let c = c.min(home);
                if ok && c > 0 {
                    let nc = ((cy as i64 + dy) as usize) * nside + (cx as i64 + dx) as usize;
                    groups.push((Some(nc), c));
                    home -= c;
                }
            }
            groups.insert(0, (None, home));
        } else {
            groups.push((None, remaining));
        }
        for (target, count) in groups {
            let mut left = count;
            while left > 0 {
                let mut d = Draw::new(self.code, pid, self.tick, p::BIRTH * 1000 + rec);
                rec += 1;
                let r: Recipe = match mate_rid {
                    Some(m) => {
                        let mr = self.recipe(m).clone();
                        let (r, unmatched) = cross(&parent_r, &mr, &mut d);
                        if d.chance(unmatched) {
                            // the young record fails; its matter returns (SPEC GAP 80)
                            let nf = self.recipes[rid].as_ref().unwrap().1.full_n.min(left).max(1);
                            young_matter_out(self, nf);
                            left -= nf;
                            continue;
                        }
                        r
                    }
                    None => (*parent_r).clone(),
                };
                // the draws of one copy are spent as in section 14, so a run with no copying
                // errors and N = 1 repeats the old one
                let nd = 2 + NNEED + r.genes.len();
                for _ in 0..nd {
                    d.f();
                }
                let (plan_parts_empty, nfull, rc_young) = if mate_rid.is_none() {
                    let pl = &self.recipes[rid].as_ref().unwrap().1;
                    (pl.parts.is_empty(), pl.full_n.max(1), root_cost)
                } else {
                    let pl = expand(&r, &self.ch, &self.s);
                    let rc: f64 = (0..NT).map(|t| pl.parts.first().map(|p| p.tissue[t]).unwrap_or(0.0) * build_cost(&self.s, t)).sum();
                    (pl.parts.is_empty(), self.count_by_energy(&pl), rc)
                };
                let m = nfull.min(left);
                left -= m;
                if plan_parts_empty {
                    young_matter_out(self, m);
                    continue;
                }
                // 14.7: the loud stop counts records
                if self.living + 1 > 50_000 {
                    if self.soft_stop {
                        self.overflow = true;
                        young_matter_out(self, m + left);
                        return;
                    }
                    panic!("more than 50,000 living records at tick {}: light, vents and elements are not limiting life", self.tick);
                }
                // SPEC GAP 85: the parent record pays the difference in root cost
                life.e -= m as f64 * b.young_kg * (rc_young - root_cost) / nself;
                let crid = if mate_rid.is_none() { rid } else { self.add_recipe(r) };
                let (x, y) = match target {
                    None => {
                        let x = (px + d.range(-2.0, 2.0)).max(0.0).min(self.size_m() - 0.01);
                        let y = (py + d.range(-2.0, 2.0)).max(0.0).min(self.size_m() - 0.01);
                        if self.things[i].n > 1 {
                            let (x0, y0) = (cx as f64 * CELL_M, cy as f64 * CELL_M);
                            (x.max(x0).min(x0 + CELL_M - 0.001), y.max(y0).min(y0 + CELL_M - 0.001))
                        } else {
                            (x, y)
                        }
                    }
                    Some(c) => (((c % nside) as f64) * CELL_M + d.range(0.0, CELL_M - 0.001), ((c / nside) as f64) * CELL_M + d.range(0.0, CELL_M - 0.001)),
                };
                let id = self.newborn(crid, x, y, b.young_kg, e_young, wshare, life.gen + 1, pid, life.lineage);
                if let Some(j) = self.get(id) {
                    self.things[j].n = m;
                }
                if self.hooks.keep_parents {
                    self.hooks.parents.insert(id, pid);
                }
                if b.feed_h > 0.0 {
                    life.young.push((id, self.tick + b.feed_h as u64));
                }
                if self.hooks.gen_len.len() < 2_000_000 {
                    self.hooks.gen_len.push(((life.age / 24.0) as f32, is_mover(&life.pr)));
                }
                self.ys.births += m;
                self.ys.birth_records += 1;
            }
        }
        life.kids += k as u32;
        life.brood_p = 0.0;
    }

    fn feed_young(&mut self, i: usize, life: &mut Life) {
        if life.young.is_empty() {
            return;
        }
        let tick = self.tick;
        life.young.retain(|&(_, until)| until > tick);
        let lvl = life.plan.brood.as_ref().map(|b| b.level).unwrap_or(1.0);
        for k in 0..life.young.len() {
            let yid = life.young[k].0;
            if let Some(j) = self.get(yid) {
                let dx = self.things[j].x - self.things[i].x;
                let dy = self.things[j].y - self.things[i].y;
                if dx * dx + dy * dy > 9.0 {
                    continue;
                }
                let spare = life.e - 0.5 * lvl * life.pr.ecap;
                if spare <= 0.0 {
                    return;
                }
                // 14.1: g per young body; the parent's bodies share the cost (SPEC GAP 81)
                let ratio = self.things[j].n as f64 / self.things[i].n.max(1) as f64;
                if let Some(yl) = self.things[j].life.as_mut() {
                    let want = (yl.pr.ecap - yl.e).max(0.0);
                    let g = (spare * self.s.feed_share / ratio.max(1e-12)).min(want);
                    yl.e += g;
                    life.e -= g * ratio;
                }
            }
        }
    }

    /// A living thing becomes a dead thing.
    pub fn kill(&mut self, i: usize, cause: usize) {

        let life = match self.things[i].life.take() {
            Some(l) => l,
            None => return,
        };
        self.living -= 1;
        let cell = self.f.idx(self.things[i].x, self.things[i].y);
        // 14.5: death takes the whole record; its n bodies' pools and liquid go to the field
        let nn = self.things[i].n as f64;
        let el: Vec<f64> = life.pool.iter().map(|x| x * nn).collect();
        let en: f64 = (0..self.ch.ne).map(|e| life.pool[e] * self.ch.el[e].refe).sum::<f64>() * nn;
        self.f.add_loose(cell, &el, en);
        if let Some(l) = self.ch.liquid {
            if life.water > 0.0 {
                self.comp_to_cell(cell, l, life.water * nn);
            }
        }
        // free energy stays in the store (or the root): SPEC GAP 24
        let e = life.e;
        let store: f64 = self.things[i].parts.iter().map(|p| p.tissue[T_STORE]).sum();
        let np = self.things[i].parts.len();
        for (k, p) in self.things[i].parts.iter_mut().enumerate() {
            if store > 0.0 {
                p.extra_e += e * p.tissue[T_STORE] / store;
            } else if k == 0 || np == 1 {
                p.extra_e += e;
            }
        }
        if life.held != 0 {
            if let Some(h) = self.get(life.held) {
                self.things[h].held_by = 0;
            }
        }
        self.things[i].parts.retain(|p| p.tissue_kg() > 0.0 || !p.comp.is_empty());
        for p in self.things[i].parts.iter_mut() {
            p.parent = 0;
        }
        self.things[i].look_dirty = true;
        self.ys.deaths[cause] += 1;
        self.ys.death_bodies[cause] += self.things[i].n;
        self.use_recipe(life.rid, -1);
        self.things[i].of_plan = Some(life.plan.clone());
        if self.hooks.keep_gen_stats {
            let g = life.gen as usize;
            if self.hooks.gen_stats.len() <= g {
                self.hooks.gen_stats.resize(g + 1, [0.0; 8]);
            }
            let days = life.age.max(24.0) / 24.0;
            let rate = life.gained / days;
            let np = life.pr.parts.iter().filter(|p| p.present).count() as f64;
            let row = &mut self.hooks.gen_stats[g];
            if is_mover(&life.pr) {
                row[2] += 1.0;
                row[3] += rate;
                row[6] += np;
                row[7] += life.pr.mass;
            } else if life.pr.catcher_area > 0.0 {
                row[0] += 1.0;
                row[1] += rate;
                row[4] += np;
                row[5] += life.pr.mass;
            }
        }
        if self.hooks.keep_dead {
            let pr = &life.pr;
            let tk: f64 = self.things[i].parts.iter().map(|p| p.tissue_kg()).sum();
            self.hooks.dead.push(DeadRec {
                id: self.things[i].id,
                gen: life.gen,
                lineage: life.lineage,
                parent: life.parent,
                cluster: self.cluster_of_plan(&life),
                mover: is_mover(pr),
                feeder: pr.catcher_area > 0.0 && !is_mover(pr),
                birth: life.birth,
                death: self.tick,
                gained: life.gained,
                gained_food: life.gained_food,
                parts: pr.parts.iter().filter(|p| p.present).count(),
                mass: pr.mass,
                nerve_share: if tk > 0.0 { pr.nerve_kg / tk } else { 0.0 },
                meet_fell: life.meet_fell.clone(),
                harsh_meals: life.harsh_meals.clone(),
                takes_by_smell: life.takes_by_smell.clone(),
                kids: life.kids,
                cause,
                helper_set: life.plan.helper_set.clone(),
            });
        }
    }

    pub fn cluster_of_plan(&self, life: &Life) -> u32 {
        *self.clusters.get(&life.plan.cluster_key).unwrap_or(&0)
    }

    // ---------- books ----------
    pub fn thing_books(&self, t: &Thing, el: &mut [f64], en: &mut f64) {
        // 14.1: one record holds n identical bodies
        if t.n != 1 {
            let mut e1 = vec![0.0; el.len()];
            let mut n1 = 0.0;
            let mut one = t.clone();
            one.n = 1;
            self.thing_books(&one, &mut e1, &mut n1);
            for k in 0..el.len() {
                el[k] += e1[k] * t.n as f64;
            }
            *en += n1 * t.n as f64;
            return;
        }
        let ch = &self.ch;
        let kpm = ch.living_kg_per_mol;
        for p in &t.parts {
            for tt in 0..NT {
                let mol = p.tissue[tt] / kpm;
                for e in 0..ch.ne {
                    el[e] += mol * ch.living[e] as f64;
                }
                *en += mol * ch.living_ref + p.tissue[tt] * build_cost(&self.s, tt);
            }
            for &(c, mol) in &p.comp {
                for e in 0..ch.ne {
                    el[e] += mol * ch.comp[c].count[e] as f64;
                }
                *en += mol * ch.comp[c].h;
            }
            *en += p.extra_e;
        }
        for c in &t.inside {
            self.thing_books(c, el, en);
        }
        if let Some(l) = &t.life {
            *en += l.e;
            for e in 0..ch.ne {
                el[e] += l.pool[e];
                *en += l.pool[e] * ch.el[e].refe;
            }
            if let Some(lq) = ch.liquid {
                for e in 0..ch.ne {
                    el[e] += l.water * ch.comp[lq].count[e] as f64;
                }
                *en += l.water * ch.comp[lq].h;
            }
        }
    }

    pub fn books(&self) -> (Vec<f64>, f64) {
        let (mut el, mut en) = self.f.books(&self.ch);
        for t in &self.things {
            if !t.gone {
                self.thing_books(t, &mut el, &mut en);
            }
        }
        (el, en)
    }

    /// Check the books: every element conserved; energy now = energy at start + light − heat.
    pub fn check_books(&mut self) -> (f64, f64) {
        let (el, en) = self.books();
        let mut worst_el: f64 = 0.0;
        for e in 0..self.ch.ne {
            let a = self.books0.0[e] + self.source_el[e];
            let rel = (el[e] - a).abs() / a.abs().max(1.0);
            worst_el = worst_el.max(rel);
        }
        let expect = self.books0.1 + self.light_in - self.heat_out + self.source_en;
        let scale = self.books0.1.abs().max(self.light_in).max(1.0);
        let rel_en = (en - expect).abs() / scale;
        if worst_el > 1e-6 || rel_en > 1e-6 {
            panic!("BOOKS DO NOT BALANCE at tick {}: worst element drift {:.3e}, energy drift {:.3e} (have {:.6e}, expect {:.6e})", self.tick, worst_el, rel_en, en, expect);
        }
        (worst_el, rel_en)
    }
}

pub fn is_mover(pr: &Props) -> bool {
    pr.mover_kg > 0.0 && (pr.v_ground > 1e-4 || pr.v_liquid > 1e-4)
}

fn part_distance(a: &Part, b: &Part) -> f64 {
    let ta = a.tissue_kg().max(1e-12);
    let tb = b.tissue_kg().max(1e-12);
    let mut d = 0.0;
    for t in 0..NT {
        d += (a.tissue[t] / ta - b.tissue[t] / tb).abs();
    }
    let rel = |x: f64, y: f64| if x + y > 0.0 { (x - y).abs() / (x + y) } else { 0.0 };
    d + rel(a.len, b.len) + rel(a.wid, b.wid) + rel(a.thick, b.thick) + (a.edge - b.edge).abs()
}

/// Similarity in [0,1] between two parts (1 identical).
pub fn part_similarity(a: &Part, b: &Part) -> f64 {
    1.0 - (part_distance(a, b) / 6.0).min(1.0)
}

pub fn hash_pick(world: u64, id: u64, tick: u64, purpose: u64, n: usize) -> usize {
    if n == 0 {
        return 0;
    }
    (h4(world, id, tick, purpose) % n as u64) as usize
}
