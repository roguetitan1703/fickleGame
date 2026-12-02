use crate::rnd::rnd;

/// Time spent finding neighbours (building the grid), summed over steps; for timing only.
pub static GRID_NS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

pub const CELL: i64 = 65536;
pub const ONE: i64 = 1024;
pub const M: i64 = 4096;
pub const CONTACT: i64 = 256;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Piece {
    pub n: u64,
    pub x: i64,
    pub y: i64,
    pub r: i64,
    pub w: i64,
    pub s: i64,
    pub ux: i64,
    pub uy: i64,
    pub qx: i64,
    pub qy: i64,
    /// Law L3: the axis (unit vector at scale Q), the turning remainder, and the adhesion
    /// of the front and back halves.
    pub ax: i64,
    pub ay: i64,
    pub qt: i64,
    pub af: i64,
    pub ab: i64,
    /// Law L4: the passage the piece leaves to what spreads (0 to 1,024; 1,024 is none cut),
    /// and the permeability of the front and back half (0 to 1,024).
    pub pt: u16,
    pub pf: u16,
    pub pb: u16,
}

pub const Q: i64 = 1 << 30;
pub const BSC: i64 = 1 << 15;
pub const SUNIT: i64 = 1 << 16;
pub const WIDTH: i64 = 4;

/// A bond (law L3). `pl[k]` holds `pi, qi, pj, qj` of place k (k = 0 is sign +1 first);
/// `fi`, `fj` say whether the bond sits on the front half of piece `i`, `j`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bond {
    pub i: usize,
    pub j: usize,
    pub pl: [[i64; 4]; 2],
    pub fi: bool,
    pub fj: bool,
}

/// The bonds of a step, with a per-piece index into them.
#[derive(Default, Debug)]
pub struct Bonds {
    pub list: Vec<Bond>,
    start: Vec<u32>,
    idx: Vec<u32>,
}

impl Bonds {
    /// The list with no index yet; `index` must be called before it is used.
    pub fn unindexed(list: Vec<Bond>) -> Bonds {
        Bonds { list, start: Vec::new(), idx: Vec::new() }
    }

    pub fn from_list(list: Vec<Bond>, n: usize) -> Bonds {
        let mut b = Bonds { list, start: Vec::new(), idx: Vec::new() };
        b.index(n);
        b
    }

    pub fn index(&mut self, n: usize) {
        self.start.clear();
        self.idx.clear();
        if self.list.is_empty() {
            return;
        }
        self.start.resize(n + 1, 0);
        for b in &self.list {
            self.start[b.i + 1] += 1;
            self.start[b.j + 1] += 1;
        }
        for k in 0..n {
            self.start[k + 1] += self.start[k];
        }
        self.idx.resize(self.list.len() * 2, 0);
        let mut fill = self.start.clone();
        for (k, b) in self.list.iter().enumerate() {
            self.idx[fill[b.i] as usize] = k as u32;
            fill[b.i] += 1;
            self.idx[fill[b.j] as usize] = k as u32;
            fill[b.j] += 1;
        }
    }

    fn of(&self, i: usize) -> &[u32] {
        if self.start.is_empty() {
            &[]
        } else {
            &self.idx[self.start[i] as usize..self.start[i + 1] as usize]
        }
    }

    fn has(&self, i: usize, j: usize) -> bool {
        self.of(i).iter().any(|&k| {
            let b = &self.list[k as usize];
            b.i == i && b.j == j
        })
    }
}

/// What the pieces of a step report about bonds: new candidates and the indices of bonds
/// that broke (each reported once, by its lower piece).
#[derive(Default)]
pub struct StepOut {
    pub new_bonds: Vec<Bond>,
    pub broken: Vec<u32>,
}

/// Remove the broken bonds and add the new ones, keeping the list in order of (lower, higher).
/// Returns (formed, broken).
pub fn apply_bonds(list: &mut Vec<Bond>, mut new: Vec<Bond>, mut broken: Vec<u32>) -> (u64, u64) {
    broken.sort_unstable();
    broken.dedup();
    let nb = broken.len();
    if nb > 0 {
        let (mut k, mut bi) = (0u32, 0usize);
        list.retain(|_| {
            let drop = bi < nb && broken[bi] == k;
            if drop {
                bi += 1;
            }
            k += 1;
            !drop
        });
    }
    let nn = new.len();
    if nn > 0 {
        list.append(&mut new);
        list.sort_unstable_by_key(|b| (b.i, b.j));
    }
    (nn as u64, nb as u64)
}

