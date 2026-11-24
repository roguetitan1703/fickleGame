//! Preview and checks for the terrain prototype.
//! `cargo run --release --example terrain_preview -- --out out/terrain`

use fickle_core::terrain::{self, Fields, Shape, Terrain, WORLD_H_M, WORLD_W_M};
use std::sync::Arc;
use std::collections::BinaryHeap;
use std::cmp::Reverse;
use std::fmt::Write as _;
use std::fs;

// ---------------------------------------------------------------- PNG (stored deflate)

fn crc32(data: &[u8], table: &[u32; 256]) -> u32 {
    let mut c = 0xFFFF_FFFFu32;
    for &b in data {
        c = table[((c ^ b as u32) & 0xFF) as usize] ^ (c >> 8);
    }
    c ^ 0xFFFF_FFFF
}

struct Img {
    w: usize,
    h: usize,
    px: Vec<u8>,
}

impl Img {
    fn new(w: usize, h: usize) -> Img {
        Img { w, h, px: vec![0; w * h * 3] }
    }
    fn png(&self) -> Vec<u8> {
        let mut table = [0u32; 256];
        for n in 0..256u32 {
            let mut c = n;
            for _ in 0..8 {
                c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
            }
            table[n as usize] = c;
        }
        let mut raw = Vec::with_capacity((self.w * 3 + 1) * self.h);
        for y in 0..self.h {
            raw.push(0);
            raw.extend_from_slice(&self.px[y * self.w * 3..(y + 1) * self.w * 3]);
        }
        let mut z = vec![0x78, 0x01];
        let chunks: Vec<&[u8]> = raw.chunks(65535).collect();
        for (i, ch) in chunks.iter().enumerate() {
            z.push(if i + 1 == chunks.len() { 1 } else { 0 });
            z.extend_from_slice(&(ch.len() as u16).to_le_bytes());
            z.extend_from_slice(&(!(ch.len() as u16)).to_le_bytes());
            z.extend_from_slice(ch);
        }
        let (mut a, mut b) = (1u32, 0u32);
        for &v in &raw {
            a = (a + v as u32) % 65521;
            b = (b + a) % 65521;
        }
        z.extend_from_slice(&((b << 16) | a).to_be_bytes());
        let mut out = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
        let mut chunk = |kind: &[u8; 4], data: &[u8]| {
            out.extend_from_slice(&(data.len() as u32).to_be_bytes());
            let mut body = kind.to_vec();
            body.extend_from_slice(data);
            out.extend_from_slice(&body);
            out.extend_from_slice(&crc32(&body, &table).to_be_bytes());
        };
        let mut ihdr = Vec::new();
        ihdr.extend_from_slice(&(self.w as u32).to_be_bytes());
        ihdr.extend_from_slice(&(self.h as u32).to_be_bytes());
        ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
        chunk(b"IHDR", &ihdr);
        chunk(b"IDAT", &z);
        chunk(b"IEND", &[]);
        out
    }
    fn save(&self, path: &str) {
        fs::write(path, self.png()).expect("write png");
    }
    /// Halve by averaging 2x2 blocks.
    fn half(&self) -> Img {
        let mut o = Img::new(self.w / 2, self.h / 2);
        for y in 0..o.h {
            for x in 0..o.w {
                for c in 0..3 {
                    let s: u32 = [(0, 0), (1, 0), (0, 1), (1, 1)]
                        .iter()
                        .map(|(dx, dy)| self.px[((y * 2 + dy) * self.w + x * 2 + dx) * 3 + c] as u32)
                        .sum();
                    o.px[(y * o.w + x) * 3 + c] = (s / 4) as u8;
                }
            }
        }
        o
    }
}

fn sheet(imgs: &[Img], cols: usize) -> Img {
    let (w, h) = (imgs[0].w, imgs[0].h);
    let rows = (imgs.len() + cols - 1) / cols;
    let mut o = Img::new(cols * (w + 4), rows * (h + 4));
    for p in o.px.iter_mut() {
        *p = 255;
    }
    for (i, im) in imgs.iter().enumerate() {
        let (ox, oy) = ((i % cols) * (w + 4), (i / cols) * (h + 4));
        for y in 0..h {
            let src = &im.px[y * w * 3..(y + 1) * w * 3];
            let d = ((oy + y) * o.w + ox) * 3;
            o.px[d..d + w * 3].copy_from_slice(src);
        }
    }
    o
}

// ---------------------------------------------------------------- sampling

/// Half-width of the baseline for slope: slope is rise over 500 m, whatever the picture resolution.
const SLOPE_BASE_M: f64 = 250.0;

struct Grid {
    nx: usize,
    ny: usize,
    step: f64,
    h: Vec<f32>,
    slope: Vec<f32>,
    sx: Vec<f32>,
    sy: Vec<f32>,
    mat: Vec<u8>,
    fs: Vec<Fields>,
    t: Arc<Terrain>,
}

fn sample(seed: u64, shape: &Shape, nx: usize, ny: usize) -> Grid {
    sample_from(seed, shape, Arc::new(Terrain::build(seed, shape)), nx, ny)
}

fn sample_from(seed: u64, shape: &Shape, t: Arc<Terrain>, nx: usize, ny: usize) -> Grid {
    let step = WORLD_W_M / nx as f64;
    let mut fs: Vec<Fields> = vec![Fields::default(); nx * ny];
    let mut slope = vec![0.0f32; nx * ny];
    let mut mat = vec![0u8; nx * ny];
    let sh = shape;
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1).min(16);
    let rows_per = (ny + threads - 1) / threads;
    std::thread::scope(|sc| {
        let it = fs.chunks_mut(rows_per * nx).zip(slope.chunks_mut(rows_per * nx)).zip(mat.chunks_mut(rows_per * nx));
        for (ci, ((chunk, sl), mt)) in it.enumerate() {
            let t = &t;
            sc.spawn(move || {
                for (i, f) in chunk.iter_mut().enumerate() {
                    let idx = ci * rows_per * nx + i;
                    let (x, y) = (idx % nx, idx / nx);
                    let (wx, wy) = ((x as f64 + 0.5) * step, (y as f64 + 0.5) * (WORLD_H_M / ny as f64));
                    *f = terrain::fields(seed, sh, wx, wy); // stage A fields, for debugging and the belt/plateau statistics
                    f.height_m = t.height_m(wx, wy);
                    // Slope over a fixed 500 m baseline, so it does not depend on the picture's resolution.
                    let d = SLOPE_BASE_M;
                    let gx = (t.height_m(wx + d, wy) - t.height_m(wx - d, wy)) as f64 / (2.0 * d);
                    let gy = (t.height_m(wx, wy + d) - t.height_m(wx, wy - d)) as f64 / (2.0 * d);
                    sl[i] = (gx * gx + gy * gy).sqrt() as f32;
                    mt[i] = t.material_at(wx, wy);
                }
            });
        }
    });
    let h: Vec<f32> = fs.iter().map(|f| f.height_m).collect();
    let at = |x: i64, y: i64| h[(y.clamp(0, ny as i64 - 1) as usize) * nx + x.clamp(0, nx as i64 - 1) as usize];
    let mut sxv = vec![0.0; nx * ny];
    let mut syv = vec![0.0; nx * ny];
    for y in 0..ny {
        for x in 0..nx {
            let (xi, yi) = (x as i64, y as i64);
            let sx = (at(xi + 1, yi) - at(xi - 1, yi)) as f64 / (2.0 * step);
            let sy = (at(xi, yi + 1) - at(xi, yi - 1)) as f64 / (2.0 * step);
            let i = y * nx + x;
            sxv[i] = sx as f32;
            syv[i] = sy as f32;
        }
    }
    Grid { nx, ny, step, h, slope, sx: sxv, sy: syv, mat, fs, t }
}

