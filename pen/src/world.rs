//! The pen: set-up, growth, the tick loop and what a creature does each tick.

use crate::body::*;
use crate::diary::Diary;
use crate::materials::*;
use crate::meet::Outcome;
use crate::mind::*;
use crate::rng::*;
use crate::things::*;
use std::collections::BTreeSet;

pub const W: i32 = 48;
pub const H: i32 = 48;
pub const DAY: i64 = 1440;
pub const ENERGY_FULL: f64 = 6000.0;
pub const WATER_FULL: f64 = 1.5;
pub const REST_COST: f64 = 0.85;
pub const MOVE_COST: f64 = 2.55;
pub const ACT_COST: f64 = 1.7;
pub const WATER_LOSS: f64 = 0.00035;
pub const HEAL: f64 = 0.1 / 1440.0;
pub const N_CREATURES: usize = 6;
pub const BLOCK: i32 = 8;
pub const NB: i32 = 6;

/// The cell to go to for a block: its centre cell, or the nearest walkable cell of the block
/// (ties by lowest y then x). SPEC GAP 1: the centre of an 8 x 8 block is taken as cell (4,4) of it.
pub fn block_goal(w: &World, bx: i32, by: i32) -> Option<(i32, i32)> {
    let (cx, cy) = (bx * BLOCK + 4, by * BLOCK + 4);
    let mut best: Option<(i32, i32, i32)> = None;
    for y in by * BLOCK..(by + 1) * BLOCK {
        for x in bx * BLOCK..(bx + 1) * BLOCK {
            if !w.walkable(x, y) {
                continue;
            }
            let d = (x - cx) * (x - cx) + (y - cy) * (y - cy);
            if best.map_or(true, |b| d < b.0) {
                best = Some((d, x, y));
            }
        }
    }
    best.map(|b| (b.1, b.2))
}

pub fn is_day(tick: i64) -> bool {
    let m = tick % DAY;
    (360..1080).contains(&m)
}

#[derive(Clone, Copy)]
pub struct Settings {
    pub hurt_share: f64,
    pub curiosity: f64,
    /// A dial of the world, not of the mind: how many low bushes of easy fruit the pen has (6 in the spec).
    pub bushes: u32,
    /// Discomfort felt per kJ of work beyond resting (tune).
    pub effort: f64,
    /// How far a creature believes what it saw another do: 0 turns watching off (tune).
    pub watch_trust: f64,
    /// A dial of the world: how many creatures (6 in the spec). Food, stones, sticks and logs scale with it.
    pub creatures: u32,
}
impl Default for Settings {
    fn default() -> Self {
        // Lead, 26 Nov, worked by hand: at 0.25 one bare forelimb strike on wood cost 0.11 of a life; at 0.05 it
        // costs 0.02 and a day heals five such mistakes. Curiosity 0.05 was worth more than a fruit to a hungry
        // creature (a fruit eases D by about 0.04); 0.005 falls below the cost of one act after about 5 tries.
        Settings { hurt_share: 0.05, curiosity: 0.005, bushes: 6, effort: 0.0003, watch_trust: 0.5, creatures: N_CREATURES as u32 }
    }
}

pub struct Plant {
    pub label: &'static str,
    pub x: i32,
    pub y: i32,
    pub proto: usize,
    pub height: f64,
    pub every: i64,
    pub cap: usize,
    pub fall_after: u32,
    pub shake: f64, // 0 = none
    pub drop_every: i64,
    pub drop_radius: i32,
    pub offset: i64,
    pub fruit: Vec<u32>,
}

#[derive(Clone, Copy)]
pub struct Doing {
    pub opt: Opt,
    pub left: u32,
}

pub struct Pending {
    pub opt: Opt,
    pub tick0: i64,
    pub gaps0: [f64; 5],
    /// Energy and water gaps at the start of the act, not cut off at comfort (may be below zero).
    pub raw0: [f64; 2],
    pub d0: f64,
    pub keys: [Key; 5],
    pub bundle: Option<Bundle>,
    pub held_b: Option<u32>,
    pub ids_before: Vec<u32>,
    pub tpos: (i32, i32),
    pub text: Option<String>,
    pub tlabel: &'static str,
    pub twet: bool,
    pub theight: f64,
    pub hlabel: &'static str,
    pub outcome: Outcome,
    pub gapmax: f64,
    /// Per-tick change of the alone gap if the creature stayed where it is (+1/720 alone, -1/60 with company within 6 m, else 0).
    pub alone_rate: f64,
}

#[derive(Clone)]
pub struct Budget {
    pub ein: Vec<f64>,
    pub rest: f64,
    pub mv: f64,
    pub act: f64,
    pub win: f64,
    pub wout: f64,
}

