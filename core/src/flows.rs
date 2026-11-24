//! The flows that run all the time: water over the ground, heat, and water through the air.
//!
//! Each function named after a phase works on the rows y0..y1 of one band (see `engine`). It
//! writes only cells in those rows and reads neighbours only from arrays nobody writes in the
//! same phase, so the order in which bands run cannot change the result.

use crate::engine::*;
use crate::rng::{randf, Purpose};
use crate::shapes::{ramp, share};
use crate::world::World;

/// The default freezing line, for observers that have no world at hand. Rules use the setting.
pub const FREEZE: f32 = -1.0;

/// Directions: left, right, up, down. `OPP[d]` is the direction back.
const OPP: [usize; 4] = [1, 0, 3, 2];

#[inline(always)]
fn neighbour(c: &Ctx, i: usize, d: usize) -> Option<usize> {
    let (x, y) = (i % c.w, i / c.w);
    match d {
        0 if x > 0 => Some(i - 1),
        1 if x + 1 < c.w => Some(i + 1),
        2 if y > 0 => Some(i - c.w),
        3 if y + 1 < c.h => Some(i + c.w),
        _ => None,
    }
}

/// How many sub-steps the water needs so that neither levelling nor running overshoots.
pub fn water_substeps(c: &Ctx) -> u32 {
    let s = c.s();
    let k = s.level_spread * c.dt_water / (c.cell_m * c.cell_m);
    let mob = s.river_speed * c.dt_water / c.cell_m;
    ((k / 0.25).ceil().max((mob / s.run_share_max).ceil()).max(1.0)) as u32
}

/// Sub-steps for the wind so that air never moves more than nine tenths of a cell per sub-step.
pub fn air_substeps(c: &Ctx) -> u32 {
    let speed = c.wind.0.abs() + c.wind.1.abs();
    ((speed * c.dt_air / c.cell_m / 0.9).ceil().max(1.0)) as u32
}

/// The sea is held level by the ocean, through an explicit two-way flow. Dissolved nutrients that
/// reach the sea settle on the sea floor. On land, water dissolves nutrients and lets them settle.
pub fn sea_and_soil(c: &Ctx, band: usize, y0: usize, y1: usize) {
    let s = c.s();
    let acc = c.acc(band);
    let dt = c.dt_water / c.water_sub as f32;
    for i in y0 * c.w..y1 * c.w {
        if c.is_sea(i) {
            // The sea dissolves what the ground under it weathers, and it settles on the sea floor.
            let l = c.nutr.r(i) * share(s.leach, dt);
            if l > 0.0 {
                c.mv(acc, F_LEACH, i, l);
            }
            let d = c.diss.r(i);
            if d > 0.0 {
                c.mv(acc, F_TO_FLOOR, i, d);
            }
            let want = (c.sea - c.height.r(i)).max(0.0);
            let have = c.water.r(i);
            if want > have {
                c.mv(acc, F_SEA_FILL, i, want - have);
            } else if have > want {
                c.mv(acc, F_SEA_DRAIN, i, have - want);
            }
        } else {
            let wat = c.water.r(i);
            if wat > s.leach_depth && c.heat.r(i) > s.freeze {
                let l = c.nutr.r(i) * share(s.leach, dt);
                if l > 0.0 {
                    c.mv(acc, F_LEACH, i, l);
                }
            }
            let d = c.diss.r(i);
            if d > 0.0 {
                // Where the water has gone, everything it carried is left behind.
                let st = if wat <= 1e-6 { d } else { d * share(s.settle_out, dt) };
                c.mv(acc, F_SETTLE, i, st);
            }
        }
    }
}