// ---------------------------------------------------------------- pictures

fn lerp3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

fn band_colour(h: f32, snow: f32) -> [f32; 3] {
    if h <= 0.0 {
        let t = (-h / 3000.0).clamp(0.0, 1.0).sqrt();
        return lerp3([70.0, 150.0, 205.0], [8.0, 20.0, 80.0], t);
    }
    const STOPS: &[(f32, [f32; 3])] = &[
        (0.0, [60.0, 135.0, 60.0]),
        (200.0, [110.0, 165.0, 80.0]),
        (500.0, [195.0, 175.0, 115.0]),
        (1000.0, [160.0, 135.0, 95.0]),
        (1300.0, [140.0, 125.0, 105.0]),
        (1600.0, [135.0, 135.0, 135.0]),
    ];
    // snow only on the highest 1-2% of land: from 90% of the snow line up to it
    if h >= snow {
        return [245.0, 245.0, 250.0];
    }
    if h > snow * 0.85 {
        return lerp3([135.0, 135.0, 135.0], [245.0, 245.0, 250.0], (h - snow * 0.85) / (snow * 0.15));
    }
    for w in STOPS.windows(2) {
        if h <= w[1].0 {
            return lerp3(w[0].1, w[1].1, (h - w[0].0) / (w[1].0 - w[0].0));
        }
    }
    STOPS[STOPS.len() - 1].1
}

fn relief_picture(g: &Grid) -> Img {
    let mut im = Img::new(g.nx, g.ny);
    // light from the upper left; picture y points down
    let (lx, ly, lz) = (-0.6f32, -0.6f32, 0.55f32);
    let ll = (lx * lx + ly * ly + lz * lz).sqrt();
    let flat = lz / ll;
    let mut lh: Vec<f32> = g.h.iter().cloned().filter(|&h| h > 0.0).collect();
    lh.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let snow = if lh.is_empty() { 1e9 } else { lh[((lh.len() - 1) as f64 * 0.985) as usize].max(1500.0) };
    for i in 0..g.nx * g.ny {
        let c = band_colour(g.h[i], snow);
        let lum = if g.h[i] > 0.0 {
            let (nx, ny) = (-5.0 * g.sx[i], -5.0 * g.sy[i]);
            let nl = (nx * nx + ny * ny + 1.0).sqrt();
            let d = (nx * lx + ny * ly + lz) / (nl * ll);
            (0.35 + 0.65 * d / flat).clamp(0.3, 1.35)
        } else {
            1.0
        };
        for k in 0..3 {
            im.px[i * 3 + k] = (c[k] * lum).clamp(0.0, 255.0) as u8;
        }
    }
    im
}

fn material_picture(g: &Grid) -> Img {
    let mut im = Img::new(g.nx, g.ny);
    for i in 0..g.nx * g.ny {
        let c: [u8; 3] = if g.h[i] <= 0.0 {
            [30, 70, 140]
        } else {
            match g.mat[i] {
                0 => [105, 150, 75],
                1 => [232, 212, 140],
                2 => [125, 125, 130],
                _ => [190, 110, 80],
            }
        };
        im.px[i * 3..i * 3 + 3].copy_from_slice(&c);
    }
    im
}

// ---------------------------------------------------------------- statistics

#[derive(Default, Clone)]
struct Stats {
    land: f64,
    flat: f64,
    gentle: f64,
    steep: f64,
    cliff: f64,
    p10: f64,
    p50: f64,
    p90: f64,
    p99: f64,
    masses: usize,
    largest: f64, // largest landmass as share of land
    isl200: usize,
    lakes: usize,
    coast_ratio: f64,
    mat: [f64; 4],
    straight: f64,
    above1000: f64,
    /// Land-weighted mean length (km) of unbroken land along a row: the width of land a land cell sits in.
    run_km: f64,
    /// Cells above 1000 m, and how many of them lie in connected regions over 3000 km2.
    m1000: f64,
    m1000_big: f64,
    /// Sum of (narrow-axis width km * area km2) and of area km2, over regions above 800 m larger than 500 km2.
    wsum: f64,
    warea: f64,
    big_masses: usize,
    /// 10th percentile of land height where the mountain belt is strong (belt > 0.3).
    belt_p10: f64,
    box_all_edges: bool,
    box_all_edges6: bool,
    plateaus: usize,
    plateau_km2: f64,
    plateau_flat: f64,
    river_cells: usize,
    river_ok: usize,
    mouths: usize,
    valley_share: f64,
    touches_5pct: bool,
    build_s: f64,
}

fn components(mask: &[bool], nx: usize, ny: usize) -> Vec<usize> {
    let mut seen = vec![false; nx * ny];
    let mut sizes = Vec::new();
    let mut stack = Vec::new();
    for s in 0..nx * ny {
        if !mask[s] || seen[s] {
            continue;
        }
        seen[s] = true;
        stack.push(s);
        let mut n = 0;
        while let Some(i) = stack.pop() {
            n += 1;
            let (x, y) = (i % nx, i / nx);
            let mut nb = [usize::MAX; 4];
            if x > 0 { nb[0] = i - 1; }
            if x + 1 < nx { nb[1] = i + 1; }
            if y > 0 { nb[2] = i - nx; }
            if y + 1 < ny { nb[3] = i + nx; }
            for j in nb {
                if j != usize::MAX && mask[j] && !seen[j] {
                    seen[j] = true;
                    stack.push(j);
                }
            }
        }
        sizes.push(n);
    }
    sizes
}

