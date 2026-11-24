//! The observer. The simulation never knows the words used here: it only has numbers. This layer
//! watches the numbers and gives names to the patterns, the way a naturalist would.

use crate::engine::{Group, NA, NS, N_DISS, N_LIVING, N_SOIL, STOCKS, W_SOIL, W_STANDING, W_VAPOUR};
use crate::plants::{Species, HEIGHT, M_OPT, WATER, WOOD};

/// Stands at least this tall (m) are counted as tall by the observer. The rules never read it.
pub const TALL_M: f32 = 5.0;

/// Is this kind tall, as the observer counts it?
#[inline]
pub fn is_tall(s: &Species) -> bool {
    s.g[HEIGHT] >= TALL_M
}

/// A height in metres as a 0..1 index for drawing, on the scale of the old height gene: 0.1 m is
/// 0.07, 1 m is 0.22, 5 m is 0.6 and 40 m or more is 1. Straight between those points.
pub fn height_index(h: f32) -> f32 {
    let pts = [(0.0f32, 0.0f32), (0.1, 0.07), (1.0, 0.22), (5.0, 0.6), (40.0, 1.0)];
    for k in 1..pts.len() {
        if h <= pts[k].0 {
            let (a, b) = (pts[k - 1], pts[k]);
            return a.1 + (b.1 - a.1) * (h.max(0.0) - a.0) / (b.0 - a.0);
        }
    }
    1.0
}
use crate::world::World;

/// Standing water deeper than this makes a cell count as water, not land (m).
pub const WET_CELL: f32 = 0.12;
/// Standing water deeper than this counts as a river, lake or ice cell (m).
pub const WATER_CELL: f32 = 0.08;
/// Frozen water deeper than this shows as snow or ice (m).
pub const SNOW_SEEN: f32 = 0.03;

/// Water held on the map (standing, in the soil, in the air), m3. The sea reservoir is not included.
pub fn total_water(wd: &World) -> f64 {
    let h = crate::engine::holdings(wd);
    [W_STANDING, W_SOIL, W_VAPOUR].iter().map(|&s| h[s * NA..(s + 1) * NA].iter().sum::<f64>()).sum()
}

/// Nutrients held on the map (soil, dissolved, in plants), kg.
pub fn total_nutr(wd: &World) -> f64 {
    let h = crate::engine::holdings(wd);
    [N_SOIL, N_DISS, N_LIVING].iter().map(|&s| h[s * NA..(s + 1) * NA].iter().sum::<f64>()).sum()
}

/// Largest yearly book error so far (as a share of the stock) among the stocks of a group.
pub fn book_error(wd: &World, g: Group) -> f64 {
    let mut worst = 0.0f64;
    for y in &wd.book.years {
        for s in 0..NS {
            if STOCKS[s].group == g && y.err[s].abs() > worst.abs() {
                worst = y.err[s];
            }
        }
    }
    worst
}

/// Count the cells each plant kind holds, and free the slots of kinds that have died out.
pub fn census(wd: &mut World) {
    for s in wd.species.iter_mut() {
        s.cells = 0;
    }
    for i in 0..wd.w * wd.h {
        let p = wd.plant[i] as usize;
        if p != 0 {
            wd.species[p].cells += 1;
        }
    }
    wd.free.clear();
    for (k, s) in wd.species.iter().enumerate().skip(1) {
        if s.cells == 0 && !s.founder {
            wd.free.push(k as u16);
        }
    }
}

/// What a naturalist would call a plant's shape.
pub fn form(s: &Species) -> &'static str {
    let g = &s.g;
    if g[WATER] > 0.6 {
        "waterweed"
    } else if g[WATER] > 0.3 {
        "reed"
    } else if g[HEIGHT] < 0.1 {
        "moss"
    } else if g[HEIGHT] < 1.0 {
        "grass"
    } else if g[HEIGHT] < TALL_M {
        if g[WOOD] > 0.3 { "shrub" } else { "herb" }
    } else if g[WOOD] > 0.5 {
        "tree"
    } else {
        "cane"
    }
}

/// What climate it belongs to.
pub fn climate(s: &Species) -> &'static str {
    let t = s.t_opt();
    if t < 4.0 {
        "frost"
    } else if t < 13.0 {
        "cool"
    } else if t < 23.0 {
        "mild"
    } else if t < 31.0 {
        "warm"
    } else {
        "sun"
    }
}

