//! A standalone terrain prototype: several slow fields pushed through hand-shaped curves.
//!
//! `height_m` is a pure function of (seed, shape, world position in metres), so any map size or
//! resolution samples the same land. No dependencies, no platform randomness, no sin/exp.
//!
//! Fields (all smooth value-noise fbm, each seen through its own domain warp):
//!   continent (~500 km) decides ocean, shelf, coast, lowland, interior;
//!   erosion (~250 km): high is worn flat, low is mountainous;
//!   ridges (~90 km): folded noise, crests form connected chains;
//!   weird (~180 km): where high, plateaus;
//!   detail (12 km and 3 km): small relief, scaled by how rough the country is.
//! Valleys use a separate noise folded the same way (the lowest lines of the *ridge* noise are
//! isolated blobs, not lines, so they cannot be river corridors; a second folded noise gives lines).

pub const WORLD_W_M: f64 = 1_024_000.0;
pub const WORLD_H_M: f64 = 640_000.0;

// ---------------------------------------------------------------------------------------------
// Curve tables. These are meant to be tuned. Each is (input, output), piecewise linear.
// ---------------------------------------------------------------------------------------------

/// Base height (m) by `u`, the continent value measured from the coast (0 = coast, negative = sea).
/// Steep variant, used where erosion is low: sea cliffs, a sharp drop off the shelf.
const BASE_STEEP: &[(f64, f64)] = &[
    (-0.60, -3800.0),
    (-0.25, -3300.0),
    (-0.15, -3000.0), // deep ocean
    (-0.08, -600.0),  // steep slope between deep ocean and shelf
    (-0.055, -150.0), // shelf edge
    (-0.02, -90.0),
    (-0.003, -40.0),
    (0.0, 0.0), // coast
    (0.003, 110.0), // sea cliff
    (0.03, 140.0),
    (0.12, 200.0), // lowland
    (0.25, 330.0),
    (0.40, 480.0), // interior
    (0.60, 600.0),
];
/// Gentle variant, used where erosion is high: wide shallow shelf, wide gentle beach.
const BASE_GENTLE: &[(f64, f64)] = &[
    (-0.60, -3800.0),
    (-0.25, -3300.0),
    (-0.17, -3000.0),
    (-0.11, -500.0),
    (-0.07, -90.0),
    (-0.03, -30.0),
    (0.0, 0.0),
    (0.04, 8.0),
    (0.10, 30.0),
    (0.16, 90.0), // lowland
    (0.25, 180.0),
    (0.40, 380.0), // interior
    (0.60, 550.0),
];
/// Relief amplitude as a share of the mountain height, by erosion. High erosion is a true plain.
const ERODE_RELIEF: &[(f64, f64)] = &[(0.0, 1.0), (0.3, 0.8), (0.48, 0.32), (0.62, 0.06), (0.72, 0.016), (1.0, 0.012)];
/// Peak profile by folded ridge value r (1 at the crest). Flat in the lower half, sharp near the crest.
const PEAKS_SOFT: &[(f64, f64)] = &[(0.0, 0.0), (0.5, 0.0), (0.65, 0.1), (0.8, 0.3), (0.92, 0.62), (0.98, 0.9), (1.0, 1.0)];
const PEAKS_SHARP: &[(f64, f64)] = &[(0.0, 0.0), (0.55, 0.0), (0.75, 0.08), (0.88, 0.3), (0.96, 0.7), (1.0, 1.0)];
/// Tread height of plateau terraces, and the share of each tread's run that is the riser.
const TREAD_M: f64 = 180.0;
const RISER_SHARE: f64 = 0.12;
/// How far a plateau stands above the land around it at the middle of the weird field's high.
const PLATEAU_RISE_M: f64 = 1000.0;
/// Share of the world that is sea as a function of the sea_share control:
/// SEA_BASE + SEA_GAIN * sea_share (0.5 gives 57%). The coast level is found per seed as that
/// quantile of the continent field on a coarse fixed grid, so every seed has about the same
/// amount of sea (still a pure function of seed and shape; the level is cached per thread).
const SEA_BASE: f64 = 0.12;
const SEA_GAIN: f64 = 0.90;