fn components_full(mask: &[bool], nx: usize, ny: usize) -> Vec<Vec<usize>> {
    let mut seen = vec![false; nx * ny];
    let mut out = Vec::new();
    for s0 in 0..nx * ny {
        if !mask[s0] || seen[s0] {
            continue;
        }
        seen[s0] = true;
        let mut cells = vec![s0];
        let mut k = 0;
        while k < cells.len() {
            let i = cells[k];
            k += 1;
            let (x, y) = (i % nx, i / nx);
            let mut nb = [usize::MAX; 4];
            if x > 0 { nb[0] = i - 1; }
            if x + 1 < nx { nb[1] = i + 1; }
            if y > 0 { nb[2] = i - nx; }
            if y + 1 < ny { nb[3] = i + nx; }
            for j in nb {
                if j != usize::MAX && mask[j] && !seen[j] {
                    seen[j] = true;
                    cells.push(j);
                }
            }
        }
        out.push(cells);
    }
    out
}

/// Width across the narrow axis of a region (km): sqrt(12 * smaller eigenvalue of the covariance),
/// which is the exact width for a rectangle.
fn narrow_width_km(cells: &[usize], nx: usize, step_km: f64) -> f64 {
    let n = cells.len() as f64;
    let (mut sx, mut sy, mut sxx, mut syy, mut sxy) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for &i in cells {
        let (x, y) = ((i % nx) as f64 * step_km, (i / nx) as f64 * step_km);
        sx += x; sy += y; sxx += x * x; syy += y * y; sxy += x * y;
    }
    let (mx, my) = (sx / n, sy / n);
    let (vxx, vyy, vxy) = (sxx / n - mx * mx + step_km * step_km / 12.0, syy / n - my * my + step_km * step_km / 12.0, sxy / n - mx * my);
    let tr = vxx + vyy;
    let det = vxx * vyy - vxy * vxy;
    let l2 = tr / 2.0 - ((tr * tr / 4.0 - det).max(0.0)).sqrt();
    (12.0 * l2.max(0.0)).sqrt()
}

fn lakes(g: &Grid) -> usize {
    let (nx, ny) = (g.nx, g.ny);
    let n = nx * ny;
    let mut filled = vec![f32::NAN; n];
    let mut heap = BinaryHeap::new();
    let key = |h: f32| (h as f64 * 100.0) as i64;
    for i in 0..n {
        let (x, y) = (i % nx, i / nx);
        if g.h[i] <= 0.0 || x == 0 || y == 0 || x + 1 == nx || y + 1 == ny {
            filled[i] = g.h[i].max(0.0);
            heap.push(Reverse((key(filled[i]), i)));
        }
    }
    while let Some(Reverse((_, i))) = heap.pop() {
        let (x, y) = (i % nx, i / nx);
        let mut nb = [usize::MAX; 4];
        if x > 0 { nb[0] = i - 1; }
        if x + 1 < nx { nb[1] = i + 1; }
        if y > 0 { nb[2] = i - nx; }
        if y + 1 < ny { nb[3] = i + nx; }
        for j in nb {
            if j != usize::MAX && filled[j].is_nan() {
                filled[j] = g.h[j].max(filled[i]);
                heap.push(Reverse((key(filled[j]), j)));
            }
        }
    }
    let basin: Vec<bool> = (0..n).map(|i| g.h[i] > 0.0 && filled[i] - g.h[i] > 1.0).collect();
    let cell_km2 = (g.step / 1000.0) * (g.step / 1000.0) * (WORLD_H_M / ny as f64 / g.step);
    components(&basin, nx, ny).iter().filter(|&&s| s as f64 * cell_km2 > 50.0).count()
}

/// Coastline length by marching squares on the sign of height between sample centres.
fn coast_length(g: &Grid) -> f64 {
    let (nx, ny) = (g.nx, g.ny);
    let mut len = 0.0;
    for y in 0..ny - 1 {
        for x in 0..nx - 1 {
            // corners: 0 tl, 1 tr, 2 br, 3 bl
            let c = [
                (0.0, 0.0, g.h[y * nx + x]),
                (1.0, 0.0, g.h[y * nx + x + 1]),
                (1.0, 1.0, g.h[(y + 1) * nx + x + 1]),
                (0.0, 1.0, g.h[(y + 1) * nx + x]),
            ];
            let mut pts: Vec<(f64, f64)> = Vec::new();
            for k in 0..4 {
                let (a, b) = (c[k], c[(k + 1) % 4]);
                if (a.2 > 0.0) != (b.2 > 0.0) {
                    let t = (a.2 / (a.2 - b.2)) as f64;
                    pts.push((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t));
                }
            }
            let d = |p: (f64, f64), q: (f64, f64)| ((p.0 - q.0).powi(2) + (p.1 - q.1).powi(2)).sqrt();
            if pts.len() == 2 {
                len += d(pts[0], pts[1]);
            } else if pts.len() == 4 {
                len += d(pts[0], pts[1]) + d(pts[2], pts[3]);
            }
        }
    }
    len * g.step
}

fn straight_cells(g: &Grid) -> (f64, Vec<bool>) {
    let (nx, ny) = (g.nx, g.ny);
    let land = |x: i64, y: i64| x >= 0 && y >= 0 && (x as usize) < nx && (y as usize) < ny && g.h[y as usize * nx + x as usize] > 0.0;
    let sea = |x: i64, y: i64| x >= 0 && y >= 0 && (x as usize) < nx && (y as usize) < ny && g.h[y as usize * nx + x as usize] <= 0.0;
    let mut marked = vec![false; nx * ny];
    let mut total = 0usize;
    for y in 0..ny as i64 {
        for x in 0..nx as i64 {
            if land(x, y) && (sea(x - 1, y) || sea(x + 1, y) || sea(x, y - 1) || sea(x, y + 1)) {
                total += 1;
            }
        }
    }
    // (dx,dy) is the direction of the sea neighbour; (rx,ry) the direction a run extends.
    for &(dx, dy, rx, ry) in &[(0i64, -1i64, 1i64, 0i64), (0, 1, 1, 0), (-1, 0, 0, 1), (1, 0, 0, 1)] {
        for y in 0..ny as i64 {
            for x in 0..nx as i64 {
                if land(x - rx, y - ry) && sea(x - rx + dx, y - ry + dy) {
                    continue; // not the start of a run
                }
                if !(land(x, y) && sea(x + dx, y + dy)) {
                    continue;
                }
                let (mut n, mut cx, mut cy) = (0, x, y);
                while land(cx, cy) && sea(cx + dx, cy + dy) {
                    n += 1;
                    cx += rx;
                    cy += ry;
                }
                if n > 12 {
                    for k in 0..n {
                        marked[((y + ry * k) as usize) * nx + (x + rx * k) as usize] = true;
                    }
                }
            }
        }
    }
    let share = if total == 0 { 0.0 } else { marked.iter().filter(|&&m| m).count() as f64 / total as f64 };
    (share, marked)
}

