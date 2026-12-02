// A run of many steps with the threads started once and kept for all of them.
//
// Dissolved matter is held with each species in its own block: index s*w*h + y*w + x. A "row"
// is one (species, y) line of w numbers; global row r = s*h + y. Each thread owns a fixed band
// of rows (both buffers). Rows just outside a band come from copies of the edge rows that the
// neighbouring threads publish at the end of every step; one barrier per step. A missing
// neighbour (y == 0 or y == h-1) is replaced by the row itself: its flow is (0 + 0) >> shift,
// which is what the old code adds by skipping it.
//
// Pieces (law L2), when movement is on, are stepped after spreading in each step, inside the
// same threads: thread 0 builds the grid, every thread computes its share of the pieces,
// thread 0 gathers them. The result does not depend on the number of threads.
use crate::pieces::{apply_bonds, update_piece, Bonds, Ctx, Grid, Piece, StepOut};
use crate::world::{World, MOVE, SPREAD};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::atomic::{AtomicBool, AtomicUsize};
use std::sync::{Condvar, Mutex, RwLock};

/// A barrier that can be broken: when a thread panics, `abort` wakes every waiting thread and
/// every later `wait` returns false at once, so no thread is left waiting.
struct Gate {
    n: usize,
    state: Mutex<(usize, u64)>, // threads arrived, generation
    cv: Condvar,
    aborted: AtomicBool,
    first: AtomicUsize, // index of the thread that panicked first
}

impl Gate {
    fn new(n: usize) -> Gate {
        Gate {
            n,
            state: Mutex::new((0, 0)),
            cv: Condvar::new(),
            aborted: AtomicBool::new(false),
            first: AtomicUsize::new(usize::MAX),
        }
    }

    /// True when all threads arrived; false when the run was aborted.
    fn wait(&self) -> bool {
        let mut g = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if self.aborted.load(Ordering::SeqCst) {
            return false;
        }
        g.0 += 1;
        if g.0 == self.n {
            g.0 = 0;
            g.1 += 1;
            self.cv.notify_all();
            return true;
        }
        let gen = g.1;
        while g.1 == gen && !self.aborted.load(Ordering::SeqCst) {
            g = self.cv.wait(g).unwrap_or_else(|e| e.into_inner());
        }
        !self.aborted.load(Ordering::SeqCst)
    }

    fn abort(&self, who: usize) {
        let g = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let _ = self.first.compare_exchange(usize::MAX, who, Ordering::SeqCst, Ordering::SeqCst);
        self.aborted.store(true, Ordering::SeqCst);
        self.cv.notify_all();
        drop(g);
    }
}

/// Dropped while a thread unwinds: breaks the gate.
struct AbortOnPanic<'a>(&'a Gate, usize);
impl Drop for AbortOnPanic<'_> {
    fn drop(&mut self) {
        if std::thread::panicking() {
            self.0.abort(self.1);
        }
    }
}

struct Band {
    r0: usize,
    r1: usize,
    cur: Vec<i64>,
}

type Edge = Mutex<(Vec<i64>, Vec<i64>)>;

struct Shared {
    w: usize,
    h: usize,
    shift: u32,
    mask: i64,
    num: Vec<i64>,
    spreading: bool,
    moving: bool,
    split: bool,
    /// Law L4 part (a) with the pieces still: the factor of every path.
    fac: Option<crate::water::Factors>,
    steps: u64,
    step0: u64,
    t: usize,
    wp: i64,
    yf: i64,
    seed: u64,
    kfac: i64,
    barrier: Gate,
    edges: Vec<Vec<Edge>>,
    pieces: RwLock<Vec<Piece>>,
    grid: RwLock<Option<Grid>>,
    pnew: Vec<Mutex<Vec<Piece>>>,
    bonds: RwLock<Bonds>,
    bout: Vec<Mutex<StepOut>>,
    cut: AtomicU64,
    formed: AtomicU64,
    broken: AtomicU64,
}

#[inline(always)]
pub(crate) fn flow(nu: i64, a: i64, b: i64, mask: i64, shift: u32) -> i64 {
    let v = nu * (a - b);
    (v + ((v >> 63) & mask)) >> shift
}

#[inline(always)]
fn cell(a: i64, l: i64, r: i64, u: i64, d: i64, nu: i64, mask: i64, shift: u32) -> i64 {
    let mut sum: i64 = 0;
    sum += flow(nu, a, l, mask, shift);
    sum += flow(nu, a, r, mask, shift);
    sum += flow(nu, a, u, mask, shift);
    sum += flow(nu, a, d, mask, shift);
    a - sum
}