pub struct Creature {
    pub alive: bool,
    pub death: Option<(i64, &'static str)>,
    pub x: i32,
    pub y: i32,
    pub parts: Vec<Part>,
    pub held: Vec<Option<u32>>,
    pub energy: f64,
    pub water: f64,
    pub damage: f64,
    pub tired: f64,
    pub heading: u8,
    pub doing: Option<Doing>,
    pub pending: Option<Pending>,
    pub pic: Picture,
    pub touched: BTreeSet<u32>,
    pub budget: Vec<Budget>,
    pub body_weight: f64,
    pub ease: Vec<[f64; 5]>,
    /// The fifth need: 0 (company) to 1 (alone for 12 hours).
    pub alone: f64,
    /// Last tick this creature changed cell (for the "motion" feature others sense).
    pub moved: i64,
    pub touched_cr: BTreeSet<u32>,
}

#[derive(Clone)]
pub struct ActRecord {
    pub ci: u8,
    pub tick: i64,
    pub act: u8,
    pub mark: u8,
    pub tlabel: &'static str,
    pub twet: bool,
    pub theight: f64,
    pub hlabel: &'static str,
    pub took: &'static str,
    pub dd: f64,
    pub broke: bool,
    pub changed: bool,
    pub energy_in: f64,
    pub part: &'static str,
    pub dmg: f64,
    pub dmg_src: &'static str,
}

pub struct PlayRec {
    pub ci: u8,
    pub day: u16,
    pub act: u8,
    pub mark: u8,
    pub sf: u16,
    pub gapmax: f32,
}

pub struct TraceCfg {
    pub ci: usize,
    pub day: i64,
    pub from: i64,
    pub to: i64,
}

pub struct World {
    pub seed: u64,
    pub tick: i64,
    pub tables: Tables,
    pub settings: Settings,
    pub water_mat: usize,
    pub flesh_mat: usize,
    /// ids of the logs, in order (caps grow near them)
    pub logs: Vec<u32>,
    pub terrain: Vec<u8>,
    pub things: Vec<Thing>,
    pub protos: Vec<Thing>,
    pub plants: Vec<Plant>,
    pub creatures: Vec<Creature>,
    pub diary: Diary,
    pub acts: Vec<ActRecord>,
    pub plays: Vec<PlayRec>,
    pub decisions: u64,
    pub trace: Option<TraceCfg>,
    pub trace_lines: Vec<String>,
}

pub const DIRS: [(i32, i32); 8] = [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)];

// proto indices (set-up only)
pub const P_FRUIT: usize = 0;
pub const P_BERRY: usize = 1;
pub const P_NUT: usize = 2;
pub const P_KERNEL: usize = 3;
pub const P_SMALL: usize = 4;
pub const P_MEDIUM: usize = 5;
pub const P_FLAT: usize = 6;
pub const P_STICK: usize = 7;
pub const P_LOG: usize = 8;
pub const P_GRUB: usize = 9;
pub const P_CAP: usize = 10;

impl World {
    pub fn bare(tables: Tables, seed: u64, settings: Settings) -> World {
        let water_mat = tables.id("water");
        let flesh_mat = tables.id("flesh");
        let mut w = World {
            seed,
            tick: 0,
            tables,
            settings,
            water_mat,
            flesh_mat,
            logs: vec![],
            terrain: vec![0; (W * H) as usize],
            things: vec![],
            protos: vec![],
            plants: vec![],
            creatures: vec![],
            diary: Diary::new(settings.creatures as usize),
            acts: vec![],
            plays: vec![],
            decisions: 0,
            trace: None,
            trace_lines: vec![],
        };
        w.build_protos();
        w
    }

    fn build_protos(&mut self) {
        let t = &self.tables;
        let (sweet, bitter, case, kernel, grub, stone, wood, bark) =
            (t.id("sweet pulp"), t.id("bitter pulp"), t.id("nut case"), t.id("nut kernel"), t.id("grub flesh"), t.id("stone"), t.id("wood"), t.id("bark"));
        let pale = t.id("pale flesh");
        let pi = 3.14159265;
        let mut ps = vec![];
        let mut fruit = Thing::new("fruit", 0.05, 0.05, 0.05, 0.1, sweet);
        fruit.end_area = pi / 4.0 * 0.05 * 0.05;
        ps.push(fruit);
        let mut berry = Thing::new("berry", 0.015, 0.015, 0.015, 0.05, bitter);
        berry.end_area = pi / 4.0 * 0.015 * 0.015;
        ps.push(berry);
        let mut nut = Thing::new("nut", 0.04, 0.04, 0.04, 0.01, case); // SPEC GAP 2: case weight 10 g
        nut.skin = 0.003;
        nut.end_area = pi / 4.0 * 0.04 * 0.04; // SPEC GAP 3: round things' end area is pi/4 d^2
        nut.birth = Some((P_KERNEL, true));
        ps.push(nut);
        ps.push(Thing::new("nut kernel", 0.03, 0.03, 0.03, 0.05, kernel));
        let mut small = Thing::new("small stone", 0.05, 0.05, 0.05, 0.2, stone);
        small.end_area = 0.0002;
        small.edge = 0.3;
        ps.push(small);
        let mut medium = Thing::new("medium stone", 0.10, 0.10, 0.10, 1.0, stone);
        medium.end_area = 0.0004;
        medium.edge = 0.3;
        ps.push(medium);
        let mut flat = Thing::new("flat stone", 0.30, 0.30, 0.03, 6.0, stone);
        flat.regen = Some(Regen { cap: 1, every: 2880, timer: 0, child: P_GRUB, inside: false });
        flat.birth = Some((P_GRUB, false));
        ps.push(flat);
        let mut stick = Thing::new("stick", 0.8, 0.02, 0.02, 0.15, wood);
        stick.end_area = 0.0003;
        ps.push(stick);
        let mut log = Thing::new("log", 1.0, 0.2, 0.2, 100.0, bark); // SPEC GAP 4: log width 0.2, weight 100 (fixed)
        log.skin = 0.005;
        log.fixed = true;
        log.attached = true;
        log.hold = f64::INFINITY;
        log.regen = Some(Regen { cap: 6, every: 1440, timer: 0, child: P_GRUB, inside: true });
        ps.push(log);
        ps.push(Thing::new("grub", 0.03, 0.03, 0.03, 0.03, grub));
        // Step 2: a cap, 0.02 m round, 20 g, of pale flesh (0.015 harm a gram: 0.30 damage a cap)
        let mut cap = Thing::new("cap", 0.02, 0.02, 0.02, 0.02, pale);
        cap.end_area = pi / 4.0 * 0.02 * 0.02;
        ps.push(cap);
        self.protos = ps;
    }