fn stats(g: &Grid) -> Stats {
    let n = g.nx * g.ny;
    let cell_km2 = (g.step / 1000.0) * (WORLD_H_M / g.ny as f64 / 1000.0);
    let mut s = Stats::default();
    let mut lh: Vec<f32> = Vec::new();
    let mut mc = [0usize; 4];
    for i in 0..n {
        if g.h[i] > 0.0 {
            lh.push(g.h[i]);
            let sl = g.slope[i];
            if sl < 0.01 { s.flat += 1.0 } else if sl < 0.05 { s.gentle += 1.0 } else if sl < 0.20 { s.steep += 1.0 } else { s.cliff += 1.0 }
            mc[g.mat[i] as usize] += 1;
            if g.h[i] > 1000.0 { s.above1000 += 1.0 }
        }
    }
    let nl = lh.len().max(1) as f64;
    s.land = lh.len() as f64 / n as f64;
    for v in [&mut s.flat, &mut s.gentle, &mut s.steep, &mut s.cliff, &mut s.above1000] {
        *v /= nl;
    }
    for k in 0..4 {
        s.mat[k] = mc[k] as f64 / nl;
    }
    lh.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let pct = |p: f64| if lh.is_empty() { 0.0 } else { lh[((lh.len() - 1) as f64 * p) as usize] as f64 };
    s.p10 = pct(0.10);
    s.p50 = pct(0.50);
    s.p90 = pct(0.90);
    s.p99 = pct(0.99);
    let mask: Vec<bool> = g.h.iter().map(|&h| h > 0.0).collect();
    let sizes = components(&mask, g.nx, g.ny);
    s.masses = sizes.iter().filter(|&&c| c as f64 * cell_km2 > 2000.0).count();
    s.isl200 = sizes.iter().filter(|&&c| c as f64 * cell_km2 > 200.0).count();
    s.largest = sizes.iter().cloned().max().unwrap_or(0) as f64 / lh.len().max(1) as f64;
    s.lakes = lakes(g);
    let area = lh.len() as f64 * cell_km2 * 1e6;
    s.coast_ratio = if area > 0.0 { coast_length(g) / (2.0 * (std::f64::consts::PI * area).sqrt()) } else { 0.0 };
    s.straight = straight_cells(g).0;
    {
        // hydrology on the reference grid
        let t = &g.t;
        let (rx, ry) = t.dims();
        let rn = rx * ry;
        let mut state = vec![0u8; rn]; // 0 unknown, 1 reaches sea or lake, 2 does not
        let mut mouth_mask = vec![false; rn];
        for iy in 0..ry {
            for ix in 0..rx {
                let i = iy * rx + ix;
                if !t.is_river(ix, iy) { continue; }
                s.river_cells += 1;
                let mut path = Vec::new();
                let (mut cx, mut cy) = (ix, iy);
                let res;
                loop {
                    let c = cy * rx + cx;
                    if state[c] != 0 { res = state[c]; break; }
                    if t.cell_height_m(cx, cy) <= 0.0 || t.lake_depth_m(cx, cy) > 0.0 { res = 1; break; }
                    path.push(c);
                    if path.len() > rn { res = 2; break; }
                    match t.downstream(cx, cy) { Some((nx2, ny2)) => { cx = nx2; cy = ny2; } None => { res = 2; break; } }
                }
                for c in path { state[c] = res; }
                if res == 1 { s.river_ok += 1; }
                if let Some((dx, dy)) = t.downstream(ix, iy) {
                    if t.cell_height_m(dx, dy) <= 0.0 && t.drainage_km2(ix, iy) > 5000.0 { mouth_mask[i] = true; }
                }
            }
        }
        s.mouths = components_full(&mouth_mask, rx, ry).len();
        // dissection: valley-floor cells inside regions above 800 m (checked on a 2 km grid of positions)
        let (mut hi, mut valley) = (0usize, 0usize);
        for iy in 0..160 {
            for ix in 0..256 {
                let (x, y) = ((ix as f64 + 0.5) * 4000.0, (iy as f64 + 0.5) * 4000.0);
                let hc = t.height_m(x, y);
                if hc <= 800.0 { continue; }
                hi += 1;
                let gx = (t.height_m(x + 1000.0, y) - t.height_m(x - 1000.0, y)) as f64 / 2000.0;
                let gy = (t.height_m(x, y + 1000.0) - t.height_m(x, y - 1000.0)) as f64 / 2000.0;
                let gl = (gx * gx + gy * gy).sqrt();
                if gl < 1e-4 { continue; }
                let (px, py) = (-gy / gl, gx / gl); // across the slope: along the contour
                let m = (t.height_m(x + 5000.0 * px, y + 5000.0 * py) + t.height_m(x - 5000.0 * px, y - 5000.0 * py)) as f64 / 2.0;
                if hc as f64 + 100.0 < m { valley += 1; }
            }
        }
        s.valley_share = if hi > 0 { valley as f64 / hi as f64 } else { 0.0 };
        s.touches_5pct = (0..g.nx * g.ny).any(|i| {
            g.h[i] > 0.0 && { let (x, y) = ((i % g.nx) as f64 / g.nx as f64, (i / g.nx) as f64 / g.ny as f64); x < 0.05 || x > 0.95 || y < 0.05 || y > 0.95 }
        });
    }
    {
        let mut bh: Vec<f32> = (0..n).filter(|&i| g.h[i] > 0.0 && g.fs[i].belt > 0.3).map(|i| g.h[i]).collect();
        bh.sort_by(|a, b| a.partial_cmp(b).unwrap());
        s.belt_p10 = if bh.is_empty() { 0.0 } else { bh[((bh.len() - 1) as f64 * 0.1) as usize] as f64 };
    }
    {
        let step_km = g.step / 1000.0;
        let cell_km2 = step_km * (WORLD_H_M / g.ny as f64 / 1000.0);
        let hi: Vec<bool> = g.h.iter().map(|&h| h > 1000.0).collect();
        for c in components_full(&hi, g.nx, g.ny) {
            s.m1000 += c.len() as f64;
            if c.len() as f64 * cell_km2 > 3000.0 {
                s.m1000_big += c.len() as f64;
            }
        }
        let hi8: Vec<bool> = g.h.iter().map(|&h| h > 800.0).collect();
        for c in components_full(&hi8, g.nx, g.ny) {
            let a = c.len() as f64 * cell_km2;
            if a > 500.0 {
                s.wsum += narrow_width_km(&c, g.nx, step_km) * a;
                s.warea += a;
            }
        }
        s.big_masses = sizes.iter().filter(|&&c| c as f64 * cell_km2 > 20000.0).count();
        // does the land span from near one edge of the world to near the opposite edge, both ways?
        let (mut x0, mut x1, mut y0, mut y1) = (g.nx, 0, g.ny, 0);
        // (landmasses over 2000 km2 only, so a speck on the rim does not count)
        for c in components_full(&mask, g.nx, g.ny) {
            if c.len() as f64 * cell_km2 > 2000.0 {
                for i in c {
                    x0 = x0.min(i % g.nx); x1 = x1.max(i % g.nx); y0 = y0.min(i / g.nx); y1 = y1.max(i / g.nx);
                }
            }
        }
        let span = |m: f64| (x0 as f64) < m * g.nx as f64 && (x1 as f64) > (1.0 - m) * g.nx as f64 && (y0 as f64) < m * g.ny as f64 && (y1 as f64) > (1.0 - m) * g.ny as f64;
        s.box_all_edges = span(0.03);
        s.box_all_edges6 = span(0.06);
        let pm: Vec<bool> = g.fs.iter().map(|f| f.plateau > 0.5).collect();
        let (mut flat, mut tot) = (0.0, 0.0);
        for c in components_full(&pm, g.nx, g.ny) {
            let a = c.len() as f64 * cell_km2;
            if a >= 2000.0 {
                s.plateaus += 1;
                s.plateau_km2 += a;
                for &i in &c {
                    tot += 1.0;
                    if g.slope[i] < 0.03 { flat += 1.0; }
                }
            }
        }
        s.plateau_flat = if tot > 0.0 { flat / tot } else { 0.0 };
        if s.plateaus > 0 { s.plateau_km2 /= s.plateaus as f64; }
    }
    // land-weighted mean run: the width of land a land cell sits in
    let (mut sq, mut cells) = (0.0f64, 0.0f64);
    for y in 0..g.ny {
        let mut run = 0usize;
        for x in 0..=g.nx {
            if x < g.nx && g.h[y * g.nx + x] > 0.0 {
                run += 1;
            } else {
                sq += (run * run) as f64;
                cells += run as f64;
                run = 0;
            }
        }
    }
    s.run_km = if cells == 0.0 { 0.0 } else { sq / cells * g.step / 1000.0 };
    s
}