#[derive(Clone, Debug)]
pub struct Shape {
    /// How much of the world is sea: more sea at higher values (moves the coast level).
    pub sea_share: f64,
    /// Size of continental features, from small (180 km) to large (820 km).
    pub continent_size: f64,
    /// From one supercontinent (0) to many islands (1): raises the frequency and drops a central bulge.
    pub fragmentation: f64,
    /// Peak relief of the mountains (0.5 is about 2500 m); the only control that scales height.
    pub mountain_height: f64,
    /// How much of the land is mountainous: biases the erosion field.
    pub mountain_share: f64,
    /// Roughness: blends the peak curve toward sharper crests and scales the small detail.
    pub ruggedness: f64,
    /// How wide and how low the river corridors cut.
    pub valley_depth: f64,
    /// How much of the land is plateau: lowers the threshold on the weird field.
    pub plateau_share: f64,
    /// Warp amplitude and fine-octave weight at the coast, so coastlines are more or less ragged.
    pub coast_raggedness: f64,
    /// Small islands on the shelf: lowers the threshold of the island noise.
    pub island_scatter: f64,
}

impl Default for Shape {
    fn default() -> Self {
        Shape {
            sea_share: 0.5,
            continent_size: 0.5,
            fragmentation: 0.5,
            mountain_height: 0.5,
            mountain_share: 0.5,
            ruggedness: 0.5,
            valley_depth: 0.5,
            plateau_share: 0.5,
            coast_raggedness: 0.5,
            island_scatter: 0.5,
        }
    }
}

/// The intermediate fields at a point, for debugging and for the material rule.
#[derive(Clone, Copy, Debug, Default)]
pub struct Fields {
    /// Continent value 0..1 after the edge falloff is NOT applied (raw), and `u` the distance from the coast.
    pub continent: f32,
    pub u: f32,
    /// Erosion after the mountain_share bias (0 mountainous, 1 worn flat).
    pub erosion: f32,
    /// Folded ridge value (1 at a crest).
    pub ridges: f32,
    pub weird: f32,
    pub detail_m: f32,
    /// 1 on a valley floor, 0 outside the valley.
    pub valley: f32,
    pub base_m: f32,
    pub relief_m: f32,
    /// Plateau weight 0..1; riser is 1 on a terrace riser.
    pub plateau: f32,
    pub riser: f32,
    pub sand_noise: f32,
    pub clay_noise: f32,
    pub height_m: f32,
}

// ---------------------------------------------------------------------------------------------
// Noise
// ---------------------------------------------------------------------------------------------