    pub fn terr(&self, x: i32, y: i32) -> u8 {
        self.terrain[(y * W + x) as usize]
    }
    pub fn walkable(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && x < W && y < H && self.terr(x, y) != 2
    }
    pub fn hard(&self, t: &Thing) -> f64 {
        self.tables.hardness(t.mat, t.wet)
    }
    pub fn trace_on(&self, ci: usize) -> bool {
        match &self.trace {
            Some(c) => {
                let m = self.tick % DAY;
                c.ci == ci && self.tick / DAY == c.day && m >= c.from && m < c.to
            }
            None => false,
        }
    }

    pub fn add_thing(&mut self, mut t: Thing) -> u32 {
        t.id = self.things.len() as u32;
        let id = t.id;
        self.things.push(t);
        id
    }

    /// A free thing from a prototype, with its birth child (a kernel inside a nut, a grub under a flat stone).
    pub fn spawn(&mut self, proto: usize, x: i32, y: i32) -> u32 {
        let mut t = self.protos[proto].clone();
        t.x = x;
        t.y = y;
        t.place = Place::Ground;
        let birth = t.birth;
        let id = self.add_thing(t);
        if let Some((cp, inside)) = birth {
            self.spawn_child(id, cp, inside);
        }
        id
    }

    pub fn spawn_child(&mut self, parent: u32, proto: usize, inside: bool) -> u32 {
        let mut c = self.protos[proto].clone();
        let (px, py) = (self.things[parent as usize].x, self.things[parent as usize].y);
        c.x = px;
        c.y = py;
        c.place = if inside { Place::Inside(parent) } else { Place::Under(parent) };
        let wgt = c.weight;
        let id = self.add_thing(c);
        if inside {
            self.things[parent as usize].payload += wgt;
        }
        id
    }

    fn land_cell(&self, d: &mut Draw) -> (i32, i32) {
        for _ in 0..200 {
            let x = d.below(W as usize) as i32;
            let y = d.below(H as usize) as i32;
            if self.terr(x, y) == 0 {
                return (x, y);
            }
        }
        (0, 0)
    }

    pub fn add_plant(&mut self, label: &'static str, x: i32, y: i32, proto: usize, height: f64, every: i64, cap: usize, fall_after: u32, shake: f64, drop_every: i64, tall: f64) -> usize {
        let idx = self.plants.len();
        let offset = (h4(self.seed, 3000 + idx as u64, 0, p::GROW) % 240) as i64;
        let wood = self.tables.id("wood");
        let mut stem = Thing::new(label, tall, 0.3, 0.3, 1000.0, wood);
        stem.x = x;
        stem.y = y;
        stem.fixed = true;
        stem.attached = true;
        stem.hold = f64::INFINITY;
        stem.plant = idx as i32;
        self.add_thing(stem);
        self.plants.push(Plant { label, x, y, proto, height, every, cap, fall_after, shake, drop_every, drop_radius: 3, offset, fruit: vec![] });
        idx
    }

    pub fn spawn_fruit(&mut self, pi: usize) {
        let (proto, x, y, height, fall) = {
            let p = &self.plants[pi];
            (p.proto, p.x, p.y, p.height, p.fall_after)
        };
        let id = self.spawn(proto, x, y);
        let t = &mut self.things[id as usize];
        t.attached = true;
        t.height = height;
        t.hold = 5.0;
        t.fall_after = fall;
        t.plant = pi as i32;
        self.plants[pi].fruit.push(id);
    }

