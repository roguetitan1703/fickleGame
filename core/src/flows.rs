//! The flows that run all the time: water over the ground, heat, and water through the air.
//!
//! Each function named after a phase works on the rows y0..y1 of one band (see `engine`). It
//! writes only cells in those rows and reads neighbours only from arrays nobody writes in the
//! same phase, so the order in which bands run cannot change the result.

use crate::engine::*;
use crate::rng::{randf, Purpose};
use crate::shapes::{ramp, saturating, share};
use crate::world::World;

/// The default freezing line, for observers that have no world at hand. Rules use the setting.
pub const FREEZE: f32 = -1.0;

/// The eight neighbours: west, east, north, south, then the corners. `OPP[d]` is the way back.
const DX: [isize; 8] = [-1, 1, 0, 0, -1, 1, -1, 1];
const DY: [isize; 8] = [0, 0, -1, 1, -1, -1, 1, 1];
const OPP: [usize; 8] = [1, 0, 3, 2, 7, 6, 5, 4];
/// Weights of the eight neighbours in a spreading rule. Sides 2/3 and corners 1/6 is the
/// neighbourhood that spreads alike in every direction, so a pool grows round, not square or
/// diamond. A spreading rate per day of D m2/day moves D * dt / cell^2 * weight * difference.
pub const W8: [f32; 8] = [2.0 / 3.0, 2.0 / 3.0, 2.0 / 3.0, 2.0 / 3.0, 1.0 / 6.0, 1.0 / 6.0, 1.0 / 6.0, 1.0 / 6.0];
/// The sum of the weights: a spreading share k is stable and never overshoots while k * W8_SUM <= 1.
pub const W8_SUM: f32 = 10.0 / 3.0;

/// Sum of eight per-direction amounts in pairs that a left-right mirror maps onto themselves.
#[inline(always)]
pub fn sum8(a: &[f32; 8]) -> f32 {
    ((a[0] + a[1]) + (a[2] + a[3])) + ((a[4] + a[5]) + (a[6] + a[7]))
}

#[inline(always)]
pub fn neighbour8(w: usize, h: usize, i: usize, d: usize) -> Option<usize> {
    let x = (i % w) as isize + DX[d];
    let y = (i / w) as isize + DY[d];
    if x < 0 || y < 0 || x >= w as isize || y >= h as isize {
        None
    } else {
        Some(y as usize * w + x as usize)
    }
}

/// How many sub-steps the water needs so that neither levelling nor running overshoots.
/// Levelling a share k * W8_SUM of a drop per sub-step overshoots only past 1; the margin is
/// `LEVEL_MARGIN` (0.8 until step 3, which cost a fifth sub-step at 512 by 320).
pub fn water_substeps(c: &Ctx) -> u32 {
    let s = c.s();
    let k = s.level_spread * c.dt_water / (c.cell_m * c.cell_m) * W8_SUM;
    let mob = s.river_speed * c.dt_water / c.cell_m;
    ((k / LEVEL_MARGIN).ceil().max((mob / s.run_share_max).ceil()).max(1.0)) as u32
}
pub const LEVEL_MARGIN: f32 = 0.9;

/// Sub-steps for the wind so that air never moves more than nine tenths of a cell per sub-step.
pub fn air_substeps(c: &Ctx) -> u32 {
    let speed = c.wind.0.abs() + c.wind.1.abs();
    ((speed * c.dt_air / c.cell_m / 0.9).ceil().max(1.0)) as u32
}

/// Plant cover of a cell, 0..1.
#[inline(always)]
fn cover(c: &Ctx, i: usize) -> f32 {
    let p = c.plant.r(i) as usize;
    if p == 0 { 0.0 } else { (c.bio.r(i) / c.sp(p).cap).min(1.0) }
}

