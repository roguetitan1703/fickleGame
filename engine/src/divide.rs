// Law L10: division, and the end of a piece. The arithmetic is that of `lifecycle` in
// docs/spec/worked/L10.py, operation for operation. It is worked at the very start of a step,
// before law L9 and every other law, on the pieces in the order of their numbers.
//
// The pieces of a world are kept in the order of their numbers. A number can be free (a piece
// was removed), so the place of a piece in the world's order is not always its number. Bonds
// name pieces by their place in that order; whenever the order changes the bonds are written
// again.
//
// Bonds (law L3) are not in the lead's program. A bond of a dividing piece goes to the daughter
// in whose half its place lies (the half the bond is recorded on), and each place is written
// again from that daughter's centre: the place as a distance from the parent's centre, less the
// daughter's shift from it, put in the daughter's own frame. A bond of a removed piece is removed.
use crate::chem::{Chem, HEAT};
use crate::light::Lit;
use crate::makeup::{derive, Make};
use crate::pieces::{inframe, lever, Bond, Piece, CELL, Q};
use crate::turn::{direction, TAG};
use crate::genome::{copy_daughter, fingerprint, Copied, CopyLog, GMAX};
use crate::world::{World, COPY, GENOME, TURN};

/// What happened to a piece, for the recorder (`World::log_events`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// The piece `parent` divided at the centre `(x, y)`; the back daughter is `back`; each
    /// daughter holds `bf` and `bb` of built matter.
    Divide { step: u64, parent: u64, back: u64, parent_born: u64, x: i64, y: i64, bf: i64, bb: i64 },
    Remove { step: u64, n: u64, x: i64, y: i64, age: u64 },
    Refuse { step: u64, n: u64 },
}

/// The least built matter a daughter may hold.
pub const TMIN: i64 = 1 << 28;

struct Daughter {
    piece: Piece,
    pools: Vec<i64>,
    chem: Chem,
    lit: Lit,
    mk: Make,
    /// Law L12: the genome the daughter carries and the parts of its built B that are each gene's
    /// product (unused without `GENOME`).
    gid: u32,
    gp: [i64; GMAX],
}

/// What a bond needs to know of a piece that divided: where it was, and each daughter's
/// radius and shift from the parent's centre.
struct Div {
    r: i64,
    ax: i64,
    ay: i64,
    rf: i64,
    rb: i64,
    sf: (i64, i64),
    sb: (i64, i64),
    back: usize,
}

fn cell_of(world: &World, a: &Piece) -> usize {
    let (w, h) = (world.params.width as i64, world.params.height as i64);
    (a.y.div_euclid(CELL).clamp(0, h - 1) * w + a.x.div_euclid(CELL).rem_euclid(w)) as usize
}

fn compact<T>(v: &mut Vec<T>, gone: &[bool]) {
    let mut i = 0;
    v.retain(|_| {
        i += 1;
        !gone[i - 1]
    });
}

