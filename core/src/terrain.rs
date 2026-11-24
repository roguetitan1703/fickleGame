//! A standalone terrain prototype: several slow fields pushed through hand-shaped curves.
//!
//! `height_m` is a pure function of (seed, shape, world position in metres), so any map size or
//! resolution samples the same land. No dependencies, no platform randomness, no sin/exp.
//!
//! Fields (all smooth value-noise fbm, each seen through its own domain warp):
//!   continent: two scales (about 700 km and 250 km) against a FIXED sea threshold, so worlds vary
//!     by seed from one big land to an archipelago, held inside a warped, off-centre outline of
//!     the seed's own (not the frame), so coasts do not run along the map border;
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
const COAST0: f64 = 0.36;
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
    let (px, py) = warp(seed, 1, x, y, 320e3, 30e3);
    // a second, weaker warp at about 90 km gives bays and headlands instead of long combed strokes
    let (hx, hy) = warp(seed, 21, px, py, 90e3, 12e3);
    let (qx, qy) = warp(seed, 7, hx, hy, 40e3, 2e3 + 12e3 * rag);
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
    let chan = smoothstep(0.7, 0.95, 1.0 - (2.0 * chn - 1.0).abs()) * 0.6 * ((fr - 0.3) / 0.7).max(0.0);
    // Edge (step 4): land is held inside a warped, off-centre outline that depends on the seed, not
    // inside the frame, so coasts do not run parallel to the map border. The outline is an ellipse
    // (centre, radii and a slight turn from the seed) measured at a position pushed about by a
    // large slow warp, its radius swelling and shrinking with a slow noise (lobes and bights).
    // Inside it the continent field alone decides; across its rim a penalty pushes to sea. Only the outermost few per cent of
    // the frame still force open sea (`guard`, itself measured at a warped position), and the
    // outline seldom reaches them. sea_share also scales the outline.
    let r_out = outline(seed, x, y, s.sea_share);
    let wob = stretch(fbm(px / 40e3, py / 40e3, field_seed(seed, 11), 3, 0.5, 9, 1.0), 2.2);
    let rr = r_out * (0.9 + 0.2 * wob);
    let e = 1.0 - smoothstep(OUTLINE_IN, OUTLINE_OUT, rr);
    let pen = 3.0 * (1.0 - e) * (1.0 - e);
    let bias = 0.3 * smoothstep(0.7, OUTLINE_OUT, rr);
    let fine = stretch(fbm(px / 14e3, py / 14e3, field_seed(seed, 12), 3, 0.55, 9, 1.0), 2.2) - 0.5;
    let rough = fine * 8.0 * e * (1.0 - e);
    let (gx, gy) = warp(seed, 46, x, y, 150e3, 40e3);
    let edge_d = (gx.min(WORLD_W_M - gx) / WORLD_W_M).min(gy.min(WORLD_H_M - gy) / WORLD_H_M);
    // a shallow push over the outer tenth (so the coast it makes wanders with the continent field), and
    // a hard one over the last 2%
    let guard = 0.6 * (1.0 - smoothstep(0.0, 0.1, edge_d)) + 3.0 * (1.0 - smoothstep(0.0, GUARD, edge_d));
    // deep water ramps up over a wider band beyond the outline, so the shelf follows it too
    let e_deep = 1.0 - smoothstep(OUTLINE_IN, OUTLINE_OUT + 0.5, rr);
    Cont { c, a_big, total: c - chan - pen - bias - guard + rough, e: e_deep }
}

/// The outline's rim, in its own radius units: land fades out between these.
const OUTLINE_IN: f64 = 0.8;
const OUTLINE_OUT: f64 = 1.1;
/// Open sea is forced only this close to the frame (share of the world's width or height).
const GUARD: f64 = 0.02;

fn unit(seed: u64, salt: u64) -> f64 {
    (mix64(seed ^ mix64(salt)) >> 11) as f64 / 9_007_199_254_740_992.0
}

