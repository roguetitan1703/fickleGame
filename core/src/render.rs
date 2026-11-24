//! Turning the quantities into a picture. Each lens shows the same world through one quantity.

use crate::flows::air_capacity;
use crate::observe::{SNOW_SEEN, WET_CELL};
use crate::observe::{height_index, TALL_M};
use crate::plants::{GENES, HEIGHT, M_OPT, WATER, WOOD};
use crate::rng::hash2;
use crate::world::{World, MATERIALS};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Lens {
    Natural,
    Heat,
    Moisture,
    Nutrients,
    Air,
    PlantHeight,
    Kinds,
    /// The natural view with plants shown only as a soft tint, for when plants are drawn one by
    /// one on top.
    Ground,
}

impl Lens {
    pub fn from_index(i: u32) -> Lens {
        match i {
            1 => Lens::Heat,
            2 => Lens::Moisture,
            3 => Lens::Nutrients,
            4 => Lens::Air,
            5 => Lens::PlantHeight,
            6 => Lens::Kinds,
            7 => Lens::Ground,
            _ => Lens::Natural,
        }
    }
}

#[inline]
fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

fn ramp(stops: &[(f32, [f32; 3])], v: f32) -> [f32; 3] {
    if v <= stops[0].0 {
        return stops[0].1;
    }
    for k in 1..stops.len() {
        if v <= stops[k].0 {
            let (a, b) = (stops[k - 1], stops[k]);
            return mix(a.1, b.1, (v - a.0) / (b.0 - a.0));
        }
    }
    stops[stops.len() - 1].1
}

/// The colour of a plant kind comes from its numbers, so a new kind looks like what it is.
pub fn plant_color(g: &[f32; GENES]) -> [f32; 3] {
    if g[WATER] > 0.6 {
        return [40.0, 132.0, 118.0];
    }
    let cold = (1.0 - g[0] * 2.2).clamp(0.0, 1.0);
    let dry = (1.0 - g[M_OPT] * 3.0).clamp(0.0, 1.0);
    let mut c = [118.0, 176.0, 78.0];
    c = mix(c, [176.0, 168.0, 96.0], dry);
    c = mix(c, [134.0, 168.0, 148.0], cold * 0.8);
    let dark = 0.15 + 0.55 * height_index(g[HEIGHT]) * (0.5 + 0.5 * g[WOOD]);
    c = mix(c, [22.0, 62.0, 44.0], dark);
    if g[WATER] > 0.3 {
        c = mix(c, [150.0, 172.0, 84.0], 0.6);
    }
    c
}

/// Read a field between cell centres, blending the four nearest cells.
#[inline]
fn between(f: &[f32], w: usize, h: usize, fx: f32, fy: f32) -> f32 {
    let fx = fx.clamp(0.0, (w - 1) as f32);
    let fy = fy.clamp(0.0, (h - 1) as f32);
    let (x0, y0) = (fx as usize, fy as usize);
    let (x1, y1) = ((x0 + 1).min(w - 1), (y0 + 1).min(h - 1));
    let (tx, ty) = (fx - x0 as f32, fy - y0 as f32);
    let top = f[y0 * w + x0] * (1.0 - tx) + f[y0 * w + x1] * tx;
    let bot = f[y1 * w + x0] * (1.0 - tx) + f[y1 * w + x1] * tx;
    top * (1.0 - ty) + bot * ty
}

/// Draw one picture element per cell.
pub fn draw(wd: &mut World, lens: Lens) {
    draw_scaled(wd, lens, 1)
}

/// Draw the whole world at `k` by `k` picture elements per cell.
pub fn draw_scaled(wd: &mut World, lens: Lens, k: usize) {
    let (w, h) = (wd.w, wd.h);
    draw_region(wd, lens, k, 0, 0, w, h)
}

