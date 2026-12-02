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
    Some(Pair { c, fx, fy, n, o })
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
}

/// Total force on piece `i` (contacts, floor, surface, weight), the sum of its covers,
/// and the signed push of the walls. `buf` receives (cover, ux, uy) of each neighbour.
pub fn forces(i: usize, pieces: &[Piece], grid: &Grid, ctx: &Ctx, buf: &mut Vec<(i64, i64, i64)>) -> Forces {
    let a = &pieces[i];
    let (mut fx, mut fy, mut cov) = (0i64, 0i64, 0i64);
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
        }
    });
    let (wy, wall, _) = walls(a, ctx);
    fy += wy;
    fy += a.w;
    Forces { fx, fy, cov, wall }
}

/// New state of piece `i` from the old pieces, and the number of moves cut short.
pub fn update_piece(i: usize, pieces: &[Piece], grid: &Grid, ctx: &Ctx, buf: &mut Vec<(i64, i64, i64)>) -> (Piece, u64) {
    let a = &pieces[i];
    let f = forces(i, pieces, grid, ctx, buf);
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
    };
    (p, cut)
}

/// The step for all pieces. Returns the moves cut short.
pub fn step_all(old: &[Piece], new: &mut Vec<Piece>, ctx: &Ctx, threads: usize, single: bool) -> u64 {
    let n = old.len();
    new.clear();
    new.resize(n, Piece::default());
    if n == 0 {
        return 0;
    }
    let t0 = std::time::Instant::now();
    let grid = Grid::build(old, ctx.wp, ctx.yf, single);
    GRID_NS.fetch_add(t0.elapsed().as_nanos() as u64, std::sync::atomic::Ordering::Relaxed);
    let t = threads.max(1).min(n);
    let work = |i0: usize, out: &mut [Piece]| -> u64 {
        let mut buf = Vec::new();
        let mut cut = 0;
        for (k, slot) in out.iter_mut().enumerate() {
            let (p, c) = update_piece(i0 + k, old, &grid, ctx, &mut buf);
            *slot = p;
            cut += c;
        }
        cut
    };
    if t == 1 {
        return work(0, &mut new[..]);
    }
    let mut total = 0;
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
            total += h.join().unwrap();
        }
    });
    total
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