    pub fn new(seed: u64, table_b: bool, settings: Settings) -> World {
        let mut w = World::bare(table(table_b), seed, settings);
        // pond: 60 cells in the lower right corner; edge cells shallow, the rest deep
        let mut cells: Vec<(i32, usize)> = vec![];
        for y in 0..H {
            for x in 0..W {
                let d = (x - (W - 1)) * (x - (W - 1)) + (y - (H - 1)) * (y - (H - 1));
                cells.push((d, (y * W + x) as usize));
            }
        }
        cells.sort();
        let mut water = vec![false; (W * H) as usize];
        for c in cells.iter().take(60) {
            water[c.1] = true;
        }
        for y in 0..H {
            for x in 0..W {
                let i = (y * W + x) as usize;
                if !water[i] {
                    continue;
                }
                let mut shallow = false;
                for (dx, dy) in DIRS.iter() {
                    let (nx, ny) = (x + dx, y + dy);
                    if nx >= 0 && ny >= 0 && nx < W && ny < H && !water[(ny * W + nx) as usize] {
                        shallow = true;
                    }
                }
                w.terrain[i] = if shallow { 1 } else { 2 };
            }
        }
        // plants
        let mut pd = 0u64;
        let mut next = |w: &World, pd: &mut u64| -> (i32, i32) {
            *pd += 1;
            let mut d = Draw::new(w.seed, 1000 + *pd, 0, p::MAP);
            w.land_cell(&mut d)
        };
        // Step 2: group size is a dial. Counts scale by creatures / 6, rounded, at least 1 (integer arithmetic).
        let cr = w.settings.creatures;
        let sc = |n: u32| -> u32 { ((n * cr + 3) / 6).max(1) };
        for _ in 0..sc(w.settings.bushes) {
            let (x, y) = next(&w, &mut pd);
            w.add_plant("low bush", x, y, P_FRUIT, 0.3, 240, 3, 0, 0.0, 0, 0.6);
        }
        for _ in 0..sc(4) {
            let (x, y) = next(&w, &mut pd);
            w.add_plant("tree", x, y, P_FRUIT, 1.2, 240, 6, 2880, 40.0, 0, 3.0);
        }
        for _ in 0..sc(3) {
            let (x, y) = next(&w, &mut pd);
            w.add_plant("berry bush", x, y, P_BERRY, 0.3, 240, 4, 0, 0.0, 0, 0.6);
        }
        // nut tree by the pond: the land cell whose drop area is about 3 in 10 shallow water
        let mut best = (f64::INFINITY, 0, 0);
        for y in 0..H {
            for x in 0..W {
                if w.terr(x, y) != 0 {
                    continue;
                }
                let (mut sh, mut tot) = (0, 0);
                for yy in (y - 3).max(0)..=(y + 3).min(H - 1) {
                    for xx in (x - 3).max(0)..=(x + 3).min(W - 1) {
                        if (xx, yy) == (x, y) || w.terr(xx, yy) == 2 {
                            continue;
                        }
                        tot += 1;
                        if w.terr(xx, yy) == 1 {
                            sh += 1;
                        }
                    }
                }
                let dev = (sh as f64 / tot as f64 - 0.3).abs();
                if dev < best.0 {
                    best = (dev, x, y);
                }
            }
        }
        // the daily nuts (10 a tree at 6 creatures) scale; drop interval is a whole number of ticks
        let nut_every = (DAY as u32 / sc(10)) as i64;
        w.add_plant("nut tree", best.1, best.2, P_NUT, 0.0, 0, 0, 0, 0.0, nut_every, 3.0);
        let (x, y) = next(&w, &mut pd);
        w.add_plant("nut tree", x, y, P_NUT, 0.0, 0, 0, 0, 0.0, nut_every, 3.0);
        // SPEC GAP 5: each fruit plant starts with half its cap of fruit (rounded up)
        for pi in 0..w.plants.len() {
            let n = (w.plants[pi].cap + 1) / 2;
            for _ in 0..n {
                w.spawn_fruit(pi);
            }
        }
        // loose things
        let mut k = 0u64;
        for (proto, n) in [(P_SMALL, sc(12)), (P_MEDIUM, sc(8)), (P_FLAT, sc(8)), (P_STICK, sc(8))] {
            for _ in 0..n {
                k += 1;
                let mut d = Draw::new(seed, 2000 + k, 0, p::MAP);
                let (x, y) = w.land_cell(&mut d);
                w.spawn(proto, x, y);
            }
        }
        for _ in 0..sc(3) {
            k += 1;
            let mut d = Draw::new(seed, 2000 + k, 0, p::MAP);
            let (x, y) = w.land_cell(&mut d);
            let id = w.spawn(P_LOG, x, y);
            w.logs.push(id);
            for _ in 0..3 {
                w.spawn_child(id, P_GRUB, true); // SPEC GAP 6: a log starts with 3 grubs
            }
        }
        // creatures
        for ci in 0..cr as usize {
            let mut d = Draw::new(seed, 4000 + ci as u64, 0, p::MAP);
            let (x, y) = w.land_cell(&mut d);
            w.add_creature(x, y);
        }
        w
    }