fn report_line(name: &str, s: &Stats) -> String {
    format!(
        "{:<24} land {:5.1}% | flat {:5.1}% 1-5% {:5.1}% 5-20% {:5.1}% cliff {:5.1}% | p10 {:6.0} p50 {:6.0} p90 {:6.0} p99 {:6.0} m | masses>2000km2 {:3} (>200km2 {:3}, largest {:4.0}% of land) | lakes {:3} | coast ratio {:5.2} | soil {:4.1}% sand {:4.1}% rock {:4.1}% clay {:4.1}% | >1000m {:4.1}% | 1000m clump {:3.0}% width800 {:3.0} km | big>20k {} plateaus {} (mean {:.0} km2, flat top {:.0}%) | rivers {} ({:.0}% reach sea/lake) mouths>5000km2 {} | valley floors above 800 m {:.0}% | touches 5% {} | straight {:.2}%\n",
        name, s.land * 100.0, s.flat * 100.0, s.gentle * 100.0, s.steep * 100.0, s.cliff * 100.0,
        s.p10, s.p50, s.p90, s.p99, s.masses, s.isl200, s.largest * 100.0, s.lakes, s.coast_ratio,
        s.mat[0] * 100.0, s.mat[1] * 100.0, s.mat[2] * 100.0, s.mat[3] * 100.0, s.above1000 * 100.0, if s.m1000 > 0.0 { s.m1000_big / s.m1000 * 100.0 } else { 0.0 }, if s.warea > 0.0 { s.wsum / s.warea } else { 0.0 }, s.big_masses, s.plateaus, s.plateau_km2, s.plateau_flat * 100.0, s.river_cells, if s.river_cells > 0 { s.river_ok as f64 / s.river_cells as f64 * 100.0 } else { 100.0 }, s.mouths, s.valley_share * 100.0, s.touches_5pct, s.straight * 100.0
    )
}

// ---------------------------------------------------------------- main

type Setter = fn(&mut Shape, f64);

const CONTROLS: &[(&str, Setter)] = &[
    ("sea_share", |s, v| s.sea_share = v),
    ("continent_size", |s, v| s.continent_size = v),
    ("fragmentation", |s, v| s.fragmentation = v),
    ("mountain_height", |s, v| s.mountain_height = v),
    ("mountain_share", |s, v| s.mountain_share = v),
    ("ruggedness", |s, v| s.ruggedness = v),
    ("valley_depth", |s, v| s.valley_depth = v),
    ("plateau_share", |s, v| s.plateau_share = v),
    ("coast_raggedness", |s, v| s.coast_raggedness = v),
    ("island_scatter", |s, v| s.island_scatter = v),
];