/// Water between the surface and the ground, one cell at a time.
///
/// The ocean holds sea cells level, and the ground under them full, through explicit flows; what
/// is dissolved in sea water settles on the sea floor. On land, standing water soaks into the soil
/// as fast as the ground lets it through; soil wetter than it can hold drains down to the
/// groundwater, taking a share of its nutrients; groundwater seeps out into the cell's small
/// streams where the water table stands above them, and comes out as springs where it stands above
/// the ground. A cell part way between land and sea does each in proportion.
pub fn ground(c: &Ctx, band: usize, y0: usize, y1: usize) {
    // A copy of the settings: read through the shared pointer, every setting would be loaded again
    // after each write to the map (the compiler cannot tell they do not overlap).
    let s = &c.s().clone();
    let acc = c.acc(band);
    let dt = c.dt_water;
    let nc_hold = s.nutr_hold_depth;
    // How firmly the ocean holds each cell, and which cells lie in open sea, were worked out
    // before the step (`World::refresh_sea`), only when the ground or the sea had changed.
    for i in y0 * c.w..y1 * c.w {
        let hold_w = c.sea_hold(i);
        let ar = c.area_of.r(i) as usize;
        let m = c.mat.r(i) as usize;
        let (base, room) = c.gw_base(i);
        let depth = c.gw_depth[m];
        if hold_w > 0.0 {
            // The sea dissolves what the ground under it weathers, and it settles on the sea floor.
            let l = c.nutr.r(i) * share(s.leach, dt) * hold_w;
            if l > 0.0 {
                c.mv_in(acc, ar, F_LEACH, i, l);
            }
            let d = c.diss.r(i) * hold_w;
            if d > 0.0 {
                c.mv_in(acc, ar, F_TO_FLOOR, i, d);
            }
            let gd = c.gdiss.r(i) * hold_w;
            if gd > 0.0 {
                c.mv_in(acc, ar, F_GW_TO_FLOOR, i, gd);
            }
            let want = (c.sea - c.height.r(i)).max(0.0);
            let have = c.water.r(i);
            let d = (want - have) * hold_w;
            if c.trace_sea.1 > 0 {
                c.trace_sea.add(i, -d);
            }
            if d > 0.0 {
                c.mv_in(acc, ar, F_SEA_FILL, i, d);
            } else if d < 0.0 {
                c.mv_in(acc, ar, F_SEA_DRAIN, i, -d);
            }
            let gwant = room * (c.sea - base).clamp(0.0, depth);
            let gd = (gwant - c.gw.r(i)) * hold_w;
            if gd > 0.0 {
                c.mv_in(acc, ar, F_SEA_GW_IN, i, gd);
            } else if gd < 0.0 {
                c.mv_in(acc, ar, F_SEA_GW_OUT, i, -gd);
            }
        }
        let land = 1.0 - hold_w;
        if land <= 0.0 {
            continue;
        }
        let thaw = ramp(c.heat.r(i), s.freeze - 1.0, s.freeze + 1.0);
        let cond = c.cond[m];
        let hold = c.hold[m];

        // Standing water dissolves soil nutrients. Dissolved nutrients settle out of slow or still
        // water, less the faster it runs (its speed in the last water sub-step), and all of them
        // where no water is left (what evaporates leaves its load behind, see `evaporate`).
        let wat = c.water.r(i);
        let l = c.nutr.r(i) * share(s.leach, dt) * ramp(wat, 0.0, s.leach_depth) * thaw * land;
        if l > 0.0 {
            c.mv_in(acc, ar, F_LEACH, i, l);
        }
        let d = c.diss.r(i);
        if d > 0.0 {
            let st = if wat <= 0.0 {
                d * land
            } else {
                let speed = if c.water_sub > 0 { c.wsum.r(i) * c.water_sub as f32 / c.dt_water * c.cell_m / wat } else { 0.0 };
                let slow = (1.0 - speed / s.settle_speed).clamp(0.0, 1.0);
                d * share(s.settle_out * slow, dt) * land
            };
            if st > 0.0 {
                if wat <= 0.0 {
                    c.mv_in(acc, ar, F_DRY_LEAVE, i, st);
                } else {
                    // Under deep water it is laid down on the lake bed, not in the soil.
                    let deep = ramp(wat, 0.75 * s.bed_depth, 1.25 * s.bed_depth);
                    if deep < 1.0 {
                        c.mv_in(acc, ar, F_SETTLE, i, st * (1.0 - deep));
                    }
                    if deep > 0.0 {
                        c.mv_in(acc, ar, F_TO_BED, i, st * deep);
                    }
                }
            }
        }
        // Where the water over a lake bed is shallow, the bed slowly returns to the soil.
        let b = c.bed.r(i);
        if b > 0.0 {
            let shallow = 1.0 - ramp(wat, 0.75 * s.bed_depth, 1.25 * s.bed_depth);
            let r = b * share(s.bed_return, dt) * shallow;
            if r > 0.0 {
                c.mv_in(acc, ar, F_BED_RETURN, i, r);
            }
        }

        // Soaking in: as fast as the ground passes water, faster under plants, hardly at all
        // when frozen; no more than the soil has room for plus what can drain on through it.
        let wat = c.water.r(i);
        let gw_left = (room * depth - c.gw.r(i)).max(0.0);
        if wat > 0.0 {
            let k = cond * (1.0 + s.root_open * cover(c, i)) * (s.frozen_soak + (1.0 - s.frozen_soak) * thaw);
            let space = (1.0 - c.moist.r(i)).max(0.0) * hold;
            let pass = (cond * dt).min(gw_left);
            let sk = wat.min(k * dt).min(space + pass) * land;
            if sk > 0.0 {
                let dk = c.diss.r(i) * (sk / wat);
                c.mv_in(acc, ar, F_SOAK, i, sk);
                if dk > 0.0 {
                    c.mv_in(acc, ar, F_DISS_SOAK, i, dk);
                }
            }
        }

        // Draining down: only water above what the soil holds on to, at the ground's own pace,
        // and all of any excess over a full soil.
        let mo = c.moist.r(i);
        let fc = s.field_share;
        if mo > fc && gw_left > 0.0 {
            let excess = (mo - fc) * hold;
            let pace = cond * dt * thaw.max(s.frozen_soak) * ((mo - fc) / (1.0 - fc));
            let over = (mo - 1.0).max(0.0) * hold;
            let dr = excess.min(gw_left).min(pace.max(over));
            if dr > 0.0 {
                c.mv_in(acc, ar, F_DRAIN, i, dr);
                // The water draining through takes a share of the soil's nutrients with it.
                let ln = c.nutr.r(i).max(0.0) * saturating(dr, nc_hold);
                if ln > 0.0 {
                    c.mv_in(acc, ar, F_LEACH_DOWN, i, ln);
                }
            }
        }

        // Groundwater coming out: into the cell's small streams where the table stands above
        // them (Darcy's rule over half the stream spacing), and as springs above the ground.
        let g = c.gw.r(i);
        if g > 0.0 {
            let table = base + g / room;
            let ground_h = c.height.r(i);
            let mut out = 0.0;
            if table > ground_h {
                out += (table - ground_h) * room;
            }
            let drain_h = ground_h - s.stream_cut;
            let top = table.min(ground_h);
            if top > drain_h {
                let t = cond * (g / room);
                let q = 4.0 * t * (top - drain_h) / (s.stream_gap * s.stream_gap) * dt;
                out += q.min((top - drain_h) * room * 0.5);
            }
            let out = out.min(g) * land;
            if out > 0.0 {
                let gn = c.gdiss.r(i) * (out / g);
                if table > ground_h {
                    c.mv_in(acc, ar, F_SPRING, i, out);
                } else {
                    c.mv_in(acc, ar, F_BASEFLOW, i, out);
                }
                if gn > 0.0 {
                    c.mv_in(acc, ar, F_GW_EMERGE, i, gn);
                }
            }
        }
    }
}

