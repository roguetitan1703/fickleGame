//! Turning the quantities into a picture. Each lens shows the same world through one quantity.

use crate::flows::{air_capacity, FREEZE};
use crate::plants::{HEIGHT, M_OPT, WATER, WOOD};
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
pub fn plant_color(g: &[f32; 8]) -> [f32; 3] {
    if g[WATER] > 0.6 {
        return [40.0, 132.0, 118.0];
    }
    let cold = (1.0 - g[0] * 2.2).clamp(0.0, 1.0);
    let dry = (1.0 - g[M_OPT] * 3.0).clamp(0.0, 1.0);
    let mut c = [118.0, 176.0, 78.0];
    c = mix(c, [176.0, 168.0, 96.0], dry);
    c = mix(c, [134.0, 168.0, 148.0], cold * 0.8);
    let dark = 0.15 + 0.55 * g[HEIGHT] * (0.5 + 0.5 * g[WOOD]);
    c = mix(c, [22.0, 62.0, 44.0], dark);
    if g[WATER] > 0.3 {
        c = mix(c, [150.0, 172.0, 84.0], 0.6);
    }
    c
}

pub fn draw(wd: &mut World, lens: Lens) {
    let (w, h) = (wd.w, wd.h);
    let sea = wd.dials.sea;
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let wat = wd.water[i];
            // Light from the upper left gives the ground its relief.
            let l = if x > 0 { wd.height[i - 1] } else { wd.height[i] };
            let r = if x + 1 < w { wd.height[i + 1] } else { wd.height[i] };
            let u = if y > 0 { wd.height[i - w] } else { wd.height[i] };
            let d = if y + 1 < h { wd.height[i + w] } else { wd.height[i] };
            let shade = (1.0 + ((l - r) + (u - d)) * 7.0).clamp(0.62, 1.32);
            let m = MATERIALS[wd.mat[i] as usize];
            let ground = [m.color[0] as f32, m.color[1] as f32, m.color[2] as f32];

            let mut c = match lens {
                Lens::Natural => {
                    let mut c = mix(ground, [70.0, 58.0, 44.0], wd.moist[i] * 0.35);
                    let p = wd.plant[i] as usize;
                    if p != 0 {
                        let sp = &wd.species[p];
                        let cover = (wd.bio[i] / (sp.max_bio() * 0.5)).min(1.0);
                        // Tall woody stands are dappled so that a forest reads as a forest.
                        let dapple = if sp.g[HEIGHT] > 0.5 && (x * 7 + y * 13) % 5 < 2 { 0.86 } else { 1.0 };
                        let pc = plant_color(&sp.g);
                        c = mix(c, [pc[0] * dapple, pc[1] * dapple, pc[2] * dapple], cover * 0.95);
                    }
                    c = mix(c, [34.0, 28.0, 26.0], wd.char[i] * 0.75);
                    c = [c[0] * shade, c[1] * shade, c[2] * shade];
                    if wat > 0.0015 {
                        if wd.heat[i] < FREEZE {
                            let snow = [236.0 * shade.min(1.1), 242.0 * shade.min(1.1), 250.0];
                            c = mix(c, snow, (wat / 0.006).min(1.0));
                        } else {
                            let deep = ramp(&[(0.0, [96.0, 176.0, 208.0]), (0.03, [52.0, 128.0, 190.0]), (0.15, [28.0, 74.0, 140.0]), (0.4, [16.0, 42.0, 96.0])], wat);
                            c = mix(c, deep, (wat / 0.008).min(1.0));
                        }
                    }
                    if wd.burn[i] > 0.0 {
                        let flick = ((x * 31 + y * 17 + wd.tick as usize * 7) % 3) as f32;
                        c = [255.0, 150.0 + flick * 40.0, 40.0];
                    } else if wd.heat[i] > 120.0 {
                        c = mix(c, [255.0, 110.0, 40.0], ((wd.heat[i] - 120.0) / 300.0).min(0.7));
                    }
                    // Rain shows as a pale veil.
                    c = mix(c, [214.0, 224.0, 236.0], (wd.rain[i] * 260.0).min(0.42));
                    c
                }
                Lens::Heat => {
                    let c = ramp(
                        &[(-25.0, [36.0, 40.0, 120.0]), (-5.0, [86.0, 150.0, 220.0]), (5.0, [150.0, 214.0, 200.0]), (16.0, [196.0, 222.0, 120.0]), (28.0, [240.0, 176.0, 70.0]), (40.0, [214.0, 70.0, 50.0]), (120.0, [255.0, 240.0, 220.0])],
                        wd.heat[i],
                    );
                    [c[0] * shade, c[1] * shade, c[2] * shade]
                }
                Lens::Moisture => {
                    if wat > 0.006 {
                        [24.0, 60.0, 130.0]
                    } else {
                        let c = ramp(&[(0.0, [226.0, 200.0, 140.0]), (0.3, [150.0, 190.0, 130.0]), (0.7, [60.0, 150.0, 170.0]), (1.0, [40.0, 96.0, 180.0])], wd.moist[i]);
                        [c[0] * shade, c[1] * shade, c[2] * shade]
                    }
                }
                Lens::Nutrients => {
                    if wat > 0.02 && wd.height[i] < sea {
                        [30.0, 40.0, 60.0]
                    } else {
                        let c = ramp(&[(0.0, [60.0, 48.0, 60.0]), (0.15, [150.0, 90.0, 80.0]), (0.4, [220.0, 170.0, 80.0]), (0.8, [250.0, 240.0, 150.0])], wd.nutr[i]);
                        [c[0] * shade, c[1] * shade, c[2] * shade]
                    }
                }
                Lens::Air => {
                    let full = (wd.vapor[i] / air_capacity(wd, i)).min(1.2);
                    let base = if wat > 0.006 { [30.0, 50.0, 90.0] } else { [70.0 * shade, 72.0 * shade, 66.0 * shade] };
                    let c = mix(base, [236.0, 240.0, 250.0], full * 0.75);
                    mix(c, [90.0, 150.0, 255.0], (wd.rain[i] * 500.0).min(0.9))
                }
                Lens::PlantHeight => {
                    let p = wd.plant[i] as usize;
                    if wat > 0.006 && p == 0 {
                        [24.0, 44.0, 84.0]
                    } else if p == 0 {
                        [52.0 * shade, 48.0 * shade, 46.0 * shade]
                    } else {
                        ramp(&[(0.0, [226.0, 226.0, 150.0]), (0.25, [150.0, 200.0, 96.0]), (0.6, [50.0, 140.0, 90.0]), (1.0, [16.0, 60.0, 80.0])], wd.species[p].g[HEIGHT])
                    }
                }
                Lens::Kinds => {
                    let p = wd.plant[i] as u32;
                    if p == 0 {
                        if wat > 0.006 { [24.0, 44.0, 84.0] } else { [52.0 * shade, 48.0 * shade, 46.0 * shade] }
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
            let o = i * 4;
            wd.pixels[o] = c[0] as u8;
            wd.pixels[o + 1] = c[1] as u8;
            wd.pixels[o + 2] = c[2] as u8;
            wd.pixels[o + 3] = 255;
        }
    }
}