/// Draw `k` by `k` picture elements per cell. The simulation is not any finer, but the picture is:
/// smooth quantities (height, water, heat) are blended between cells, the edges between plant
/// stands and ground materials are broken up so they do not show as squares, and a fine grain
/// stands in for the leaves and stones that are smaller than a cell.
///
/// Only the cells from (x0, y0), `cw` wide and `ch` high, are drawn, so a zoomed-in view costs
/// less and can afford to be finer.
pub fn draw_region(wd: &mut World, lens: Lens, k: usize, x0: usize, y0: usize, cw: usize, ch: usize) {
    let k = k.clamp(1, 4);
    let (w, h) = (wd.w, wd.h);
    let x0 = x0.min(w - 1);
    let y0 = y0.min(h - 1);
    let cw = cw.clamp(1, w - x0);
    let ch = ch.clamp(1, h - y0);
    let (ow, oh) = (cw * k, ch * k);
    let (bx, by) = (x0 * k, y0 * k);
    let mut pix = std::mem::take(&mut wd.pixels);
    if pix.len() != ow * oh * 4 {
        pix.resize(ow * oh * 4, 255);
    }
    let inv = 1.0 / k as f32;
    let sea = wd.dials.sea;
    let fine = k > 1;
    let jitter = if fine { 0.9 } else { 0.0 };
    for ry in 0..oh {
        let py = ry + by;
        let fy = (py as f32 + 0.5) * inv - 0.5;
        for rx in 0..ow {
            let px = rx + bx;
            let fx = (px as f32 + 0.5) * inv - 0.5;
            // Two fixed speckle values per picture element. They never change, so nothing shimmers.
            let n1 = hash2(px as i32, py as i32, 7);
            let n2 = hash2(px as i32, py as i32, 19);
            let cx = (fx + (n1 - 0.5) * jitter).round().clamp(0.0, (w - 1) as f32) as usize;
            let cy = (fy + (n2 - 0.5) * jitter).round().clamp(0.0, (h - 1) as f32) as usize;
            let i = cy * w + cx;

            // Light from the upper left gives the ground its relief.
            let l = between(&wd.height, w, h, fx - 1.0, fy);
            let r = between(&wd.height, w, h, fx + 1.0, fy);
            let u = between(&wd.height, w, h, fx, fy - 1.0);
            let d = between(&wd.height, w, h, fx, fy + 1.0);
            let grain = if fine { (n1 - 0.5) * 0.07 } else { 0.0 };
            let shade = (1.0 + ((l - r) + (u - d)) * (7.0 / 3000.0) + grain).clamp(0.62, 1.32);
            let wat = between(&wd.water, w, h, fx, fy);
            let m = MATERIALS[wd.mat[i] as usize];
            let ground = [m.color[0] as f32, m.color[1] as f32, m.color[2] as f32];

            let mut c = match lens {
                Lens::Natural | Lens::Ground => {
                    let soft = lens == Lens::Ground;
                    let mut c = mix(ground, [70.0, 58.0, 44.0], between(&wd.moist, w, h, fx, fy) * 0.35);
                    let p = wd.plant[i] as usize;
                    if p != 0 {
                        let sp = &wd.species[p];
                        let cover = (wd.bio[i] / (sp.max_bio() * 0.5)).min(1.0);
                        let tall = sp.g[HEIGHT] >= TALL_M;
                        // Tall woody stands get crowns and gaps; low plants get a light tuft texture.
                        let tex = if fine {
                            if tall {
                                if n2 < 0.30 { 0.78 } else if n2 > 0.86 { 1.12 } else { 1.0 }
                            } else {
                                0.94 + 0.12 * n2
                            }
                        } else if tall && (cx * 7 + cy * 13) % 5 < 2 {
                            0.86
                        } else {
                            1.0
                        };
                        // Thin cover shows the ground through it, one speck at a time.
                        let shows = if soft { cover * 0.5 } else if fine { if n1 < cover * 1.15 { 1.0 } else { 0.25 } } else { cover };
                        let tex = if soft { 0.9 } else { tex };
                        let pc = plant_color(&sp.g);
                        c = mix(c, [pc[0] * tex, pc[1] * tex, pc[2] * tex], shows * 0.95);
                    }
                    c = mix(c, [34.0, 28.0, 26.0], wd.char[i] * 0.75);
                    c = [c[0] * shade, c[1] * shade, c[2] * shade];
                    if wat > SNOW_SEEN {
                        if wd.heat[i] < wd.set.freeze {
                            let snow = [236.0 * shade.min(1.1), 242.0 * shade.min(1.1), 250.0];
                            c = mix(c, snow, (wat / 0.12).min(1.0));
                        } else {
                            let deep = ramp(&[(0.0, [96.0, 176.0, 208.0]), (1.0, [52.0, 128.0, 190.0]), (150.0, [28.0, 74.0, 140.0]), (1200.0, [16.0, 42.0, 96.0])], wat);
                            let ripple = if fine { 1.0 + (n2 - 0.5) * 0.05 } else { 1.0 };
                            c = mix(c, [deep[0] * ripple, deep[1] * ripple, deep[2] * ripple], (wat / 0.16).min(1.0));
                        }
                    }
                    if wd.burn[i] > 0.0 && !soft {
                        let flick = ((px * 31 + py * 17 + wd.tick as usize * 7) % 3) as f32;
                        c = [255.0, 150.0 + flick * 40.0, 40.0];
                    } else if wd.heat[i] > 120.0 {
                        c = mix(c, [255.0, 110.0, 40.0], ((wd.heat[i] - 120.0) / 300.0).min(0.7));
                    }
                    // Rain shows as a pale veil.
                    c = mix(c, [214.0, 224.0, 236.0], (between(&wd.rain, w, h, fx, fy) * 260.0).min(0.42));
                    c
                }
                Lens::Heat => {
                    let c = ramp(
                        &[(-25.0, [36.0, 40.0, 120.0]), (-5.0, [86.0, 150.0, 220.0]), (5.0, [150.0, 214.0, 200.0]), (16.0, [196.0, 222.0, 120.0]), (28.0, [240.0, 176.0, 70.0]), (40.0, [214.0, 70.0, 50.0]), (120.0, [255.0, 240.0, 220.0])],
                        between(&wd.heat, w, h, fx, fy),
                    );
                    [c[0] * shade, c[1] * shade, c[2] * shade]
                }
                Lens::Moisture => {
                    if wat > WET_CELL {
                        [24.0, 60.0, 130.0]
                    } else {
                        let c = ramp(&[(0.0, [226.0, 200.0, 140.0]), (0.3, [150.0, 190.0, 130.0]), (0.7, [60.0, 150.0, 170.0]), (1.0, [40.0, 96.0, 180.0])], between(&wd.moist, w, h, fx, fy));
                        [c[0] * shade, c[1] * shade, c[2] * shade]
                    }
                }
                Lens::Nutrients => {
                    if wat > WET_CELL && wd.height[i] < sea {
                        [30.0, 40.0, 60.0]
                    } else {
                        let c = ramp(&[(0.0, [60.0, 48.0, 60.0]), (0.15, [150.0, 90.0, 80.0]), (0.4, [220.0, 170.0, 80.0]), (0.8, [250.0, 240.0, 150.0])], between(&wd.nutr, w, h, fx, fy));
                        [c[0] * shade, c[1] * shade, c[2] * shade]
                    }
                }
                Lens::Air => {
                    let full = (between(&wd.vapor, w, h, fx, fy) / air_capacity(wd, i)).min(1.2);
                    let base = if wat > WET_CELL { [30.0, 50.0, 90.0] } else { [70.0 * shade, 72.0 * shade, 66.0 * shade] };
                    let c = mix(base, [236.0, 240.0, 250.0], full * 0.75);
                    mix(c, [90.0, 150.0, 255.0], (between(&wd.rain, w, h, fx, fy) * 500.0).min(0.9))
                }
                Lens::PlantHeight => {
                    let p = wd.plant[i] as usize;
                    if wat > WET_CELL && p == 0 {
                        [24.0, 44.0, 84.0]
                    } else if p == 0 {
                        [52.0 * shade, 48.0 * shade, 46.0 * shade]
                    } else {
                        // Canopy height in metres.
                        ramp(&[(0.0, [236.0, 232.0, 160.0]), (1.0, [190.0, 214.0, 110.0]), (5.0, [110.0, 180.0, 90.0]), (15.0, [40.0, 130.0, 90.0]), (30.0, [20.0, 72.0, 90.0]), (50.0, [70.0, 30.0, 110.0])], wd.species[p].g[HEIGHT])
                    }
                }
                Lens::Kinds => {
                    let p = wd.plant[i] as u32;
                    if p == 0 {
                        if wat > WET_CELL { [24.0, 44.0, 84.0] } else { [52.0 * shade, 48.0 * shade, 46.0 * shade] }
                    } else {
                        // A stable, well-spread colour per kind.
                        let hsh = p.wrapping_mul(2654435761);
                        [90.0 + (hsh & 0xFF) as f32 * 0.62, 90.0 + ((hsh >> 8) & 0xFF) as f32 * 0.62, 90.0 + ((hsh >> 16) & 0xFF) as f32 * 0.62]
                    }
                }
            };
            for v in c.iter_mut() {
                *v = v.clamp(0.0, 255.0);
            }
            let o = (ry * ow + rx) * 4;
            pix[o] = c[0] as u8;
            pix[o + 1] = c[1] as u8;
            pix[o + 2] = c[2] as u8;
            pix[o + 3] = 255;
        }
    }
    wd.pixels = pix;
}