/// Exact floor of the square root, integers only.
pub fn isqrt(v: u64) -> u64 {
    if v < 2 {
        return v;
    }
    let bits = 64 - v.leading_zeros();
    let mut x: u64 = 1u64 << ((bits + 1) / 2);
    loop {
        let y = (x + v / x) / 2;
        if y >= x {
            return x;
        }
        x = y;
    }
}

#[derive(Clone, Copy)]
pub struct Ctx {
    pub wp: i64,
    pub yf: i64,
    pub seed: u64,
    pub step: u64,
    pub kfac: i64,
}

fn mul_div(n: i64, dx: i64, d: i64) -> i64 {
    match n.checked_mul(dx) {
        Some(v) => v / d,
        None => ((n as i128 * dx as i128) / d as i128) as i64,
    }
}

/// What a pair does, seen from piece `a`: the cover share of `b` in `a`'s surroundings,
/// the force on `a`, and the contact (n, o) (zero when not overlapping).
pub struct Pair {
    pub c: i64,
    pub fx: i64,
    pub fy: i64,
    pub n: i64,
    pub o: i64,
    pub dx: i64,
    pub dy: i64,
    pub d: i64,
    pub g: i64,
}

pub fn pair(a: &Piece, b: &Piece, ctx: &Ctx) -> Option<Pair> {
    let mut dx = b.x - a.x;
    let half = ctx.wp / 2;
    if dx > half {
        dx -= ctx.wp;
    } else if dx < -half {
        dx += ctx.wp;
    }
    let dy = b.y - a.y;
    let rsum = a.r + b.r;
    let h = a.r.min(b.r) / 4;
    if dx.abs() > rsum + h || dy.abs() > rsum + h {
        return None;
    }
    let d = isqrt((dx * dx + dy * dy) as u64) as i64;
    let g = d - rsum;
    if g >= h {
        return None;
    }
    let t = if g <= 0 { h } else { h - g };
    let c = (ONE * b.r * t) / (3 * rsum * h);
    let (mut fx, mut fy, mut n, mut o) = (0, 0, 0, 0);
    if g < 0 {
        o = -g;
        let rr = (a.r * b.r) / rsum;
        let k = (ctx.kfac * rr) / M;
        let sij = (2 * a.s * b.s) / (a.s + b.s);
        n = (sij * k * o) / ONE;
        if d > 0 {
            fx = -mul_div(n, dx, d);
            fy = -mul_div(n, dy, d);
        } else {
            let (lo, hi) = if a.n < b.n { (a.n, b.n) } else { (b.n, a.n) };
            let bit = rnd(ctx.seed, ctx.step, lo, hi) & 1;
            let on_higher = if bit == 1 { n } else { -n };
            fx = if a.n < b.n { -on_higher } else { on_higher };
        }
    }
    Some(Pair { c, fx, fy, n, o, dx, dy, d, g })
}

fn lever(a: &Piece, p: i64, q: i64) -> (i64, i64) {
    let wx = p * a.ax - q * a.ay;
    let wy = p * a.ay + q * a.ax;
    (mul_div(a.r, wx, Q * BSC), mul_div(a.r, wy, Q * BSC))
}

fn inframe(a: &Piece, lx: i64, ly: i64) -> (i64, i64) {
    let p = mul_div(lx * a.ax + ly * a.ay, BSC, a.r * Q);
    let q = mul_div(ly * a.ax - lx * a.ay, BSC, a.r * Q);
    (p, q)
}

/// A new bond for the pair (a lower, b higher) if its facing halves both have adhesion.
fn try_form(a: &Piece, b: &Piece, p: &Pair) -> Option<Bond> {
    let (dx, dy, d) = (p.dx, p.dy, p.d);
    let aw = a.r.min(b.r) / WIDTH;
    let mut pl = [[0i64; 4]; 2];
    for (k, sgn) in [1i64, -1i64].iter().enumerate() {
        let lix = (a.r * dx - sgn * aw * dy) / d;
        let liy = (a.r * dy + sgn * aw * dx) / d;
        let ljx = (-b.r * dx - sgn * aw * dy) / d;
        let ljy = (-b.r * dy + sgn * aw * dx) / d;
        let (pi, qi) = inframe(a, lix, liy);
        let (pj, qj) = inframe(b, ljx, ljy);
        pl[k] = [pi, qi, pj, qj];
    }
    let pmi = pl[0][0] + pl[1][0];
    let pmj = pl[0][2] + pl[1][2];
    let ha = if pmi >= 0 { a.af } else { a.ab };
    let hb = if pmj >= 0 { b.af } else { b.ab };
    if ha.min(hb) > 0 {
        Some(Bond { i: a.n as usize, j: b.n as usize, pl, fi: pmi >= 0, fj: pmj >= 0 })
    } else {
        None
    }
}