fn row_step(row: &[i64], up: &[i64], dn: &[i64], out: &mut [i64], nu: i64, mask: i64, shift: u32) {
    let w = row.len();
    for &x in &[0usize, w - 1] {
        let l = row[if x == 0 { w - 1 } else { x - 1 }];
        let r = row[if x == w - 1 { 0 } else { x + 1 }];
        out[x] = cell(row[x], l, r, up[x], dn[x], nu, mask, shift);
    }
    if w >= 3 {
        let n = w - 2;
        let c = &row[1..1 + n];
        let l = &row[..n];
        let r = &row[2..2 + n];
        let u = &up[1..1 + n];
        let d = &dn[1..1 + n];
        let o = &mut out[1..1 + n];
        for i in 0..n {
            o[i] = cell(c[i], l[i], r[i], u[i], d[i], nu, mask, shift);
        }
    }
}

/// A row with the factors of its paths: `gx` the row's paths to the right, `gup` the paths from
/// the row above (none at the top), `gdn` the row's paths downward.
#[allow(clippy::too_many_arguments)]
fn row_step_g(
    row: &[i64],
    up: &[i64],
    dn: &[i64],
    out: &mut [i64],
    nu: i64,
    mask: i64,
    shift: u32,
    gx: &[u16],
    gup: Option<&[u16]>,
    gdn: &[u16],
) {
    let w = row.len();
    // At the top row `up` is the row itself, so its flow is 0 whatever factor is read.
    let gup = gup.unwrap_or(gdn);
    let cut = |v: i64, g: u16| {
        let v = v * g as i64;
        (v + ((v >> 63) & 1023)) >> 10
    };
    for &x in &[0usize, w - 1] {
        let lx = if x == 0 { w - 1 } else { x - 1 };
        let rx = if x + 1 == w { 0 } else { x + 1 };
        let a = row[x];
        let mut sum: i64 = 0;
        sum += cut(flow(nu, a, row[lx], mask, shift), gx[lx]);
        sum += cut(flow(nu, a, row[rx], mask, shift), gx[x]);
        sum += cut(flow(nu, a, up[x], mask, shift), gup[x]);
        sum += cut(flow(nu, a, dn[x], mask, shift), gdn[x]);
        out[x] = a - sum;
    }
    if w >= 3 {
        let n = w - 2;
        let c = &row[1..1 + n];
        let l = &row[..n];
        let r = &row[2..2 + n];
        let u = &up[1..1 + n];
        let d = &dn[1..1 + n];
        let gl = &gx[..n];
        let gr = &gx[1..1 + n];
        let gu = &gup[1..1 + n];
        let gd = &gdn[1..1 + n];
        let o = &mut out[1..1 + n];
        for i in 0..n {
            let a = c[i];
            let sum = cut(flow(nu, a, l[i], mask, shift), gl[i])
                + cut(flow(nu, a, r[i], mask, shift), gr[i])
                + cut(flow(nu, a, u[i], mask, shift), gu[i])
                + cut(flow(nu, a, d[i], mask, shift), gd[i]);
            o[i] = a - sum;
        }
    }
}

