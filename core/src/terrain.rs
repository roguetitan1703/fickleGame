//! A standalone terrain prototype: several slow fields pushed through hand-shaped curves.
//!
//! `height_m` is a pure function of (seed, shape, world position in metres), so any map size or
//! resolution samples the same land. No dependencies, no platform randomness, no sin/exp.
//!
//! Fields (all smooth value-noise fbm, each seen through its own domain warp):
//!   continent: two scales (about 700 km and 250 km) against a FIXED sea threshold, so worlds vary
//!     by seed from one big land to an archipelago;
//!   erosion (~250 km): high is worn flat, low is mountainous;
//!   belt (~400 km): a folded noise whose crest lines are long curving mountain belts, strongest a
//!     little inland of the coast; inside a belt the relief is a ridged multifractal (60 km down to
//!     4 km, each octave weighted by the one before, so detail gathers on high ground);
//!   foothills: the belt mask falls off over tens of km to rolling hills, then plains;
//!   weird (~180 km): where high, flat-topped table-lands with steep edges;
//!   islands: groups and arcs on the shallow shelf, only inside a low-frequency "island zone".
//! No painted valley lines: rivers are for the simulation's water to cut later.

pub const WORLD_W_M: f64 = 1_024_000.0;
pub const WORLD_H_M: f64 = 640_000.0;

// ---------------------------------------------------------------------------------------------
// Curve tables and constants. These are meant to be tuned. Tables are (input, output), piecewise linear.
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
const ERODE_RELIEF: &[(f64, f64)] = &[(0.0, 1.0), (0.5, 0.9), (0.65, 0.55), (0.8, 0.15), (1.0, 0.02)];
/// How much of the belt strength survives, by `u` (distance inland of the coast in continent units):
/// zero at sea, full a little inland, lower deep in the interior.
const BELT_MARGIN: &[(f64, f64)] = &[(0.0, 0.0), (0.03, 0.5), (0.10, 1.0), (0.22, 1.0), (0.40, 0.55), (0.60, 0.45)];
/// Tread height of the table-lands: their tops are quantised to this, so they are flat.
const TREAD_M: f64 = 180.0;
/// Fixed sea threshold on the continent field at sea_share 0.5 (calibrated over 200 seeds so the
/// mean land share is 40-45%); the sea_share control moves it one-for-one.
const COAST0: f64 = 0.51;
/// Foothill relief at most this many metres.
const FOOTHILL_M: f64 = 280.0;

