// Law L1 on the processor, each species in its own block: index s*w*h + y*w + x.
// Threads are started once per run and kept for all steps. Safe code only.
//
// A "row" is one (species, y) line of w numbers; global row r = s*h + y. Each thread owns a
// fixed band of rows of both buffers. Neighbouring rows outside the band come from copies of
// the edge rows that the neighbouring threads publish at the end of every step. One barrier
// per step. A missing neighbour (y == 0 or y == h-1) is replaced by the row itself: its flow
// is (0 + 0) >> shift = 0, which is exactly what the engine adds by skipping it.
//
// The inner loop uses wrapping operations so the compiler may compute cells together; for
// amounts inside the engine's bound (2^46) and num*8 <= den, they give the same values as
// the checked operations.
use std::sync::{Barrier, Mutex};

pub struct Spec {
    pub w: usize,
    pub h: usize,
    pub k: usize,
    pub shift: u32,
    pub mask: i64,
    pub num: Vec<i64>,
}

pub struct Band {
    r0: usize,
    r1: usize,
    cur: Vec<i64>,
}

pub fn to_planes(cells: &[i64], n: usize, k: usize) -> Vec<i64> {
    let mut t = vec![0i64; cells.len()];
    for s in 0..k {
        for i in 0..n {
            t[s * n + i] = cells[i * k + s];
        }
    }
    t
}

pub fn from_planes(planes: &[i64], n: usize, k: usize) -> Vec<i64> {
    let mut t = vec![0i64; planes.len()];
    for s in 0..k {
        for i in 0..n {
            t[i * k + s] = planes[s * n + i];
        }
    }
    t
}

pub fn prepare(planes: &[i64], sp: &Spec, threads: usize) -> Vec<Band> {
    let rows = sp.k * sp.h;
    let t = threads.max(1).min(rows);
    (0..t)
        .map(|i| {
            let r0 = i * rows / t;
            let r1 = (i + 1) * rows / t;
            Band { r0, r1, cur: planes[r0 * sp.w..r1 * sp.w].to_vec() }
        })
        .collect()
}

pub fn gather(bands: &[Band]) -> Vec<i64> {
    let mut v = Vec::new();
    for b in bands {
        v.extend_from_slice(&b.cur);
    }
    v
}

#[inline(always)]
fn flow(nu: i64, a: i64, b: i64, mask: i64, shift: u32) -> i64 {
    let v = nu.wrapping_mul(a.wrapping_sub(b));
    v.wrapping_add((v >> 63) & mask) >> shift
}

fn row_step(row: &[i64], up: &[i64], dn: &[i64], out: &mut [i64], nu: i64, mask: i64, shift: u32) {
    let w = row.len();
    // edges with wrap
    for &x in &[0usize, w - 1] {
        let l = row[if x == 0 { w - 1 } else { x - 1 }];
        let r = row[if x == w - 1 { 0 } else { x + 1 }];
        let a = row[x];
        let sum = flow(nu, a, l, mask, shift)
            .wrapping_add(flow(nu, a, r, mask, shift))
            .wrapping_add(flow(nu, a, up[x], mask, shift))
            .wrapping_add(flow(nu, a, dn[x], mask, shift));
        out[x] = a.wrapping_sub(sum);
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
            let a = c[i];
            let sum = flow(nu, a, l[i], mask, shift)
                .wrapping_add(flow(nu, a, r[i], mask, shift))
                .wrapping_add(flow(nu, a, u[i], mask, shift))
                .wrapping_add(flow(nu, a, d[i], mask, shift));
            o[i] = a.wrapping_sub(sum);
        }
    }
}

/// Run `steps` steps; consumes the bands and returns them holding the final state.
pub fn run(bands: Vec<Band>, sp: &Spec, steps: u64) -> Vec<Band> {
    let t = bands.len();
    let (w, h) = (sp.w, sp.h);
    let barrier = Barrier::new(t);
    // edges[parity][thread] = (first row, last row) of the thread's band
    let edges: Vec<Vec<Mutex<(Vec<i64>, Vec<i64>)>>> = (0..2)
        .map(|_| (0..t).map(|_| Mutex::new((vec![0; w], vec![0; w]))).collect())
        .collect();
    let edges = &edges;
    let barrier = &barrier;
    std::thread::scope(|sc| {
        let handles: Vec<_> = bands
            .into_iter()
            .enumerate()
            .map(|(i, mut band)| {
                sc.spawn(move || {
                    let nrows = band.r1 - band.r0;
                    let mut nxt = vec![0i64; band.cur.len()];
                    let mut top = vec![0i64; w];
                    let mut bot = vec![0i64; w];
                    let publish = |cur: &Vec<i64>, parity: usize| {
                        let mut e = edges[parity][i].lock().unwrap();
                        e.0.copy_from_slice(&cur[..w]);
                        e.1.copy_from_slice(&cur[(nrows - 1) * w..nrows * w]);
                    };
                    publish(&band.cur, 0);
                    barrier.wait();
                    for step in 0..steps {
                        let par = (step % 2) as usize;
                        if i > 0 {
                            top.copy_from_slice(&edges[par][i - 1].lock().unwrap().1);
                        }
                        if i + 1 < t {
                            bot.copy_from_slice(&edges[par][i + 1].lock().unwrap().0);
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
                            let nu = sp.num[r / h];
                            row_step(row, up, dn, &mut nxt[lr * w..(lr + 1) * w], nu, sp.mask, sp.shift);
                        }
                        std::mem::swap(&mut band.cur, &mut nxt);
                        publish(&band.cur, 1 - par);
                        barrier.wait();
                    }
                    band
                })
            })
            .collect();
        handles.into_iter().map(|j| j.join().unwrap()).collect()
    })
}