/// What a bond does to piece `me` (one of its two): None if it breaks, otherwise the force on
/// `me` and the torque on `me`. The two pieces get exactly opposite forces.
pub fn bond_effect(bd: &Bond, p: &[Piece], ctx: &Ctx, me: usize) -> Option<(i64, i64, i64)> {
    let a = &p[bd.i];
    let b = &p[bd.j];
    let mut dx = b.x - a.x;
    let half = ctx.wp / 2;
    if dx > half {
        dx -= ctx.wp;
    } else if dx < -half {
        dx += ctx.wp;
    }
    let dy = b.y - a.y;
    let d = isqrt((dx * dx + dy * dy) as u64) as i64;
    let rsum = a.r + b.r;
    let rr = (a.r * b.r) / rsum;
    let sij = (2 * a.s * b.s) / (a.s + b.s);
    let kb = (sij * ((ctx.kfac * rr) / M)) / (4 * ONE);
    let ha = if bd.fi { a.af } else { a.ab };
    let hb = if bd.fj { b.af } else { b.ab };
    let sg = ha.min(hb) * SUNIT;
    let (mut sfx, mut sfy, mut tqi, mut tqj) = (0i64, 0i64, 0i64, 0i64);
    for pl in &bd.pl {
        let (lix, liy) = lever(a, pl[0], pl[1]);
        let (ljx, ljy) = lever(b, pl[2], pl[3]);
        let ex = dx + ljx - lix;
        let ey = dy + ljy - liy;
        let (mut enx, mut eny, mut en) = (0i64, 0i64, 0i64);
        if d > 0 {
            en = (ex * dx + ey * dy) / d;
            enx = mul_div(en, dx, d);
            eny = mul_div(en, dy, d);
        }
        let etx = ex - enx;
        let ety = ey - eny;
        if en < 0 {
            enx = 0;
            eny = 0;
        }
        let fx = kb * (enx + etx);
        let fy = kb * (eny + ety);
        let f2 = (fx as i128) * (fx as i128) + (fy as i128) * (fy as i128);
        if 4 * f2 > (sg as i128) * (sg as i128) {
            return None;
        }
        sfx += fx;
        sfy += fy;
        tqi += lix * fy - liy * fx;
        tqj += ljx * (-fy) - ljy * (-fx);
    }
    if me == bd.i {
        Some((sfx, sfy, tqi))
    } else {
        Some((-sfx, -sfy, tqj))
    }
}

/// Floor and surface: (push on y, signed wall sum, energy term).
pub fn walls(a: &Piece, ctx: &Ctx) -> (i64, i64, i128) {
    let k = (ctx.kfac * a.r) / M;
    let mut fy = 0;
    let mut wall = 0;
    let mut energy: i128 = 0;
    let o = a.y + a.r - ctx.yf;
    if o > 0 {
        let n = (a.s * k * o) / ONE;
        fy -= n;
        wall -= n;
        energy += n as i128 * o as i128;
    }
    let o = a.r - a.y;
    if o > 0 {
        let n = (a.s * k * o) / ONE;
        fy += n;
        wall += n;
        energy += n as i128 * o as i128;
    }
    (fy, wall, energy)
}

pub struct Grid {
    nx: usize,
    ny: usize,
    bw: i64,
    bh: i64,
    start: Vec<u32>,
    items: Vec<u32>,
}

impl Grid {
    fn cell_of(&self, x: i64, y: i64) -> (usize, usize) {
        let bx = ((x / self.bw) as usize).min(self.nx - 1);
        let by = y.div_euclid(self.bh).clamp(0, self.ny as i64 - 1) as usize;
        (bx, by)
    }

