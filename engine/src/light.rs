// Law L6: light. Direct light down a line from every cell of the top row, scattered light along
// eight directions, pieces capturing part of what crosses the cells they cover. The arithmetic
// is that of docs/spec/worked/L6.py, operation for operation.
//
// Every line is independent of every other line. A thread works a set of lines and writes what
// each cell of a line made into a buffer in the order of the lines; a second pass puts those
// buffers in the order of the cells. What a piece captured is summed by each thread in its own
// accumulators and the accumulators are added at the end: integer sums, in any order. So the
// result does not depend on the number of threads.
use crate::pieces::CELL;
use crate::world::{World, SCATTER};
use std::sync::atomic::AtomicU64;

/// Time spent (nanoseconds, all runs of this process) in the cover of cells, in direct light
/// and in scattered light. For `fe bench-pieces --light`.
pub static COVER_NS: AtomicU64 = AtomicU64::new(0);
pub static DIRECT_NS: AtomicU64 = AtomicU64::new(0);
pub static SCATTER_NS: AtomicU64 = AtomicU64::new(0);

pub const LIMIT: i64 = 1 << 46;
/// Path through one cell, in 1,024ths of a cell, by sideways half cells for each row down.
const PL: [i64; 3] = [1024, 1145, 1448];
/// The eight directions of scattered light, (dx, dy), y downward.
const DIRS: [(i64, i64); 8] = [(0, 1), (0, -1), (1, 0), (-1, 0), (1, 1), (-1, 1), (1, -1), (-1, -1)];

/// What a piece holds for law L6: for each waveband what it captures, absorbs as heat and
/// scatters (in 1,024ths), and what it captured in the last step by its front and back half.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Lit {
    pub opt: [[i64; 3]; 2],
    pub lf: i64,
    pub lb: i64,
}

impl Lit {
    pub fn any(&self) -> bool {
        self.opt.iter().flatten().any(|v| *v > 0) || self.lf > 0 || self.lb > 0
    }
    /// All it captured in the last step.
    pub fn u(&self) -> i64 {
        self.lf + self.lb
    }
}

struct Lines<'a> {
    w: usize,
    h: usize,
    kws: i64,
    step: u64,
    tot: &'a [i64],
    ssc: &'a [i64],
    start: &'a [u32],
    items: &'a [u32],
    cap: &'a [i64],
}

impl Lines<'_> {
    fn name(&self, c: usize) -> String {
        format!("step {}, cell ({}, {})", self.step, c % self.w, c / self.w)
    }

    /// A line arrives at cell `c` with `i` along a path `pl`. Returns what is left, the heat
    /// made in the cell and the amount scattered. What pieces capture goes to `acc`.
    #[inline(always)]
    fn cross(&self, i: i64, c: usize, pl: i64, first: bool, acc: &mut [[i64; 2]]) -> (i64, i64, i64) {
        if !(0..LIMIT).contains(&i) {
            panic!("{}: light on a line reaches 2^46", self.name(c));
        }
        let aw = (((i * pl) >> 10) * self.kws) >> 10;
        let i = i - aw;
        if self.tot.is_empty() {
            return (i, aw, 0);
        }
        let t = self.tot[c];
        if t >= 65536 {
            panic!("{}: the numbers of the pieces covering one cell reach 65,536", self.name(c));
        }
        if t == 0 || i == 0 {
            return (i, aw, 0);
        }
        let j = (i * pl) >> 10;
        let d = 1024 + ((t * pl) >> 10);
        let loss = (j * t) / d;
        let sc = if first { (loss * self.ssc[c]) / t } else { 0 };
        let mut taken = 0;
        for k in self.start[c]..self.start[c + 1] {
            let it = self.items[k as usize];
            let p = (it & 0x7fff_ffff) as usize;
            let u = (j * self.cap[p]) / d;
            acc[p][(it >> 31) as usize] += u;
            taken += u;
        }
        (i - loss, aw + loss - sc - taken, sc)
    }
}

/// How a line's cell shifts sideways by row: direct light `(j * k) >> 1`; scattered light
/// `dx * n` with `n` the number of rows passed.
#[derive(Clone, Copy)]
struct Shift {
    direct: bool,
    k: i64,
    dx: i64,
    up: bool,
    h: usize,
}

impl Shift {
    fn at(&self, j: usize) -> i64 {
        if self.direct {
            (j as i64 * self.k) >> 1
        } else {
            let n = if self.up { self.h - 1 - j } else { j };
            self.dx * n as i64
        }
    }
}

fn bounds(n: usize, t: usize) -> Vec<usize> {
    (0..=t).map(|i| i * n / t).collect()
}