/// How firmly the ocean holds each cell (`seahold`), and which cells lie in open sea (`open`: held
/// fully, with every neighbour held fully too). They depend only on the ground, the sea level and
/// `sea_margin`, so `World::refresh_sea` calls this only when one of those has changed.
pub fn sea_cells(height: &[f32], w: usize, h: usize, sea: f32, margin: f32, seahold: &mut [f32], open: &mut [u8]) {
    let full = |x: usize, y: usize| x == 0 || y == 0 || x + 1 == w || y + 1 == h || sea - height[y * w + x] >= margin;
    // Column by column: is the cell held fully together with the cells above and below it.
    let mut col = vec![false; w];
    for y in 0..h {
        for (x, v) in col.iter_mut().enumerate() {
            *v = full(x, y) && (y == 0 || full(x, y - 1)) && (y + 1 == h || full(x, y + 1));
        }
        for x in 0..w {
            let i = y * w + x;
            seahold[i] = if x == 0 || y == 0 || x + 1 == w || y + 1 == h { 1.0 } else { ramp(sea - height[i], 0.0, margin) };
            let o = col[x] && (x == 0 || col[x - 1]) && (x + 1 == w || col[x + 1]);
            open[i] = o as u8;
        }
    }
}

/// Offsets of the eight neighbours in a row-major map `w` wide, in the order of `DX`/`DY`.
#[inline(always)]
fn offsets(w: usize) -> [isize; 8] {
    let w = w as isize;
    [-1, 1, -w, w, -w - 1, -w + 1, w - 1, w + 1]
}

