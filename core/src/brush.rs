//! Your hand in the world. Brushes change quantities, never outcomes: you add heat, not "desert".

use crate::plants::NC;
use crate::world::{World, MATERIALS};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tool {
    Raise,
    Lower,
    Water,
    Drain,
    Heat,
    Cold,
    Material(u8),
    /// Plant one of the founder kinds (1-based index into the species table).
    Seed(u16),
    Clear,
    Feed,
    Lightning,
}

/// Apply a brush at (cx, cy) with the given radius in cells. `strength` is 0..1.
pub fn apply(wd: &mut World, tool: Tool, cx: f32, cy: f32, radius: f32, strength: f32) {
    if tool == Tool::Lightning {
        let (x, y) = (cx as isize, cy as isize);
        if x > 0 && y > 0 && (x as usize) < wd.w - 1 && (y as usize) < wd.h - 1 {
            let i = y as usize * wd.w + x as usize;
            wd.heat[i] += 900.0;
        }
        return;
    }
    let r = radius.max(0.5);
    let (x0, x1) = (((cx - r).floor().max(1.0)) as usize, ((cx + r).ceil().min((wd.w - 2) as f32)) as usize);
    let (y0, y1) = (((cy - r).floor().max(1.0)) as usize, ((cy + r).ceil().min((wd.h - 2) as f32)) as usize);
    if x0 > x1 || y0 > y1 {
        return;
    }
    for y in y0..=y1 {
        for x in x0..=x1 {
            let d = ((x as f32 - cx).powi(2) + (y as f32 - cy).powi(2)).sqrt();
            if d > r {
                continue;
            }
            // Soft edge.
            let k = strength * (1.0 - (d / r) * (d / r) * 0.7);
            let i = y * wd.w + x;
            match tool {
                Tool::Raise => {
                    // Ground pushed up under water displaces it: the surface stays where it was and
                    // the depth shrinks, so land raised from the sea floor comes up dry at the top.
                    let dh = (0.012 * k).min(1.0 - wd.height[i]);
                    wd.height[i] += dh;
                    let out = wd.water[i].min(dh);
                    wd.water[i] -= out;
                    wd.ledger.water_flux -= out as f64;
                }
                Tool::Lower => wd.height[i] = (wd.height[i] - 0.012 * k).max(0.0),
                Tool::Water => {
                    let add = 0.004 * k;
                    wd.water[i] += add;
                    wd.ledger.water_flux += add as f64;
                }
                Tool::Drain => {
                    let take = wd.water[i].min(0.02 * k);
                    wd.water[i] -= take;
                    wd.ledger.water_flux -= take as f64;
                }
                Tool::Heat => wd.heat[i] += 14.0 * k,
                Tool::Cold => wd.heat[i] -= 10.0 * k,
                Tool::Material(m) => {
                    let m = (m as usize).min(MATERIALS.len() - 1);
                    if wd.mat[i] as usize != m {
                        // Keep the same depth of water in the soil when the soil itself changes.
                        let depth = wd.moist[i] * MATERIALS[wd.mat[i] as usize].hold;
                        let hold = MATERIALS[m].hold;
                        let kept = depth.min(hold);
                        wd.water[i] += depth - kept;
                        wd.moist[i] = kept / hold;
                        wd.mat[i] = m as u8;
                    }
                }
                Tool::Seed(s) => {
                    if (s as usize) < wd.species.len() && s != 0 && wd.plant[i] == 0 && wd.burn[i] == 0.0 {
                        wd.plant[i] = s;
                        wd.bio[i] = 0.06;
                        wd.ledger.nutr_flux += (0.06 * NC) as f64;
                    }
                }
                Tool::Clear => {
                    if wd.plant[i] != 0 {
                        wd.ledger.nutr_flux -= (wd.bio[i] * NC) as f64;
                        wd.bio[i] = 0.0;
                        wd.plant[i] = 0;
                    }
                }
                Tool::Feed => {
                    let add = 0.02 * k;
                    wd.nutr[i] += add;
                    wd.ledger.nutr_flux += add as f64;
                }
                Tool::Lightning => {}
            }
        }
    }
}