fn worker(i: usize, sh: &Shared, mut band: Band) -> Band {
    let (w, h, t) = (sh.w, sh.h, sh.t);
    let _guard = AbortOnPanic(&sh.barrier, i);
    let nrows = band.r1 - band.r0;
    let mut nxt = vec![0i64; band.cur.len()];
    let mut top = vec![0i64; w];
    let mut bot = vec![0i64; w];
    let mut buf: Vec<(i64, i64, i64)> = Vec::new();
    let publish = |cur: &[i64], parity: usize| {
        let mut e = sh.edges[parity][i].lock().unwrap();
        e.0.copy_from_slice(&cur[..w]);
        e.1.copy_from_slice(&cur[(nrows - 1) * w..nrows * w]);
    };
    if sh.spreading {
        publish(&band.cur, 0);
    }
    if !sh.barrier.wait() {
        return band;
    }
    for step in 0..sh.steps {
        if sh.spreading {
            let par = (step % 2) as usize;
            if i > 0 {
                top.copy_from_slice(&sh.edges[par][i - 1].lock().unwrap().1);
            }
            if i + 1 < t {
                bot.copy_from_slice(&sh.edges[par][i + 1].lock().unwrap().0);
            }
            for lr in 0..nrows {
                let r = band.r0 + lr;
                let y = r % h;
                let row = &band.cur[lr * w..(lr + 1) * w];
                let up: &[i64] = if y == 0 {
                    row
                } else if lr == 0 {
                    &top
                } else {
                    &band.cur[(lr - 1) * w..lr * w]
                };
                let dn: &[i64] = if y + 1 == h {
                    row
                } else if lr + 1 == nrows {
                    &bot
                } else {
                    &band.cur[(lr + 1) * w..(lr + 2) * w]
                };
                let nu = sh.num[r / h];
                if let Some(f) = &sh.fac {
                    let gup = if y == 0 { None } else { Some(&f.gy[(y - 1) * w..y * w]) };
                    row_step_g(
                        row,
                        up,
                        dn,
                        &mut nxt[lr * w..(lr + 1) * w],
                        nu,
                        sh.mask,
                        sh.shift,
                        &f.gx[y * w..(y + 1) * w],
                        gup,
                        &f.gy[y * w..(y + 1) * w],
                    );
                } else {
                    row_step(row, up, dn, &mut nxt[lr * w..(lr + 1) * w], nu, sh.mask, sh.shift);
                }
            }
            std::mem::swap(&mut band.cur, &mut nxt);
            publish(&band.cur, 1 - par);
        }
        if !sh.barrier.wait() {
            return band;
        }
        if sh.moving {
            if i == 0 {
                let p = sh.pieces.read().unwrap();
                let t0 = std::time::Instant::now();
                let g = Grid::build(&p, sh.wp, sh.yf, false);
                crate::pieces::GRID_NS.fetch_add(t0.elapsed().as_nanos() as u64, Ordering::Relaxed);
                *sh.grid.write().unwrap() = Some(g);
                let t1 = std::time::Instant::now();
                sh.bonds.write().unwrap().index(p.len());
                if sh.split {
                    let s = &crate::pieces::SPLIT_NS;
                    s[5].fetch_add(t1.duration_since(t0).as_nanos() as u64, Ordering::Relaxed);
                    s[6].fetch_add(t1.elapsed().as_nanos() as u64, Ordering::Relaxed);
                }
            }
            if !sh.barrier.wait() {
                return band;
            }
            {
                let p = sh.pieces.read().unwrap();
                let g = sh.grid.read().unwrap();
                let g = g.as_ref().unwrap();
                let bs = sh.bonds.read().unwrap();
                let ctx = Ctx { wp: sh.wp, yf: sh.yf, seed: sh.seed, step: sh.step0 + step, kfac: sh.kfac };
                let n = p.len();
                let (i0, i1) = (i * n / t, (i + 1) * n / t);
                let mut out = sh.pnew[i].lock().unwrap();
                out.clear();
                let mut so = sh.bout[i].lock().unwrap();
                so.new_bonds.clear();
                so.broken.clear();
                let mut cut = 0u64;
                if sh.split {
                    let mut sp = crate::pieces::SplitNs::default();
                    let (mut cand, mut pend) = (Vec::new(), Vec::new());
                    for j in i0..i1 {
                        let (np, c) = crate::pieces::update_piece_timed(
                            j, &p, g, &bs, &ctx, &mut buf, &mut so, &mut cand, &mut pend, &mut sp,
                        );
                        out.push(np);
                        cut += c;
                    }
                    sp.flush();
                } else {
                    for j in i0..i1 {
                        let (np, c) = update_piece(j, &p, g, &bs, &ctx, &mut buf, &mut so);
                        out.push(np);
                        cut += c;
                    }
                }
                sh.cut.fetch_add(cut, Ordering::Relaxed);
            }
            if !sh.barrier.wait() {
                return band;
            }
            if i == 0 {
                let tg = std::time::Instant::now();
                let mut p = sh.pieces.write().unwrap();
                p.clear();
                for k in 0..t {
                    p.extend_from_slice(&sh.pnew[k].lock().unwrap());
                }
                let mut new = Vec::new();
                let mut broken = Vec::new();
                for k in 0..t {
                    let mut so = sh.bout[k].lock().unwrap();
                    new.append(&mut so.new_bonds);
                    broken.append(&mut so.broken);
                }
                let tm = std::time::Instant::now();
                if !new.is_empty() || !broken.is_empty() {
                    let mut bs = sh.bonds.write().unwrap();
                    let (f, b) = apply_bonds(&mut bs.list, new, broken);
                    sh.formed.fetch_add(f, Ordering::Relaxed);
                    sh.broken.fetch_add(b, Ordering::Relaxed);
                }
                if sh.split {
                    let s = &crate::pieces::SPLIT_NS;
                    s[7].fetch_add(tm.duration_since(tg).as_nanos() as u64, Ordering::Relaxed);
                    s[8].fetch_add(tm.elapsed().as_nanos() as u64, Ordering::Relaxed);
                }
            }
        }
    }
    band
}