/// The neighbours of cell (x, y): their indices and whether each is on the map. Inside the map
/// (the common case) no bounds are checked.
#[inline(always)]
fn around(w: usize, h: usize, x: usize, y: usize, i: usize, off: &[isize; 8]) -> ([usize; 8], u8) {
    let mut j = [0usize; 8];
    if x > 0 && y > 0 && x + 1 < w && y + 1 < h {
        for d in 0..8 {
            j[d] = (i as isize + off[d]) as usize;
        }
        return (j, 0xFF);
    }
    let mut ok = 0u8;
    for d in 0..8 {
        let (nx, ny) = (x as isize + DX[d], y as isize + DY[d]);
        if nx >= 0 && ny >= 0 && nx < w as isize && ny < h as isize {
            j[d] = ny as usize * w + nx as usize;
            ok |= 1 << d;
        }
    }
    (j, ok)
}

/// Each cell works out how much of its standing water runs to each lower neighbour: a share of the
/// drop in the water surface (levelling), never more than the water can travel in the time
/// (running). Ice and snow move at a small share of that, and only the part above `ice_stays`,
/// fading in over a degree either side of freezing. Nothing runs into or out of open sea, which
/// the ocean holds level anyway.
///
/// The eight outflows are kept as eight planes of the map (`out8[d * n + i]`), with each cell's
/// total sent, total dissolved sent and dissolved share in `wsum`, so `run_in` reads neighbours'
/// outflows from contiguous rows.
pub fn run_out(c: &Ctx, _band: usize, y0: usize, y1: usize) {
    // A copy of the settings: read through the shared pointer, every setting would be loaded again
    // after each write to the map (the compiler cannot tell they do not overlap).
    let s = &c.s().clone();
    let n = c.n();
    let dt = c.dt_water / c.water_sub as f32;
    let k = s.level_spread * dt / (c.cell_m * c.cell_m);
    let mob = (s.river_speed * dt / c.cell_m).min(s.run_share_max);
    let (w, h) = (c.w, c.h);
    let off = offsets(w);
    for y in y0..y1 {
        for x in 0..w {
            let i = y * w + x;
            let wa = c.water.r(i);
            if wa <= 0.0 || c.open.r(i) != 0 {
                // Only the total: the planes of a cell that sends nothing are never read.
                c.wsum.w(i, 0.0);
                continue;
            }
            let thaw = ramp(c.heat.r(i), s.freeze - 1.0, s.freeze + 1.0);
            let ice = 1.0 - thaw;
            let kk = k * (thaw + ice * s.ice_creep);
            let movable = (thaw * wa + ice * s.ice_creep * (wa - s.ice_stays).max(0.0)) * mob;
            let hi = c.height.r(i);
            let mut want = [0.0f32; 8];
            if x > 0 && y > 0 && x + 1 < w && y + 1 < h {
                // Inside the map (most cells): the same, with every neighbour read straight.
                macro_rules! to {
                    ($d:expr) => {{
                        let j = (i as isize + off[$d]) as usize;
                        if c.open.r(j) == 0 {
                            let drop = (hi - c.height.r(j)) + (wa - c.water.r(j));
                            if drop > 0.0 {
                                want[$d] = kk * W8[$d] * drop;
                            }
                        }
                    }};
                }
                to!(0);
                to!(1);
                to!(2);
                to!(3);
                to!(4);
                to!(5);
                to!(6);
                to!(7);
            } else {
                let (js, ok) = around(w, h, x, y, i, &off);
                for d in 0..8 {
                    if ok & (1 << d) == 0 {
                        continue;
                    }
                    let j = js[d];
                    if c.open.r(j) != 0 {
                        continue;
                    }
                    // Ground and water are compared separately, so the drop keeps the precision of the
                    // water depths instead of the rounding of a surface hundreds of metres up.
                    let drop = (hi - c.height.r(j)) + (wa - c.water.r(j));
                    if drop > 0.0 {
                        want[d] = kk * W8[d] * drop;
                    }
                }
            }
            let total = sum8(&want);
            let allowed = movable * (1.0 - 1e-6);
            let scale = if total > allowed && total > 0.0 { allowed / total } else { 1.0 };
            // (A vanishing depth can make the share overflow; then nothing dissolved leaves.)
            let dis = c.diss.r(i) / wa;
            let dis = if dis.is_finite() { dis } else { 0.0 };
            let mut f8 = [0.0f32; 8];
            let mut d8 = [0.0f32; 8];
            for d in 0..8 {
                let f = want[d] * scale;
                f8[d] = f;
                d8[d] = f * dis;
                c.out8.w(d * n + i, f);
            }
            c.wsum.w(i, sum8(&f8));
            c.wsum.w(n + i, sum8(&d8));
            c.wsum.w(2 * n + i, dis);
        }
    }
}