    pub fn build(pieces: &[Piece], wp: i64, yf: i64, single: bool) -> Grid {
        let rmax = pieces.iter().map(|p| p.r).max().unwrap_or(1);
        let reach = (9 * rmax + 3) / 4;
        let (nx, ny) = if single {
            (1usize, 1usize)
        } else {
            (((wp / reach).max(1)) as usize, ((yf / reach) + 1).max(1) as usize)
        };
        let mut g = Grid {
            nx,
            ny,
            bw: wp / nx as i64,
            bh: reach,
            start: vec![0; nx * ny + 1],
            items: vec![0; pieces.len()],
        };
        let cells: Vec<usize> = pieces
            .iter()
            .map(|p| {
                let (bx, by) = g.cell_of(p.x, p.y);
                by * nx + bx
            })
            .collect();
        for &c in &cells {
            g.start[c + 1] += 1;
        }
        for i in 0..nx * ny {
            g.start[i + 1] += g.start[i];
        }
        let mut fill = g.start.clone();
        for (i, &c) in cells.iter().enumerate() {
            g.items[fill[c] as usize] = i as u32;
            fill[c] += 1;
        }
        g
    }

    pub fn for_each<F: FnMut(usize)>(&self, x: i64, y: i64, mut f: F) {
        let (bx, by) = self.cell_of(x, y);
        let mut xs = [0usize; 3];
        let mut nxs = 0;
        for k in [self.nx + bx - 1, bx, bx + 1] {
            let c = k % self.nx;
            if !xs[..nxs].contains(&c) {
                xs[nxs] = c;
                nxs += 1;
            }
        }
        let y0 = by.saturating_sub(1);
        let y1 = (by + 1).min(self.ny - 1);
        for yy in y0..=y1 {
            for &xx in &xs[..nxs] {
                let c = yy * self.nx + xx;
                for k in self.start[c]..self.start[c + 1] {
                    f(self.items[k as usize] as usize);
                }
            }
        }
    }
}

pub struct Forces {
    pub fx: i64,
    pub fy: i64,
    pub cov: i64,
    pub wall: i64,
    pub tq: i64,
}

/// Total force on piece `i` (contacts, floor, surface, weight), the sum of its covers,
/// and the signed push of the walls. `buf` receives (cover, ux, uy) of each neighbour.
pub fn forces(
    i: usize,
    pieces: &[Piece],
    grid: &Grid,
    bonds: &Bonds,
    ctx: &Ctx,
    buf: &mut Vec<(i64, i64, i64)>,
    out: &mut StepOut,
) -> Forces {
    let a = &pieces[i];
    let (mut fx, mut fy, mut cov, mut tq) = (0i64, 0i64, 0i64, 0i64);
    buf.clear();
    grid.for_each(a.x, a.y, |j| {
        if j == i {
            return;
        }
        let b = &pieces[j];
        if let Some(p) = pair(a, b, ctx) {
            cov += p.c;
            buf.push((p.c, b.ux, b.uy));
            fx += p.fx;
            fy += p.fy;
            if j > i
                && p.g <= 0
                && p.d > 0
                && (a.af > 0 || a.ab > 0)
                && (b.af > 0 || b.ab > 0)
                && !bonds.has(i, j)
            {
                if let Some(bd) = try_form(a, b, &p) {
                    out.new_bonds.push(bd);
                }
            }
        }
    });
    for &k in bonds.of(i) {
        let bd = &bonds.list[k as usize];
        match bond_effect(bd, pieces, ctx, i) {
            None => {
                if bd.i == i {
                    out.broken.push(k);
                }
            }
            Some((bx, by, bt)) => {
                fx += bx;
                fy += by;
                tq += bt;
            }
        }
    }
    let (wy, wall, _) = walls(a, ctx);
    fy += wy;
    fy += a.w;
    Forces { fx, fy, cov, wall, tq }
}

/// New state of piece `i` from the old pieces, and the number of moves cut short.
pub fn update_piece(
    i: usize,
    pieces: &[Piece],
    grid: &Grid,
    bonds: &Bonds,
    ctx: &Ctx,
    buf: &mut Vec<(i64, i64, i64)>,
    out: &mut StepOut,
) -> (Piece, u64) {
    let f = forces(i, pieces, grid, bonds, ctx, buf, out);
    finish_piece(&pieces[i], &f, buf, ctx)
}

/// Where the time of a piece update goes (`--split` of `fe bench-pieces`): nanoseconds summed
/// over all threads and steps. a neighbours, b contacts and covers (law L2), c forces of bonds,
/// d candidates for new bonds, e movement and turning, f..: work on one thread between the
/// parallel parts (grid build, copying the new pieces, indexing the bonds, merging the lists).
pub static SPLIT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub static SPLIT_NS: [std::sync::atomic::AtomicU64; 9] = [const { std::sync::atomic::AtomicU64::new(0) }; 9];