fn join_all<T: Send>(hs: Vec<std::thread::ScopedJoinHandle<'_, T>>) -> Vec<T> {
    hs.into_iter()
        .map(|h| match h.join() {
            Ok(v) => v,
            Err(p) => std::panic::resume_unwind(p),
        })
        .collect()
}

/// Direct light from every top cell, lines `bnd[t] .. bnd[t + 1]` for thread `t`. Gives, for
/// each thread, the heat and the scattered amount of each (row, line) visited.
fn direct(l: &Lines, bnd: &[usize], i0: i64, k: i64, pl: i64, first: bool, accs: &mut [Vec<[i64; 2]>]) -> Vec<(Vec<i64>, Vec<i64>, Vec<i64>)> {
    let (w, h) = (l.w, l.h);
    let work = |a: usize, b: usize, acc: &mut Vec<[i64; 2]>| {
        let nw = b - a;
        let mut hb = vec![0i64; h * nw];
        // the scattered amounts: only when scattered light is on (otherwise every one is 0)
        let mut sb = if first { vec![0i64; h * nw] } else { Vec::new() };
        let mut rows = vec![0i64; h];
        for x0 in a..b {
            let mut i = i0;
            for j in 0..h {
                rows[j] += i;
                let x = (x0 as i64 + ((j as i64 * k) >> 1)).rem_euclid(w as i64) as usize;
                let (ni, hv, sc) = l.cross(i, j * w + x, pl, first, acc);
                hb[j * nw + x0 - a] = hv;
                if first {
                    sb[j * nw + x0 - a] = sc;
                }
                i = ni;
            }
            hb[(h - 1) * nw + x0 - a] += i;
        }
        (hb, sb, rows)
    };
    let t = accs.len();
    if t == 1 {
        return vec![work(bnd[0], bnd[1], &mut accs[0])];
    }
    std::thread::scope(|sc| {
        let hs: Vec<_> = accs
            .iter_mut()
            .enumerate()
            .map(|(ti, acc)| {
                let work = &work;
                let (a, b) = (bnd[ti], bnd[ti + 1]);
                sc.spawn(move || work(a, b, acc))
            })
            .collect();
        join_all(hs)
    })
}

/// A line of scattered light for each column going `dx`, `dy` (not sideways).
fn scat_cols(l: &Lines, bnd: &[usize], dx: i64, dy: i64, emit: &[i64], accs: &mut [Vec<[i64; 2]>]) -> (Vec<Vec<i64>>, i64) {
    let (w, h) = (l.w, l.h);
    let pl = if dx != 0 { 1448 } else { 1024 };
    let work = |a: usize, b: usize, acc: &mut Vec<[i64; 2]>| {
        let nw = b - a;
        let mut hb = vec![0i64; h * nw];
        let mut left = 0i64;
        for x0 in a..b {
            let mut i = 0i64;
            for n in 0..h {
                let j = if dy > 0 { n } else { h - 1 - n };
                let x = (x0 as i64 + dx * n as i64).rem_euclid(w as i64) as usize;
                let c = j * w + x;
                let (ni, hv, _) = l.cross(i, c, pl, false, acc);
                i = ni + emit[c];
                hb[j * nw + x0 - a] = hv;
            }
            if dy > 0 {
                hb[(h - 1) * nw + x0 - a] += i;
            } else {
                left += i;
            }
        }
        (hb, left)
    };
    let t = accs.len();
    let outs = if t == 1 {
        vec![work(bnd[0], bnd[1], &mut accs[0])]
    } else {
        std::thread::scope(|sc| {
            let hs: Vec<_> = accs
                .iter_mut()
                .enumerate()
                .map(|(ti, acc)| {
                    let work = &work;
                    let (a, b) = (bnd[ti], bnd[ti + 1]);
                    sc.spawn(move || work(a, b, acc))
                })
                .collect();
            join_all(hs)
        })
    };
    let left = outs.iter().map(|o| o.1).sum();
    (outs.into_iter().map(|o| o.0).collect(), left)
}