/// Each cell gives what it sends and takes what its neighbours send it; dissolved nutrients go
/// with the water in proportion.
pub fn run_in(c: &Ctx, band: usize, y0: usize, y1: usize) {
    let acc = c.acc(band);
    let n = c.n();
    let (w, h) = (c.w, c.h);
    let off = offsets(w);
    for y in y0..y1 {
        for x in 0..w {
            let i = y * w + x;
            if c.open.r(i) != 0 {
                continue;
            }
            let border = c.area_inner.r(i) == 0;
            let (mut iw, mut id) = ([0.0f32; 8], [0.0f32; 8]);
            if !border && x > 0 && y > 0 && x + 1 < w && y + 1 < h {
                // Inside the map and inside one area (most cells): the same sums with every
                // neighbour read straight, and nothing to write in the books.
                macro_rules! from {
                    ($d:expr) => {{
                        let j = (i as isize + off[$d]) as usize;
                        if c.wsum.r(j) > 0.0 {
                            let f = c.out8.r(OPP[$d] * n + j);
                            if f > 0.0 {
                                iw[$d] = f;
                                id[$d] = f * c.wsum.r(2 * n + j);
                            }
                        }
                    }};
                }
                from!(0);
                from!(1);
                from!(2);
                from!(3);
                from!(4);
                from!(5);
                from!(6);
                from!(7);
                let ws = c.wsum.r(i);
                let wv = (c.water.r(i) - ws) + sum8(&iw);
                let dv = (c.diss.r(i) - if ws > 0.0 { c.wsum.r(n + i) } else { 0.0 }) + sum8(&id);
                if c.trace_run.1 > 0 {
                    c.trace_run.add(i, wv.max(0.0) - c.water.r(i));
                }
                c.water.w(i, wv.max(0.0));
                c.diss.w(i, dv.max(0.0));
                continue;
            }
            let (js, ok) = around(w, h, x, y, i, &off);
            for d in 0..8 {
                if ok & (1 << d) == 0 {
                    continue;
                }
                let j = js[d];
                if c.wsum.r(j) <= 0.0 {
                    continue;
                }
                let f = c.out8.r(OPP[d] * n + j);
                if f > 0.0 {
                    iw[d] = f;
                    id[d] = f * c.wsum.r(2 * n + j);
                    if border {
                        c.cross(acc, F_RUN, j, i, f);
                        c.cross(acc, F_CARRY, j, i, id[d]);
                    }
                }
            }
            // Sums taken in mirror-symmetric pairs, so a world and its mirror image round alike.
            let wv = (c.water.r(i) - c.wsum.r(i)) + sum8(&iw);
            let dv = (c.diss.r(i) - if c.wsum.r(i) > 0.0 { c.wsum.r(n + i) } else { 0.0 }) + sum8(&id);
            if c.trace_run.1 > 0 {
                c.trace_run.add(i, wv.max(0.0) - c.water.r(i));
            }
            c.water.w(i, wv.max(0.0));
            c.diss.w(i, dv.max(0.0));
        }
    }
}