/// Parts (a) and (b) of law L10. Returns true if any piece was removed or divided.
pub fn lifecycle(world: &mut World) -> bool {
    let k = world.params.species as usize;
    let cn = (world.params.width * world.params.height) as usize;
    let wp = world.wp();
    let mut changed = false;

    // (a) the end of a piece: no built matter. Its pools go to the cell of its centre, its usable
    // energy to that cell as heat, and its number becomes free.
    let n0 = world.pieces.len();
    let genome = world.processes & GENOME != 0;
    let gone: Vec<bool> = (0..n0).map(|i| world.mk[i].on && world.chem[i].built.iter().sum::<i64>() == 0).collect();
    if gone.iter().any(|g| *g) {
        changed = true;
        for i in 0..n0 {
            if !gone[i] {
                continue;
            }
            let c = cell_of(world, &world.pieces[i]);
            for s in 0..k {
                world.cells[s * cn + c] += world.pools[i * k + s];
            }
            world.cells[HEAT * cn + c] += world.chem[i].e;
            if world.log_events {
                let (p, born) = (world.pieces[i], world.mk[i].born);
                world.events.push(Event::Remove { step: world.step, n: p.n, x: p.x, y: p.y, age: world.step - born });
            }
            world.free.push(world.pieces[i].n);
            world.removed += 1;
        }
        let mut map = vec![usize::MAX; n0];
        let mut at = 0;
        for i in 0..n0 {
            if !gone[i] {
                map[i] = at;
                at += 1;
            }
        }
        compact(&mut world.pieces, &gone);
        compact(&mut world.chem, &gone);
        compact(&mut world.lit, &gone);
        compact(&mut world.mk, &gone);
        if genome {
            compact(&mut world.gid, &gone);
            let mut i = 0;
            world.gp.retain(|_| {
                i += 1;
                !gone[(i - 1) / GMAX]
            });
        }
        let mut i = 0;
        world.pools.retain(|_| {
            i += 1;
            !gone[(i - 1) / k]
        });
        world.bonds.retain(|b| !gone[b.i] && !gone[b.j]);
        for b in world.bonds.iter_mut() {
            b.i = map[b.i];
            b.j = map[b.j];
        }
    }

    // (b) division, in the order of the numbers
    let m = world.pieces.len();
    let mut new: Vec<Daughter> = Vec::new();
    let mut divs: Vec<(usize, Div)> = Vec::new();
    // Law L11, part (c): the pieces that have a bond keep their axis; the others draw one.
    let turn = world.processes & TURN != 0;
    let mut bonded = vec![false; if turn { m } else { 0 }];
    if turn {
        for b in world.bonds.iter() {
            bonded[b.i] = true;
            bonded[b.j] = true;
        }
    }
    for i in 0..m {
        let mk = world.mk[i];
        if !mk.on || mk.divide_at == 0 || world.chem[i].built.iter().sum::<i64>() < mk.divide_at {
            continue;
        }
        let sh = mk.share;
        let built = world.chem[i].built;
        let fb = built.map(|v| (v * sh) >> 10);
        let bb = [built[0] - fb[0], built[1] - fb[1], built[2] - fb[2]];
        if fb.iter().sum::<i64>() < TMIN || bb.iter().sum::<i64>() < TMIN || m + new.len() >= world.max_pieces {
            world.refused += 1;
            if world.log_events {
                world.events.push(Event::Refuse { step: world.step, n: world.pieces[i].n });
            }
            continue;
        }
        if turn && !bonded[i] {
            let (tx, ty) = direction(crate::rnd::rnd(world.params.seed, world.step, world.pieces[i].n, TAG));
            world.pieces[i].ax = tx;
            world.pieces[i].ay = ty;
        }
        let r = world.pieces[i].r; // the parent's radius, from the step before
        let mut d = Daughter {
            piece: world.pieces[i],
            pools: world.pools[i * k..(i + 1) * k].to_vec(),
            chem: world.chem[i],
            lit: world.lit[i],
            mk,
            gid: 0,
            gp: [0; GMAX],
        };
        let mut copied: Option<(Copied, Copied, u32, u32)> = None;
        // Law L12: each part is shared like every other amount (the front daughter takes
        // `(P x sh) >> 10`), both carry the parent's genome and division is off in both until the
        // next tick. A piece without a genome divides as before.
        if genome && world.gid[i] != 0 {
            d.gid = world.gid[i];
            for g in 0..GMAX {
                let p = world.gp[i * GMAX + g];
                let f = (p * sh) >> 10;
                world.gp[i * GMAX + g] = f;
                d.gp[g] = p - f;
            }
            world.mk[i].divide_at = 0;
            d.mk.divide_at = 0;
            // Law L13: each daughter's genome is copied separately, the front daughter first, after
            // law L12's sharing. The table gains its entries in the order of the dividing pieces.
            if world.processes & COPY != 0 {
                let n = world.pieces[i].n;
                let pg = world.gid[i];
                let mut front = [0i64; GMAX];
                front.copy_from_slice(&world.gp[i * GMAX..(i + 1) * GMAX]);
                let (fg, fparts, cf) = copy_daughter(world, n, 0, pg, front);
                world.gid[i] = fg;
                world.gp[i * GMAX..(i + 1) * GMAX].copy_from_slice(&fparts);
                let (bg, bparts, cb) = copy_daughter(world, n, 1, pg, d.gp);
                d.gid = bg;
                d.gp = bparts;
                if world.log_events {
                    copied = Some((cf, cb, fg, bg));
                }
            }
        }
        for s in 0..k {
            let f = (world.pools[i * k + s] * sh) >> 10;
            d.pools[s] -= f;
            world.pools[i * k + s] = f;
        }
        let fe = (world.chem[i].e * sh) >> 10;
        d.chem.e = world.chem[i].e - fe;
        world.chem[i].e = fe;
        world.chem[i].built = fb;
        d.chem.built = bb;
        world.lit[i].lf = 0;
        world.lit[i].lb = 0;
        d.lit.lf = 0;
        d.lit.lb = 0;
        d.mk.born = world.step;
        let rf = derive(fb, mk.sw, mk.perm, mk.adh, mk.seal).r;
        let rb = derive(bb, mk.sw, mk.perm, mk.adh, mk.seal).r;
        let (px, py) = (world.pieces[i].x, world.pieces[i].y);
        let (ax, ay) = (world.pieces[i].ax, world.pieces[i].ay);
        let sf = ((ax * (r - rf)) / Q, (ay * (r - rf)) / Q);
        let sb = (-((ax * (r - rb)) / Q), -((ay * (r - rb)) / Q));
        world.pieces[i].x = (px + sf.0).rem_euclid(wp);
        world.pieces[i].y = py + sf.1;
        d.piece.x = (px + sb.0).rem_euclid(wp);
        d.piece.y = py + sb.1;
        world.free.sort();
        d.piece.n = if world.free.is_empty() {
            let top = world.pieces.iter().map(|p| p.n).chain(new.iter().map(|q| q.piece.n)).max().unwrap();
            top + 1
        } else {
            world.free.remove(0)
        };
        if world.log_events {
            world.events.push(Event::Divide {
                step: world.step,
                parent: world.pieces[i].n,
                back: d.piece.n,
                parent_born: mk.born,
                x: px,
                y: py,
                bf: fb.iter().sum(),
                bb: bb.iter().sum(),
            });
            if let Some((cf, cb, fg, bg)) = copied {
                let mut errors: Vec<(u64, crate::genome::CopyEv)> = cf.events.iter().map(|e| (0, *e)).collect();
                errors.extend(cb.events.iter().map(|e| (1, *e)));
                world.copy_log.push(CopyLog {
                    step: world.step,
                    parent: world.pieces[i].n,
                    back: d.piece.n,
                    fp: [fingerprint(&world.genomes[fg as usize - 1]), fingerprint(&world.genomes[bg as usize - 1])],
                    genes: [world.genomes[fg as usize - 1].len(), world.genomes[bg as usize - 1].len()],
                    errors,
                });
            }
        }
        divs.push((i, Div { r, ax, ay, rf, rb, sf, sb, back: m + new.len() }));
        new.push(d);
        world.divided += 1;
        changed = true;
    }
    if new.is_empty() {
        return changed;
    }

    // Bonds of the pieces that divided: each end goes to the daughter in whose half it lies.
    if !world.bonds.is_empty() {
        let mut of = vec![usize::MAX; m];
        for (di, (i, _)) in divs.iter().enumerate() {
            of[*i] = di;
        }
        for bd in world.bonds.iter_mut() {
            for end in 0..2 {
                let at = if end == 0 { bd.i } else { bd.j };
                if of[at] == usize::MAX {
                    continue;
                }
                let dv = &divs[of[at]].1;
                let front = if end == 0 { bd.fi } else { bd.fj };
                let parent = Piece { r: dv.r, ax: dv.ax, ay: dv.ay, ..Default::default() };
                let (rd, shift) = if front { (dv.rf, dv.sf) } else { (dv.rb, dv.sb) };
                let daughter = Piece { r: rd, ax: dv.ax, ay: dv.ay, ..Default::default() };
                for pl in bd.pl.iter_mut() {
                    let o = end * 2;
                    let (lx, ly) = lever(&parent, pl[o], pl[o + 1]);
                    let (p, q) = inframe(&daughter, lx - shift.0, ly - shift.1);
                    pl[o] = p;
                    pl[o + 1] = q;
                }
                let to = if front { at } else { dv.back };
                if end == 0 {
                    bd.i = to;
                } else {
                    bd.j = to;
                }
            }
        }
    }

    // The pieces in the order of their numbers again.
    let total = m + new.len();
    let mut order: Vec<(u64, usize)> = Vec::with_capacity(total);
    for i in 0..m {
        order.push((world.pieces[i].n, i));
    }
    for (j, d) in new.iter().enumerate() {
        order.push((d.piece.n, m + j));
    }
    order.sort_unstable();
    let mut pos = vec![0usize; total];
    for (at, (_, e)) in order.iter().enumerate() {
        pos[*e] = at;
    }
    let mut pieces = Vec::with_capacity(total);
    let mut chem = Vec::with_capacity(total);
    let mut lit = Vec::with_capacity(total);
    let mut mkv = Vec::with_capacity(total);
    let mut gids: Vec<u32> = Vec::with_capacity(if genome { total } else { 0 });
    let mut gps: Vec<i64> = Vec::with_capacity(if genome { total * GMAX } else { 0 });
    let mut pools = Vec::with_capacity(total * k);
    for (_, e) in &order {
        if *e < m {
            pieces.push(world.pieces[*e]);
            chem.push(world.chem[*e]);
            lit.push(world.lit[*e]);
            mkv.push(world.mk[*e]);
            if genome {
                gids.push(world.gid[*e]);
                gps.extend_from_slice(&world.gp[*e * GMAX..(*e + 1) * GMAX]);
            }
            pools.extend_from_slice(&world.pools[*e * k..(*e + 1) * k]);
        } else {
            let d = &new[*e - m];
            pieces.push(d.piece);
            chem.push(d.chem);
            lit.push(d.lit);
            mkv.push(d.mk);
            if genome {
                gids.push(d.gid);
                gps.extend_from_slice(&d.gp);
            }
            pools.extend_from_slice(&d.pools);
        }
    }
    world.pieces = pieces;
    world.chem = chem;
    world.lit = lit;
    world.mk = mkv;
    if genome {
        world.gid = gids;
        world.gp = gps;
    }
    world.pools = pools;
    if !world.bonds.is_empty() {
        for bd in world.bonds.iter_mut() {
            let (i, j) = (pos[bd.i], pos[bd.j]);
            if i < j {
                bd.i = i;
                bd.j = j;
            } else {
                // the two ends change places; so do the two places of the bond, since the
                // place with the other sign across the line is the one seen from the other end
                let old = bd.pl;
                bd.pl = [[old[1][2], old[1][3], old[1][0], old[1][1]], [old[0][2], old[0][3], old[0][0], old[0][1]]];
                let f = bd.fi;
                bd.fi = bd.fj;
                bd.fj = f;
                bd.i = j;
                bd.j = i;
            }
        }
        world.bonds.sort_unstable_by_key(|b: &Bond| (b.i, b.j));
    }
    changed
}