#[derive(Clone, Debug)]
pub struct Shape {
    /// How much of the world is sea: more sea at higher values (moves the fixed sea threshold on the continent field).
    pub sea_share: f64,
    /// Size of the big continental features, from about 300 km to 1100 km.
    pub continent_size: f64,
    /// From a few big lands (0) to many islands (1): raises the weight and frequency of the 250 km scale and cuts sea channels.
    pub fragmentation: f64,
    /// Peak relief of the mountains (0.5 is about 2500 m); the only control that scales height.
    pub mountain_height: f64,
    /// How much of the land is mountainous: widens the mountain belts and biases the erosion field.
    pub mountain_share: f64,
    /// Roughness: sharpens the ridges of the multifractal and scales plains detail.
    pub ruggedness: f64,
    /// How deeply side valleys cut between spurs: how strongly each octave of relief is weighted by the one before.
    pub valley_depth: f64,
    /// How much of the land is plateau: lowers the threshold on the weird field.
    pub plateau_share: f64,
    /// Warp amplitude and fine-octave weight at the coast, so coastlines are more or less ragged.
    pub coast_raggedness: f64,
    /// Island groups and arcs on the shallow shelf: lowers the island threshold (islands only appear where the island-zone noise is high).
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
    /// Continent value 0..1 (before the sea threshold, falloff and channels), and `u`, the distance from the coast.
    pub continent: f32,
    pub u: f32,
    /// Erosion after the mountain_share bias (0 mountainous, 1 worn flat).
    pub erosion: f32,
    /// Mountain belt strength 0..1 (belt mask x margin x erosion), and the ridged multifractal 0..1.
    pub belt: f32,
    pub ridges: f32,
    pub weird: f32,
    pub detail_m: f32,
    pub base_m: f32,
    pub relief_m: f32,
    pub foothill_m: f32,
    /// Table-land weight 0..1; riser is 1 on a table-land edge.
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

struct Cont {
    c: f64,
    a_big: f64,
    total: f64,
    e: f64,
}

fn continent_total(seed: u64, s: &Shape, x: f64, y: f64) -> Cont {
    let fr = s.fragmentation;
    let rag = s.coast_raggedness;
    let (px, py) = warp(seed, 1, x, y, 320e3, 60e3);
    let (qx, qy) = warp(seed, 7, px, py, 40e3, 2e3 + 12e3 * rag);
    let lam1 = 300e3 + 800e3 * s.continent_size;
    let fmul = if fr < 0.5 { 0.3 + 1.4 * fr } else { 1.0 + 4.0 * (fr - 0.5) };
    let lam2 = 250e3 * (0.7 + 0.6 * s.continent_size) / fmul;
    let a = fbm(qx / lam1, qy / lam1, field_seed(seed, 1), 2, 0.5, 9, 1.0);
    let b = fbm(qx / lam2, qy / lam2, field_seed(seed, 2), 6, 0.5, 3, 0.8 + 2.4 * rag);
    let wb = 0.1 + 1.0 * fr;
    let c = stretch((0.3 * a + wb * b) / (0.3 + wb), 2.2);
    let a_big = stretch(a, 2.4);
    // fragmentation also cuts sea channels along crest lines of another noise
    let chn = stretch(fbm(qx / (300e3 / fmul) + 31.0, qy / (300e3 / fmul), field_seed(seed, 13), 3, 0.5, 9, 1.0), 2.2);
    let chan = smoothstep(0.7, 0.95, 1.0 - (2.0 * chn - 1.0).abs()) * 0.6 * ((fr - 0.45) / 0.55).max(0.0);
    // falloff only in the outer 5% of the world, a smooth push down to deep sea. The distance is
    // measured at the warped position (the warp fades out at the very edge, which stays sea) and
    // scaled by a wandering noise, so the contour bends instead of running straight along the edge.
    let t_true = (x.min(WORLD_W_M - x) / (0.045 * WORLD_W_M)).min(y.min(WORLD_H_M - y) / (0.045 * WORLD_H_M));
    let fade = smoothstep(0.8, 3.0, t_true);
    let (wx, wy) = (x + (px - x) * fade, y + (py - y) * fade);
    let tw = (wx.min(WORLD_W_M - wx) / (0.045 * WORLD_W_M)).min(wy.min(WORLD_H_M - wy) / (0.045 * WORLD_H_M));
    let wob = stretch(fbm(px / 25e3, py / 25e3, field_seed(seed, 11), 3, 0.5, 9, 1.0), 2.2);
    let e = smoothstep(0.0, 1.0, (tw * (0.7 + 0.3 * wob)).clamp(0.0, 1.0));
    let pen = 3.0 * (1.0 - e) * (1.0 - e);
    // fine roughness inside the band only (zero at both ends), so land cut off by it has a ragged edge
    let fine = stretch(fbm(px / 14e3, py / 14e3, field_seed(seed, 12), 3, 0.55, 9, 1.0), 2.2) - 0.5;
    let rough = fine * 4.0 * e * (1.0 - e);
    let guard = 3.0 * (1.0 - smoothstep(0.0, 0.8, t_true));
    Cont { c, a_big, total: c - chan - pen - guard + rough, e: smoothstep(0.0, 1.0, t_true.min(1.0)) }
}

/// Ridge sharpness: (1-|2n-1|) raised to 1.5 (smooth) through 2.5 (default) to 3.5 (rugged) (integer powers and sqrt only).
fn sharpen(r: f64, rug: f64) -> f64 {
    let q = r.sqrt();
    if rug < 0.5 {
        lerp(r * q, r * r * q, rug * 2.0) // exponent 1.5 to 2.5
    } else {
        lerp(r * r * q, r * r * r * q, (rug - 0.5) * 2.0) // 2.5 to 3.5
    }
}

fn eval(seed: u64, s: &Shape, x: f64, y: f64, want_mat: bool) -> Fields {
    let rug = s.ruggedness;

    // 1. continent against a fixed threshold
    let cont = continent_total(seed, s, x, y);
    let coast = COAST0 + (s.sea_share - 0.5);
    let u = cont.total - coast;

    // 2. erosion
    let (wx, wy) = warp(seed, 2, x, y, 320e3, 60e3);
    let en = stretch(fbm(wx / 250e3, wy / 250e3, field_seed(seed, 2), 4, 0.5, 9, 1.0), 2.2);
    let ee = (en - (s.mountain_share - 0.5) * 0.5).clamp(0.0, 1.0);

    // base height; steep coast where erosion is low. Deep sea only where the big-scale field is low
    // too, so a hollow inside a continent is a shallow sea, not a 3 km hole.
    let g = smoothstep(0.35, 0.65, ee);
    let mut base = lerp(curve(BASE_STEEP, u), curve(BASE_GENTLE, u), g);
    if u < 0.0 {
        let deep = (1.0 - smoothstep(coast - 0.30, coast - 0.10, cont.a_big)).max(1.0 - cont.e);
        // a sea inside a continent deepens gradually with distance from the coast; open ocean may be deep
        let shallow = (-120.0 + 1500.0 * u).max(-1200.0);
        base = base.max(lerp(shallow, -3000.0, deep));
    }
    let ramp = smoothstep(0.0, 0.08, u);

    // 3. mountain belts
    let (bx, by) = warp(seed, 3, x, y, 320e3, 60e3);
    let nb = stretch(fbm(bx / 400e3, by / 400e3, field_seed(seed, 3), 3, 0.5, 9, 1.0), 2.2);
    let b = 1.0 - (2.0 * nb - 1.0).abs();
    let b0 = 0.95 - 0.4 * s.mountain_share;
    let mask = smoothstep(b0, b0 + 0.2, b);
    let foot = smoothstep(b0 - 0.3, b0, b);
    let belt = mask * curve(BELT_MARGIN, u) * (0.3 + 0.7 * curve(ERODE_RELIEF, ee));
    let rel = 7500.0 * s.mountain_height * belt;

    // ridged multifractal inside the belt: 60 km down to 4 km, each octave weighted by the last
    let kw = 0.3 + 0.7 * s.valley_depth;
    // (warped again a little so the first octave does not show the lattice's boxes)
    let (rx0, ry0) = warp(seed, 17, bx + 77e3, by - 31e3, 120e3, 25e3);
    let (mut mx, mut my) = ((0.8 * rx0 + 0.6 * ry0) / 60e3, (-0.6 * rx0 + 0.8 * ry0) / 60e3);
    let (mut amp, mut prev, mut total) = (1.0, 1.0, 0.0);
    for o in 0..5u64 {
        let n = stretch(vnoise(mx, my, field_seed(seed, 20 + o)), 2.4);
        let r = sharpen(1.0 - (2.0 * n - 1.0).abs(), rug);
        let w = if o == 0 { 1.0 } else { 1.0 - kw + kw * prev };
        total += amp * w * r;
        prev = r;
        amp *= 0.4 + 0.3 * rug; // a little over half at default ruggedness (0.55); rougher keeps more of the fine octaves
        let (nx, ny) = (0.8 * mx + 0.6 * my, -0.6 * mx + 0.8 * my);
        mx = nx * 2.0;
        my = ny * 2.0;
    }
    let rr = (total / 0.9).min(1.3);
    let mut h = base + rel * (0.4 + 0.6 * rr);

    // foothills and plains detail
    let hn = stretch(fbm(bx / 30e3, by / 30e3, field_seed(seed, 4), 3, 0.5, 9, 1.0), 2.2);
    let foothill = FOOTHILL_M * foot * (1.0 - ee) * (0.3 + 0.7 * hn) * ramp;
    let (ax, ay) = (0.8 * bx + 0.6 * by, -0.6 * bx + 0.8 * by);
    let dn1 = vnoise(ax / 12e3, ay / 12e3, field_seed(seed, 5)) - 0.5;
    let dn2 = vnoise(ay / 3e3, ax / 3e3, field_seed(seed, 55)) - 0.5;
    let det = (dn1 * 6.0 + dn2 * 2.0) * smoothstep(0.0, 0.05, u);
    h += foothill + det;

    // 4. table-lands: flat tops (quantised to whole treads), steep edges
    let (vx, vy) = warp(seed, 6, x, y, 320e3, 60e3);
    let wn = stretch(fbm(vx / 180e3 + 17.0, vy / 180e3, field_seed(seed, 6), 3, 0.5, 9, 1.0), 2.2);
    let thr = 0.88 - 0.25 * s.plateau_share;
    let edge = smoothstep(thr, thr + 0.004, wn);
    let tent = 1.0 - ((ee - 0.55).abs() / 0.35).min(1.0);
    let gate = smoothstep(0.0, 0.5, tent) * smoothstep(40.0, 120.0, base) * (1.0 - smoothstep(0.05, 0.3, belt));
    let wp = edge * gate;
    let mut riser = 0.0;
    if wp > 0.0 {
        let lift = 160.0 + 240.0 * stretch(fbm(vx / 120e3, vy / 120e3, field_seed(seed, 16), 2, 0.5, 9, 1.0), 2.2);
        let top = ((base + lift) / TREAD_M).ceil() * TREAD_M;
        h = lerp(h, top, wp);
        if wp > 0.03 && wp < 0.97 {
            riser = 1.0;
        }
    }

    // 5. island groups and arcs on the shallow shelf, only inside the island zone
    let sw = smoothstep(-0.14, -0.10, u) * (1.0 - smoothstep(-0.02, -0.005, u));
    if sw > 0.3 && base > -500.0 {
        let (ix, iy) = warp(seed, 8, x, y, 320e3, 60e3);
        let zone = stretch(fbm(ix / 250e3, iy / 250e3, field_seed(seed, 8), 2, 0.5, 9, 1.0), 2.2);
        let zg = smoothstep(0.3, 0.5, zone);
        if zg > 0.0 {
            let nm = stretch(fbm(ix / 30e3, iy / 30e3, field_seed(seed, 14), 2, 0.5, 9, 1.0), 2.2);
            let na = stretch(fbm(iy / 90e3, ix / 90e3, field_seed(seed, 15), 2, 0.5, 9, 1.0), 2.2);
            let m = 0.55 * nm + 0.45 * (1.0 - (2.0 * na - 1.0).abs());
            let k = ((m - (0.9 - 0.55 * s.island_scatter)) / 0.2).clamp(0.0, 1.0) * zg;
            if k > 0.0 {
                let iamp = 40.0 + 260.0 * s.mountain_height;
                let isl = -20.0 + (iamp + 20.0) * k;
                h = lerp(h, h.max(isl), smoothstep(0.3, 0.7, sw));
            }
        }
    }

    let (mut sand, mut clay) = (0.0, 0.0);
    if want_mat {
        // same domain-warped coordinates as everything else
        let (mx2, my2) = warp(seed, 9, x, y, 320e3, 60e3);
        sand = stretch(fbm(mx2 / 150e3, my2 / 150e3, field_seed(seed, 9), 2, 0.5, 9, 1.0), 2.0);
        clay = stretch(fbm(my2 / 45e3, mx2 / 45e3, field_seed(seed, 10), 2, 0.5, 9, 1.0), 2.0);
    }

    Fields {
        continent: cont.c as f32,
        u: u as f32,
        erosion: ee as f32,
        belt: belt as f32,
        ridges: rr as f32,
        weird: wn as f32,
        detail_m: det as f32,
        base_m: base as f32,
        relief_m: rel as f32,
        foothill_m: foothill as f32,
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
    if f.base_m < 150.0 && slope < 0.01 && f.clay_noise > 0.65 {
        return 3; // low flat basins
    }
    0
}