/// Sideways scattered light, a line for each row, twice round the world. Adds to `heat`.
fn scat_rows(l: &Lines, dx: i64, emit: &[i64], heat: &mut [i64], accs: &mut [Vec<[i64; 2]>]) {
    let (w, h) = (l.w, l.h);
    let work = |r0: usize, r1: usize, band: &mut [i64], acc: &mut Vec<[i64; 2]>| {
        for j in r0..r1 {
            let mut i = 0i64;
            let mut last = 0;
            for lap in 0..2 {
                for q in 0..w {
                    let x = if dx > 0 { q } else { w - 1 - q };
                    let c = j * w + x;
                    let (ni, hv, _) = l.cross(i, c, 1024, false, acc);
                    i = ni;
                    band[(j - r0) * w + x] += hv;
                    if lap == 0 {
                        i += emit[c];
                    }
                    last = x;
                }
            }
            band[(j - r0) * w + last] += i;
        }
    };
    let t = accs.len().min(h);
    let rb = bounds(h, t);
    if t == 1 {
        work(0, h, heat, &mut accs[0]);
        return;
    }
    std::thread::scope(|sc| {
        let mut rest: &mut [i64] = heat;
        let mut hs = Vec::new();
        for (ti, acc) in accs.iter_mut().take(t).enumerate() {
            let (r0, r1) = (rb[ti], rb[ti + 1]);
            let (head, tail) = rest.split_at_mut((r1 - r0) * w);
            rest = tail;
            let work = &work;
            hs.push(sc.spawn(move || work(r0, r1, head, acc)));
        }
        join_all(hs);
    });
}

/// Put the line-order buffers of the threads in the order of the cells and add them to `out`.
fn gather(w: usize, h: usize, bnd: &[usize], bufs: &[&[i64]], sh: Shift, out: &mut [i64], threads: usize) {
    let work = |r0: usize, r1: usize, band: &mut [i64]| {
        for j in r0..r1 {
            let s = sh.at(j);
            for (ti, buf) in bufs.iter().enumerate() {
                let (a, b) = (bnd[ti], bnd[ti + 1]);
                let nw = b - a;
                for x0 in a..b {
                    let x = (x0 as i64 + s).rem_euclid(w as i64) as usize;
                    band[(j - r0) * w + x] += buf[j * nw + x0 - a];
                }
            }
        }
    };
    let t = threads.max(1).min(h);
    let rb = bounds(h, t);
    if t == 1 {
        work(0, h, out);
        return;
    }
    std::thread::scope(|sc| {
        let mut rest: &mut [i64] = out;
        let mut hs = Vec::new();
        for ti in 0..t {
            let (r0, r1) = (rb[ti], rb[ti + 1]);
            let (head, tail) = rest.split_at_mut((r1 - r0) * w);
            rest = tail;
            let work = &work;
            hs.push(sc.spawn(move || work(r0, r1, head)));
        }
        join_all(hs);
    });
}

