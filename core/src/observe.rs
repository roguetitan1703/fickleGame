//! The observer. The simulation never knows the words used here: it only has numbers. This layer
//! watches the numbers and gives names to the patterns, the way a naturalist would.

use crate::plants::{Species, HEIGHT, M_OPT, NC, WATER, WOOD};
use crate::world::{World, MATERIALS};

pub fn total_water(wd: &World) -> f64 {
    let mut t = 0.0f64;
    for i in 0..wd.w * wd.h {
        t += wd.water[i] as f64 + wd.vapor[i] as f64 + (wd.moist[i] * MATERIALS[wd.mat[i] as usize].hold) as f64;
    }
    t
}

pub fn total_nutr(wd: &World) -> f64 {
    let mut t = 0.0f64;
    for i in 0..wd.w * wd.h {
        t += wd.nutr[i] as f64 + (wd.bio[i] * NC) as f64;
    }
    t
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
    } else if g[HEIGHT] < 0.07 {
        "moss"
    } else if g[HEIGHT] < 0.22 {
        "grass"
    } else if g[HEIGHT] < 0.6 {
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
    /// How far the books are off, as a share of the total. Should stay near zero.
    pub water_err: f64,
    pub nutr_err: f64,
}

pub fn stats(wd: &mut World) -> Stats {
    census(wd);
    let n = wd.w * wd.h;
    let sea = wd.dials.sea;
    let (mut land, mut fresh, mut ice, mut dry, mut wet, mut planted) = (0u32, 0u32, 0u32, 0u32, 0u32, 0u32);
    let mut heat = 0.0f64;
    for i in 0..n {
        heat += wd.heat[i] as f64;
        let wat = wd.water[i];
        if wat > 0.004 {
            if wd.heat[i] < crate::flows::FREEZE {
                ice += 1;
            } else if wd.height[i] + wat > sea + 0.01 {
                fresh += 1;
            }
        }
        if wat < 0.006 {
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
    let tw = total_water(wd);
    let tn = total_nutr(wd);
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
        water_err: (tw - (wd.ledger.water0 + wd.ledger.water_flux)) / tw.max(1e-9),
        nutr_err: (tn - (wd.ledger.nutr0 + wd.ledger.nutr_flux)) / tn.max(1e-9),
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
    }
    h
}
