//! The engine under the rules: named stocks, flows between them, and the books.
//!
//! Every change to a conserved stock goes through `Ctx::mv` (or `World::mv` outside the step),
//! which moves the amount and adds it to a table indexed by flow and area. The books are then
//! checked by the engine once a year for every conserved stock, not by hand-kept ledgers.
//!
//! The step runs as phases. In a parallel phase each thread works on whole horizontal bands of
//! rows; it writes only cells in its own bands and reads neighbours only from arrays nobody writes
//! in that phase. Each band keeps its own tally, and tallies are merged in band order, so the
//! result never depends on the number of threads.

use crate::plants::Species;
use crate::settings::Settings;
use crate::world::World;

pub const AX: usize = 8;
pub const AY: usize = 5;
pub const NA: usize = AX * AY;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Group {
    Water,
    Nutrients,
    Heat,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Place {
    /// One value per cell, in the unit given per square metre.
    Cells,
    /// A single reservoir for the whole world.
    Pool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Role {
    Store,
    /// Outside the world: things come from it or go to it, and it keeps a running count.
    Boundary,
    /// Inside the world, but where things are laid down and kept for a long time (the sea floor,
    /// lake beds). The books check it; it is not expected to level off.
    Sink,
}

#[derive(Clone, Copy, Debug)]
pub struct StockDef {
    pub name: &'static str,
    pub unit: &'static str,
    pub group: Group,
    pub place: Place,
    pub role: Role,
}

#[derive(Clone, Copy, Debug)]
pub struct FlowDef {
    pub name: &'static str,
    pub from: usize,
    pub to: usize,
}

pub const W_STANDING: usize = 0;
pub const W_SOIL: usize = 1;
pub const W_VAPOUR: usize = 2;
pub const W_SEA: usize = 3;
pub const W_EDGE: usize = 4;
pub const W_HAND: usize = 5;
pub const N_SOIL: usize = 6;
pub const N_DISS: usize = 7;
pub const N_LIVING: usize = 8;
pub const N_ROCK: usize = 9;
pub const N_FLOOR: usize = 10;
pub const N_SMOKE: usize = 11;
pub const N_HAND: usize = 12;
pub const H_CELLS: usize = 13;
pub const H_SUN: usize = 14;
pub const H_SPACE: usize = 15;
pub const W_GROUND: usize = 16;
pub const N_GWDISS: usize = 17;
pub const N_BED: usize = 18;
pub const N_ANIMAL: usize = 19;
pub const N_CARCASS: usize = 20;
pub const W_ANIMAL: usize = 21;
pub const NS: usize = 22;

use Group::*;
use Place::*;
use Role::*;

pub const STOCKS: [StockDef; NS] = [
    StockDef { name: "standing water", unit: "m3", group: Water, place: Cells, role: Store },
    StockDef { name: "soil water", unit: "m3", group: Water, place: Cells, role: Store },
    StockDef { name: "water in the air", unit: "m3", group: Water, place: Cells, role: Store },
    StockDef { name: "sea reservoir", unit: "m3", group: Water, place: Pool, role: Store },
    StockDef { name: "edge air", unit: "m3", group: Water, place: Pool, role: Boundary },
    StockDef { name: "hand (water)", unit: "m3", group: Water, place: Pool, role: Boundary },
    StockDef { name: "soil nutrients", unit: "kg", group: Nutrients, place: Cells, role: Store },
    StockDef { name: "dissolved nutrients", unit: "kg", group: Nutrients, place: Cells, role: Store },
    StockDef { name: "nutrients in plants", unit: "kg", group: Nutrients, place: Cells, role: Store },
    StockDef { name: "rock", unit: "kg", group: Nutrients, place: Pool, role: Boundary },
    StockDef { name: "sea floor", unit: "kg", group: Nutrients, place: Pool, role: Sink },
    StockDef { name: "smoke", unit: "kg", group: Nutrients, place: Pool, role: Boundary },
    StockDef { name: "hand (nutrients)", unit: "kg", group: Nutrients, place: Pool, role: Boundary },
    StockDef { name: "heat in cells", unit: "C*m2", group: Heat, place: Cells, role: Store },
    StockDef { name: "sun", unit: "C*m2", group: Heat, place: Pool, role: Boundary },
    StockDef { name: "space", unit: "C*m2", group: Heat, place: Pool, role: Boundary },
    StockDef { name: "groundwater", unit: "m3", group: Water, place: Cells, role: Store },
    StockDef { name: "nutrients in groundwater", unit: "kg", group: Nutrients, place: Cells, role: Store },
    StockDef { name: "lake bed", unit: "kg", group: Nutrients, place: Cells, role: Sink },
    StockDef { name: "nutrients in animals", unit: "kg", group: Nutrients, place: Cells, role: Store },
    StockDef { name: "nutrients in carcasses", unit: "kg", group: Nutrients, place: Cells, role: Store },
    StockDef { name: "water in animals", unit: "m3", group: Water, place: Cells, role: Store },
];

pub const F_RAIN_LAND: usize = 0;
pub const F_RAIN_SEA: usize = 1;
pub const F_EVAP_SEA: usize = 2;
pub const F_EVAP_FRESH: usize = 3;
pub const F_EVAP_ICE: usize = 4;
pub const F_EVAP_SOIL: usize = 5;
pub const F_SOAK: usize = 6;
pub const F_SPILL: usize = 7;
pub const F_SEA_FILL: usize = 8;
pub const F_SEA_DRAIN: usize = 9;
pub const F_EDGE_IN: usize = 10;
pub const F_EDGE_OUT: usize = 11;
pub const F_HAND_W_IN: usize = 12;
pub const F_HAND_W_OUT: usize = 13;
pub const F_RUN: usize = 14;
pub const F_SEEP: usize = 15;
pub const F_WIND: usize = 16;
pub const F_WEATHER: usize = 17;
pub const F_UPTAKE: usize = 18;
pub const F_DECAY: usize = 19;
pub const F_ASH: usize = 20;
pub const F_SMOKE: usize = 21;
pub const F_LEACH: usize = 22;
pub const F_SETTLE: usize = 23;
pub const F_TO_FLOOR: usize = 24;
pub const F_CARRY: usize = 25;
pub const F_SEED: usize = 26;
pub const F_HAND_N_SOIL: usize = 27;
pub const F_HAND_N_PLANT: usize = 28;
pub const F_HAND_N_OUT: usize = 29;
pub const F_WARM: usize = 30;
pub const F_COOL: usize = 31;
pub const F_DRAIN: usize = 32;
pub const F_BASEFLOW: usize = 33;
pub const F_SPRING: usize = 34;
pub const F_GW_RUN: usize = 35;
pub const F_SEA_GW_IN: usize = 36;
pub const F_SEA_GW_OUT: usize = 37;
pub const F_ROOTS: usize = 38;
pub const F_LEACH_DOWN: usize = 39;
pub const F_GW_CARRY: usize = 40;
pub const F_GW_EMERGE: usize = 41;
pub const F_GW_TO_FLOOR: usize = 42;
pub const F_DISS_SOAK: usize = 43;
pub const F_LAB_SOIL: usize = 44;
pub const F_LAB_VAPOUR: usize = 45;
pub const F_DRY_LEAVE: usize = 46;
pub const F_TO_BED: usize = 47;
pub const F_BED_RETURN: usize = 48;
pub const F_GRAZE: usize = 49;
pub const F_DUNG: usize = 50;
pub const F_DIE: usize = 51;
pub const F_SCAVENGE: usize = 52;
pub const F_ROT: usize = 53;
pub const F_DRINK: usize = 54;
pub const F_BREATH: usize = 55;
pub const F_ANIMAL_N_MOVE: usize = 56;
pub const F_ANIMAL_W_MOVE: usize = 57;
pub const NF: usize = 58;

pub const FLOWS: [FlowDef; NF] = [
    FlowDef { name: "rain on land", from: W_VAPOUR, to: W_STANDING },
    FlowDef { name: "rain on sea", from: W_VAPOUR, to: W_STANDING },
    FlowDef { name: "evaporation from sea", from: W_SEA, to: W_VAPOUR },
    FlowDef { name: "evaporation from fresh water", from: W_STANDING, to: W_VAPOUR },
    FlowDef { name: "ice and snow to air", from: W_STANDING, to: W_VAPOUR },
    FlowDef { name: "evaporation from soil and leaves", from: W_SOIL, to: W_VAPOUR },
    FlowDef { name: "soaking in", from: W_STANDING, to: W_SOIL },
    FlowDef { name: "soil water spilled (brush)", from: W_SOIL, to: W_STANDING },
    FlowDef { name: "ocean fills sea cells", from: W_SEA, to: W_STANDING },
    FlowDef { name: "sea cells drain to ocean", from: W_STANDING, to: W_SEA },
    FlowDef { name: "air blowing in at the edge", from: W_EDGE, to: W_VAPOUR },
    FlowDef { name: "air blowing out at the edge", from: W_VAPOUR, to: W_EDGE },
    FlowDef { name: "water painted in", from: W_HAND, to: W_STANDING },
    FlowDef { name: "water drained by hand", from: W_STANDING, to: W_HAND },
    FlowDef { name: "running water between areas", from: W_STANDING, to: W_STANDING },
    FlowDef { name: "soil water seeping between areas", from: W_SOIL, to: W_SOIL },
    FlowDef { name: "wind carrying water between areas", from: W_VAPOUR, to: W_VAPOUR },
    FlowDef { name: "rock weathering", from: N_ROCK, to: N_SOIL },
    FlowDef { name: "plant uptake", from: N_SOIL, to: N_LIVING },
    FlowDef { name: "decay and death", from: N_LIVING, to: N_SOIL },
    FlowDef { name: "ash", from: N_LIVING, to: N_SOIL },
    FlowDef { name: "smoke", from: N_LIVING, to: N_SMOKE },
    FlowDef { name: "dissolved by water", from: N_SOIL, to: N_DISS },
    FlowDef { name: "settling out", from: N_DISS, to: N_SOIL },
    FlowDef { name: "washed to the sea floor", from: N_DISS, to: N_FLOOR },
    FlowDef { name: "carried by water between areas", from: N_DISS, to: N_DISS },
    FlowDef { name: "seeds between areas", from: N_LIVING, to: N_LIVING },
    FlowDef { name: "fed by hand", from: N_HAND, to: N_SOIL },
    FlowDef { name: "planted by hand", from: N_HAND, to: N_LIVING },
    FlowDef { name: "cleared by hand", from: N_LIVING, to: N_HAND },
    FlowDef { name: "warming by sun and season", from: H_SUN, to: H_CELLS },
    FlowDef { name: "cooling to space", from: H_CELLS, to: H_SPACE },
    FlowDef { name: "draining down", from: W_SOIL, to: W_GROUND },
    FlowDef { name: "groundwater seeping into streams", from: W_GROUND, to: W_STANDING },
    FlowDef { name: "springs (table above ground)", from: W_GROUND, to: W_STANDING },
    FlowDef { name: "groundwater flowing between areas", from: W_GROUND, to: W_GROUND },
    FlowDef { name: "sea fills ground under the sea", from: W_SEA, to: W_GROUND },
    FlowDef { name: "ground under the sea drains to it", from: W_GROUND, to: W_SEA },
    FlowDef { name: "deep roots lift groundwater", from: W_GROUND, to: W_SOIL },
    FlowDef { name: "washed down with draining water", from: N_SOIL, to: N_GWDISS },
    FlowDef { name: "carried by groundwater between areas", from: N_GWDISS, to: N_GWDISS },
    FlowDef { name: "coming up with springs and seepage", from: N_GWDISS, to: N_DISS },
    FlowDef { name: "groundwater to the sea floor", from: N_GWDISS, to: N_FLOOR },
    FlowDef { name: "soaking in with water", from: N_DISS, to: N_GWDISS },
    FlowDef { name: "soil water set by the lab", from: W_HAND, to: W_SOIL },
    FlowDef { name: "water in the air set by the lab", from: W_HAND, to: W_VAPOUR },
    FlowDef { name: "left behind where water dries", from: N_DISS, to: N_SOIL },
    FlowDef { name: "settling on a lake bed", from: N_DISS, to: N_BED },
    FlowDef { name: "lake bed back to soil", from: N_BED, to: N_SOIL },
    FlowDef { name: "plants eaten by animals", from: N_LIVING, to: N_ANIMAL },
    FlowDef { name: "dung", from: N_ANIMAL, to: N_SOIL },
    FlowDef { name: "animal deaths", from: N_ANIMAL, to: N_CARCASS },
    FlowDef { name: "flesh eaten", from: N_CARCASS, to: N_ANIMAL },
    FlowDef { name: "carcasses rotting", from: N_CARCASS, to: N_SOIL },
    FlowDef { name: "drunk by animals", from: W_STANDING, to: W_ANIMAL },
    FlowDef { name: "breathed and sweated out", from: W_ANIMAL, to: W_VAPOUR },
    FlowDef { name: "animals carrying nutrients between areas", from: N_ANIMAL, to: N_ANIMAL },
    FlowDef { name: "animals carrying water between areas", from: W_ANIMAL, to: W_ANIMAL },
];

/// A band's tally for one year: flow totals per area (in per-cell units: metres or kg/m2 summed
/// over cells) and changes to the pools.
#[derive(Clone)]
pub struct Acc {
    pub tab: Vec<f64>,
    pub pool: [f64; NS],
    /// Sum and count of sea-cell temperatures, for the open ocean's temperature.
    pub sea_sum: f64,
    pub sea_n: f64,
}

impl Acc {
    fn new() -> Acc {
        Acc { tab: vec![0.0; NF * NA], pool: [0.0; NS], sea_sum: 0.0, sea_n: 0.0 }
    }
    #[inline(always)]
    pub fn rec(&mut self, f: usize, area: usize, amt: f32) {
        debug_assert!(f < NF && area < NA);
        // Every flow and area index is in range (areas come from `area_of`, below NA), and this runs
        // several times per cell per step, so the bounds check is left out.
        unsafe { *self.tab.get_unchecked_mut(f * NA + area) += amt as f64 };
    }
}

/// What a band hands back besides its tally: cells that caught fire and seeds that were cast.
#[derive(Clone, Default)]
pub struct BandOut {
    pub lit: Vec<(u32, f32)>,
    pub seeds: Vec<crate::plants::Cast>,
}

/// One year's books.
#[derive(Clone)]
pub struct YearBook {
    /// Flow totals, NF x NA, in m3 or kg.
    pub flows: Vec<f64>,
    /// Holdings at the end of the year, NS x NA (pools are put in area 0).
    pub held: Vec<f64>,
    /// For each stock: (change held) - (flows in - flows out), relative to the larger holding.
    pub err: [f64; NS],
}

impl YearBook {
    pub fn flow(&self, f: usize) -> f64 {
        self.flows[f * NA..(f + 1) * NA].iter().sum()
    }
    pub fn held(&self, s: usize) -> f64 {
        self.held[s * NA..(s + 1) * NA].iter().sum()
    }
}

#[derive(Clone)]
pub struct Book {
    pub area_of: Vec<u8>,
    /// 1 where the cell and its eight neighbours (those on the map) are all in one area, so a
    /// sideways move to or from a neighbour never crosses areas and is not written.
    pub area_inner: Vec<u8>,
    /// Square metres per cell.
    pub cell_area: f64,
    /// Pools, in m3 or kg.
    pub pool: [f64; NS],
    /// One tally per band, plus one last for work done outside the step (brushes, fire).
    pub accs: Vec<Acc>,
    pub outs: Vec<BandOut>,
    /// Holdings per stock and area when the current year began.
    pub held0: Vec<f64>,
    /// Holdings when the books were opened.
    pub held_open: Vec<f64>,
    pub years: Vec<YearBook>,
    /// Bands as row ranges.
    pub bands: Vec<(usize, usize)>,
    pub open: bool,
}

impl Book {
    pub fn new(w: usize, h: usize, cell_m: f32) -> Book {
        let mut area_of = vec![0u8; w * h];
        for y in 0..h {
            for x in 0..w {
                area_of[y * w + x] = ((y * AY / h) * AX + x * AX / w) as u8;
            }
        }
        let mut area_inner = vec![0u8; w * h];
        for y in 0..h {
            for x in 0..w {
                let a = area_of[y * w + x];
                let mut same = true;
                for yy in y.saturating_sub(1)..(y + 2).min(h) {
                    for xx in x.saturating_sub(1)..(x + 2).min(w) {
                        same &= area_of[yy * w + xx] == a;
                    }
                }
                area_inner[y * w + x] = same as u8;
            }
        }
        // Bands of about four rows, fixed by the map size alone.
        let nb = (h / 4).max(1);
        let bands: Vec<(usize, usize)> = (0..nb).map(|b| (b * h / nb, (b + 1) * h / nb)).collect();
        Book {
            area_of,
            area_inner,
            cell_area: cell_m as f64 * cell_m as f64,
            pool: [0.0; NS],
            accs: (0..=nb).map(|_| Acc::new()).collect(),
            outs: (0..nb).map(|_| BandOut::default()).collect(),
            held0: vec![0.0; NS * NA],
            held_open: vec![0.0; NS * NA],
            years: Vec::new(),
            bands,
            open: false,
        }
    }

    /// The tally used for work outside the step.
    pub fn serial(&mut self) -> &mut Acc {
        self.accs.last_mut().unwrap()
    }

    /// Apply the pool changes every band has gathered, in band order.
    pub fn settle_pools(&mut self) {
        let ca = self.cell_area;
        for a in self.accs.iter_mut() {
            for s in 0..NS {
                if a.pool[s] != 0.0 {
                    self.pool[s] += a.pool[s] * ca;
                    a.pool[s] = 0.0;
                }
            }
        }
    }
}

/// Holdings per stock and area, in m3 or kg.
pub fn holdings(wd: &World) -> Vec<f64> {
    let mut held = vec![0.0f64; NS * NA];
    let ca = wd.book.cell_area;
    let nc = wd.set.nutr_content;
    for i in 0..wd.w * wd.h {
        let a = wd.book.area_of[i] as usize;
        held[W_STANDING * NA + a] += wd.water[i] as f64;
        held[W_SOIL * NA + a] += (wd.moist[i] * wd.hold(i)) as f64;
        held[W_VAPOUR * NA + a] += wd.vapor[i] as f64;
        held[N_SOIL * NA + a] += wd.nutr[i] as f64;
        held[N_DISS * NA + a] += wd.diss[i] as f64;
        held[N_LIVING * NA + a] += (wd.bio[i] * nc) as f64;
        held[H_CELLS * NA + a] += wd.heat[i] as f64;
        held[W_GROUND * NA + a] += wd.gw[i] as f64;
        held[N_GWDISS * NA + a] += wd.gdiss[i] as f64;
        held[N_BED * NA + a] += wd.bed[i] as f64;
    }
    for v in held.iter_mut() {
        *v *= ca;
    }
    crate::animals::holdings(wd, &mut held);
    for s in 0..NS {
        if STOCKS[s].place == Pool {
            held[s * NA] = wd.book.pool[s];
        }
    }
    held
}

/// The books right now, for each group: (all stocks now - all stocks at opening) over what the
/// map holds (the ocean and outside stocks left out of the divisor). Every flow moves between two
/// stocks, so anything else is an error.
pub fn books_now(wd: &World, g: Group) -> f64 {
    let mut h = holdings(wd);
    for st in 0..NS {
        if STOCKS[st].place == Pool {
            h[st * NA] += wd.book.accs.iter().map(|a| a.pool[st]).sum::<f64>() * wd.book.cell_area;
        }
    }
    let (mut now, mut then, mut map) = (0.0f64, 0.0f64, 0.0f64);
    for s in 0..NS {
        if STOCKS[s].group != g {
            continue;
        }
        let a: f64 = h[s * NA..(s + 1) * NA].iter().sum();
        let b: f64 = wd.book.held_open[s * NA..(s + 1) * NA].iter().sum();
        now += a;
        then += b;
        if STOCKS[s].place == Cells {
            map += a;
        }
    }
    (now - then) / map.max(1e-30)
}

/// Open the books: from now on every year is checked.
pub fn open_books(wd: &mut World) {
    wd.book.settle_pools();
    for a in wd.book.accs.iter_mut() {
        a.tab.iter_mut().for_each(|v| *v = 0.0);
    }
    wd.book.held0 = holdings(wd);
    wd.book.held_open = wd.book.held0.clone();
    wd.book.years.clear();
    wd.book.open = true;
}

/// Close the year: merge the band tallies in band order, take holdings, check every stock.
pub fn close_year(wd: &mut World) {
    wd.book.settle_pools();
    let ca = wd.book.cell_area;
    let mut flows = vec![0.0f64; NF * NA];
    for a in wd.book.accs.iter_mut() {
        for k in 0..NF * NA {
            flows[k] += a.tab[k];
            a.tab[k] = 0.0;
        }
    }
    for v in flows.iter_mut() {
        *v *= ca;
    }
    let held = holdings(wd);
    let mut err = [0.0f64; NS];
    for s in 0..NS {
        if STOCKS[s].group == Heat {
            continue;
        }
        let sum = |h: &Vec<f64>| h[s * NA..(s + 1) * NA].iter().sum::<f64>();
        let (h0, h1) = (sum(&wd.book.held0), sum(&held));
        let mut net = 0.0;
        for f in 0..NF {
            let fd = FLOWS[f];
            if fd.from == fd.to {
                continue;
            }
            let t: f64 = flows[f * NA..(f + 1) * NA].iter().sum();
            if fd.to == s {
                net += t;
            }
            if fd.from == s {
                net -= t;
            }
        }
        let scale = h0.abs().max(h1.abs()).max(1e-30);
        err[s] = ((h1 - h0) - net) / scale;
    }
    if wd.book.open {
        wd.book.years.push(YearBook { flows, held: held.clone(), err });
    }
    wd.book.held0 = held;
}

/// A raw view of one array, shared by the threads of a step. Each phase writes only cells of its
/// own bands and reads neighbours only from arrays no one writes in that phase.
pub struct P<T>(pub *mut T, pub usize);
impl<T> Clone for P<T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for P<T> {}
unsafe impl<T> Send for P<T> {}
unsafe impl<T> Sync for P<T> {}
impl<T> P<T> {
    pub fn of(v: &mut Vec<T>) -> P<T> {
        P(v.as_mut_ptr(), v.len())
    }
}
impl<T: Copy> P<T> {
    #[inline(always)]
    pub fn r(self, i: usize) -> T {
        debug_assert!(i < self.1);
        unsafe { *self.0.add(i) }
    }
    #[inline(always)]
    pub fn w(self, i: usize, v: T) {
        debug_assert!(i < self.1);
        unsafe { *self.0.add(i) = v }
    }
    #[inline(always)]
    pub fn add(self, i: usize, v: T)
    where
        T: std::ops::Add<Output = T>,
    {
        self.w(i, self.r(i) + v)
    }
}

/// Everything a phase needs, as raw views and copied numbers. Built by the main thread before
/// each step; the world is not touched any other way while phases run.
#[derive(Clone, Copy)]
pub struct Ctx {
    pub w: usize,
    pub h: usize,
    pub cell_m: f32,
    pub dt: f32,
    pub tick: u64,
    pub seed: u64,
    pub set: *const Settings,
    pub sun: f32,
    pub radiation: f32,
    pub oxygen: f32,
    pub sea: f32,
    pub tilt: f32,
    pub season: f32,
    pub wind: (f32, f32),
    pub sea_t: f32,
    pub height: P<f32>,
    pub water: P<f32>,
    pub heat: P<f32>,
    pub moist: P<f32>,
    pub nutr: P<f32>,
    pub diss: P<f32>,
    pub gw: P<f32>,
    pub gdiss: P<f32>,
    pub bed: P<f32>,
    pub vapor: P<f32>,
    pub rain: P<f32>,
    pub mat: P<u8>,
    pub lat: P<f32>,
    pub plant: P<u16>,
    pub bio: P<f32>,
    pub burn: P<f32>,
    pub char: P<f32>,
    pub area_of: P<u8>,
    pub area_inner: P<u8>,
    pub species: P<Species>,
    /// Scratch arrays: eight outflows per cell (surface water, its nutrients, groundwater, its
    /// nutrients), and spare buffers.
    pub out8: P<f32>,
    pub wsum: P<f32>,
    pub gout8: P<f32>,
    pub gsum: P<f32>,
    pub seahold: P<f32>,
    pub open: P<u8>,
    pub tmp: P<f32>,
    pub tmp2: P<f32>,
    pub accs: P<Acc>,
    pub outs: P<BandOut>,
    pub bands: P<(usize, usize)>,
    pub no_rain: bool,
    pub fixed_heat: f32,
    pub trace_run: P<f32>,
    pub trace_rain: P<f32>,
    pub trace_sea: P<f32>,
    pub hold: [f32; 4],
    pub cond: [f32; 4],
    pub gw_room: [f32; 4],
    pub gw_depth: [f32; 4],
    pub weather: [f32; 4],
    /// Water runs this step in this many sub-steps (0: not this step), each of dt_water / water_sub days.
    pub water_sub: u32,
    pub dt_water: f32,
    /// Heat and air run this step if dt_air > 0, the wind in air_sub sub-steps.
    pub dt_air: f32,
    pub air_sub: u32,
    /// Soil and plants run this step if dt_life > 0.
    pub dt_life: f32,
}
unsafe impl Send for Ctx {}
unsafe impl Sync for Ctx {}

impl Ctx {
    #[inline(always)]
    pub fn s(&self) -> &Settings {
        unsafe { &*self.set }
    }
    #[inline(always)]
    pub fn n(&self) -> usize {
        self.w * self.h
    }
    #[inline(always)]
    pub fn hold(&self, i: usize) -> f32 {
        self.hold[self.mat.r(i) as usize]
    }
    #[inline(always)]
    pub fn sp(&self, p: usize) -> &Species {
        debug_assert!(p < self.species.1);
        unsafe { &*self.species.0.add(p) }
    }
    #[inline(always)]
    pub fn is_edge(&self, i: usize) -> bool {
        let x = i % self.w;
        let y = i / self.w;
        x == 0 || y == 0 || x == self.w - 1 || y == self.h - 1
    }
    /// Cells held level by the ocean: the map's border, and ground well below sea level.
    #[inline(always)]
    pub fn is_sea(&self, i: usize) -> bool {
        self.sea_hold(i) >= 0.5
    }
    /// How firmly the ocean holds this cell at sea level, 0..1 (see `World::sea_hold`), as the
    /// ground phase last worked it out.
    #[inline(always)]
    pub fn sea_hold(&self, i: usize) -> f32 {
        self.seahold.r(i)
    }
    /// The same, worked out from the height, for the cell at column x of row y.
    #[inline(always)]
    pub fn sea_hold_at(&self, i: usize, x: usize, y: usize) -> f32 {
        if x == 0 || y == 0 || x + 1 == self.w || y + 1 == self.h { 1.0 } else { crate::shapes::ramp(self.sea - self.height.r(i), 0.0, self.s().sea_margin) }
    }
    /// Bottom of the ground that can hold groundwater, and the share of it water can fill.
    #[inline(always)]
    pub fn gw_base(&self, i: usize) -> (f32, f32) {
        let m = self.mat.r(i) as usize;
        (self.height.r(i) - self.gw_depth[m], self.gw_room[m])
    }
    #[inline(always)]
    pub fn table(&self, i: usize) -> f32 {
        let (b, r) = self.gw_base(i);
        b + self.gw.r(i) / r
    }
    #[inline(always)]
    pub fn insolation(&self, i: usize) -> f32 {
        let s = self.s();
        self.sun * (s.insol_base + s.insol_lat * self.lat.r(i))
    }

    #[inline(always)]
    fn take(&self, acc: &mut Acc, stock: usize, i: usize, amt: f32) {
        match stock {
            W_STANDING => self.water.add(i, -amt),
            W_SOIL => self.moist.add(i, -amt / self.hold(i)),
            W_VAPOUR => self.vapor.add(i, -amt),
            N_SOIL => self.nutr.add(i, -amt),
            N_DISS => self.diss.add(i, -amt),
            N_LIVING => self.bio.add(i, -amt / self.s().nutr_content),
            W_GROUND => self.gw.add(i, -amt),
            N_GWDISS => self.gdiss.add(i, -amt),
            N_BED => self.bed.add(i, -amt),
            _ => acc.pool[stock] -= amt as f64,
        }
    }
    #[inline(always)]
    fn put(&self, acc: &mut Acc, stock: usize, i: usize, amt: f32) {
        match stock {
            W_STANDING => self.water.add(i, amt),
            W_SOIL => self.moist.add(i, amt / self.hold(i)),
            W_VAPOUR => self.vapor.add(i, amt),
            N_SOIL => self.nutr.add(i, amt),
            N_DISS => self.diss.add(i, amt),
            N_LIVING => self.bio.add(i, amt / self.s().nutr_content),
            W_GROUND => self.gw.add(i, amt),
            N_GWDISS => self.gdiss.add(i, amt),
            N_BED => self.bed.add(i, amt),
            _ => acc.pool[stock] += amt as f64,
        }
    }

    /// Move `amt` (per square metre of cell `i`) along flow `f`, and write it in the books.
    #[inline(always)]
    pub fn mv(&self, acc: &mut Acc, f: usize, i: usize, amt: f32) {
        let fd = FLOWS[f];
        self.take(acc, fd.from, i, amt);
        self.put(acc, fd.to, i, amt);
        acc.rec(f, self.area_of.r(i) as usize, amt);
    }

    /// The same, with the cell's area already read (`area_of[i]`).
    #[inline(always)]
    pub fn mv_in(&self, acc: &mut Acc, area: usize, f: usize, i: usize, amt: f32) {
        debug_assert!(area == self.area_of.r(i) as usize);
        let fd = FLOWS[f];
        self.take(acc, fd.from, i, amt);
        self.put(acc, fd.to, i, amt);
        acc.rec(f, area, amt);
    }

    /// Note a sideways move from cell `i` to cell `j` that has already been applied. Only moves
    /// between areas are written, as an outflow from one and an inflow to the other.
    #[inline(always)]
    pub fn cross(&self, acc: &mut Acc, f: usize, i: usize, j: usize, amt: f32) {
        let (a, b) = (self.area_of.r(i), self.area_of.r(j));
        if a != b {
            acc.rec(f, a as usize, -amt);
            acc.rec(f, b as usize, amt);
        }
    }

    #[inline(always)]
    pub fn acc(&self, band: usize) -> &mut Acc {
        unsafe { &mut *self.accs.0.add(band) }
    }
    #[inline(always)]
    pub fn out(&self, band: usize) -> &mut BandOut {
        unsafe { &mut *self.outs.0.add(band) }
    }
}

/// A barrier that spins briefly before yielding: phases are short, so waking sleeping threads
/// would cost more than the work.
pub struct Spin {
    n: usize,
    count: std::sync::atomic::AtomicUsize,
    gen: std::sync::atomic::AtomicUsize,
    lock: std::sync::Mutex<()>,
    cv: std::sync::Condvar,
}

impl Spin {
    pub fn new(n: usize) -> Spin {
        Spin { n, count: std::sync::atomic::AtomicUsize::new(0), gen: std::sync::atomic::AtomicUsize::new(0), lock: std::sync::Mutex::new(()), cv: std::sync::Condvar::new() }
    }
    /// Spin a little, then sleep, so a busy machine does not starve the thread being waited on.
    pub fn wait(&self) {
        use std::sync::atomic::Ordering::*;
        if self.n <= 1 {
            return;
        }
        let g = self.gen.load(Acquire);
        if self.count.fetch_add(1, AcqRel) + 1 == self.n {
            self.count.store(0, Relaxed);
            {
                let _l = self.lock.lock().unwrap();
                self.gen.fetch_add(1, Release);
            }
            self.cv.notify_all();
            return;
        }
        for _ in 0..4000 {
            if self.gen.load(Acquire) != g {
                return;
            }
            std::hint::spin_loop();
        }
        let mut l = self.lock.lock().unwrap();
        while self.gen.load(Acquire) == g {
            l = self.cv.wait(l).unwrap();
        }
    }
}

/// A slot for the context, written by the main thread between barriers and read by all.
pub struct Slot(pub std::cell::UnsafeCell<Option<Ctx>>);
unsafe impl Sync for Slot {}
