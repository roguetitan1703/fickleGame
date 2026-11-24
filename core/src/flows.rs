//! The flows that run all the time: water over the ground, heat, and water through the air.

use crate::world::World;

/// Water colder than this is ice or snow. It creeps at 1/25 of the liquid rate and evaporates slowly.
pub const FREEZE: f32 = -1.0;

/// Depth of frozen water that stays where it fell. Only ice deeper than this creeps downhill.
const ICE_STAYS: f32 = 0.02;

/// The sea is held at sea level. It is the one place water enters or leaves the world.
pub fn sea_edge(wd: &mut World) {
    let (w, h) = (wd.w, wd.h);
    let sea = wd.dials.sea;
    let mut flux = 0.0f64;
    let mut fix = |i: usize, wd: &mut World| {
        let want = (sea - wd.height[i]).max(0.0);
        flux += (want - wd.water[i]) as f64;
        wd.water[i] = want;
    };
    for x in 0..w {
        fix(x, wd);
        fix((h - 1) * w + x, wd);
    }
    for y in 1..h - 1 {
        fix(y * w, wd);
        fix(y * w + w - 1, wd);
    }
    // The sea is one level surface. Flow between cells is too slow to keep a whole ocean level by
    // itself, so any ground clearly below sea level is treated as part of it.
    // TODO: this also fills a pit dug below sea level far inland. Replace with a real test of
    // whether the cell is connected to the open sea.
    for i in 0..w * h {
        if wd.height[i] < sea - 0.004 {
            fix(i, wd);
        }
    }
    wd.ledger.water_flux += flux;
}

/// Water runs downhill. Each pair of neighbours moves a quarter of the way toward a level surface,
/// so the total is conserved exactly and the flow cannot overshoot.
pub fn water(wd: &mut World) {
    let (w, h) = (wd.w, wd.h);
    // Alternate the sweep direction so that flow has no built-in drift.
    let flip = wd.tick % 2 == 1;
    for yy in 0..h {
        let y = if flip { h - 1 - yy } else { yy };
        for xx in 0..w {
            let x = if flip { w - 1 - xx } else { xx };
            let i = y * w + x;
            if x + 1 < w {
                exchange(wd, i, i + 1);
            }
            if y + 1 < h {
                exchange(wd, i, i + w);
            }
        }
    }
}

#[inline]
fn exchange(wd: &mut World, a: usize, b: usize) {
    let wa = wd.water[a];
    let wb = wd.water[b];
    if wa <= 0.0 && wb <= 0.0 {
        return;
    }
    let d = (wd.height[a] + wa) - (wd.height[b] + wb);
    if d > 0.0 {
        let f = (d * rate(wd.heat[a])).min(movable(wd.heat[a], wa));
        wd.water[a] = wa - f;
        wd.water[b] = wb + f;
    } else if d < 0.0 {
        let f = (-d * rate(wd.heat[b])).min(movable(wd.heat[b], wb));
        wd.water[b] = wb - f;
        wd.water[a] = wa + f;
    }
}

/// Share of a height difference that moves in one exchange. Ice creeps at 1/25 of the liquid rate.
#[inline]
fn rate(heat: f32) -> f32 {
    if heat < FREEZE { 0.25 / 25.0 } else { 0.25 }
}

/// How much of a cell's water can leave it. Liquid can all go. Only the part of ice deeper than
/// `ICE_STAYS` slides, so thin snow stays put.
#[inline]
fn movable(heat: f32, depth: f32) -> f32 {
    if heat < FREEZE { (depth - ICE_STAYS).max(0.0) } else { depth }
}

/// Heat settles toward what the sun, the season and the altitude give, and spreads to neighbours.
/// Water changes temperature more slowly than land.
pub fn heat(wd: &mut World) {
    let (w, h) = (wd.w, wd.h);
    let season = wd.season();
    wd.scratch.copy_from_slice(&wd.heat);
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let here = wd.scratch[i];
            let l = if x > 0 { wd.scratch[i - 1] } else { here };
            let r = if x + 1 < w { wd.scratch[i + 1] } else { here };
            let u = if y > 0 { wd.scratch[i - w] } else { here };
            let d = if y + 1 < h { wd.scratch[i + w] } else { here };
            let avg = (l + r + u + d) * 0.25;
            let eq = wd.equilibrium(i, season);
            let deep = wd.water[i] > 0.02;
            let settle = if deep { 0.03 } else { 0.08 };
            // Very hot cells shed heat faster, so fire heat does not linger for seasons.
            let shed = if here > 60.0 { 0.25 } else { settle };
            wd.heat[i] = here + (eq - here) * shed + (avg - here) * 0.18;
        }
    }
}

/// How much water the air above a cell can carry. Warm air carries more; air forced up over high
/// ground carries less, which is why rain falls on the windward side of mountains.
#[inline]
pub fn air_capacity(wd: &World, i: usize) -> f32 {
    let t = wd.heat[i].clamp(-10.0, 45.0);
    let above = (wd.height[i] - wd.dials.sea).max(0.0);
    ((0.010 + 0.0009 * (t + 10.0)) * (1.0 - 1.5 * above)).max(0.002)
}