/// Light for one step, worked from the positions at the start. Sets every piece's income (the
/// usable energy it is given), what it captured by each half, and the totals of the world.
/// Returns the heat made in every cell, to be added after the other parts.
pub fn shine(world: &mut World, threads: usize) -> Vec<i64> {
    use std::sync::atomic::Ordering::Relaxed;
    let (w, h) = (world.params.width as usize, world.params.height as usize);
    let cn = w * h;
    let n = world.pieces.len();
    if world.lit.len() < n {
        world.lit.resize(n, Lit::default());
    }
    let t0 = std::time::Instant::now();
    // the cover: for every cell the pieces whose disc covers its centre, with the half
    let mut pairs: Vec<(u32, u32)> = Vec::new();
    for (pi, a) in world.pieces.iter().enumerate() {
        if !world.lit[pi].any() {
            continue;
        }
        let r = a.r;
        let j0 = ((a.y - r).div_euclid(CELL)).max(0);
        let j1 = ((a.y + r).div_euclid(CELL)).min(h as i64 - 1);
        let i0 = (a.x - r).div_euclid(CELL);
        let i1 = (a.x + r).div_euclid(CELL);
        for j in j0..=j1 {
            let dy = j * CELL + CELL / 2 - a.y;
            for i in i0..=i1 {
                let dx = i * CELL + CELL / 2 - a.x;
                if dx * dx + dy * dy <= r * r {
                    let front = (dx * a.ax + dy * a.ay) >= 0;
                    let cell = j as usize * w + i.rem_euclid(w as i64) as usize;
                    pairs.push((cell as u32, pi as u32 | if front { 0 } else { 1 << 31 }));
                }
            }
        }
    }
    // front half counts to accumulator 0, back half to 1: the flag is the high bit
    let mut start = vec![0u32; cn + 1];
    for p in &pairs {
        start[p.0 as usize + 1] += 1;
    }
    for c in 0..cn {
        start[c + 1] += start[c];
    }
    let mut items = vec![0u32; pairs.len()];
    let mut fill = start.clone();
    for p in &pairs {
        items[fill[p.0 as usize] as usize] = p.1;
        fill[p.0 as usize] += 1;
    }
    drop(pairs);
    crate::light::COVER_NS.fetch_add(t0.elapsed().as_nanos() as u64, Relaxed);

    let scatter = world.processes & SCATTER != 0;
    let (amount, k) = world.hours[((world.step / world.per as u64) % world.hours.len() as u64) as usize];
    let mut heat = vec![0i64; cn];
    world.light_rows = [vec![0i64; h], vec![0i64; h]];
    let mut entered = 0i64;
    let mut left = 0i64;
    let tn = threads.max(1).min(w);
    let cbnd = bounds(w, tn);
    let mut accs: Vec<Vec<[i64; 2]>> = (0..tn).map(|_| vec![[0i64; 2]; n]).collect();
    for s in 0..2 {
        let kws = world.kw[s];
        let mut tot = Vec::new();
        let mut ssc = Vec::new();
        if !items.is_empty() {
            tot = vec![0i64; cn];
            ssc = vec![0i64; cn];
            for c in 0..cn {
                for q in start[c]..start[c + 1] {
                    let p = (items[q as usize] & 0x7fff_ffff) as usize;
                    let o = &world.lit[p].opt[s];
                    tot[c] += o[0] + o[1] + o[2];
                    ssc[c] += o[2];
                }
            }
        }
        let cap: Vec<i64> = world.lit.iter().map(|l| l.opt[s][0]).collect();
        let l = Lines { w, h, kws, step: world.step, tot: &tot, ssc: &ssc, start: &start, items: &items, cap: &cap };
        // direct light
        let i0 = (world.l0[s] * amount) >> 10;
        if i0 == 0 {
            continue;
        }
        let t1 = std::time::Instant::now();
        let pl = PL[k.unsigned_abs() as usize];
        entered += i0 * w as i64;
        let outs = direct(&l, &cbnd, i0, k, pl, scatter, &mut accs);
        for o in &outs {
            for j in 0..h {
                world.light_rows[s][j] += o.2[j];
            }
        }
        let hb: Vec<&[i64]> = outs.iter().map(|o| &o.0[..]).collect();
        let sb: Vec<&[i64]> = outs.iter().map(|o| &o.1[..]).collect();
        let sh = Shift { direct: true, k, dx: 0, up: false, h };
        gather(w, h, &cbnd, &hb, sh, &mut heat, threads);
        let mut scat = Vec::new();
        if scatter {
            scat = vec![0i64; cn];
            gather(w, h, &cbnd, &sb, sh, &mut scat, threads);
        }
        drop(outs);
        crate::light::DIRECT_NS.fetch_add(t1.elapsed().as_nanos() as u64, Relaxed);
        if !scatter {
            continue; // nothing is scattered: no buffer, no emission, no lines
        }
        // scattered light: an eighth of each cell's along each direction
        let t2 = std::time::Instant::now();
        let emit: Vec<i64> = scat.iter().map(|v| v >> 3).collect();
        for c in 0..cn {
            heat[c] += scat[c] - 8 * emit[c];
        }
        if emit.iter().any(|v| *v != 0) {
            for &(dx, dy) in DIRS.iter() {
                if dy == 0 {
                    scat_rows(&l, dx, &emit, &mut heat, &mut accs);
                } else {
                    let (bufs, lf) = scat_cols(&l, &cbnd, dx, dy, &emit, &mut accs);
                    left += lf;
                    let refs: Vec<&[i64]> = bufs.iter().map(|b| &b[..]).collect();
                    let sh = Shift { direct: false, k: 0, dx, up: dy < 0, h };
                    gather(w, h, &cbnd, &refs, sh, &mut heat, threads);
                }
            }
        }
        crate::light::SCATTER_NS.fetch_add(t2.elapsed().as_nanos() as u64, Relaxed);
    }
    // what a piece gets
    let mut usable = 0i64;
    for i in 0..n {
        let (mut f, mut b) = (0i64, 0i64);
        for a in &accs {
            f += a[i][0];
            b += a[i][1];
        }
        let lit = &mut world.lit[i];
        lit.lf = f;
        lit.lb = b;
        let u = f + b;
        let use_ = u >> 1;
        world.chem[i].income = use_;
        usable += use_;
        let a = &world.pieces[i];
        let cx = a.x.div_euclid(CELL).rem_euclid(w as i64) as usize;
        let cy = a.y.div_euclid(CELL).clamp(0, h as i64 - 1) as usize;
        heat[cy * w + cx] += u - use_;
    }
    debug_assert_eq!(entered, heat.iter().sum::<i64>() + usable + left);
    world.entered += entered;
    world.left += left;
    heat
}