/// Each cell works out how much of its water runs to each lower neighbour: a share of the drop
/// in the water surface (levelling), never more than the water can travel in the time (running).
/// Ice and snow move at a small share of that, and only the part above `ice_stays`.
pub fn run_out(c: &Ctx, _band: usize, y0: usize, y1: usize) {
    let s = c.s();
    let dt = c.dt_water / c.water_sub as f32;
    let k = s.level_spread * dt / (c.cell_m * c.cell_m);
    let mob = (s.river_speed * dt / c.cell_m).min(1.0);
    for i in y0 * c.w..y1 * c.w {
        let wa = c.water.r(i);
        let o = i * 4;
        if wa <= 0.0 {
            for d in 0..4 {
                c.out4.w(o + d, 0.0);
                c.dout4.w(o + d, 0.0);
            }
            continue;
        }
        let ha = c.height.r(i) + wa;
        let frozen = c.heat.r(i) < s.freeze;
        let (kk, movable) = if frozen { (k * s.ice_creep, (wa - s.ice_stays).max(0.0) * mob * s.ice_creep) } else { (k, wa * mob) };
        let mut want = [0.0f32; 4];
        let mut total = 0.0f32;
        for d in 0..4 {
            if let Some(j) = neighbour(c, i, d) {
                let drop = ha - (c.height.r(j) + c.water.r(j));
                if drop > 0.0 {
                    want[d] = kk * drop;
                    total += want[d];
                }
            }
        }
        let allowed = movable * (1.0 - 1e-6);
        let scale = if total > allowed && total > 0.0 { allowed / total } else { 1.0 };
        let dis = c.diss.r(i);
        for d in 0..4 {
            let f = want[d] * scale;
            c.out4.w(o + d, f);
            c.dout4.w(o + d, if f > 0.0 { dis * (f / wa) } else { 0.0 });
        }
    }
}

/// Each cell gives what it sends and takes what its neighbours send it.
pub fn run_in(c: &Ctx, band: usize, y0: usize, y1: usize) {
    let acc = c.acc(band);
    for i in y0 * c.w..y1 * c.w {
        let o = i * 4;
        let mut wv = c.water.r(i) - (c.out4.r(o) + c.out4.r(o + 1) + c.out4.r(o + 2) + c.out4.r(o + 3));
        let mut dv = c.diss.r(i) - (c.dout4.r(o) + c.dout4.r(o + 1) + c.dout4.r(o + 2) + c.dout4.r(o + 3));
        for d in 0..4 {
            if let Some(j) = neighbour(c, i, d) {
                let f = c.out4.r(j * 4 + OPP[d]);
                if f > 0.0 {
                    wv += f;
                    c.cross(acc, F_RUN, j, i, f);
                    let df = c.dout4.r(j * 4 + OPP[d]);
                    dv += df;
                    c.cross(acc, F_CARRY, j, i, df);
                }
            }
        }
        c.water.w(i, wv.max(0.0));
        c.diss.w(i, dv.max(0.0));
    }
}

/// Heat settles toward what the sun, the season and the altitude give, and spreads to neighbours.
/// Water changes temperature more slowly than land. The new values go to a spare buffer.
pub fn heat_spread(c: &Ctx, band: usize, y0: usize, y1: usize) {
    let s = c.s();
    let acc = c.acc(band);
    let dt = c.dt_air;
    let r = (s.heat_spread * dt / (c.cell_m * c.cell_m)).min(0.2);
    let (w, h) = (c.w, c.h);
    for y in y0..y1 {
        for x in 0..w {
            let i = y * w + x;
            let here = c.heat.r(i);
            let l = if x > 0 { c.heat.r(i - 1) } else { here };
            let rr = if x + 1 < w { c.heat.r(i + 1) } else { here };
            let u = if y > 0 { c.heat.r(i - w) } else { here };
            let d = if y + 1 < h { c.heat.r(i + w) } else { here };
            let eq = crate::world::equilibrium(s, c.insolation(i), c.lat.r(i), c.height.r(i) - c.sea, c.season);
            let deep = c.water.r(i) > s.water_deep;
            let settle = if here > s.hot_line { s.shed_hot } else if deep { s.settle_water } else { s.settle_land };
            let relax = (eq - here) * share(settle, dt);
            let mut v = here + relax + r * ((l + rr + u + d) - 4.0 * here);
            let a = c.area_of.r(i) as usize;
            if relax > 0.0 {
                acc.rec(F_WARM, a, relax);
            } else {
                acc.rec(F_COOL, a, -relax);
            }
            if c.is_sea(i) {
                v += (c.sea_t - here) * share(s.sea_mix, dt);
                acc.sea_sum += here as f64;
                acc.sea_n += 1.0;
            }
            c.tmp2.w(i, v);
        }
    }
}