/// Distance from the seed's outline centre in outline radii (1 on the rim) at a world position,
/// after the large slow warp and the swelling of the radius.
fn outline(seed: u64, x: f64, y: f64, sea_share: f64) -> f64 {
    // off-centre: up to 6% of the width and 5% of the height either way
    let cx = WORLD_W_M * (0.5 + 0.12 * (unit(seed, 0x0C1) - 0.5));
    let cy = WORLD_H_M * (0.5 + 0.10 * (unit(seed, 0x0C2) - 0.5));
    // radii, and a turn of up to about 19 degrees either way (as a unit vector, no trigonometry)
    let rx = WORLD_W_M * (0.50 + 0.05 * unit(seed, 0x0C3));
    let ry = WORLD_H_M * (0.50 + 0.05 * unit(seed, 0x0C4));
    let (ax, ay) = (1.0, 0.7 * (unit(seed, 0x0C6) - 0.5));
    let al = (ax * ax + ay * ay).sqrt();
    let (ux, uy) = (ax / al, ay / al);
    // large low-frequency warp, then a smaller one
    let (wx, wy) = warp(seed, 43, x, y, 520e3, 70e3);
    let (wx, wy) = warp(seed, 44, wx, wy, 220e3, 45e3);
    let (dx, dy) = (wx - cx, wy - cy);
    let (u, v) = (dx * ux + dy * uy, -dx * uy + dy * ux);
    // more sea, a smaller outline
    let r = ((u / rx) * (u / rx) + (v / ry) * (v / ry)).sqrt() / (1.0 + 0.5 * (0.5 - sea_share));
    // the radius swells and shrinks by up to a fifth with a slow noise (about 300 km): lobes
    let lobe = stretch(fbm(wx / 300e3 + 5.0, wy / 300e3, field_seed(seed, 45), 2, 0.5, 9, 1.0), 1.8);
    r / (0.8 + 0.4 * lobe)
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
    let (wx, wy) = warp(seed, 2, x, y, 320e3, 30e3);
    let en = stretch(fbm(wx / 250e3, wy / 250e3, field_seed(seed, 2), 4, 0.5, 9, 1.0), 2.2);
    let ee = (en - (s.mountain_share - 0.5) * 0.5).clamp(0.0, 1.0);

    // base height; steep coast where erosion is low. Deep sea only where the big-scale field is low
    // too, so a hollow inside a continent is a shallow sea, not a 3 km hole.
    let g = smoothstep(0.35, 0.65, ee);
    let mut base = lerp(curve(BASE_STEEP, u), curve(BASE_GENTLE, u), g);
    if u < 0.0 {
        let deep = (1.0 - smoothstep(coast - 0.30, coast - 0.10, cont.a_big)).max(1.0 - cont.e);
        // a sea inside a continent deepens gradually with distance from the coast; open ocean may be deep
        let nm = stretch(fbm(wx / 60e3, wy / 60e3, field_seed(seed, 32), 2, 0.5, 9, 1.0), 2.2);
        // banks and troughs on the shelf (kept under the surface)
        let shallow = ((-120.0 + 1500.0 * u).max(-1200.0) + 90.0 * (nm - 0.5) * 2.0 * (1.0 - deep)).min(-8.0);
        base = base.max(lerp(shallow, -3000.0, deep));
    }
    let ramp = smoothstep(0.0, 0.08, u);

    // 3. mountain belts
    let (bx, by) = warp(seed, 3, x, y, 320e3, 30e3);
    // belts: elongated zones (3 to 5 times longer than wide), found by sampling a noise in coordinates
    // aligned to a slowly turning per-world direction, then thresholded softly (no folded ribbons)
    let hd = mix64(seed ^ 0xBE17);
    let (v0x, v0y) = (((hd >> 11) as f64 / 9_007_199_254_740_992.0) - 0.5, ((mix64(hd) >> 11) as f64 / 9_007_199_254_740_992.0) - 0.5);
    let dn1 = fbm(bx / 600e3, by / 600e3, field_seed(seed, 30), 2, 0.5, 9, 1.0) - 0.5;
    let dn2 = fbm(bx / 600e3 + 7.0, by / 600e3, field_seed(seed, 31), 2, 0.5, 9, 1.0) - 0.5;
    let (dvx, dvy) = (v0x + 1.4 * dn1, v0y + 1.4 * dn2);
    let dl = (dvx * dvx + dvy * dvy).sqrt().max(1e-6);
    let (vx0, vy0) = (dvx / dl, dvy / dl);
    let (ul, wl) = (bx * vx0 + by * vy0, -bx * vy0 + by * vx0);
    let nz = (vnoise(ul / 1100e3, wl / 260e3, field_seed(seed, 3)) + 0.5 * vnoise(ul / 550e3 + 9.0, wl / 130e3, field_seed(seed, 33))) / 1.5;
    let nb = stretch(nz, 2.6);
    let thr_b = 0.6 - 0.4 * (s.mountain_share - 0.5);
    let mask = smoothstep(thr_b, thr_b + 0.2, nb);
    let foot = smoothstep(thr_b - 0.25, thr_b, nb);
    let belt = mask * curve(BELT_MARGIN, u) * (0.3 + 0.7 * curve(ERODE_RELIEF, ee));
    let rel = 7200.0 * s.mountain_height * belt;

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
    let (vx, vy) = warp(seed, 6, x, y, 320e3, 30e3);
    let wn = stretch(fbm(vx / 180e3 + 17.0, vy / 180e3, field_seed(seed, 6), 3, 0.5, 9, 1.0), 2.2);
    let thr = 0.9 - 0.4 * s.plateau_share;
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
        let (ix, iy) = warp(seed, 8, x, y, 320e3, 30e3);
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
        let (mx2, my2) = warp(seed, 9, x, y, 320e3, 30e3);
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

/// Stage A only: the noise skeleton before running water has worn it (for debugging and comparison).
pub fn skeleton_height_m(seed: u64, shape: &Shape, x_m: f64, y_m: f64) -> f32 {
    eval(seed, shape, x_m, y_m, false).height_m
}

/// Stage A: all the intermediate fields of the noise skeleton at a point, for debugging.
pub fn fields(seed: u64, shape: &Shape, x_m: f64, y_m: f64) -> Fields {
    eval(seed, shape, x_m, y_m, true)
}

/// Same rule when the fields are already known. `slope` is rise over run (0.2 is 20%).
pub fn material_from(f: &Fields, height: f32, slope: f32) -> u8 {
    material_of(&Kept::from(f), height, slope)
}

/// The fields the land build still needs after the skeleton (the material rule, the cut and the
/// uplift), kept per grid cell: about half the memory of all of `Fields`.
#[derive(Clone, Copy, Debug, Default)]
struct Kept {
    erosion: f32,
    belt: f32,
    base_m: f32,
    riser: f32,
    sand_noise: f32,
    clay_noise: f32,
    height_m: f32,
}

impl From<&Fields> for Kept {
    fn from(f: &Fields) -> Kept {
        Kept { erosion: f.erosion, belt: f.belt, base_m: f.base_m, riser: f.riser, sand_noise: f.sand_noise, clay_noise: f.clay_noise, height_m: f.height_m }
    }
}

fn material_of(f: &Kept, height: f32, slope: f32) -> u8 {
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

// ---------------------------------------------------------------------------------------------
// Stage B: running water wears the skeleton down on a fixed reference grid
// ---------------------------------------------------------------------------------------------

/// The reference grid: 1 km cells over the whole world. Every map resolution samples this.
pub const GRID_NX: usize = 1024;
pub const GRID_NY: usize = 640;
/// Drainage area (km2) from which a cell is drawn as a river, and the depth (m) of a filled pit
/// from which it is a lake.
pub const RIVER_KM2: f32 = 150.0;
pub const LAKE_DEPTH_M: f32 = 3.0;

// Stream-power constants. These are meant to be tuned.
/// Cut per round is K * hardness * softness * sqrt(area km2) * slope (metres).
const CUT_K: f64 = 14.0;
/// Hardness by material: soil, sand, rock, clay. Rock cuts slowest.
const HARDNESS: [f32; 4] = [1.0, 1.3, 0.35, 1.1];
/// Creep (diffusion) share per round on soft ground; rock gets 40% of it.
const CREEP_BASE: f64 = 0.05;
const CREEP_ROUGH: f64 = 0.16;
/// Uplift in the mountain belts, metres per round at belt strength 1 and mountain_height 0.5.
const UPLIFT_M: f64 = 3.0;
/// Deposit where the bed is flatter than this, taking this share of the sediment, at most this many m per round.
const DEPOSIT_SLOPE: f32 = 0.004;
const DEPOSIT_SHARE: f32 = 0.3;
const DEPOSIT_CAP_M: f32 = 1.5;
/// Share of a pit's depth (beyond 2 m) that silts up each round.
const LAKE_SILT: f32 = 0.03;
const NONE: u32 = u32::MAX;

struct Route {
    filled: Vec<f32>,
    recv: Vec<u32>,
    order: Vec<u32>,
    seen: Vec<bool>,
    /// 1 for the cells in `order` (the land when the flood ran), for loops whose cells do not
    /// depend on each other and can go row by row instead of in flood order.
    member: Vec<u8>,
    queue: FloodQueue,
}

/// The flood's queue. Cells come out by (height step, cell index), lowest first: exactly the order
/// of a binary heap keyed `step << 32 | index`, which is what the flood used before. Height steps
/// (1/128 m) never go below the step last taken out, so the steps are buckets visited in rising
/// order (linked lists through `next`, with a bitmap of the ones in use), and only the bucket being
/// emptied is a small heap by cell index.
struct FloodQueue {
    head: Vec<u32>,
    next: Vec<u32>,
    bits: Vec<u64>,
    base: u64,
    cur: usize,
    heap: std::collections::BinaryHeap<std::cmp::Reverse<u32>>,
}

impl FloodQueue {
    fn new(n: usize) -> FloodQueue {
        FloodQueue { head: Vec::new(), next: vec![NONE; n], bits: Vec::new(), base: 0, cur: usize::MAX, heap: std::collections::BinaryHeap::new() }
    }
    /// Empty the queue; steps from `base` up can be pushed.
    fn reset(&mut self, base: u64, span: usize) {
        self.base = base;
        self.cur = usize::MAX;
        self.heap.clear();
        self.head.clear();
        self.head.resize(span, NONE);
        self.bits.clear();
        self.bits.resize(span / 64 + 1, 0);
    }
    #[inline(always)]
    fn push(&mut self, step: u64, i: u32) {
        let b = (step - self.base) as usize;
        if b == self.cur {
            self.heap.push(std::cmp::Reverse(i));
            return;
        }
        debug_assert!(self.cur == usize::MAX || b > self.cur);
        if b >= self.head.len() {
            self.head.resize(b + 1 + b / 4, NONE);
            self.bits.resize(self.head.len() / 64 + 1, 0);
        }
        self.next[i as usize] = self.head[b];
        self.head[b] = i;
        self.bits[b / 64] |= 1 << (b % 64);
    }
    #[inline(always)]
    fn pop(&mut self) -> Option<u32> {
        if let Some(std::cmp::Reverse(i)) = self.heap.pop() {
            return Some(i);
        }
        // the next bucket in use above the current one
        let from = if self.cur == usize::MAX { 0 } else { self.cur + 1 };
        let mut w = from / 64;
        if w >= self.bits.len() {
            return None;
        }
        let mut word = self.bits[w] & (!0u64 << (from % 64));
        while word == 0 {
            w += 1;
            if w >= self.bits.len() {
                return None;
            }
            word = self.bits[w];
        }
        let b = w * 64 + word.trailing_zeros() as usize;
        self.bits[w] &= !(1 << (b % 64));
        self.cur = b;
        let mut c = self.head[b];
        self.head[b] = NONE;
        if self.next[c as usize] == NONE {
            return Some(c); // the common case: one cell on this step
        }
        while c != NONE {
            self.heap.push(std::cmp::Reverse(c));
            c = self.next[c as usize];
        }
        self.heap.pop().map(|std::cmp::Reverse(i)| i)
    }
}

/// Priority-flood from the sea (and the grid border) with a tiny slope across pits, so every land cell
/// has a downstream neighbour among its 8. `order` lists land cells from the sea inland, and
/// `recv` is each cell's downstream neighbour (NONE for an outlet at the border).
fn route(h: &[f32], nx: usize, ny: usize, r: &mut Route) {
    const EPS: f32 = 0.01;
    let n = nx * ny;
    assert!(h.len() == n && r.seen.len() == n && r.recv.len() == n && r.filled.len() == n && nx >= 3 && ny >= 3);
    r.order.clear();
    for i in 0..n {
        r.seen[i] = h[i] <= 0.0;
        r.member[i] = 0;
        r.recv[i] = NONE;
        r.filled[i] = h[i];
    }
    // The height step of the key the flood has always used: (step << 32 | cell), lowest first.
    let step = |v: f32| ((v + 6000.0) * 128.0) as u64;
    let land = |i: usize| h[i] > 0.0;
    // First the cells the flood starts from (land on the grid border, sea beside land); the order
    // of pushes never matters, only the keys.
    let mut start: Vec<u32> = Vec::new();
    for y in 0..ny {
        let border_row = y == 0 || y + 1 == ny;
        for x in 0..nx {
            let i = y * nx + x;
            let border = border_row || x == 0 || x + 1 == nx;
            if land(i) {
                if border {
                    r.seen[i] = true;
                    start.push(i as u32);
                }
                continue;
            }
            let coastal = if !border {
                land(i - nx - 1) || land(i - nx) || land(i - nx + 1) || land(i - 1) || land(i + 1) || land(i + nx - 1) || land(i + nx) || land(i + nx + 1)
            } else {
                let mut c = false;
                for dy in -1i64..=1 {
                    for dx in -1i64..=1 {
                        let (xx, yy) = (x as i64 + dx, y as i64 + dy);
                        if xx >= 0 && yy >= 0 && (xx as usize) < nx && (yy as usize) < ny && land(yy as usize * nx + xx as usize) {
                            c = true;
                        }
                    }
                }
                c
            };
            if coastal {
                start.push(i as u32);
            }
        }
    }
    let lo = start.iter().map(|&i| step(h[i as usize])).min().unwrap_or(0);
    let hi = h.iter().fold(0.0f32, |m, &v| m.max(v));
    let heap = &mut r.queue;
    heap.reset(lo, (step(hi + 1.0).saturating_sub(lo) as usize).max(1));
    for &i in start.iter() {
        heap.push(step(h[i as usize]), i);
    }
    // Neighbours in the order the flood has always visited them: rows above to below, left to right.
    let off: [isize; 8] = [-(nx as isize) - 1, -(nx as isize), -(nx as isize) + 1, -1, 1, nx as isize - 1, nx as isize, nx as isize + 1];
    const DXY: [(i64, i64); 8] = [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)];
    while let Some(v) = heap.pop() {
        let i = v as usize;
        let (x, y) = (i % nx, i / nx);
        if h[i] > 0.0 {
            r.order.push(i as u32);
            r.member[i] = 1;
        }
        let fi = r.filled[i] + EPS;
        let inner = x > 0 && y > 0 && x + 1 < nx && y + 1 < ny;
        for d in 0..8 {
            let j = if inner {
                (i as isize + off[d]) as usize
            } else {
                let (xx, yy) = (x as i64 + DXY[d].0, y as i64 + DXY[d].1);
                if xx < 0 || yy < 0 || xx as usize >= nx || yy as usize >= ny {
                    continue;
                }
                yy as usize * nx + xx as usize
            };
            if !r.seen[j] {
                r.seen[j] = true;
                let f = h[j].max(fi);
                r.filled[j] = f;
                r.recv[j] = i as u32;
                heap.push(step(f), j as u32);
            }
        }
    }
}

fn dist_to(nx: usize, i: usize, r: usize) -> f32 {
    if (i % nx != r % nx) && (i / nx != r / nx) { 1.4142 } else { 1.0 }
}

/// Cost of each piece of the land build, in milliseconds as measured in Chromium (wasm) on a desktop
/// core. The page hands `step` a budget in these units; they only need to be in proportion to each other.
const COST_ROW: f32 = 2.1;
const COST_PREP: f32 = 35.0;
const COST_ROUTE: f32 = 41.0;
const COST_CUT: f32 = 11.0;
const COST_CREEP: f32 = 9.5;
const COST_FINAL_ROUTE: f32 = 36.0;
const COST_MATERIAL: f32 = 16.0;
/// Rows of the skeleton raised by one piece of work (`build` raises them all in one, in threads).
const BAND_ROWS: usize = 8;

/// Time spent in each piece of the land build, nanoseconds, by phase (see `LAND_PROF_NAMES`).
pub static LAND_PROF: [std::sync::atomic::AtomicU64; 8] = [const { std::sync::atomic::AtomicU64::new(0) }; 8];
pub const LAND_PROF_NAMES: [&str; 8] = ["skeleton", "prep", "route", "cut", "creep", "final route", "material", ""];

#[derive(Clone, Copy, PartialEq, Debug)]
enum Phase {
    Skeleton,
    Prep,
    Route,
    Cut,
    Creep,
    FinalRoute,
    Material,
    Done,
}

fn slope_at(h: &[f32], nx: usize, ny: usize, step: f64, i: usize) -> f32 {
    let (x, y) = (i % nx, i / nx);
    let at = |xx: usize, yy: usize| h[yy.min(ny - 1) * nx + xx.min(nx - 1)];
    let sx = (at(x + 1, y) - at(x.saturating_sub(1), y)) / (2.0 * step as f32);
    let sy = (at(x, y + 1) - at(x, y.saturating_sub(1))) / (2.0 * step as f32);
    (sx * sx + sy * sy).sqrt()
}

/// The land build as resumable pieces. `Terrain::build` runs it to the end in one call; the browser
/// calls `step` with a small budget between frames, so the page never waits long.
/// The result does not depend on how the work is cut up.
pub struct TerrainBuild {
    seed: u64,
    shape: Shape,
    nx: usize,
    ny: usize,
    step_m: f64,
    rows_per_piece: usize,
    phase: Phase,
    row: usize,
    round: u32,
    rounds: u32,
    fs: Vec<Kept>,
    h: Vec<f32>,
    kc: Vec<f32>,
    /// 1 on rock (creep is weaker there).
    rock: Vec<u8>,
    uplift: Vec<f32>,
    creep: f32,
    /// Square kilometres per grid cell (1 on the reference grid).
    cell_km2: f32,
    rt: Route,
    area: Vec<f32>,
    /// Scratch for one round: what each cell's stream cut (the cut), then the new heights (creep).
    cuts: Vec<f32>,
    lake: Vec<f32>,
    mat: Vec<u8>,
    done_cost: f32,
    total_cost: f32,
    result: Option<Terrain>,
}

impl TerrainBuild {
    /// Start a build in small pieces (for the browser).
    pub fn new(seed: u64, shape: &Shape) -> TerrainBuild {
        TerrainBuild::sized(seed, shape, GRID_NX, GRID_NY)
    }

    /// A build on a grid of `nx` by `ny` cells over the same extent (for measuring what a coarser
    /// grid would save and change; the world always uses GRID_NX by GRID_NY). Drainage areas count
    /// each cell's square kilometres and creep is scaled to the same spread per metre, so at 1 km
    /// this is exactly `new`.
    pub fn sized(seed: u64, shape: &Shape, nx: usize, ny: usize) -> TerrainBuild {
        let n = nx * ny;
        let rounds = (30.0 + 60.0 * shape.valley_depth).round() as u32;
        let per_round = COST_ROUTE + COST_CUT + COST_CREEP;
        TerrainBuild {
            seed,
            shape: shape.clone(),
            nx,
            ny,
            step_m: WORLD_W_M / nx as f64,
            rows_per_piece: BAND_ROWS,
            phase: Phase::Skeleton,
            row: 0,
            round: 0,
            rounds,
            fs: vec![Kept::default(); n],
            h: Vec::new(),
            kc: Vec::new(),
            rock: Vec::new(),
            uplift: Vec::new(),
            creep: 0.0,
            cell_km2: ((WORLD_W_M / nx as f64) * (WORLD_W_M / nx as f64) / 1e6) as f32,
            rt: Route { filled: vec![0.0; n], recv: vec![NONE; n], order: Vec::with_capacity(n), seen: vec![false; n], member: vec![0; n], queue: FloodQueue::new(n) },
            area: vec![0f32; n],
            cuts: vec![0f32; n],
            lake: Vec::new(),
            mat: Vec::new(),
            done_cost: 0.0,
            total_cost: ny as f32 * COST_ROW + COST_PREP + rounds as f32 * per_round + COST_FINAL_ROUTE + COST_MATERIAL,
            result: None,
        }
    }

    /// 0 raising the land (the skeleton), 1 carving rivers (running water), 2 finished.
    pub fn stage(&self) -> u32 {
        match self.phase {
            Phase::Skeleton | Phase::Prep => 0,
            Phase::Done => 2,
            _ => 1,
        }
    }

    pub fn is_done(&self) -> bool {
        self.phase == Phase::Done
    }

    /// Progress inside the current stage, 0..1 (1 once finished).
    pub fn stage_progress(&self) -> f32 {
        let a = ny_cost(self.ny) + COST_PREP;
        match self.stage() {
            0 => (self.done_cost / a).min(1.0),
            1 => ((self.done_cost - a) / (self.total_cost - a)).clamp(0.0, 1.0),
            _ => 1.0,
        }
    }

    /// Progress of the whole build, 0..1.
    pub fn progress(&self) -> f32 {
        (self.done_cost / self.total_cost).min(1.0)
    }

    /// What the next piece costs.
    fn next_cost(&self) -> f32 {
        match self.phase {
            Phase::Skeleton => (self.row + self.rows_per_piece).min(self.ny).saturating_sub(self.row) as f32 * COST_ROW,
            Phase::Prep => COST_PREP,
            Phase::Route => COST_ROUTE,
            Phase::Cut => COST_CUT,
            Phase::Creep => COST_CREEP,
            Phase::FinalRoute => COST_FINAL_ROUTE,
            Phase::Material => COST_MATERIAL,
            Phase::Done => 0.0,
        }
    }

    /// Do pieces of work while they fit in `budget` cost units (always at least one piece), or until
    /// the build is finished. Returns the progress of the whole build.
    pub fn step(&mut self, budget: f32) -> f32 {
        let mut spent = 0.0f32;
        while self.phase != Phase::Done && (spent <= 0.0 || spent + self.next_cost() <= budget) {
            spent += self.piece();
        }
        self.progress()
    }

    /// The finished land (None until the build is done; callable once).
    pub fn take(&mut self) -> Option<Terrain> {
        self.result.take()
    }

    #[inline(never)]
    fn piece(&mut self) -> f32 {
        let t0 = crate::clock::now_ns();
        let ph = self.phase as usize;
        let cost = self.piece_inner();
        crate::clock::lap(t0, &LAND_PROF[ph]);
        cost
    }

    fn piece_inner(&mut self) -> f32 {
        let (nx, ny) = (self.nx, self.ny);
        let n = nx * ny;
        let step = self.step_m;
        let cell_km2 = self.cell_km2;
        let cost;
        match self.phase {
            Phase::Skeleton => {
                let r0 = self.row;
                let r1 = (r0 + self.rows_per_piece).min(ny);
                let (seed, shape) = (self.seed, &self.shape);
                let band = &mut self.fs[r0 * nx..r1 * nx];
                let threads = std::thread::available_parallelism().map(|t| t.get()).unwrap_or(1).min(16);
                let rows = r1 - r0;
                if threads <= 1 || rows < threads * 2 {
                    // No threads (the browser) or a thin band: the same values, one after another.
                    for (idx, f) in band.iter_mut().enumerate() {
                        let idx = r0 * nx + idx;
                        *f = Kept::from(&eval(seed, shape, ((idx % nx) as f64 + 0.5) * step, ((idx / nx) as f64 + 0.5) * step, true));
                    }
                } else {
                    let per = (rows + threads - 1) / threads;
                    std::thread::scope(|sc| {
                        for (ci, chunk) in band.chunks_mut(per * nx).enumerate() {
                            sc.spawn(move || {
                                for (i, f) in chunk.iter_mut().enumerate() {
                                    let idx = r0 * nx + ci * per * nx + i;
                                    *f = Kept::from(&eval(seed, shape, ((idx % nx) as f64 + 0.5) * step, ((idx / nx) as f64 + 0.5) * step, true));
                                }
                            });
                        }
                    });
                }
                self.row = r1;
                if r1 == ny {
                    self.phase = Phase::Prep;
                }
                cost = (r1 - r0) as f32 * COST_ROW;
            }
            Phase::Prep => {
                let shape = &self.shape;
                let mut h: Vec<f32> = self.fs.iter().map(|f| f.height_m).collect();
                drop_small_land(&mut h, nx, ny, self.cell_km2);
                // a metre of fixed per-cell jitter so flow on flats meanders instead of running in straight
                // 8-direction lines (deterministic: a hash of the seed and the cell)
                for (i, v) in h.iter_mut().enumerate() {
                    if *v > 5.0 {
                        *v += (lattice(i as i64, 7, self.seed ^ 0x51DE) as f32 - 0.5) * 1.5;
                    }
                }
                // per-cell constants for the cut, from the skeleton's material
                let rug = shape.ruggedness;
                let vd = shape.valley_depth;
                let k_all = CUT_K * (0.6 + 0.8 * vd);
                let mut kc = vec![0f32; n];
                let mut rock = vec![0u8; n];
                let mut uplift = vec![0f32; n];
                for i in 0..n {
                    let m = material_of(&self.fs[i], h[i], slope_at(&h, nx, ny, step, i));
                    kc[i] = (k_all as f32) * HARDNESS[m as usize] * (0.4 + 1.6 * self.fs[i].erosion) * (0.2 + 5.5 * (2.0 * self.fs[i].belt).min(1.0));
                    rock[i] = (m == 2) as u8;
                    uplift[i] = self.fs[i].belt * (UPLIFT_M * 2.0 * shape.mountain_height) as f32;
                }
                self.creep = (CREEP_BASE + CREEP_ROUGH * (1.0 - rug)) as f32 / self.cell_km2;
                self.h = h;
                self.kc = kc;
                self.rock = rock;
                self.uplift = uplift;
                self.phase = if self.rounds > 0 { Phase::Route } else { Phase::FinalRoute };
                cost = COST_PREP;
            }
            Phase::Route => {
                let rt = &mut self.rt;
                route(&self.h, nx, ny, rt);
                let h: &mut [f32] = &mut self.h;
                let area: &mut [f32] = &mut self.area;
                let (order, recv, filled): (&[u32], &[u32], &[f32]) = (&rt.order, &rt.recv, &rt.filled);
                // drainage area, upstream cells first
                for i in 0..n {
                    area[i] = if h[i] > 0.0 { cell_km2 } else { 0.0 };
                }
                for k in (0..order.len()).rev() {
                    let i = order[k] as usize;
                    let r = recv[i];
                    if r != NONE && h[r as usize] > 0.0 {
                        area[r as usize] += area[i];
                    }
                }
                // lakes silt up: pits slowly fill toward their spill level (deep ones stay lakes longer).
                // Each cell on its own, so row by row over the cells in `order`.
                let member: &[u8] = &rt.member;
                for i in 0..n {
                    if member[i] != 0 {
                        let d = filled[i] - h[i];
                        if d > 2.0 {
                            h[i] += LAKE_SILT * (d - 2.0);
                        }
                    }
                }
                self.phase = Phase::Cut;
                cost = COST_ROUTE;
            }
            Phase::Cut => {
                let h: &mut [f32] = &mut self.h;
                let cuts: &mut [f32] = &mut self.cuts;
                let (area, kc): (&[f32], &[f32]) = (&self.area, &self.kc);
                let (order, recv): (&[u32], &[u32]) = (&self.rt.order, &self.rt.recv);
                // cut, downstream cells first so the receiver is already lowered
                for c in cuts.iter_mut() {
                    *c = 0.0;
                }
                for k in 0..order.len() {
                    let i = order[k] as usize;
                    let r = recv[i];
                    if r == NONE {
                        continue;
                    }
                    let r = r as usize;
                    let hr = if h[r] <= 0.0 { 1.0 } else { h[r] };
                    if h[i] <= hr {
                        continue;
                    }
                    let slope = (h[i] - hr) / dist_to(nx, i, r) / step as f32;
                    let c = (kc[i] * area[i].sqrt() * slope).min(h[i] - hr);
                    h[i] -= c;
                    cuts[i] = c;
                }
                // deposit, upstream cells first: flat reaches, river mouths and the shelf take part of the load
                for k in (0..order.len()).rev() {
                    let i = order[k] as usize;
                    let r = recv[i];
                    let mut q = cuts[i];
                    let hr = if r == NONE { h[i] } else if h[r as usize] <= 0.0 { 1.0 } else { h[r as usize] };
                    let slope = (h[i] - hr).max(0.0) / dist_to(nx, i, if r == NONE { i } else { r as usize }) / step as f32;
                    if q > 0.0 && slope < DEPOSIT_SLOPE {
                        let d = (DEPOSIT_SHARE * q).min(DEPOSIT_CAP_M);
                        h[i] += d;
                        q -= d;
                    }
                    if r != NONE {
                        let r = r as usize;
                        if h[r] > 0.0 {
                            cuts[r] += q;
                        } else if h[r] > -250.0 && q > 0.0 {
                            h[r] = (h[r] + (0.4 * q).min(3.0)).min(-0.5); // builds the shelf out; never turns sea into land (that made grid-aligned lumps)
                        }
                    }
                }
                self.phase = Phase::Creep;
                cost = COST_CUT;
            }
            Phase::Creep => {
                let h: &mut [f32] = &mut self.h;
                let h2: &mut [f32] = &mut self.cuts;
                let (rock, uplift, creep): (&[u8], &[f32], f32) = (&self.rock, &self.uplift, self.creep);
                // creep: soft diffusion over land, weaker on rock. Each cell reads only `h` and writes
                // only its own `h2`, so it goes row by row over the cells in `order` (the same values
                // as in flood order), with no bounds checks inside the grid.
                let member: &[u8] = &self.rt.member;
                h2.copy_from_slice(h);
                const DXY: [(i64, i64, f32); 8] = [(-1, -1, 0.7), (0, -1, 1.0), (1, -1, 0.7), (-1, 0, 1.0), (1, 0, 1.0), (-1, 1, 0.7), (0, 1, 1.0), (1, 1, 0.7)];
                for y in 0..ny {
                    for x in 0..nx {
                        let i = y * nx + x;
                        if member[i] == 0 {
                            continue;
                        }
                        let (mut sum, mut wsum) = (0.0f32, 0.0f32);
                        if x > 0 && y > 0 && x + 1 < nx && y + 1 < ny {
                            let rows = [&h[i - nx - 1..i - nx + 2], &h[i - 1..i + 2], &h[i + nx - 1..i + nx + 2]];
                            for &(dx, dy, w) in DXY.iter() {
                                
                                let v = rows[(dy + 1) as usize][(dx + 1) as usize];
                                if v > 0.0 {
                                    sum += w * v;
                                    wsum += w;
                                }
                            }
                        } else {
                            for &(dx, dy, w) in DXY.iter() {
                                let (xx, yy) = (x as i64 + dx, y as i64 + dy);
                                if xx < 0 || yy < 0 || xx as usize >= nx || yy as usize >= ny {
                                    continue;
                                }
                                let v = h[yy as usize * nx + xx as usize];
                                if v > 0.0 {
                                    sum += w * v;
                                    wsum += w;
                                }
                            }
                        }
                        if wsum > 0.0 {
                            h2[i] = h[i] + creep * (1.0 - 0.6 * rock[i] as f32) * (sum / wsum - h[i]);
                        }
                    }
                }
                // uplift in the belts
                for i in 0..n {
                    h[i] = if h2[i] > 0.0 { h2[i] + uplift[i] } else { h2[i] };
                }
                self.round += 1;
                self.phase = if self.round < self.rounds { Phase::Route } else { Phase::FinalRoute };
                cost = COST_CREEP;
            }
            Phase::FinalRoute => {
                // final routing: drainage and lakes
                route(&self.h, nx, ny, &mut self.rt);
                let h: &[f32] = &self.h;
                let area: &mut [f32] = &mut self.area;
                let (order, recv, filled): (&[u32], &[u32], &[f32]) = (&self.rt.order, &self.rt.recv, &self.rt.filled);
                for i in 0..n {
                    area[i] = if h[i] > 0.0 { cell_km2 } else { 0.0 };
                }
                for k in (0..order.len()).rev() {
                    let i = order[k] as usize;
                    let r = recv[i];
                    if r != NONE && h[r as usize] > 0.0 {
                        area[r as usize] += area[i];
                    }
                }
                self.lake = (0..n).map(|i| if h[i] > 0.0 { (filled[i] - h[i]).max(0.0) } else { 0.0 }).collect();
                self.phase = Phase::Material;
                cost = COST_FINAL_ROUTE;
            }
            Phase::Material => {
                // material from the worn land; rivers lay clay on their flat floors
                let mut mat = vec![0u8; n];
                for i in 0..n {
                    let sl = slope_at(&self.h, nx, ny, step, i);
                    let mut m = material_of(&self.fs[i], self.h[i], sl);
                    if self.h[i] > 0.0 && m != 2 && self.area[i] > RIVER_KM2 && sl < 0.02 {
                        m = 3;
                    }
                    mat[i] = m;
                }
                self.mat = mat;
                self.result = Some(Terrain {
                    nx,
                    ny,
                    h: std::mem::take(&mut self.h),
                    mat: std::mem::take(&mut self.mat),
                    area: std::mem::take(&mut self.area),
                    recv: std::mem::take(&mut self.rt.recv),
                    lake: std::mem::take(&mut self.lake),
                    rounds: self.rounds,
                });
                self.fs = Vec::new();
                self.phase = Phase::Done;
                cost = COST_MATERIAL;
            }
            Phase::Done => return 0.0,
        }
        self.done_cost += cost;
        cost
    }
}

fn ny_cost(ny: usize) -> f32 {
    ny as f32 * COST_ROW
}


/// The built world: height, material and drainage on the reference grid, sampled smoothly.
pub struct Terrain {
    nx: usize,
    ny: usize,
    h: Vec<f32>,
    mat: Vec<u8>,
    area: Vec<f32>,
    recv: Vec<u32>,
    lake: Vec<f32>,
    /// Rounds of running water that were applied.
    pub rounds: u32,
}

impl Terrain {
    /// Build the world for a seed and shape: noise skeleton on the 1024x640 grid, then running water.
    /// This runs the same staged builder the browser steps through, to the end in one call (the
    /// skeleton in parallel by rows; the result does not depend on the thread count or the pieces).
    pub fn build(seed: u64, shape: &Shape) -> Terrain {
        let mut b = TerrainBuild::new(seed, shape);
        b.rows_per_piece = GRID_NY;
        b.step(f32::INFINITY);
        b.take().expect("finished build")
    }


    /// Metres relative to sea level (negative under the sea) at a world position: bicubic (Catmull-Rom)
    /// through the reference grid, so any resolution sees the same land.
    pub fn height_m(&self, x_m: f64, y_m: f64) -> f32 {
        let step = WORLD_W_M / self.nx as f64;
        let gx = x_m / step - 0.5;
        let gy = y_m / (WORLD_H_M / self.ny as f64) - 0.5;
        let (fx, fy) = (gx.floor(), gy.floor());
        let (tx, ty) = ((gx - fx) as f32, (gy - fy) as f32);
        let (ix, iy) = (fx as i64, fy as i64);
        let at = |x: i64, y: i64| self.h[(y.clamp(0, self.ny as i64 - 1) as usize) * self.nx + x.clamp(0, self.nx as i64 - 1) as usize];
        let cr = |t: f32, p: [f32; 4]| 0.5 * (2.0 * p[1] + (-p[0] + p[2]) * t + (2.0 * p[0] - 5.0 * p[1] + 4.0 * p[2] - p[3]) * t * t + (-p[0] + 3.0 * p[1] - 3.0 * p[2] + p[3]) * t * t * t);
        let mut col = [0f32; 4];
        for (k, c) in col.iter_mut().enumerate() {
            let yy = iy - 1 + k as i64;
            *c = cr(tx, [at(ix - 1, yy), at(ix, yy), at(ix + 1, yy), at(ix + 2, yy)]);
        }
        cr(ty, col)
    }

    /// 0 soil, 1 sand, 2 rock, 3 clay, of the grid cell containing the position.
    pub fn material_at(&self, x_m: f64, y_m: f64) -> u8 {
        let ix = ((x_m / (WORLD_W_M / self.nx as f64)) as usize).min(self.nx - 1);
        let iy = ((y_m / (WORLD_H_M / self.ny as f64)) as usize).min(self.ny - 1);
        self.mat[iy * self.nx + ix]
    }

    /// A fingerprint of every grid array (height, material, drainage area, downstream, lake), to show
    /// two ways of building the land agree bit for bit.
    pub fn fingerprint(&self) -> u64 {
        let mut hs: u64 = 0xcbf29ce484222325;
        let mut eat = |b: u64| {
            hs ^= b;
            hs = hs.wrapping_mul(0x100000001b3);
        };
        for v in &self.h { eat(v.to_bits() as u64); }
        for v in &self.mat { eat(*v as u64); }
        for v in &self.area { eat(v.to_bits() as u64); }
        for v in &self.recv { eat(*v as u64); }
        for v in &self.lake { eat(v.to_bits() as u64); }
        eat(self.rounds as u64);
        hs
    }
    /// Grid size (1024 x 640).
    pub fn dims(&self) -> (usize, usize) {
        (self.nx, self.ny)
    }
    /// Height of a grid cell (m).
    pub fn cell_height_m(&self, ix: usize, iy: usize) -> f32 {
        self.h[iy * self.nx + ix]
    }
    /// Upstream area draining through a cell, itself included (km2).
    pub fn drainage_km2(&self, ix: usize, iy: usize) -> f32 {
        self.area[iy * self.nx + ix]
    }
    /// The cell water flows to next (a sea cell at a river mouth); None at the border.
    pub fn downstream(&self, ix: usize, iy: usize) -> Option<(usize, usize)> {
        let r = self.recv[iy * self.nx + ix];
        if r == NONE { None } else { Some((r as usize % self.nx, r as usize / self.nx)) }
    }
    /// River hint: a land cell draining more than RIVER_KM2.
    pub fn is_river(&self, ix: usize, iy: usize) -> bool {
        let i = iy * self.nx + ix;
        self.h[i] > 0.0 && self.area[i] > RIVER_KM2
    }
    /// Lake hint: depth (m) the cell sits below the level water would fill its pit to, if deeper than LAKE_DEPTH_M.
    pub fn lake_depth_m(&self, ix: usize, iy: usize) -> f32 {
        let d = self.lake[iy * self.nx + ix];
        if d > LAKE_DEPTH_M { d } else { 0.0 }
    }
}

/// Drop land patches under 150 km2 that touch the outer 15% of the world (no fringe specks).
fn drop_small_land(h: &mut [f32], nx: usize, ny: usize, cell_km2: f32) {
    let n = nx * ny;
    let mut seen = vec![false; n];
    let mut stack: Vec<usize> = Vec::new();
    let mut cells: Vec<usize> = Vec::new();
    for s0 in 0..n {
        if h[s0] <= 0.0 || seen[s0] {
            continue;
        }
        seen[s0] = true;
        stack.push(s0);
        cells.clear();
        let mut outer = false;
        while let Some(i) = stack.pop() {
            cells.push(i);
            let (x, y) = (i % nx, i / nx);
            let (fx, fy) = (x as f64 / nx as f64, y as f64 / ny as f64);
            if fx < 0.15 || fx > 0.85 || fy < 0.15 || fy > 0.85 {
                outer = true;
            }
            let mut nb = [usize::MAX; 4];
            if x > 0 { nb[0] = i - 1; }
            if x + 1 < nx { nb[1] = i + 1; }
            if y > 0 { nb[2] = i - nx; }
            if y + 1 < ny { nb[3] = i + nx; }
            for j in nb {
                if j != usize::MAX && h[j] > 0.0 && !seen[j] {
                    seen[j] = true;
                    stack.push(j);
                }
            }
        }
        if outer && (cells.len() as f32 * cell_km2) < 150.0 {
            for &i in &cells {
                h[i] = -20.0;
            }
        }
    }
}