    pub fn add_creature(&mut self, x: i32, y: i32) -> usize {
        let parts = seed_body(&self.tables);
        let n = parts.len();
        let bw = body_weight(&parts);
        let mut pic = Picture::new();
        pic.born(water_bundle(self));
        self.creatures.push(Creature {
            alive: true,
            death: None,
            x,
            y,
            parts,
            held: vec![None; n],
            energy: 3000.0,
            water: 1.0,
            damage: 0.0,
            tired: 0.0,
            heading: 0,
            doing: None,
            pending: None,
            pic,
            touched: BTreeSet::new(),
            budget: vec![],
            body_weight: bw,
            ease: vec![[0.0; 5]; (NB * NB) as usize],
            alone: 0.0,
            moved: -1000,
            touched_cr: BTreeSet::new(),
        });
        self.creatures.len() - 1
    }

    // ---------- the tick ----------

    pub fn tick(&mut self) {
        if self.tick % DAY == 0 {
            for c in self.creatures.iter_mut() {
                for e in c.ease.iter_mut() {
                    for v in e.iter_mut() {
                        *v *= 0.9;
                    }
                }
            }
        }
        self.growth();
        self.grow_caps();
        self.things_tick();
        for ci in 0..self.creatures.len() {
            self.creature_step(ci);
        }
        self.tick += 1;
    }

    fn growth(&mut self) {
        let t = self.tick;
        for pi in 0..self.plants.len() {
            let (every, drop_every, offset) = (self.plants[pi].every, self.plants[pi].drop_every, self.plants[pi].offset);
            if every > 0 && (t + offset) % every == 0 {
                let alive: Vec<u32> = self.plants[pi]
                    .fruit
                    .iter()
                    .cloned()
                    .filter(|&f| {
                        let th = &self.things[f as usize];
                        th.attached && th.place == Place::Ground
                    })
                    .collect();
                self.plants[pi].fruit = alive;
                if self.plants[pi].fruit.len() < self.plants[pi].cap {
                    self.spawn_fruit(pi);
                }
            }
            if drop_every > 0 && (t + offset) % drop_every == 0 {
                let (px, py, r, proto) = (self.plants[pi].x, self.plants[pi].y, self.plants[pi].drop_radius, self.plants[pi].proto);
                let mut cand = vec![];
                for y in (py - r).max(0)..=(py + r).min(H - 1) {
                    for x in (px - r).max(0)..=(px + r).min(W - 1) {
                        if (x, y) != (px, py) && self.terr(x, y) != 2 {
                            cand.push((x, y));
                        }
                    }
                }
                let mut d = Draw::new(self.seed, 5000 + pi as u64, t as u64, p::NUT);
                let (x, y) = cand[d.below(cand.len())];
                self.spawn(proto, x, y);
            }
        }
    }

    /// Step 2: one cap per log every 18 hours (each log on its own phase), within 2 m of it, at most 2 standing per log.
    fn grow_caps(&mut self) {
        let t = self.tick;
        for li in 0..self.logs.len() {
            let off = (h4(self.seed, 6000 + li as u64, 0, p::GROW) % 1080) as i64;
            if (t + off) % 1080 != 0 {
                continue;
            }
            let lid = self.logs[li];
            let (lx, ly) = (self.things[lid as usize].x, self.things[lid as usize].y);
            let standing = self.things.iter().filter(|c| c.mat == self.protos[P_CAP].mat && c.place == Place::Ground && (c.x - lx) * (c.x - lx) + (c.y - ly) * (c.y - ly) <= 4).count();
            if standing >= 2 {
                continue;
            }
            let mut cand = vec![];
            for y in (ly - 2).max(0)..=(ly + 2).min(H - 1) {
                for x in (lx - 2).max(0)..=(lx + 2).min(W - 1) {
                    if (x - lx) * (x - lx) + (y - ly) * (y - ly) <= 4 && self.terr(x, y) == 0 {
                        cand.push((x, y));
                    }
                }
            }
            if cand.is_empty() {
                continue;
            }
            let mut d = Draw::new(self.seed, 6000 + li as u64, t as u64, p::NUT);
            let (x, y) = cand[d.below(cand.len())];
            self.spawn(P_CAP, x, y);
        }
    }

    pub fn detach(&mut self, id: u32) {
        let t = &mut self.things[id as usize];
        t.attached = false;
        t.height = 0.0;
        t.hold = 0.0;
        t.moved = self.tick;
    }