/// Groundwater moves by Darcy's rule toward lower water tables: flow proportional to the drop in
/// the table, the ground's conductivity (the lower of two layers in series, as the harmonic mean)
/// and the mean wet thickness. It is slow, so it runs with soil and plants. Laid out like the
/// surface flow (`gout8` in planes, sums in `gsum`), and skipped in open sea.
/// Before `gw_out`: each cell's water table (`tmp2`) and its groundwater over the room the ground
/// has for it (`tmp`), worked out once instead of once for each neighbour that reads them.
pub fn gw_prep(c: &Ctx, _band: usize, y0: usize, y1: usize) {
    for i in y0 * c.w..y1 * c.w {
        let (b, r) = c.gw_base(i);
        let q = c.gw.r(i) / r;
        c.tmp.w(i, q);
        c.tmp2.w(i, b + q);
    }
}

pub fn gw_out(c: &Ctx, _band: usize, y0: usize, y1: usize) {
    let dt = c.dt_life;
    let n = c.n();
    let inv_a = 1.0 / (c.cell_m * c.cell_m);
    let (w, h) = (c.w, c.h);
    let off = offsets(w);
    // The ground's conductivity between two materials (the harmonic mean, layers in series).
    let mut khs = [0.0f32; 16];
    for (k, v) in khs.iter_mut().enumerate() {
        let (ki, kj) = (c.cond[k / 4], c.cond[k % 4]);
        *v = 2.0 * ki * kj / (ki + kj).max(1e-12);
    }
    for y in y0..y1 {
        for x in 0..w {
            let i = y * w + x;
            let g = c.gw.r(i);
            if g <= 0.0 || c.open.r(i) != 0 {
                c.gsum.w(i, 0.0);
                continue;
            }
            // The table and the wet thickness over the room, as `gw_prep` left them.
            let ti = c.tmp2.r(i);
            let qi = c.tmp.r(i);
            let mi = c.mat.r(i) as usize;
            let (js, ok) = around(w, h, x, y, i, &off);
            let mut want = [0.0f32; 8];
            for d in 0..8 {
                if ok & (1 << d) == 0 {
                    continue;
                }
                let j = js[d];
                if c.open.r(j) != 0 {
                    continue;
                }
                let drop = ti - c.tmp2.r(j);
                if drop > 0.0 {
                    let kh = khs[mi * 4 + c.mat.r(j) as usize];
                    let thick = 0.5 * (qi + c.tmp.r(j));
                    want[d] = kh * thick * drop * dt * inv_a * W8[d];
                }
            }
            // Never more than a fifth of the water.
            let total = sum8(&want);
            let allowed = g * 0.2;
            let scale = if total > allowed && total > 0.0 { allowed / total } else { 1.0 };
            let dis = c.gdiss.r(i) / g;
            let dis = if dis.is_finite() { dis } else { 0.0 };
            let mut f8 = [0.0f32; 8];
            let mut d8 = [0.0f32; 8];
            for d in 0..8 {
                let f = want[d] * scale;
                f8[d] = f;
                d8[d] = f * dis;
                c.gout8.w(d * n + i, f);
            }
            c.gsum.w(i, sum8(&f8));
            c.gsum.w(n + i, sum8(&d8));
            c.gsum.w(2 * n + i, dis);
        }
    }
}

pub fn gw_in(c: &Ctx, band: usize, y0: usize, y1: usize) {
    let acc = c.acc(band);
    let n = c.n();
    let (w, h) = (c.w, c.h);
    let off = offsets(w);
    for y in y0..y1 {
        for x in 0..w {
            let i = y * w + x;
            if c.open.r(i) != 0 {
                continue;
            }
            let (js, ok) = around(w, h, x, y, i, &off);
            let (mut iw, mut id) = ([0.0f32; 8], [0.0f32; 8]);
            let border = c.area_inner.r(i) == 0;
            for d in 0..8 {
                if ok & (1 << d) == 0 {
                    continue;
                }
                let j = js[d];
                if c.gsum.r(j) <= 0.0 {
                    continue;
                }
                let f = c.gout8.r(OPP[d] * n + j);
                if f > 0.0 {
                    iw[d] = f;
                    id[d] = f * c.gsum.r(2 * n + j);
                    if border {
                        c.cross(acc, F_GW_RUN, j, i, f);
                        c.cross(acc, F_GW_CARRY, j, i, id[d]);
                    }
                }
            }
            let gv = (c.gw.r(i) - c.gsum.r(i)) + sum8(&iw);
            let dv = (c.gdiss.r(i) - if c.gsum.r(i) > 0.0 { c.gsum.r(n + i) } else { 0.0 }) + sum8(&id);
            c.gw.w(i, gv.max(0.0));
            c.gdiss.w(i, dv.max(0.0));
        }
    }
}