pub fn name(s: &Species) -> String {
    let wet = if s.g[WATER] > 0.3 {
        ""
    } else if s.g[M_OPT] < 0.2 {
        "dry "
    } else if s.g[M_OPT] > 0.75 {
        "marsh "
    } else {
        ""
    };
    format!("{} {}{}", climate(s), wet, form(s))
}

#[derive(Clone, Debug, Default)]
pub struct Stats {
    pub year: f32,
    /// Share of the map that is land (ground above standing water).
    pub land: f32,
    /// Cells of open fresh water lying above sea level: rivers and lakes.
    pub fresh: u32,
    /// Cells of ice or snow.
    pub ice: u32,
    /// Share of land with soil drier than 0.15, and wetter than 0.6.
    pub dry: f32,
    pub wet: f32,
    /// Share of land that has plants.
    pub planted: f32,
    /// Kinds of plant alive, and how many arose by copying error rather than being placed.
    pub kinds: u32,
    pub new_kinds: u32,
    /// Named groups (climate + shape) that each cover at least 2% of the land.
    pub regions: Vec<(String, f32)>,
    pub burning: u32,
    pub burnt: u64,
    pub mean_heat: f32,
    /// The worst yearly book error so far among the stocks of each group, as a share of the stock.
    /// Should stay near zero.
    pub water_err: f64,
    pub nutr_err: f64,
}

pub fn stats(wd: &mut World) -> Stats {
    census(wd);
    let n = wd.w * wd.h;
    let sea = wd.dials.sea;
    let freeze = wd.set.freeze;
    let (mut land, mut fresh, mut ice, mut dry, mut wet, mut planted) = (0u32, 0u32, 0u32, 0u32, 0u32, 0u32);
    let mut heat = 0.0f64;
    for i in 0..n {
        heat += wd.heat[i] as f64;
        let wat = wd.water[i];
        if wat > WATER_CELL {
            if wd.heat[i] < freeze {
                ice += 1;
            } else if !wd.is_sea(i) && wd.height[i] > sea {
                fresh += 1;
            }
        }
        if wat < WET_CELL {
            land += 1;
            if wd.moist[i] < 0.15 {
                dry += 1;
            }
            if wd.moist[i] > 0.6 {
                wet += 1;
            }
            if wd.plant[i] != 0 {
                planted += 1;
            }
        }
    }
    // Group kinds by the name an observer would give them. Sorted, so the result never depends on
    // the order kinds happened to arise in.
    let mut groups: Vec<(String, u32)> = Vec::new();
    let (mut kinds, mut new_kinds) = (0u32, 0u32);
    for s in wd.species.iter().skip(1) {
        if s.cells == 0 {
            continue;
        }
        kinds += 1;
        if !s.founder {
            new_kinds += 1;
        }
        let nm = name(s);
        match groups.iter_mut().find(|g| g.0 == nm) {
            Some(g) => g.1 += s.cells,
            None => groups.push((nm, s.cells)),
        }
    }
    groups.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let l = land.max(1) as f32;
    let regions = groups.into_iter().map(|(nm, c)| (nm, c as f32 / l)).filter(|g| g.1 >= 0.02).collect();
    Stats {
        year: wd.year(),
        land: land as f32 / n as f32,
        fresh,
        ice,
        dry: dry as f32 / l,
        wet: wet as f32 / l,
        planted: planted as f32 / l,
        kinds,
        new_kinds,
        regions,
        burning: wd.burning.len() as u32,
        burnt: wd.ledger.burnt,
        mean_heat: (heat / n as f64) as f32,
        water_err: book_error(wd, Group::Water),
        nutr_err: book_error(wd, Group::Nutrients),
    }
}

/// A fingerprint of the whole world. Two worlds with the same fingerprint are the same world.
pub fn fingerprint(wd: &World) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    let mut eat = |v: u32| {
        h ^= v as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    };
    for i in 0..wd.w * wd.h {
        eat(wd.height[i].to_bits());
        eat(wd.water[i].to_bits());
        eat(wd.heat[i].to_bits());
        eat(wd.bio[i].to_bits());
        eat(wd.plant[i] as u32);
        eat(wd.moist[i].to_bits());
        eat(wd.nutr[i].to_bits());
        eat(wd.vapor[i].to_bits());
        eat(wd.diss[i].to_bits());
    }
    h
}