    pub fn things_tick(&mut self) {
        let tick = self.tick;
        for i in 0..self.things.len() {
            if self.things[i].place == Place::Gone {
                continue;
            }
            let (place, mat, attached, fixed) = {
                let t = &self.things[i];
                (t.place, t.mat, t.attached, t.fixed)
            };
            if place == Place::Ground && attached && !fixed {
                let t = &mut self.things[i];
                t.hang_age += 1;
                if t.fall_after > 0 && t.hang_age >= t.fall_after {
                    self.detach(i as u32);
                }
            }
            let in_water = place == Place::Ground && self.terr(self.things[i].x, self.things[i].y) > 0 && !self.things[i].attached;
            if let Some((_, wt, dt)) = self.tables.soak[mat] {
                let t = &mut self.things[i];
                if in_water {
                    t.wet = (t.wet + 1.0 / wt as f64).min(1.0);
                } else if place == Place::Ground || matches!(place, Place::Held(..)) {
                    t.wet = (t.wet - 1.0 / dt as f64).max(0.0);
                }
            }
            if let Some((to, ticks)) = self.tables.becomes[mat] {
                if place == Place::Ground && !attached && !in_water {
                    let t = &mut self.things[i];
                    t.ground_age += 1;
                    if t.ground_age >= ticks {
                        t.mat = to;
                        t.ground_age = 0;
                    }
                }
            }
        }
        if tick % 60 == 0 {
            let mut cnt = vec![0u32; self.things.len()];
            for t in self.things.iter() {
                match t.place {
                    Place::Inside(c) | Place::Under(c) => cnt[c as usize] += 1,
                    _ => {}
                }
            }
            for i in 0..self.things.len() {
                if self.things[i].place == Place::Gone {
                    continue;
                }
                if let Some(r) = self.things[i].regen.clone() {
                    let mut r = r;
                    if cnt[i] < r.cap {
                        r.timer += 60;
                        if r.timer >= r.every {
                            r.timer = 0;
                            self.things[i].regen = Some(r.clone());
                            self.spawn_child(i as u32, r.child, r.inside);
                            continue;
                        }
                    } else {
                        r.timer = 0;
                    }
                    self.things[i].regen = Some(r);
                }
            }
        }
    }

    // ---------- creatures ----------

    pub fn budget_mut(&mut self, ci: usize, day: usize) -> &mut Budget {
        let n = self.tables.mats.len();
        let c = &mut self.creatures[ci];
        while c.budget.len() <= day {
            c.budget.push(Budget { ein: vec![0.0; n], rest: 0.0, mv: 0.0, act: 0.0, win: 0.0, wout: 0.0 });
        }
        &mut c.budget[day]
    }

    pub fn held_weight(&self, ci: usize) -> f64 {
        let c = &self.creatures[ci];
        let mut s = 0.0;
        for h in c.held.iter().flatten() {
            s += self.things[*h as usize].total_weight();
        }
        s
    }

    fn move_toward(&mut self, ci: usize, tx: i32, ty: i32) -> bool {
        let mut moved = false;
        for _ in 0..3 {
            let (cx, cy) = (self.creatures[ci].x, self.creatures[ci].y);
            if (tx - cx).abs().max((ty - cy).abs()) <= 1 {
                break;
            }
            let cur = (tx - cx) * (tx - cx) + (ty - cy) * (ty - cy);
            let mut best = (cur, cx, cy);
            for (dx, dy) in DIRS.iter() {
                let (nx, ny) = (cx + dx, cy + dy);
                if !self.walkable(nx, ny) {
                    continue;
                }
                let d = (tx - nx) * (tx - nx) + (ty - ny) * (ty - ny);
                if d < best.0 {
                    best = (d, nx, ny);
                }
            }
            if (best.1, best.2) == (cx, cy) {
                break;
            }
            self.creatures[ci].x = best.1;
            self.creatures[ci].y = best.2;
            moved = true;
        }
        moved
    }

    fn move_away(&mut self, ci: usize, tx: i32, ty: i32) -> bool {
        let mut moved = false;
        for _ in 0..3 {
            let (cx, cy) = (self.creatures[ci].x, self.creatures[ci].y);
            let cur = (tx - cx) * (tx - cx) + (ty - cy) * (ty - cy);
            let mut best = (cur, cx, cy);
            for (dx, dy) in DIRS.iter() {
                let (nx, ny) = (cx + dx, cy + dy);
                if !self.walkable(nx, ny) {
                    continue;
                }
                let d = (tx - nx) * (tx - nx) + (ty - ny) * (ty - ny);
                if d > best.0 {
                    best = (d, nx, ny);
                }
            }
            if (best.1, best.2) == (cx, cy) {
                break;
            }
            self.creatures[ci].x = best.1;
            self.creatures[ci].y = best.2;
            moved = true;
        }
        moved
    }

    fn move_on(&mut self, ci: usize) {
        for _ in 0..3 {
            let (cx, cy) = (self.creatures[ci].x, self.creatures[ci].y);
            let h = self.creatures[ci].heading as i32;
            let mut done = false;
            for off in [0, 1, -1, 2, -2, 3, -3, 4] {
                let k = (h + off).rem_euclid(8);
                let (dx, dy) = DIRS[k as usize];
                if self.walkable(cx + dx, cy + dy) {
                    self.creatures[ci].x = cx + dx;
                    self.creatures[ci].y = cy + dy;
                    self.creatures[ci].heading = k as u8;
                    done = true;
                    break;
                }
            }
            if !done {
                break;
            }
        }
    }