#[derive(Default, Clone, Copy)]
pub struct SplitNs {
    pub a: u64,
    pub b: u64,
    pub c: u64,
    pub d: u64,
    pub e: u64,
}

impl SplitNs {
    pub fn flush(&self) {
        use std::sync::atomic::Ordering::Relaxed;
        SPLIT_NS[0].fetch_add(self.a, Relaxed);
        SPLIT_NS[1].fetch_add(self.b, Relaxed);
        SPLIT_NS[2].fetch_add(self.c, Relaxed);
        SPLIT_NS[3].fetch_add(self.d, Relaxed);
        SPLIT_NS[4].fetch_add(self.e, Relaxed);
    }
}

/// The same as `update_piece`, with its parts timed. Gives the same piece and the same lists.
#[allow(clippy::too_many_arguments)]
pub fn update_piece_timed(
    i: usize,
    pieces: &[Piece],
    grid: &Grid,
    bonds: &Bonds,
    ctx: &Ctx,
    buf: &mut Vec<(i64, i64, i64)>,
    out: &mut StepOut,
    cand: &mut Vec<usize>,
    pend: &mut Vec<(usize, Pair)>,
    sp: &mut SplitNs,
) -> (Piece, u64) {
    use std::time::Instant;
    let a = &pieces[i];
    let (mut fx, mut fy, mut cov, mut tq) = (0i64, 0i64, 0i64, 0i64);
    let t0 = Instant::now();
    buf.clear();
    cand.clear();
    pend.clear();
    grid.for_each(a.x, a.y, |j| cand.push(j));
    let t1 = Instant::now();
    for &j in cand.iter() {
        if j == i {
            continue;
        }
        let b = &pieces[j];
        if let Some(p) = pair(a, b, ctx) {
            cov += p.c;
            buf.push((p.c, b.ux, b.uy));
            fx += p.fx;
            fy += p.fy;
            if j > i && p.g <= 0 && p.d > 0 && (a.af > 0 || a.ab > 0) && (b.af > 0 || b.ab > 0) {
                pend.push((j, p));
            }
        }
    }
    let t2 = Instant::now();
    for &k in bonds.of(i) {
        let bd = &bonds.list[k as usize];
        match bond_effect(bd, pieces, ctx, i) {
            None => {
                if bd.i == i {
                    out.broken.push(k);
                }
            }
            Some((bx, by, bt)) => {
                fx += bx;
                fy += by;
                tq += bt;
            }
        }
    }
    let t3 = Instant::now();
    for (j, p) in pend.iter() {
        if !bonds.has(i, *j) {
            if let Some(bd) = try_form(a, &pieces[*j], p) {
                out.new_bonds.push(bd);
            }
        }
    }
    let t4 = Instant::now();
    let (wy, wall, _) = walls(a, ctx);
    fy += wy;
    fy += a.w;
    let f = Forces { fx, fy, cov, wall, tq };
    let r = finish_piece(a, &f, buf, ctx);
    let t5 = Instant::now();
    sp.a += (t1 - t0).as_nanos() as u64;
    sp.b += (t2 - t1).as_nanos() as u64;
    sp.c += (t3 - t2).as_nanos() as u64;
    sp.d += (t4 - t3).as_nanos() as u64;
    sp.e += (t5 - t4).as_nanos() as u64;
    r
}