fn mix64(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn lattice(ix: i64, iy: i64, seed: u64) -> f64 {
    let h = mix64(seed ^ (ix as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (iy as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F));
    (h >> 11) as f64 / 9_007_199_254_740_992.0
}

fn vnoise(x: f64, y: f64, seed: u64) -> f64 {
    let fx0 = x.floor();
    let fy0 = y.floor();
    let (ix, iy) = (fx0 as i64, fy0 as i64);
    let q = |t: f64| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let fx = q(x - fx0);
    let fy = q(y - fy0);
    let a = lattice(ix, iy, seed);
    let b = lattice(ix + 1, iy, seed);
    let c = lattice(ix, iy + 1, seed);
    let d = lattice(ix + 1, iy + 1, seed);
    (a * (1.0 - fx) + b * fx) * (1.0 - fy) + (c * (1.0 - fx) + d * fx) * fy
}

/// fbm with a turn between octaves so the lattice never lines up. `fine_from`/`fine_mul` weight
/// the finer octaves (used by coast_raggedness).
fn fbm(mut x: f64, mut y: f64, seed: u64, oct: u32, pers: f64, fine_from: u32, fine_mul: f64) -> f64 {
    let (mut amp, mut tot, mut norm) = (1.0, 0.0, 0.0);
    for o in 0..oct {
        let a = if o >= fine_from { amp * fine_mul } else { amp };
        tot += a * vnoise(x, y, mix64(seed.wrapping_add(o as u64 + 1)));
        norm += a;
        amp *= pers;
        let nx = 0.8 * x + 0.6 * y;
        let ny = -0.6 * x + 0.8 * y;
        x = nx * 2.0;
        y = ny * 2.0;
    }
    tot / norm
}

fn stretch(n: f64, k: f64) -> f64 {
    (0.5 + (n - 0.5) * k).clamp(0.0, 1.0)
}

fn smoothstep(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

fn curve(tab: &[(f64, f64)], x: f64) -> f64 {
    if x <= tab[0].0 {
        return tab[0].1;
    }
    for w in tab.windows(2) {
        if x <= w[1].0 {
            return lerp(w[0].1, w[1].1, (x - w[0].0) / (w[1].0 - w[0].0));
        }
    }
    tab[tab.len() - 1].1
}

/// Offset the point by two low-frequency noises (amplitude `amp` metres).
fn warp(seed: u64, salt: u64, x: f64, y: f64, feature: f64, amp: f64) -> (f64, f64) {
    let s = mix64(seed ^ salt.wrapping_mul(0x1234_5678_9ABC_DEF1));
    // Gentle on purpose: if the offset changes faster than the distance moved the map folds over
    // itself and leaves streaks, so the feature size must stay well above the amplitude.
    let a = stretch(fbm(x / feature, y / feature, s ^ 0xA1, 2, 0.4, 9, 1.0), 1.8);
    let b = stretch(fbm(x / feature, y / feature, s ^ 0xB2, 2, 0.4, 9, 1.0), 1.8);
    (x + (a - 0.5) * 2.0 * amp, y + (b - 0.5) * 2.0 * amp)
}

fn field_seed(seed: u64, salt: u64) -> u64 {
    mix64(seed.wrapping_mul(31).wrapping_add(salt.wrapping_mul(0xD1B5_4A32_D192_ED03)))
}

// ---------------------------------------------------------------------------------------------
// The generator
// ---------------------------------------------------------------------------------------------

/// The continent field with its edge falloff. Returns ((raw continent, continent + bulge - falloff), px, py).
fn continent_total(seed: u64, s: &Shape, x: f64, y: f64) -> ((f64, f64), f64, f64) {
    let fr = s.fragmentation;
    let rag = s.coast_raggedness;
    let (px, py) = warp(seed, 1, x, y, 320e3, 60e3);
    let (qx, qy) = warp(seed, 7, px, py, 40e3, 1e3 + 8e3 * rag);
    let fmul = if fr < 0.5 { 0.35 + 1.3 * fr } else { 1.0 + 8.0 * (fr - 0.5) };
    let lam = (100e3 + 800e3 * s.continent_size) / fmul;
    let cn = fbm(qx / lam, qy / lam, field_seed(seed, 1), 7, 0.42 + 0.1 * fr, 4, 0.4 + 1.2 * rag);
    let c = stretch(cn, 2.2);
    // fragmentation also cuts sea channels along the crest lines of another noise, which is what
    // actually splits land into separate islands (percolation keeps a smooth field joined)
    let chn = stretch(fbm(qx / (300e3 / fmul) + 31.0, qy / (300e3 / fmul), field_seed(seed, 13), 3, 0.5, 9, 1.0), 2.2);
    let chan = smoothstep(0.7, 0.95, 1.0 - (2.0 * chn - 1.0).abs()) * 0.6 * ((fr - 0.45) / 0.55).max(0.0);
    let rx = (x / WORLD_W_M - 0.5) * 2.0;
    let ry = (y / WORLD_H_M - 0.5) * 2.0;
    let bulge = (1.0 - fr) * (1.0 - fr) * (1.0 - fr) * 1.5 * (1.0 - (rx * rx + ry * ry) * 0.5);
    // distance to the edge, scaled by a wandering factor (zero stays zero) so the falloff
    // contour does not run along the edge as a straight line
    let wob = stretch(fbm(px / 35e3, py / 35e3, field_seed(seed, 11), 3, 0.5, 9, 1.0), 2.2);
    // The falloff follows the warped position (so its contour bends with the land), scaled by a
    // wander; the warp fades out at the very edge of the world so the edge itself is always sea.
    let tx = x.min(WORLD_W_M - x) / (0.08 * WORLD_W_M);
    let ty = y.min(WORLD_H_M - y) / (0.08 * WORLD_H_M);
    let fade = smoothstep(0.0, 0.6, tx.min(ty)); // the warp fades to nothing at the very edge
    let (ex, ey) = (
        (x + (px - x) * fade).min(WORLD_W_M - (x + (px - x) * fade)) / (0.08 * WORLD_W_M),
        (y + (py - y) * fade).min(WORLD_H_M - (y + (py - y) * fade)) / (0.08 * WORLD_H_M),
    );
    let e = smoothstep(0.0, 1.0, (ex.min(ey) * (0.3 + 1.4 * wob)).clamp(0.0, 1.0));
    let pen = 1.2 * (1.0 - e) * (1.0 - e);
    // fine noise on the falloff, strong where the falloff is steep, so that coast does not run straight
    let fine = stretch(fbm(px / 12e3, py / 12e3, field_seed(seed, 12), 3, 0.55, 9, 1.0), 2.2) - 0.5;
    let rough = fine * (0.02 + 0.08 * rag + 4.0 * (pen / 1.2).min(0.5));
    ((c, c + bulge - pen + rough - chan), px, py)
}

thread_local! {
    static COAST: std::cell::RefCell<Option<([u64; 5], f64)>> = const { std::cell::RefCell::new(None) };
}

/// The continent value at which the coast lies, so that SEA_BASE + SEA_GAIN*sea_share of the
/// world is below it.
fn coast_level(seed: u64, s: &Shape) -> f64 {
    let key = [seed, s.sea_share.to_bits(), s.continent_size.to_bits() ^ s.fragmentation.to_bits().rotate_left(17), s.coast_raggedness.to_bits(), 0];
    if let Some(v) = COAST.with(|c| c.borrow().as_ref().filter(|(k, _)| *k == key).map(|(_, v)| *v)) {
        return v;
    }
    const NX: usize = 64;
    const NY: usize = 40;
    let mut v = Vec::with_capacity(NX * NY);
    for j in 0..NY {
        for i in 0..NX {
            let x = (i as f64 + 0.5) / NX as f64 * WORLD_W_M;
            let y = (j as f64 + 0.5) / NY as f64 * WORLD_H_M;
            v.push(continent_total(seed, s, x, y).0 .1);
        }
    }
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let q = (SEA_BASE + SEA_GAIN * s.sea_share).clamp(0.0, 1.0);
    let level = v[((v.len() - 1) as f64 * q) as usize];
    COAST.with(|c| *c.borrow_mut() = Some((key, level)));
    level
}

fn eval(seed: u64, s: &Shape, x: f64, y: f64, want_mat: bool) -> Fields {
    let rug = s.ruggedness;

    // 1. continent
    let (total, _, _) = continent_total(seed, s, x, y);
    let c = total.0;
    let u = total.1 - coast_level(seed, s);

    // 2. erosion
    let (wx, wy) = warp(seed, 2, x, y, 320e3, 60e3);
    let en = stretch(fbm(wx / 250e3, wy / 250e3, field_seed(seed, 2), 4, 0.5, 9, 1.0), 2.2);
    let ee = (en - (s.mountain_share - 0.5) * 0.8).clamp(0.0, 1.0);

    // base height, the coast steep where erosion is low
    let g = smoothstep(0.35, 0.65, ee);
    let base = lerp(curve(BASE_STEEP, u), curve(BASE_GENTLE, u), g);

    // relief
    let ramp = smoothstep(0.0, 0.1, u) * (0.6 + 0.4 * smoothstep(0.05, 0.4, u));
    let rel = 5000.0 * s.mountain_height * curve(ERODE_RELIEF, ee) * ramp;

    // 3. ridges
    let (vx, vy) = warp(seed, 3, x, y, 320e3, 60e3);
    let rn = stretch(fbm(vx / 90e3, vy / 90e3, field_seed(seed, 3), 3, 0.5, 9, 1.0), 2.2);
    let r = 1.0 - (2.0 * rn - 1.0).abs();
    let peak = lerp(curve(PEAKS_SOFT, r), curve(PEAKS_SHARP, r), rug);
    let mut h = base + rel * peak;

    // valleys, from a second folded noise (lines, not blobs)
    let (ux, uy) = warp(seed, 6, x, y, 320e3, 60e3);
    let nv = stretch(fbm(ux / 110e3, uy / 110e3, field_seed(seed, 6), 3, 0.5, 9, 1.0), 2.2);
    let d = (2.0 * nv - 1.0).abs();
    let ds = 1.0 - (base / 500.0).clamp(0.0, 1.0); // downstream-ness: low base means downstream
    let wv = (0.08 + 0.30 * ds) * (0.4 + 1.2 * s.valley_depth);
    let t = (d / wv).min(1.0);
    let prof = lerp(t, t * t * (3.0 - 2.0 * t), ds); // V upstream, U downstream
    let on_land = smoothstep(0.0, 0.02, u);
    let vw = (1.0 - prof) * on_land;
    // Floor: a little above base upstream (shallow valley depth), cut below base downstream.
    let floor = (base + 40.0 * (1.0 - s.valley_depth) * (1.0 - ds) - 40.0 * s.valley_depth * ds).max(2.0);
    if h > floor {
        h = floor + (h - floor) * (1.0 - vw);
    }

    // detail, scaled by how rough the country is
    let (dx, dy) = warp(seed, 5, x, y, 100e3, 60e3);
    let (ax, ay) = (0.8 * dx + 0.6 * dy, -0.6 * dx + 0.8 * dy);
    let rugf = 0.4 + 1.4 * rug;
    let a1 = 3.0 + 0.09 * rel * rugf;
    let a2 = 1.0 + 0.03 * rel * rugf;
    let dn1 = vnoise(ax / 12e3, ay / 12e3, field_seed(seed, 5)) - 0.5;
    let dn2 = vnoise(ay / 3e3, ax / 3e3, field_seed(seed, 55)) - 0.5;
    let det = (dn1 * 2.0 * a1 + dn2 * 2.0 * a2) * smoothstep(0.0, 0.05, u);
    h += det;

    // 4. plateaus
    let wn = stretch(fbm(vx / 180e3 + 17.0, vy / 180e3, field_seed(seed, 4), 3, 0.5, 9, 1.0), 2.2);
    let thr = 0.8 - 0.4 * s.plateau_share;
    let tent = 1.0 - ((ee - 0.5).abs() / 0.4).min(1.0);
    let wp = smoothstep(thr, thr + 0.1, wn) * smoothstep(0.0, 0.5, tent) * smoothstep(40.0, 120.0, base);
    let mut riser = 0.0;
    if wp > 0.0 && h > 0.0 {
        // the plateau stands up out of the country around it: lift grows toward the middle of the
        // weird field's high, so the terracing has height to work on
        let lift = PLATEAU_RISE_M * (0.3 + s.mountain_height) * smoothstep(thr, 1.0, wn);
        let uu = (h + lift) / TREAD_M;
        let f = uu - uu.floor();
        let st = smoothstep(1.0 - RISER_SHARE, 1.0, f);
        let terraced = (uu.floor() + st) * TREAD_M;
        h = lerp(h, terraced, wp);
        if wp > 0.5 && f > 1.0 - RISER_SHARE {
            riser = 1.0;
        }
    }

    // islands on the shelf
    let sw = smoothstep(-0.14, -0.10, u) * (1.0 - smoothstep(-0.02, -0.005, u));
    if sw > 0.3 {
        let (ix, iy) = warp(seed, 8, x, y, 60e3, 15e3);
        let ni = stretch(fbm(ix / 18e3, iy / 18e3, field_seed(seed, 8), 2, 0.5, 9, 1.0), 2.2);
        let k = ((ni - (0.97 - 0.4 * s.island_scatter)) / 0.25).clamp(0.0, 1.0);
        let iamp = 40.0 + 260.0 * s.mountain_height;
        if k > 0.0 {
            let isl = -20.0 + (iamp + 20.0) * k;
            h = lerp(h, h.max(isl), smoothstep(0.3, 0.7, sw));
        }
    }

    let (mut sand, mut clay) = (0.0, 0.0);
    if want_mat {
        let (mx, my) = warp(seed, 9, x, y, 100e3, 40e3);
        sand = stretch(fbm(mx / 150e3, my / 150e3, field_seed(seed, 9), 2, 0.5, 9, 1.0), 2.2);
        clay = stretch(fbm(my / 45e3, mx / 45e3, field_seed(seed, 10), 2, 0.5, 9, 1.0), 2.2);
    }

    Fields {
        continent: c as f32,
        u: u as f32,
        erosion: ee as f32,
        ridges: r as f32,
        weird: wn as f32,
        detail_m: det as f32,
        valley: vw as f32,
        base_m: base as f32,
        relief_m: rel as f32,
        plateau: wp as f32,
        riser,
        sand_noise: sand as f32,
        clay_noise: clay as f32,
        height_m: h as f32,
    }
}

/// Metres relative to sea level (negative under the sea). A pure function of world position.
pub fn height_m(seed: u64, shape: &Shape, x_m: f64, y_m: f64) -> f32 {
    eval(seed, shape, x_m, y_m, false).height_m
}

/// All the intermediate fields at a point, for debugging.
pub fn fields(seed: u64, shape: &Shape, x_m: f64, y_m: f64) -> Fields {
    eval(seed, shape, x_m, y_m, true)
}

/// 0 soil, 1 sand, 2 rock, 3 clay.
pub fn material(seed: u64, shape: &Shape, x_m: f64, y_m: f64, height: f32, slope: f32) -> u8 {
    material_from(&fields(seed, shape, x_m, y_m), height, slope)
}

/// Same rule when the fields are already known. `slope` is rise over run (0.2 is 20%).
pub fn material_from(f: &Fields, height: f32, slope: f32) -> u8 {
    if slope > 0.30 || height > 1500.0 || f.riser > 0.5 {
        return 2;
    }
    if height > 0.0 && height < 15.0 && slope < 0.03 {
        return 1; // gentle coast within 15 m of the sea
    }
    if f.sand_noise > 0.78 && f.erosion > 0.5 && slope < 0.03 && height > 15.0 {
        return 1; // dry interior sand, chosen by noise
    }
    if (f.valley > 0.6 && slope < 0.05) || (f.base_m < 150.0 && slope < 0.01 && f.clay_noise > 0.65) {
        return 3; // valley floors and low flat basins
    }
    0
}