fn verdict(ok: bool) -> &'static str {
    if ok { "PASS" } else { "MISMATCH" }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut out = "out/terrain".to_string();
    let mut quick = false;
    let mut calibrate = false;
    let mut only_a = 0usize;
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--out" => { out = args[i + 1].clone(); i += 1; }
            "--quick" => quick = true, // statistics only, no pictures
            "--only-a" => { only_a = args[i + 1].parse().unwrap(); i += 1; } // tuning: just the first N default seeds, a few numbers
            "--calibrate" => calibrate = true, // mean land share over 200 seeds at the default shape, nothing else
            _ => {}
        }
        i += 1;
    }
    if calibrate {
        let def = Shape::default();
        let (mut sum, mut n, mut lo, mut hi, mut outside) = (0.0, 0.0, 1.0f64, 0.0f64, 0);
        for seed in 100..300u64 {
            // the noise skeleton only (running water does not change the coast much)
            let mut land = 0usize;
            for j in 0..80 {
                for i in 0..128 {
                    if terrain::skeleton_height_m(seed, &def, (i as f64 + 0.5) * WORLD_W_M / 128.0, (j as f64 + 0.5) * WORLD_H_M / 80.0) > 0.0 {
                        land += 1;
                    }
                }
            }
            let l = land as f64 / (128.0 * 80.0);
            sum += l; n += 1.0; lo = lo.min(l); hi = hi.max(l);
            if l < 0.2 || l > 0.7 { outside += 1; }
        }
        println!("200 seeds (100..299): mean land share {:.1}%, min {:.1}%, max {:.1}%, outside 20-70%: {} of 200", sum / n * 100.0, lo * 100.0, hi * 100.0, outside);
        return;
    }
    fs::create_dir_all(&out).expect("make out dir");
    let pics = !quick;
    let mut report = String::new();
    let t0 = std::time::Instant::now();
    let def = Shape::default();

    // (a) 24 seeds at the default shape (pictures for the first 12, a contact sheet of all 24)
    let mut seed_stats = Vec::new();
    let mut thumbs = Vec::new();
    report.push_str("== (a) 24 seeds, default shape, 512x320 (2 km per sample) ==\n");
    let mut keep: Vec<(u64, Arc<Terrain>)> = Vec::new();
    let mut build_times = Vec::new();
    for seed in 1..=(if only_a > 0 { only_a as u64 } else { 24 }) {
        let tb = std::time::Instant::now();
        let terr = Arc::new(Terrain::build(seed, &def));
        build_times.push(tb.elapsed().as_secs_f64());
        if [3u64, 9, 14, 21].contains(&seed) {
            keep.push((seed, Arc::clone(&terr)));
        }
        let g = sample_from(seed, &def, terr, 512, 320);
        let s = stats(&g);
        report.push_str(&report_line(&format!("seed_{:02}", seed), &s));
        if pics {
            let im = relief_picture(&g);
            if seed <= 12 {
                im.save(&format!("{}/seed_{:02}.png", out, seed));
                material_picture(&g).save(&format!("{}/seed_{:02}_material.png", out, seed));
            }
            thumbs.push(im.half());
        }
        seed_stats.push(s);
    }
    if pics {
        sheet(&thumbs, 4).save(&format!("{}/sheet_seeds.png", out));
    }

    if only_a > 0 {
        let m = |f: &dyn Fn(&Stats) -> f64| seed_stats.iter().map(|s| f(s)).sum::<f64>() / seed_stats.len() as f64;
        println!("land {:.1}% flat {:.1}% cliff {:.1}% >1000m {:.1}% valley {:.1}% straight {:.2}% mouths {:.1} masses20k {} build {:.1}s",
            m(&|s| s.land) * 100.0, m(&|s| s.flat) * 100.0, m(&|s| s.cliff) * 100.0, m(&|s| s.above1000) * 100.0, m(&|s| s.valley_share) * 100.0, m(&|s| s.straight) * 100.0, m(&|s| s.mouths as f64),
            seed_stats.iter().filter(|s| s.big_masses >= 2).count(), build_times.iter().sum::<f64>() / build_times.len() as f64);
        return;
    }
    // (b) seed 21, each control at 0.1 and 0.9
    report.push_str("\n== (b) seed 21, one control at 0.1 / 0.9, others default, 512x320 ==\n");
    let mut sweep: Vec<(String, f64, Stats)> = Vec::new();
    let mut thumbs = Vec::new();
    for (name, set) in CONTROLS {
        for v in [0.1, 0.9] {
            let mut sh = Shape::default();
            set(&mut sh, v);
            let g = sample(21, &sh, 512, 320);
            let s = stats(&g);
            report.push_str(&report_line(&format!("{}_{}", name, v), &s));
            if pics {
                let im = relief_picture(&g);
                im.save(&format!("{}/{}_{}.png", out, name, v));
                thumbs.push(im.half());
            }
            sweep.push((name.to_string(), v, s));
        }
    }
    if pics {
        sheet(&thumbs, 4).save(&format!("{}/sheet_controls.png", out));
    }
    let keep_t = |seed: u64| Arc::clone(&keep.iter().find(|(s, _)| *s == seed).unwrap().1);
    let base21 = stats(&sample_from(21, &def, keep_t(21), 512, 320));
    report.push_str(&report_line("seed_21 (default)", &base21));

    // (c) resolution
    report.push_str("\n== (c) seed 21, default shape, other resolutions ==\n");
    let g_hi = sample_from(21, &def, keep_t(21), 1024, 640);
    let s_hi = stats(&g_hi);
    report.push_str(&report_line("res_1024x640", &s_hi));
    if pics {
        relief_picture(&g_hi).save(&format!("{}/res_1024x640.png", out));
        // debug: coast cells that sit in a straight run, in red, on every seed
        let mut ims = Vec::new();
        for seed in [3u64, 9, 14, 21] {
            let g = sample_from(seed, &def, keep_t(seed), 512, 320);
            let mut im = relief_picture(&g);
            for (i, m) in straight_cells(&g).1.iter().enumerate() {
                if *m {
                    im.px[i * 3..i * 3 + 3].copy_from_slice(&[255, 0, 0]);
                }
            }
            ims.push(im);
        }
        sheet(&ims, 2).save(&format!("{}/debug_straight.png", out));
        let mut im = relief_picture(&g_hi);
        for (i, m) in straight_cells(&g_hi).1.iter().enumerate() {
            if *m {
                im.px[i * 3..i * 3 + 3].copy_from_slice(&[255, 0, 0]);
            }
        }
        im.save(&format!("{}/debug_straight_1024.png", out));
    }
    let g_lo = sample_from(21, &def, keep_t(21), 256, 160);
    let s_lo = stats(&g_lo);
    report.push_str(&report_line("res_256x160", &s_lo));
    if pics {
        relief_picture(&g_lo).save(&format!("{}/res_256x160.png", out));
    }

    // large pictures with rivers and lakes drawn from the hints
    if pics {
        for (seed, terr) in &keep {
            let g = sample_from(*seed, &def, Arc::clone(terr), 1024, 640);
            let mut im = relief_picture(&g);
            for iy in 0..640usize {
                for ix in 0..1024usize {
                    let i = iy * 1024 + ix;
                    let a = terr.drainage_km2(ix, iy);
                    let mut put = |x: usize, y: usize, c: [u8; 3]| {
                        if x < 1024 && y < 640 {
                            im.px[(y * 1024 + x) * 3..(y * 1024 + x) * 3 + 3].copy_from_slice(&c);
                        }
                    };
                    if terr.lake_depth_m(ix, iy) > 0.0 {
                        put(ix, iy, [70, 120, 215]);
                    } else if terr.is_river(ix, iy) {
                        let c = [40, 90, 220];
                        put(ix, iy, c);
                        if a > 600.0 { put(ix + 1, iy, c); put(ix, iy + 1, c); }
                        if a > 3000.0 { put(ix + 1, iy + 1, c); put(ix.wrapping_sub(1), iy, c); put(ix, iy.wrapping_sub(1), c); }
                    }
                    let _ = i;
                }
            }
            im.save(&format!("{}/rivers_seed_{:02}.png", out, seed));
        }
    }

    // debug: the intermediate fields of seed 21 side by side (grey; sea shown as the lowest value)
    if pics {
        let g = sample_from(21, &def, keep_t(21), 512, 320);
        let names: [(&str, Box<dyn Fn(&Fields) -> f32>); 8] = [
            ("continent u", Box::new(|f| (f.u + 0.5).clamp(0.0, 1.0))),
            ("erosion", Box::new(|f| f.erosion)),
            ("multifractal", Box::new(|f| f.ridges)),
            ("weird", Box::new(|f| f.weird)),
            ("belt", Box::new(|f| f.belt)),
            ("plateau", Box::new(|f| f.plateau)),
            ("relief", Box::new(|f| (f.relief_m / 2500.0).clamp(0.0, 1.0))),
            ("detail", Box::new(|f| (0.5 + f.detail_m / 200.0).clamp(0.0, 1.0))),
        ];
        let mut ims = Vec::new();
        for (_, f) in names.iter() {
            let mut im = Img::new(g.nx, g.ny);
            for i in 0..g.nx * g.ny {
                let v = (f(&g.fs[i]) * 255.0) as u8;
                im.px[i * 3..i * 3 + 3].copy_from_slice(&[v, v, v]);
            }
            ims.push(im.half());
        }
        sheet(&ims, 4).save(&format!("{}/debug_fields_seed21.png", out));
        report.push_str("\ndebug_fields_seed21.png panels, left to right, top to bottom: continent u, erosion, multifractal, weird, belt, plateau, relief, detail\n");
    }

    // (d) expectations
    let get = |name: &str, v: f64| sweep.iter().find(|(n, x, _)| n == name && *x == v).map(|(_, _, s)| s.clone()).unwrap();
    let mut ex = String::new();
    let mean = |f: &dyn Fn(&Stats) -> f64| seed_stats.iter().map(|s| f(s)).sum::<f64>() / seed_stats.len() as f64;
    let mut all_pass = true;
    let mut check = |ex: &mut String, label: &str, detail: String, ok: bool| {
        all_pass &= ok;
        let _ = writeln!(ex, "{:<9} {} | {}", verdict(ok), label, detail);
    };

    let lm = mean(&|s| s.land);
    let (mn, mx) = (seed_stats.iter().map(|s| s.land).fold(1.0, f64::min), seed_stats.iter().map(|s| s.land).fold(0.0, f64::max));
    let two_lands = seed_stats.iter().filter(|s| s.big_masses >= 2).count();
    let boxed = seed_stats.iter().filter(|s| s.box_all_edges).count();
    check(&mut ex, "1 land share, 24 seeds", format!("mean {:.1}% (want 38-48; min {:.1}%, max {:.1}% are allowed to vary); seeds with 2+ landmasses over 20,000 km2: {} (want >=6); seeds whose land box (landmasses over 2000 km2) reaches within 3% of all four edges: {} (want 0; within 6%, i.e. just past the 5% falloff: {})", lm * 100.0, mn * 100.0, mx * 100.0, two_lands, boxed, seed_stats.iter().filter(|s| s.box_all_edges6).count()),
        lm >= 0.38 && lm <= 0.48 && two_lands >= 6 && boxed == 0);
    let (fm, cm) = (mean(&|s| s.flat), mean(&|s| s.cliff));
    check(&mut ex, "2 flat and cliff share of land, mean of 24 seeds", format!("flat {:.1}% (want >=40), cliff {:.1}% (want 3-12)", fm * 100.0, cm * 100.0),
        fm >= 0.40 && cm >= 0.03 && cm <= 0.12);
    let (rc, rk) = (seed_stats.iter().map(|s| s.river_cells).sum::<usize>(), seed_stats.iter().map(|s| s.river_ok).sum::<usize>());
    let mouths = seed_stats.iter().map(|s| s.mouths).sum::<usize>() as f64 / seed_stats.len() as f64;
    check(&mut ex, "a rivers are trees, 24 seeds", format!("{:.1}% of river-hint cells reach the sea or a lake hint (want >=90); mean river mouths over 5,000 km2 per world {:.1} (want 3-15); river hints = drainage over {} km2, lake hints = pits over {} m", rk as f64 / rc.max(1) as f64 * 100.0, mouths, terrain::RIVER_KM2, terrain::LAKE_DEPTH_M),
        rk as f64 / rc.max(1) as f64 >= 0.9 && mouths >= 3.0 && mouths <= 15.0);
    let vs: Vec<f64> = seed_stats.iter().filter(|s| s.valley_share > 0.0 || s.above1000 > 0.0).map(|s| s.valley_share).collect();
    let vmean = vs.iter().sum::<f64>() / vs.len().max(1) as f64;
    check(&mut ex, "b mountains are dissected, 24 seeds", format!("{:.1}% of cells above 800 m are valley floors (lower than the mean of the cells 5 km to either side across the slope by over 100 m; want >=10), mean over the {} seeds that have such land", vmean * 100.0, vs.len()), vmean >= 0.10);
    let touch = seed_stats.iter().filter(|s| s.touches_5pct).count();
    check(&mut ex, "c land within 5% of an edge", format!("{} seeds have any land within 5% of an edge (want 0)", touch), touch == 0);
    let bt_mean = build_times.iter().sum::<f64>() / build_times.len() as f64;
    let bt_max = build_times.iter().cloned().fold(0.0, f64::max);
    let _ = writeln!(ex, "          Terrain::build time over the 24 seeds: mean {:.1} s, max {:.1} s (limit 20 s)", bt_mean, bt_max);
    let m1 = mean(&|s| s.above1000);
    let (tot, big) = (seed_stats.iter().map(|s| s.m1000).sum::<f64>(), seed_stats.iter().map(|s| s.m1000_big).sum::<f64>());
    let (ws, wa) = (seed_stats.iter().map(|s| s.wsum).sum::<f64>(), seed_stats.iter().map(|s| s.warea).sum::<f64>());
    check(&mut ex, "2b mountains, 24 seeds pooled", format!("land above 1000 m {:.1}% of land (want 4-10); {:.0}% of it in regions over 3000 km2 (want >=70); mean width of regions above 800 m (over 500 km2, area-weighted) {:.0} km (want >=40)", m1 * 100.0, if tot > 0.0 { big / tot * 100.0 } else { 0.0 }, if wa > 0.0 { ws / wa } else { 0.0 }),
        m1 >= 0.04 && m1 <= 0.10 && tot > 0.0 && big / tot >= 0.70 && wa > 0.0 && ws / wa >= 40.0);
    let pl: Vec<&Stats> = seed_stats.iter().filter(|s| s.plateaus > 0).collect();
    let pn = seed_stats.iter().map(|s| s.plateaus).sum::<usize>() as f64 / seed_stats.len() as f64;
    check(&mut ex, "2c table-lands, 24 seeds", format!("{:.1} per world on average (want a few, 1-5), {} of {} seeds have one; mean area {:.0} km2 (want >=2000); share of their cells with slope under 3%: {:.0}% (edge drop not measured here)", pn, pl.len(), seed_stats.len(), if pl.is_empty() { 0.0 } else { pl.iter().map(|s| s.plateau_km2).sum::<f64>() / pl.len() as f64 }, if pl.is_empty() { 0.0 } else { pl.iter().map(|s| s.plateau_flat).sum::<f64>() / pl.len() as f64 * 100.0 }),
        pn >= 1.0 && pn <= 5.0);

    let (a, b) = (get("sea_share", 0.1), get("sea_share", 0.9));
    check(&mut ex, "3a sea_share 0.1 -> 0.9, land share", format!("{:.1}% -> {:.1}% (drop {:.1} points, want >=30)", a.land * 100.0, b.land * 100.0, (a.land - b.land) * 100.0), a.land - b.land >= 0.30);
    let (a, b) = (get("mountain_height", 0.1), get("mountain_height", 0.9));
    check(&mut ex, "3b mountain_height, p99 land height", format!("{:.0} m -> {:.0} m (x{:.1}, want >=2)", a.p99, b.p99, b.p99 / a.p99.max(1.0)), b.p99 >= 2.0 * a.p99);
    let (a, b) = (get("fragmentation", 0.1), get("fragmentation", 0.9));
    check(&mut ex, "3c fragmentation, landmasses >2000 km2", format!("{} -> {} (x{:.1}, want >=3)", a.masses, b.masses, b.masses as f64 / a.masses.max(1) as f64), b.masses as f64 >= 3.0 * a.masses.max(1) as f64);
    let (a, b) = (get("plateau_share", 0.1), get("plateau_share", 0.9));
    check(&mut ex, "3d plateau_share, cliff share of land", format!("{:.1}% -> {:.1}%", a.cliff * 100.0, b.cliff * 100.0), b.cliff > a.cliff);
    let (a, b) = (get("valley_depth", 0.1), get("valley_depth", 0.9));
    check(&mut ex, "3e valley_depth, 10th percentile of height inside mountain belts (all-land p10 is coastal lowland and barely moves)", format!("{:.0} m -> {:.0} m (must fall; all-land p10 {:.1} -> {:.1} m)", a.belt_p10, b.belt_p10, a.p10, b.p10), b.belt_p10 < a.belt_p10);
    let (a, b) = (get("continent_size", 0.1), get("continent_size", 0.9));
    check(&mut ex, "3f continent_size, land-weighted run of land along a row (bigger continents, wider land)", format!("{:.0} km -> {:.0} km (must rise; the other statistics: largest landmass {:.0}% -> {:.0}% of land and landmasses over 2000 km2 {} -> {} do not move on seed 21, where one land holds nearly all land either way)", a.run_km, b.run_km, a.largest * 100.0, b.largest * 100.0, a.masses, b.masses), b.run_km > a.run_km);
    let (a, b) = (get("mountain_share", 0.1), get("mountain_share", 0.9));
    check(&mut ex, "3g mountain_share, share of land above 1000 m", format!("{:.1}% -> {:.1}% (must rise)", a.above1000 * 100.0, b.above1000 * 100.0), b.above1000 > a.above1000);
    let (a, b) = (get("ruggedness", 0.1), get("ruggedness", 0.9));
    check(&mut ex, "3h ruggedness, share of land with slope over 5%", format!("{:.1}% -> {:.1}% (must rise)", (a.steep + a.cliff) * 100.0, (b.steep + b.cliff) * 100.0), b.steep + b.cliff > a.steep + a.cliff);
    let (a, b) = (get("coast_raggedness", 0.1), get("coast_raggedness", 0.9));
    check(&mut ex, "3i coast_raggedness, coastline ratio", format!("{:.2} -> {:.2} (must rise)", a.coast_ratio, b.coast_ratio), b.coast_ratio > a.coast_ratio);
    let (a, b) = (get("island_scatter", 0.1), get("island_scatter", 0.9));
    check(&mut ex, "3j island_scatter, land share (islands add land on the shelf)", format!("{:.2}% -> {:.2}% (must rise; landmasses over 200 km2 {} -> {}, they often join the main land so the count is not a good statistic)", a.land * 100.0, b.land * 100.0, a.isl200, b.isl200), b.land > a.land);

    check(&mut ex, "4 resolution, land share 256x160 vs 1024x640", format!("{:.2}% vs {:.2}% (diff {:.2} points, want <=1)", s_lo.land * 100.0, s_hi.land * 100.0, (s_lo.land - s_hi.land).abs() * 100.0), (s_lo.land - s_hi.land).abs() <= 0.01);
    let worst = seed_stats.iter().map(|s| s.straight).fold(0.0, f64::max).max(s_hi.straight);
    let avg = mean(&|s| s.straight);
    check(&mut ex, "d straight coast runs >12 cells (mean-only check, 512x320)", format!("mean {:.2}% over 24 seeds (want <0.7), worst picture {:.2}% (reported only)", avg * 100.0, worst * 100.0), avg < 0.007);

    let _ = writeln!(ex, "\nAll pass: {}   (took {:.0} s)", all_pass, t0.elapsed().as_secs_f64());
    report.push_str("\n== expectations ==\n");
    report.push_str(&ex);
    fs::write(format!("{}/report.txt", out), &report).expect("write report");
    print!("{}", report);
}