/// How much water the air above a place can carry, metres. Warm air carries more; air forced up
/// over high ground carries less, which is why rain falls on the windward side of mountains.
#[inline(always)]
pub fn capacity(s: &crate::settings::Settings, heat: f32, above_sea: f32) -> f32 {
    let t = heat.clamp(s.cap_tmin, s.cap_tmax);
    ((s.cap_base + s.cap_per_deg * (t - s.cap_tmin)) * (1.0 - above_sea.max(0.0) / s.cap_height)).max(s.cap_min)
}

/// The same, for observers and the browser.
pub fn air_capacity(wd: &World, i: usize) -> f32 {
    capacity(&wd.set, wd.heat[i], wd.height[i] - wd.dials.sea)
}

/// Take the new temperatures, then let water evaporate into the air.
pub fn evaporate(c: &Ctx, band: usize, y0: usize, y1: usize) {
    let s = c.s();
    let acc = c.acc(band);
    let dt = c.dt_air;
    for i in y0 * c.w..y1 * c.w {
        c.heat.w(i, c.tmp2.r(i));
        let t = c.heat.r(i);
        let room = (capacity(s, t, c.height.r(i) - c.sea) - c.vapor.r(i)).max(0.0);
        if room <= 0.0 {
            continue;
        }
        let sea = c.is_sea(i);
        let wat = c.water.r(i);
        if t < s.freeze {
            if wat > 0.0 {
                // Ice returns to the air slowly, more where the sun is strong.
                let e = (s.evap_ice * c.insolation(i) * dt).min(room);
                if sea {
                    c.mv(acc, F_EVAP_SEA, i, e);
                } else {
                    let e = e.min(wat);
                    c.mv(acc, F_EVAP_ICE, i, e);
                }
            }
            continue;
        }
        if t <= 0.0 {
            continue;
        }
        if wat > 0.0 {
            let e = (s.evap_water * t * dt).min(room);
            if sea {
                // What the sun lifts off the sea comes out of the ocean.
                c.mv(acc, F_EVAP_SEA, i, e);
            } else {
                c.mv(acc, F_EVAP_FRESH, i, e.min(wat));
            }
        } else {
            let m = c.moist.r(i);
            if m > s.soil_dry_line {
                let hold = c.hold(i);
                // Plants pull water up and breathe it out, so planted ground dries faster.
                let leaf = 1.0 + (c.bio.r(i) / s.leaf_mass).min(1.0);
                let e = (s.evap_soil * leaf * m * t * dt).min(m * hold).min(room);
                c.mv(acc, F_EVAP_SOIL, i, e);
            }
        }
    }
}

/// The wind carries water in the air one sub-step: each cell keeps what does not leave and takes
/// a share from its upwind neighbours. Air from beyond the map edge carries `edge_vapour`.
pub fn blow(c: &Ctx, band: usize, y0: usize, y1: usize, _sub: usize) {
    let s = c.s();
    let acc = c.acc(band);
    let dt = c.dt_air / c.air_sub as f32;
    let (wx, wy) = c.wind;
    let ax = wx.abs() * dt / c.cell_m;
    let ay = wy.abs() * dt / c.cell_m;
    let sx: isize = if wx >= 0.0 { -1 } else { 1 };
    let sy: isize = if wy >= 0.0 { -1 } else { 1 };
    let (w, h) = (c.w as isize, c.h as isize);
    let edge = s.edge_vapour;
    for y in y0 as isize..y1 as isize {
        for x in 0..w {
            let i = (y * w + x) as usize;
            let here = c.vapor.r(i);
            let a = c.area_of.r(i) as usize;
            let (ux, uy) = (x + sx, y + sy);
            let from_x = if ux >= 0 && ux < w {
                let j = (y * w + ux) as usize;
                let v = c.vapor.r(j);
                c.cross(acc, F_WIND, j, i, v * ax);
                v
            } else {
                acc.pool[W_EDGE] -= (edge * ax) as f64;
                acc.rec(F_EDGE_IN, a, edge * ax);
                edge
            };
            let from_y = if uy >= 0 && uy < h {
                let j = (uy * w + x) as usize;
                let v = c.vapor.r(j);
                c.cross(acc, F_WIND, j, i, v * ay);
                v
            } else {
                acc.pool[W_EDGE] -= (edge * ay) as f64;
                acc.rec(F_EDGE_IN, a, edge * ay);
                edge
            };
            // Air leaving the map takes its water with it.
            let (dx, dy) = (x - sx, y - sy);
            if dx < 0 || dx >= w {
                acc.pool[W_EDGE] += (here * ax) as f64;
                acc.rec(F_EDGE_OUT, a, here * ax);
            }
            if dy < 0 || dy >= h {
                acc.pool[W_EDGE] += (here * ay) as f64;
                acc.rec(F_EDGE_OUT, a, here * ay);
            }
            c.tmp.w(i, here * (1.0 - ax - ay) + from_x * ax + from_y * ay);
        }
    }
}