#[inline(always)]
fn finish_piece(a: &Piece, f: &Forces, buf: &[(i64, i64, i64)], ctx: &Ctx) -> (Piece, u64) {
    let den = ONE * a.r;
    let (mut sx, mut sy) = (0i64, 0i64);
    for &(c0, ox, oy) in buf.iter() {
        let mut c = c0;
        if f.cov > ONE {
            c = (c * ONE) / f.cov;
        }
        sx += c * ox;
        sy += c * oy;
    }
    let numx = f.fx * M + a.r * sx + a.qx;
    let numy = f.fy * M + a.r * sy + a.qy;
    let mut ddx = numx / den;
    let mut ddy = numy / den;
    let mut qx = numx - ddx * den;
    let mut qy = numy - ddy * den;
    let cap = a.r / 8;
    let mut cut = 0u64;
    if ddx.abs() > cap {
        ddx = if ddx > 0 { cap } else { -cap };
        qx = 0;
        cut += 1;
    }
    if ddy.abs() > cap {
        ddy = if ddy > 0 { cap } else { -cap };
        qy = 0;
        cut += 1;
    }
    // Turning (law L3): the torque moves the surface as a force of torque / r would.
    let (mut nax, mut nay, mut nqt) = (a.ax, a.ay, a.qt);
    if f.tq != 0 || a.qt != 0 || a.ax != Q || a.ay != 0 {
        let numt = (f.tq / a.r) * M + a.qt;
        let mut st = numt / den;
        nqt = numt - st * den;
        if st.abs() > cap {
            st = if st > 0 { cap } else { -cap };
            nqt = 0;
            cut += 1;
        }
        let wq = (st * Q) / a.r;
        let tx = a.ax - (a.ay * wq) / Q;
        let ty = a.ay + (a.ax * wq) / Q;
        let nn = isqrt((tx * tx + ty * ty) as u64) as i64;
        nax = (tx * Q) / nn;
        nay = (ty * Q) / nn;
    }
    let p = Piece {
        n: a.n,
        x: (a.x + ddx).rem_euclid(ctx.wp),
        y: a.y + ddy,
        r: a.r,
        w: a.w,
        s: a.s,
        ux: ddx,
        uy: ddy,
        qx,
        qy,
        ax: nax,
        ay: nay,
        qt: nqt,
        af: a.af,
        ab: a.ab,
        pt: a.pt,
        pf: a.pf,
        pb: a.pb,
    };
    (p, cut)
}

/// The step for all pieces. Returns the moves cut short and what the bonds did.
pub fn step_all(
    old: &[Piece],
    new: &mut Vec<Piece>,
    ctx: &Ctx,
    bonds: &Bonds,
    threads: usize,
    single: bool,
) -> (u64, StepOut) {
    let n = old.len();
    new.clear();
    new.resize(n, Piece::default());
    if n == 0 {
        return (0, StepOut::default());
    }
    let t0 = std::time::Instant::now();
    let grid = Grid::build(old, ctx.wp, ctx.yf, single);
    GRID_NS.fetch_add(t0.elapsed().as_nanos() as u64, std::sync::atomic::Ordering::Relaxed);
    let t = threads.max(1).min(n);
    let work = |i0: usize, out: &mut [Piece]| -> (u64, StepOut) {
        let mut buf = Vec::new();
        let mut so = StepOut::default();
        let mut cut = 0;
        for (k, slot) in out.iter_mut().enumerate() {
            let (p, c) = update_piece(i0 + k, old, &grid, bonds, ctx, &mut buf, &mut so);
            *slot = p;
            cut += c;
        }
        (cut, so)
    };
    if t == 1 {
        return work(0, &mut new[..]);
    }
    let mut total = 0;
    let mut all = StepOut::default();
    std::thread::scope(|sc| {
        let mut rest: &mut [Piece] = &mut new[..];
        let mut hs = Vec::new();
        for k in 0..t {
            let i0 = k * n / t;
            let i1 = (k + 1) * n / t;
            let (head, tail) = rest.split_at_mut(i1 - i0);
            rest = tail;
            let work = &work;
            hs.push(sc.spawn(move || work(i0, head)));
        }
        for h in hs {
            let (c, mut so) = h.join().unwrap();
            total += c;
            all.new_bonds.append(&mut so.new_bonds);
            all.broken.append(&mut so.broken);
        }
    });
    (total, all)
}

/// Number of (piece, neighbour) pairs inside each other's reach (|dx|, |dy| <= R + h).
pub fn count_reach(pieces: &[Piece], ctx: &Ctx) -> u64 {
    let grid = Grid::build(pieces, ctx.wp, ctx.yf, false);
    let mut total = 0u64;
    for (i, a) in pieces.iter().enumerate() {
        grid.for_each(a.x, a.y, |j| {
            if j == i {
                return;
            }
            let b = &pieces[j];
            let mut dx = b.x - a.x;
            let half = ctx.wp / 2;
            if dx > half {
                dx -= ctx.wp;
            } else if dx < -half {
                dx += ctx.wp;
            }
            let dy = b.y - a.y;
            let reach = a.r + b.r + a.r.min(b.r) / 4;
            if dx.abs() <= reach && dy.abs() <= reach {
                total += 1;
            }
        });
    }
    total
}