    pub fn creature_step(&mut self, ci: usize) {
        if !self.creatures[ci].alive {
            return;
        }
        if self.creatures[ci].doing.is_none() {
            decide(self, ci);
        }
        let doing = self.creatures[ci].doing.unwrap();
        let o = doing.opt;
        let day = (self.tick / DAY) as usize;
        let mut ended = false;
        let mut energy_cost;
        let mut resting = false;
        let pos0 = (self.creatures[ci].x, self.creatures[ci].y);
        match o.act {
            act::APPROACH => {
                let (tx, ty) = match o.target {
                    Target::Thing(id) => {
                        let t = &self.things[id as usize];
                        if t.place != Place::Ground {
                            (self.creatures[ci].x, self.creatures[ci].y)
                        } else {
                            (t.x, t.y)
                        }
                    }
                    Target::Creature(j) => {
                        if self.creatures[j].alive {
                            (self.creatures[j].x, self.creatures[j].y)
                        } else {
                            (self.creatures[ci].x, self.creatures[ci].y)
                        }
                    }
                    Target::Water(x, y) => (x, y),
                    Target::None | Target::Block(..) => (self.creatures[ci].x, self.creatures[ci].y),
                };
                let moved = self.move_toward(ci, tx, ty);
                let (cx, cy) = (self.creatures[ci].x, self.creatures[ci].y);
                if !moved || (tx - cx).abs().max((ty - cy).abs()) <= 1 {
                    ended = true;
                }
                energy_cost = MOVE_COST * (1.0 + self.held_weight(ci) / self.creatures[ci].body_weight);
                self.budget_mut(ci, day).mv += energy_cost;
            }
            act::GOTO => {
                if let Target::Block(bx, by) = o.target {
                    let inside = |s: &World| s.creatures[ci].x / BLOCK == bx && s.creatures[ci].y / BLOCK == by;
                    if inside(self) {
                        ended = true;
                    } else {
                        let (tx, ty) = block_goal(self, bx, by).unwrap_or((self.creatures[ci].x, self.creatures[ci].y));
                        let moved = self.move_toward(ci, tx, ty);
                        if !moved || inside(self) {
                            ended = true;
                        }
                    }
                }
                energy_cost = MOVE_COST * (1.0 + self.held_weight(ci) / self.creatures[ci].body_weight);
                self.budget_mut(ci, day).mv += energy_cost;
            }
            act::RETREAT => {
                if let Target::Thing(id) = o.target {
                    let (tx, ty) = (self.things[id as usize].x, self.things[id as usize].y);
                    self.move_away(ci, tx, ty);
                }
                if let Target::Creature(j) = o.target {
                    let (tx, ty) = (self.creatures[j].x, self.creatures[j].y);
                    self.move_away(ci, tx, ty);
                }
                energy_cost = MOVE_COST * (1.0 + self.held_weight(ci) / self.creatures[ci].body_weight);
                self.budget_mut(ci, day).mv += energy_cost;
            }
            act::MOVEON => {
                if doing.left == 10 {
                    let mut d = Draw::new(self.seed, ci as u64, self.tick as u64, p::DRIFT);
                    let r = d.below(3) as u8; // drift: -1, 0 or +1 step of 45 degrees
                    let c = &mut self.creatures[ci];
                    c.heading = ((c.heading as i32 + r as i32 - 1).rem_euclid(8)) as u8;
                }
                self.move_on(ci);
                energy_cost = MOVE_COST * (1.0 + self.held_weight(ci) / self.creatures[ci].body_weight);
                self.budget_mut(ci, day).mv += energy_cost;
            }
            act::REST => {
                resting = true;
                energy_cost = REST_COST;
                self.budget_mut(ci, day).rest += energy_cost;
            }
            _ => {
                let out = crate::meet::resolve(self, ci, &o);
                if let Some(pd) = self.creatures[ci].pending.as_mut() {
                    pd.outcome = out;
                }
                energy_cost = ACT_COST;
                self.budget_mut(ci, day).act += energy_cost;
                ended = true;
            }
        }
        if (self.creatures[ci].x, self.creatures[ci].y) != pos0 {
            self.creatures[ci].moved = self.tick;
        }
        // the alone gap: rises 1 per 12 hours while no living creature is within sense range, falls 1 per hour
        // while one is within 6 m. SPEC GAP 6: within 6 m wins where both would apply (at night).
        {
            let r2 = if is_day(self.tick) { 144 } else { 9 };
            let (cx, cy) = (self.creatures[ci].x, self.creatures[ci].y);
            let (mut near, mut close) = (false, false);
            for (j, o) in self.creatures.iter().enumerate() {
                if j == ci || !o.alive {
                    continue;
                }
                let d2 = (o.x - cx) * (o.x - cx) + (o.y - cy) * (o.y - cy);
                if d2 <= r2 {
                    near = true;
                }
                if d2 <= 36 {
                    close = true;
                }
            }
            let c = &mut self.creatures[ci];
            if close {
                c.alone = (c.alone - 1.0 / 60.0).max(0.0);
            } else if !near {
                c.alone = (c.alone + 1.0 / ALONE_RISE_TICKS).min(1.0);
            }
        }
        // body per tick
        {
            let c = &mut self.creatures[ci];
            c.energy -= energy_cost;
            c.water -= WATER_LOSS;
            c.damage = (c.damage - HEAL).max(0.0);
            if resting {
                c.tired = (c.tired - 1.0 / 360.0).max(0.0);
            } else {
                c.tired = (c.tired + 1.0 / 960.0).min(1.0);
            }
        }
        self.budget_mut(ci, day).wout += WATER_LOSS;
        energy_cost = 0.0;
        let _ = energy_cost;
        // death
        let cause = {
            let c = &self.creatures[ci];
            if c.energy <= 0.0 {
                Some("hunger")
            } else if c.water <= 0.0 {
                Some("thirst")
            } else if c.damage >= 1.0 {
                Some("damage")
            } else {
                None
            }
        };
        if let Some(cause) = cause {
            self.die(ci, cause);
            return;
        }
        if ended || doing.left <= 1 {
            self.creatures[ci].doing = None;
        } else if let Some(d) = self.creatures[ci].doing.as_mut() {
            d.left -= 1;
        }
    }

