//! Making a new world from a seed.

use crate::plants::{self, Species};
use crate::rng::{hash2, Rng};
use crate::world::{Dials, Ledger, World, MATERIALS};

fn smooth(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

fn value_noise(x: f32, y: f32, seed: u32) -> f32 {
    let ix = x.floor() as i32;
    let iy = y.floor() as i32;
    let fx = smooth(x - ix as f32);
    let fy = smooth(y - iy as f32);
    let a = hash2(ix, iy, seed);
    let b = hash2(ix + 1, iy, seed);
    let c = hash2(ix, iy + 1, seed);
    let d = hash2(ix + 1, iy + 1, seed);
    (a * (1.0 - fx) + b * fx) * (1.0 - fy) + (c * (1.0 - fx) + d * fx) * fy
}

fn fbm(x: f32, y: f32, seed: u32) -> f32 {
    let mut amp = 0.5;
    let mut freq = 1.0;
    let mut total = 0.0;
    let mut norm = 0.0;
    for o in 0..5 {
        total += amp * value_noise(x * freq, y * freq, seed.wrapping_add(o * 131));
        norm += amp;
        amp *= 0.5;
        freq *= 2.0;
    }
    total / norm
}

fn fbm2(x: f32, y: f32, seed: u32) -> f32 {
    let a = value_noise(x, y, seed);
    let b = value_noise(x * 2.0, y * 2.0, seed.wrapping_add(131));
    (a + 0.5 * b) / 1.5
}

pub struct Options {
    pub w: usize,
    pub h: usize,
    pub seed: u64,
    pub dials: Dials,
    /// Start with no plants at all.
    pub bare: bool,
    /// Days of weather to run before plants are placed, so rivers and lakes exist.
    pub spin_up: u64,
}

impl Default for Options {
    fn default() -> Self {
        Options { w: 256, h: 160, seed: 1, dials: Dials::default(), bare: false, spin_up: 720 }
    }
}

pub fn new_world(o: Options) -> World {
    let n = o.w * o.h;
    let s32 = (o.seed ^ (o.seed >> 32)) as u32;
    let mut wd = World {
        w: o.w,
        h: o.h,
        tick: 0,
        seed: o.seed,
        rng: Rng::new(o.seed),
        dials: o.dials,
        height: vec![0.0; n],
        water: vec![0.0; n],
        heat: vec![0.0; n],
        moist: vec![0.3; n],
        nutr: vec![0.0; n],
        vapor: vec![0.0; n],
        rain: vec![0.0; n],
        mat: vec![0; n],
        lat: vec![0.0; n],
        plant: vec![0; n],
        bio: vec![0.0; n],
        burn: vec![0.0; n],
        char: vec![0.0; n],
        fires: vec![0; n],
        species: vec![Species::none()],
        burning: Vec::new(),
        free: Vec::new(),
        wind: (0.45, 0.12),
        prevailing: (0.45, 0.12),
        ledger: Ledger::default(),
        scratch: vec![0.0; n],
        pixels: vec![0; n * 4],
    };

    // Each world has its own prevailing wind.
    let a = wd.rng.f();
    let b = wd.rng.f() * 0.5 - 0.25;
    wd.prevailing = (if a < 0.5 { 0.5 } else { -0.5 }, b);
    wd.wind = wd.prevailing;
    let scale = 3.4 / o.h as f32;
    for y in 0..o.h {
        for x in 0..o.w {
            let i = y * o.w + x;
            let fx = x as f32 * scale;
            let fy = y as f32 * scale;
            let base = fbm(fx, fy, s32);
            let ridge = 1.0 - (fbm(fx * 0.8 + 9.0, fy * 0.8 + 4.0, s32 ^ 0x51) * 2.0 - 1.0).abs();
            let mut e = base * 0.70 + ridge * ridge * ridge * 0.36 + 0.03;
            let dx = (x as f32 / (o.w - 1) as f32 - 0.5).abs() * 2.0;
            let dy = (y as f32 / (o.h - 1) as f32 - 0.5).abs() * 2.0;
            let d = dx.max(dy);
            e -= d * d * d * 0.34;
            wd.height[i] = e.clamp(0.0, 1.0);

            let m = fbm(fx * 1.7 + 31.0, fy * 1.7 + 17.0, s32 ^ 0xA7);
            let above = e - wd.dials.sea;
            wd.mat[i] = if above > 0.30 {
                2 // rock
            } else if above < 0.02 {
                1 // sand
            } else if m > 0.62 {
                3 // clay
            } else if m < 0.34 {
                1
            } else if above > 0.22 && m > 0.5 {
                2
            } else {
                0 // soil
            };
        }
    }

    // Latitude for sunlight: the row fraction, bent by a fixed smooth field so the cold line wanders.
    let lscale = 3.0 / o.w as f32;
    let lseed = s32 ^ 0x1A7C_0DE5;
    for y in 0..o.h {
        for x in 0..o.w {
            let nz = fbm2(x as f32 * lscale, y as f32 * lscale, lseed);
            let row = y as f32 / (o.h - 1) as f32;
            wd.lat[y * o.w + x] = (row + 0.11 * (nz - 0.5) * 2.0).clamp(0.0, 1.0);
        }
    }

    settle_basins(&mut wd);

    let season = wd.season();
    for i in 0..n {
        let mat = MATERIALS[wd.mat[i] as usize];
        wd.nutr[i] = mat.fertile;
        wd.water[i] = (wd.dials.sea - wd.height[i]).max(0.0);
        wd.heat[i] = wd.equilibrium(i, season);
        wd.vapor[i] = 0.01;
    }

    // Let weather run so that rivers, lakes and dry regions exist before anything grows.
    for _ in 0..o.spin_up {
        crate::flows::sea_edge(&mut wd);
        crate::flows::water(&mut wd);
        if wd.tick % 2 == 0 {
            crate::flows::heat(&mut wd);
            crate::flows::air(&mut wd);
        }
        crate::plants::soil_only(&mut wd);
        wd.tick += 1;
    }
    wd.tick = 0;
    wd.ledger = Ledger::default();

    if !o.bare {
        plants::place_founders(&mut wd);
    } else {
        plants::add_founders(&mut wd);
    }
    wd.ledger.water0 = crate::observe::total_water(&wd);
    wd.ledger.nutr0 = crate::observe::total_nutr(&wd);
    crate::observe::census(&mut wd);
    wd
}

/// Raw noise leaves closed hollows everywhere, and every one of them would fill into a lake.
/// On a real landscape, sediment has long since filled most hollows into plains that drain to the
/// sea. This does the same: it finds the level each hollow would fill to and raises the floor most
/// of the way, leaving a gentle slope toward the outlet and only shallow dips for lakes.
fn settle_basins(wd: &mut World) {
    use std::cmp::Reverse;
    use std::collections::BinaryHeap;
    let (w, h) = (wd.w, wd.h);
    let n = w * h;
    let mut fill = vec![0.0f32; n];
    let mut seen = vec![false; n];
    // Heights are never negative, so their bit patterns sort the same way the numbers do.
    let mut heap: BinaryHeap<Reverse<(u32, u32)>> = BinaryHeap::new();
    for i in 0..n {
        if wd.is_edge(i) {
            fill[i] = wd.height[i].max(wd.dials.sea);
            seen[i] = true;
            heap.push(Reverse((fill[i].to_bits(), i as u32)));
        }
    }
    while let Some(Reverse((bits, i))) = heap.pop() {
        let level = f32::from_bits(bits);
        let i = i as usize;
        let (x, y) = (i % w, i / w);
        let mut visit = |j: usize, heap: &mut BinaryHeap<Reverse<(u32, u32)>>| {
            if !seen[j] {
                seen[j] = true;
                fill[j] = wd.height[j].max(level + 0.00025);
                heap.push(Reverse((fill[j].to_bits(), j as u32)));
            }
        };
        if x > 0 {
            visit(i - 1, &mut heap);
        }
        if x + 1 < w {
            visit(i + 1, &mut heap);
        }
        if y > 0 {
            visit(i - w, &mut heap);
        }
        if y + 1 < h {
            visit(i + w, &mut heap);
        }
    }
    for i in 0..n {
        if wd.height[i] >= wd.dials.sea - 0.01 && fill[i] > wd.height[i] {
            wd.height[i] += (fill[i] - wd.height[i]) * 0.93;
        }
    }
}