/// Heat settles toward what the sun, the season and the altitude give, and spreads to neighbours.
/// Water changes temperature more slowly than land. The new values go to a spare buffer.
pub fn heat_spread(c: &Ctx, band: usize, y0: usize, y1: usize) {
    // A copy of the settings: read through the shared pointer, every setting would be loaded again
    // after each write to the map (the compiler cannot tell they do not overlap).
    let s = &c.s().clone();
    let acc = c.acc(band);
    let dt = c.dt_air;
    let r = (s.heat_spread * dt / (c.cell_m * c.cell_m)).min(0.2);
    let (w, h) = (c.w, c.h);
    // The tallies are added to in the same order as always, but held in registers between
    // cells (through memory each add waited for the one before): warming and cooling for the
    // area of the run of cells now being worked, the sea's sum and count for the band.
    let mut cur = usize::MAX;
    let (mut warm, mut cool) = (0.0f64, 0.0f64);
    let (mut sea_sum, mut sea_n) = (acc.sea_sum, acc.sea_n);
    let sea_share = share(s.sea_mix, dt);
    for y in y0..y1 {
        for x in 0..w {
            let i = y * w + x;
            let here = c.heat.r(i);
            let l = if x > 0 { c.heat.r(i - 1) } else { here };
            let rr = if x + 1 < w { c.heat.r(i + 1) } else { here };
            let u = if y > 0 { c.heat.r(i - w) } else { here };
            let d = if y + 1 < h { c.heat.r(i + w) } else { here };
            let insol = c.sun * (s.insol_base + s.insol_lat * c.lat.r(i));
            let eq = crate::world::equilibrium(s, insol, c.lat.r(i), c.height.r(i) - c.sea, c.season);
            let deep = c.water.r(i) > s.water_deep;
            let settle = if here > s.hot_line { s.shed_hot } else if deep { s.settle_water } else { s.settle_land };
            let relax = (eq - here) * share(settle, dt);
            let mut v = here + relax + r * ((l + rr + u + d) - 4.0 * here);
            let a = c.area_of.r(i) as usize;
            if a != cur {
                if cur != usize::MAX {
                    acc.tab[F_WARM * NA + cur] = warm;
                    acc.tab[F_COOL * NA + cur] = cool;
                }
                cur = a;
                warm = acc.tab[F_WARM * NA + a];
                cool = acc.tab[F_COOL * NA + a];
            }
            if relax > 0.0 {
                warm += relax as f64;
            } else {
                cool += -relax as f64;
            }
            if c.is_sea(i) {
                v += (c.sea_t - here) * sea_share;
                sea_sum += here as f64;
                sea_n += 1.0;
            }
            c.tmp2.w(i, if c.fixed_heat.is_nan() { v } else { c.fixed_heat });
        }
    }
    if cur != usize::MAX {
        acc.tab[F_WARM * NA + cur] = warm;
        acc.tab[F_COOL * NA + cur] = cool;
    }
    acc.sea_sum = sea_sum;
    acc.sea_n = sea_n;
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
    // A copy of the settings: read through the shared pointer, every setting would be loaded again
    // after each write to the map (the compiler cannot tell they do not overlap).
    let s = &c.s().clone();
    let acc = c.acc(band);
    let dt = c.dt_air;
    for i in y0 * c.w..y1 * c.w {
        c.heat.w(i, c.tmp2.r(i));
        let t = c.heat.r(i);
        // What the air can hold stays the same until the next heat phase, so rain reads it from tmp2.
        let cap = capacity(s, t, c.height.r(i) - c.sea);
        c.tmp2.w(i, cap);
        let room = (cap - c.vapor.r(i)).max(0.0);
        if room <= 0.0 {
            continue;
        }
        let sea = c.is_sea(i);
        let wat = c.water.r(i);
        // Ice and open water blend over a degree either side of freezing, open water and bare
        // soil over the first centimetre of standing water, so no cell switches from one to the
        // other at a line.
        let thaw = ramp(t, s.freeze - 1.0, s.freeze + 1.0);
        let film = if sea { 1.0 } else { ramp(wat, 0.0, 0.01) };
        let mut left = room;
        if wat > 0.0 || sea {
            // Ice returns to the air slowly, more where the sun is strong; open water by warmth.
            let e = ((1.0 - thaw) * s.evap_ice * c.insolation(i) + thaw * s.evap_water * t.max(0.0)) * film * dt;
            let e = e.min(left);
            if e > 0.0 {
                if sea {
                    // What the sun lifts off the sea comes out of the ocean.
                    c.mv(acc, F_EVAP_SEA, i, e);
                } else {
                    let e = e.min(wat);
                    // What the water carried stays behind in the ground, in proportion.
                    let dk = c.diss.r(i) * (e / wat);
                    c.mv(acc, if thaw < 0.5 { F_EVAP_ICE } else { F_EVAP_FRESH }, i, e);
                    if dk > 0.0 {
                        c.mv(acc, F_DRY_LEAVE, i, dk);
                    }
                    left -= e;
                }
            }
        }
        if !sea && film < 1.0 && t > 0.0 {
            let m = c.moist.r(i);
            let hold = c.hold(i);
            // Plants pull water up and breathe it out, so planted ground dries faster.
            let leaf = 1.0 + (c.bio.r(i) / s.leaf_mass).min(1.0);
            let wet = ramp(m, 0.0, 2.0 * s.soil_dry_line);
            let e = (s.evap_soil * leaf * m * wet * t * (1.0 - film) * dt).min(m * hold).min(left);
            if e > 0.0 {
                c.mv(acc, F_EVAP_SOIL, i, e);
            }
        }
    }
}