/// `steps` steps of `w`, the same result as `w.advance(threads)` that many times.
pub fn run(world: &mut World, steps: u64, threads: usize) {
    let spreading = world.processes & SPREAD != 0;
    let moving = world.processes & MOVE != 0 && !world.pieces.is_empty();
    if steps == 0 {
        return;
    }
    if !spreading && !moving {
        world.step += steps;
        return;
    }
    let p = &world.params;
    let (w, h, k) = (p.width as usize, p.height as usize, p.species as usize);
    let rows = k * h;
    let t = if spreading {
        threads.max(1).min(rows)
    } else {
        threads.max(1).min(world.pieces.len())
    };
    let mut bands: Vec<Band> = (0..t)
        .map(|i| {
            if spreading {
                let (r0, r1) = (i * rows / t, (i + 1) * rows / t);
                Band { r0, r1, cur: world.cells[r0 * w..r1 * w].to_vec() }
            } else {
                Band { r0: 0, r1: 0, cur: Vec::new() }
            }
        })
        .collect();
    let sh = Shared {
        w,
        h,
        shift: p.den.trailing_zeros(),
        mask: (p.den - 1) as i64,
        num: p.num.iter().map(|v| *v as i64).collect(),
        spreading,
        moving,
        split: crate::pieces::SPLIT.load(Ordering::Relaxed),
        fac: if spreading && world.processes & crate::world::OBSTRUCT != 0 {
            Some(crate::water::factors(&world.pieces, w, h))
        } else {
            None
        },
        steps,
        step0: world.step,
        t,
        wp: world.wp(),
        yf: world.yf(),
        seed: p.seed,
        kfac: world.contact,
        barrier: Gate::new(t),
        edges: (0..2)
            .map(|_| (0..t).map(|_| Mutex::new((vec![0; w], vec![0; w]))).collect())
            .collect(),
        pieces: RwLock::new(std::mem::take(&mut world.pieces)),
        grid: RwLock::new(None),
        pnew: (0..t).map(|_| Mutex::new(Vec::new())).collect(),
        bonds: RwLock::new(Bonds::unindexed(std::mem::take(&mut world.bonds))),
        bout: (0..t).map(|_| Mutex::new(StepOut::default())).collect(),
        cut: AtomicU64::new(0),
        formed: AtomicU64::new(0),
        broken: AtomicU64::new(0),
    };
    type Outcome = Result<Band, Box<dyn std::any::Any + Send>>;
    let mut outcomes: Vec<Outcome> = if t == 1 {
        let b = bands.pop().unwrap();
        vec![std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| worker(0, &sh, b)))]
    } else {
        let sh = &sh;
        std::thread::scope(|sc| {
            let hs: Vec<_> = bands
                .into_iter()
                .enumerate()
                .map(|(i, b)| sc.spawn(move || worker(i, sh, b)))
                .collect();
            hs.into_iter().map(|j| j.join()).collect()
        })
    };
    if outcomes.iter().any(|o| o.is_err()) {
        // Pass on the panic of the thread that failed first, with its own message.
        let first = sh.barrier.first.load(Ordering::SeqCst);
        let at = if first < outcomes.len() && outcomes[first].is_err() {
            first
        } else {
            outcomes.iter().position(|o| o.is_err()).unwrap()
        };
        world.pieces = sh.pieces.into_inner().unwrap_or_else(|e| e.into_inner());
        world.bonds = sh.bonds.into_inner().unwrap_or_else(|e| e.into_inner()).list;
        match outcomes.swap_remove(at) {
            Err(payload) => std::panic::resume_unwind(payload),
            Ok(_) => unreachable!(),
        }
    }
    let done: Vec<Band> = outcomes.into_iter().map(|o| o.ok().unwrap()).collect();
    if spreading {
        for b in &done {
            world.cells[b.r0 * w..b.r1 * w].copy_from_slice(&b.cur);
        }
    }
    world.cut_short += sh.cut.load(Ordering::Relaxed);
    world.formed += sh.formed.load(Ordering::Relaxed);
    world.broken += sh.broken.load(Ordering::Relaxed);
    world.bonds = sh.bonds.into_inner().unwrap().list;
    world.pieces = sh.pieces.into_inner().unwrap();
    world.step += steps;
}