/// Water evaporates into the air, the wind carries it, and it falls where the air can hold no more.
pub fn air(wd: &mut World) {
    let (w, h) = (wd.w, wd.h);

    // Wind turns slowly. It is driven by the world's own generator, so it replays exactly.
    if wd.tick % 60 == 0 {
        let (mut wx, mut wy) = wd.wind;
        wx += (wd.rng.f() - 0.5) * 0.16 + (wd.prevailing.0 - wx) * 0.12;
        wy += (wd.rng.f() - 0.5) * 0.16 + (wd.prevailing.1 - wy) * 0.12;
        // Keep the total under one cell per step so the transport below stays stable.
        let total = wx.abs() + wy.abs();
        if total > 0.85 {
            wx *= 0.85 / total;
            wy *= 0.85 / total;
        }
        if total < 0.25 {
            wx += 0.1;
        }
        wd.wind = (wx, wy);
    }
    let (wx, wy) = wd.wind;
    let (ax, ay) = (wx.abs(), wy.abs());

    // Evaporation.
    for i in 0..w * h {
        let t = wd.heat[i];
        if t < FREEZE && wd.water[i] > 0.0 {
            // Ice returns to the air: 1/6 of the open-water rate, with the temperature term floored
            // at 1 degree, scaled by the sun the cell gets.
            let room = (air_capacity(wd, i) - wd.vapor[i]).max(0.0);
            let e = (0.00045 * 1.0 / 20.0 / 6.0 * wd.insolation(i)).min(wd.water[i]).min(room);
            wd.water[i] -= e;
            wd.vapor[i] += e;
            continue;
        }
        if t <= 0.0 {
            continue;
        }
        let room = (air_capacity(wd, i) - wd.vapor[i]).max(0.0);
        if room <= 0.0 {
            continue;
        }
        if wd.water[i] > 0.0 && t > FREEZE {
            let e = (0.00045 * t / 20.0).min(wd.water[i]).min(room);
            wd.water[i] -= e;
            wd.vapor[i] += e;
        } else if wd.moist[i] > 0.02 {
            let hold = crate::world::MATERIALS[wd.mat[i] as usize].hold;
            // Plants pull water up and breathe it out, so planted ground dries faster.
            let leaf = 1.0 + wd.bio[i].min(1.0);
            let e = (0.00030 * leaf * wd.moist[i] * t / 20.0).min(wd.moist[i] * hold).min(room);
            wd.moist[i] -= e / hold;
            wd.vapor[i] += e;
        }
    }

    // Transport by wind. Each cell hands a share to its downwind neighbours, so the total is conserved.
    wd.scratch.copy_from_slice(&wd.vapor);
    let sx: isize = if wx >= 0.0 { -1 } else { 1 };
    let sy: isize = if wy >= 0.0 { -1 } else { 1 };
    let mut flux = 0.0f64;
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let here = wd.scratch[i];
            let ux = x as isize + sx;
            let uy = y as isize + sy;
            // Air arriving from outside the map carries sea air.
            let from_x = if ux >= 0 && (ux as usize) < w { wd.scratch[y * w + ux as usize] } else { flux += (0.012 * ax) as f64; 0.012 };
            let from_y = if uy >= 0 && (uy as usize) < h { wd.scratch[uy as usize * w + x] } else { flux += (0.012 * ay) as f64; 0.012 };
            // Air leaving the map takes its water with it.
            let dx = x as isize - sx;
            let dy = y as isize - sy;
            if dx < 0 || dx as usize >= w {
                flux -= (here * ax) as f64;
            }
            if dy < 0 || dy as usize >= h {
                flux -= (here * ay) as f64;
            }
            wd.vapor[i] = here * (1.0 - ax - ay) + from_x * ax + from_y * ay;
        }
    }
    wd.ledger.water_flux += flux;

    // Rain and snow.
    for i in 0..w * h {
        wd.rain[i] *= 0.9;
        let cap = air_capacity(wd, i);
        let v = wd.vapor[i];
        // Air that is forced over its limit drops the excess quickly: this is rain on the windward
        // side of high ground. Humid air below its limit still rains a little as it travels, so
        // rain thins out with distance from the sea.
        let humid = v / cap;
        let mut fall = 0.0;
        if humid > 1.0 {
            fall += (v - cap) * 0.35;
        }
        if humid > 0.3 {
            fall += v * 0.004 * ((humid - 0.3) / 0.7).min(1.0);
        }
        if fall > 0.0 {
            wd.vapor[i] = v - fall;
            wd.water[i] += fall;
            wd.rain[i] += fall;
        }
    }

    // Storms throw lightning. A strike is nothing but a spike of heat; whether it starts a fire
    // depends on fuel, dryness and oxygen, like any other heat.
    if wd.rng.f() < 0.02 {
        let i = wd.rng.below(w * h);
        // Storms need some water in the air. Whether a strike starts a fire is decided by the
        // fuel it lands on, like any other heat.
        if wd.vapor[i] > 0.3 * air_capacity(wd, i) && wd.water[i] < 0.004 {
            wd.heat[i] += 450.0;
            if let Some(budget) = crate::plants::ignition(wd, i) {
                crate::plants::light(wd, i, budget);
            }
        }
    }
}