/// The wind carries water in the air one sub-step: each cell keeps what does not leave and takes
/// a share from its upwind neighbours. Air from beyond the map edge carries `edge_vapour`.
pub fn blow(c: &Ctx, band: usize, y0: usize, y1: usize, _sub: usize) {
    // A copy of the settings: read through the shared pointer, every setting would be loaded again
    // after each write to the map (the compiler cannot tell they do not overlap).
    let s = &c.s().clone();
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
            let border = c.area_inner.r(i) == 0;
            let (ux, uy) = (x + sx, y + sy);
            let from_x = if ux >= 0 && ux < w {
                let j = (y * w + ux) as usize;
                let v = c.vapor.r(j);
                if border {
                    c.cross(acc, F_WIND, j, i, v * ax);
                }
                v
            } else {
                acc.pool[W_EDGE] -= (edge * ax) as f64;
                acc.rec(F_EDGE_IN, a, edge * ax);
                edge
            };
            let from_y = if uy >= 0 && uy < h {
                let j = (uy * w + x) as usize;
                let v = c.vapor.r(j);
                if border {
                    c.cross(acc, F_WIND, j, i, v * ay);
                }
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
    // A copy of the settings: read through the shared pointer, every setting would be loaded again
    // after each write to the map (the compiler cannot tell they do not overlap).
    let s = &c.s().clone();
    let acc = c.acc(band);
    let dt = c.dt_air / c.air_sub as f32;
    let forget = share(s.rain_memory, dt);
    for i in y0 * c.w..y1 * c.w {
        c.vapor.w(i, c.tmp.r(i));
        // What the air can hold, as `evaporate` worked it out this step (the heat has not changed since).
        let cap = c.tmp2.r(i);
        let v = c.vapor.r(i);
        let humid = v / cap;
        let mut fall = 0.0;
        if humid > 1.0 {
            fall += (v - cap) * share(s.rain_over, dt);
        }
        if humid > s.rain_humid {
            fall += v * share(s.rain_drizzle, dt) * ramp(humid, s.rain_humid, 1.0);
        }
        if c.no_rain {
            fall = 0.0;
        }
        if fall > 0.0 && c.trace_rain.1 > 0 {
            c.trace_rain.add(i, fall);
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