/// Take the carried air, then rain and snow: air forced over its limit drops the excess quickly
/// (rain on the windward side of high ground); humid air below its limit drizzles as it travels,
/// so rain thins out with distance from the sea.
pub fn rain(c: &Ctx, band: usize, y0: usize, y1: usize) {
    let s = c.s();
    let acc = c.acc(band);
    let dt = c.dt_air / c.air_sub as f32;
    let forget = share(s.rain_memory, dt);
    for i in y0 * c.w..y1 * c.w {
        c.vapor.w(i, c.tmp.r(i));
        let cap = capacity(s, c.heat.r(i), c.height.r(i) - c.sea);
        let v = c.vapor.r(i);
        let humid = v / cap;
        let mut fall = 0.0;
        if humid > 1.0 {
            fall += (v - cap) * share(s.rain_over, dt);
        }
        if humid > s.rain_humid {
            fall += v * share(s.rain_drizzle, dt) * ramp(humid, s.rain_humid, 1.0);
        }
        if fall > 0.0 {
            c.mv(acc, if c.is_sea(i) { F_RAIN_SEA } else { F_RAIN_LAND }, i, fall);
        }
        let r = c.rain.r(i);
        c.rain.w(i, r + (fall / dt - r) * forget);
    }
}

/// The wind turns every so often, toward the prevailing wind with a random push.
pub fn turn_wind(wd: &mut World) {
    let s = &wd.set;
    if wd.tick % wd.steps_for_days(s.wind_turn as f64) != 0 {
        return;
    }
    let (mut wx, mut wy) = wd.wind;
    // Keyed by the day, not the step, so the same world at a different step length has the same weather.
    let day = wd.day().round() as u64;
    let r0 = randf(wd.seed, Purpose::Wind, 0, day, 0);
    let r1 = randf(wd.seed, Purpose::Wind, 0, day, 1);
    wx += (r0 - 0.5) * s.wind_jitter + (wd.prevailing.0 - wx) * s.wind_pull;
    wy += (r1 - 0.5) * s.wind_jitter + (wd.prevailing.1 - wy) * s.wind_pull;
    let total = wx.abs() + wy.abs();
    if total > s.wind_max {
        wx *= s.wind_max / total;
        wy *= s.wind_max / total;
    }
    if total < s.wind_min {
        wx += 0.4 * s.wind_min;
    }
    wd.wind = (wx, wy);
}

/// Storms throw lightning. A strike is nothing but a spike of heat; whether it starts a fire
/// depends on fuel, dryness and oxygen, like any other heat.
pub fn lightning(wd: &mut World, dt: f32) {
    let n = wd.w * wd.h;
    let km2 = n as f64 * wd.book.cell_area / 1e6;
    let p = (wd.set.lightning as f64 * km2 * dt as f64) as f32;
    if randf(wd.seed, Purpose::Lightning, 0, wd.tick, 0) >= p {
        return;
    }
    let i = (crate::rng::rand(wd.seed, Purpose::Lightning, 0, wd.tick, 1) % n as u64) as usize;
    if wd.vapor[i] > wd.set.storm_humid * air_capacity(wd, i) && wd.water[i] < wd.set.storm_dry {
        wd.heat[i] += wd.set.strike_heat;
        if let Some(budget) = crate::plants::ignition(wd, i) {
            crate::plants::light(wd, i, budget);
        }
    }
}

/// The open ocean's temperature follows the map's sea cells slowly.
pub fn follow_sea(wd: &mut World, dt: f32) {
    let (mut sum, mut n) = (0.0f64, 0.0f64);
    for a in wd.book.accs.iter_mut() {
        sum += a.sea_sum;
        n += a.sea_n;
        a.sea_sum = 0.0;
        a.sea_n = 0.0;
    }
    if n > 0.0 {
        let mean = (sum / n) as f32;
        wd.sea_t += (mean - wd.sea_t) * share(1.0 / wd.set.sea_heat_memory, dt);
    }
}