    /// A creature dies (or is removed): what it held drops where it stood, and it is no longer sensed.
    pub fn die(&mut self, ci: usize, cause: &'static str) {
        let tick = self.tick;
        let held: Vec<u32> = self.creatures[ci].held.iter().flatten().cloned().collect();
        let (x, y) = (self.creatures[ci].x, self.creatures[ci].y);
        for h in held {
            let t = &mut self.things[h as usize];
            t.place = Place::Ground;
            t.x = x;
            t.y = y;
        }
        let c = &mut self.creatures[ci];
        for h in c.held.iter_mut() {
            *h = None;
        }
        c.alive = false;
        c.death = Some((tick, cause));
        c.doing = None;
        if let Some(pd) = c.pending.take() {
            if let Some(mut s) = pd.text {
                s.push_str(&format!(" | result: {}", if cause == "removed" { "removed".to_string() } else { format!("died of {}", cause) }));
                self.trace_lines.push(s);
            }
        }
    }

    pub fn finish(&mut self) {
        for ci in 0..self.creatures.len() {
            if let Some(pd) = self.creatures[ci].pending.take() {
                if let Some(mut s) = pd.text {
                    s.push_str(" | result: (run ended)");
                    self.trace_lines.push(s);
                }
            }
        }
    }

    // ---------- state hash ----------

    pub fn state_hash(&self) -> u64 {
        let mut h = 0x1234_5678_9abc_def0u64;
        let mut u = |v: u64| {
            h = mix(h ^ v);
        };
        u(self.tick as u64);
        for t in self.things.iter() {
            u(t.id as u64);
            u(match t.place {
                Place::Ground => 1,
                Place::Held(a, b) => 2 + ((a as u64) << 8) + ((b as u64) << 16),
                Place::Inside(c) => 3 + ((c as u64) << 8),
                Place::Under(c) => 4 + ((c as u64) << 8),
                Place::Gone => 5,
            });
            u(t.x as u64);
            u(t.y as u64);
            u(t.mat as u64);
            for f in [t.height, t.weight, t.payload, t.wet, t.len, t.hold.min(1e9)] {
                u(f.to_bits());
            }
            u(t.attached as u64);
            u(t.ground_age as u64);
            u(t.hang_age as u64);
            u(t.moved as u64);
            if let Some(r) = &t.regen {
                u(r.timer as u64);
            }
        }
        for c in self.creatures.iter() {
            u(c.alive as u64);
            u(c.x as u64);
            u(c.y as u64);
            for f in [c.energy, c.water, c.damage, c.tired, c.alone] {
                u(f.to_bits());
            }
            u(c.moved as u64);
            for id in c.touched_cr.iter() {
                u(*id as u64);
            }
            u(c.heading as u64);
            for e in c.ease.iter() {
                for v in e.iter() {
                    u(v.to_bits());
                }
            }
            for hd in c.held.iter() {
                u(hd.map_or(u64::MAX, |v| v as u64));
            }
            for id in c.touched.iter() {
                u(*id as u64);
            }
            for (k, e) in c.pic.map.iter() {
                u(k.grain as u64);
                u(k.act as u64);
                u(k.mark as u64);
                u(k.tgt as u64);
                u(k.held as u64);
                u(e.tried as u64);
                u(e.seen as u64);
                for v in e.own.iter().chain(e.eventual.iter()) {
                    u(v.to_bits());
                }
                u(e.dd.to_bits());
                u(e.spread.to_bits());
                for (a, n) in e.after.iter() {
                    u(a.target as u64);
                    u(a.new as u64);
                    u(*n as u64);
                }
            }
        }
        for p in self.plants.iter() {
            for f in p.fruit.iter() {
                u(*f as u64);
            }
        }
        u(self.decisions);
        u(self.diary.legacy_lines());
        h
    }
}
