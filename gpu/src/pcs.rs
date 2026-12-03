// E010: law L2 (pieces of matter in water) on the card, compared with the engine.
use crate::cl::{self, Arg, Buf, Multi};
use fickle_engine::cases::{self, R0};
use fickle_engine::hash::fingerprint;
use fickle_engine::pieces::{pair, Ctx, Piece};
use fickle_engine::save::to_bytes;
use fickle_engine::world::World;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

pub const SOURCE: &str = include_str!("pieces.cl");
const NAMES: [&str; 3] = ["clear_bins", "fill_bins", "step_pieces"];
/// Pieces a bin holds; one more sets the error flag and the run ends with an error.
const CAP: usize = 64;

struct Pair2 {
    b: [Buf; 2],
}

/// A world of pieces living on the card. Each property in its own array; x, y, ux, uy, qx, qy are
/// double-buffered (old and new), the rest never change.
pub struct PRun<'a> {
    m: &'a Multi,
    n: usize,
    x: Pair2,
    y: Pair2,
    ux: Pair2,
    uy: Pair2,
    qx: Pair2,
    qy: Pair2,
    r: Buf,
    w: Buf,
    s: Buf,
    id: Buf,
    counts: Buf,
    items: Buf,
    flags: Buf,
    stats: Buf,
    cur: usize,
    wp: i64,
    yf: i64,
    seed: u64,
    kfac: i64,
    nx: i32,
    ny: i32,
    bw: i64,
    bh: i64,
    nbins: usize,
    pub step: u64,
    start_step: u64,
    pub steps_done: u64,
    /// kernel used by `step_enqueue`: 2 = the true step_pieces, 3 = a timing probe (never checked)
    pub kidx: usize,
}

pub struct Counts {
    pub cut: u64,
    pub coincident: u64,
    pub too_wide: u64,
}

fn col(p: &[Piece], f: impl Fn(&Piece) -> i64) -> Vec<i64> {
    p.iter().map(f).collect()
}

impl<'a> PRun<'a> {
    pub fn new(m: &'a Multi, world: &World) -> Result<PRun<'a>, String> {
        let p = &world.pieces;
        let n = p.len();
        if n == 0 || n > i32::MAX as usize {
            return Err("pieces: need 1 to 2^31-1 pieces".into());
        }
        let wp = world.wp();
        let yf = world.yf();
        // the bins are those of the engine (engine/src/pieces.rs, Grid::build with single = false)
        let rmax = p.iter().map(|q| q.r).max().unwrap();
        let reach = (9 * rmax + 3) / 4;
        let nx = (wp / reach).max(1);
        let ny = ((yf / reach) + 1).max(1);
        let nbins = (nx * ny) as usize;
        let bytes_items = nbins * CAP * 4;
        if bytes_items > (1usize << 31) {
            return Err(format!("bins need {} bytes", bytes_items));
        }
        let mk = |data: &[i64]| -> Result<Pair2, String> {
            let a = m.buffer(n * 8)?;
            let b = m.buffer(n * 8)?;
            m.write_i64(&a, data)?;
            m.write_i64(&b, data)?;
            Ok(Pair2 { b: [a, b] })
        };
        let one = |data: &[i64]| -> Result<Buf, String> {
            let a = m.buffer(n * 8)?;
            m.write_i64(&a, data)?;
            Ok(a)
        };
        let run = PRun {
            m,
            n,
            x: mk(&col(p, |q| q.x))?,
            y: mk(&col(p, |q| q.y))?,
            ux: mk(&col(p, |q| q.ux))?,
            uy: mk(&col(p, |q| q.uy))?,
            qx: mk(&col(p, |q| q.qx))?,
            qy: mk(&col(p, |q| q.qy))?,
            r: one(&col(p, |q| q.r))?,
            w: one(&col(p, |q| q.w))?,
            s: one(&col(p, |q| q.s))?,
            id: one(&col(p, |q| q.n as i64))?,
            counts: m.buffer(nbins * 4)?,
            items: m.buffer(bytes_items)?,
            flags: m.buffer(16)?,
            stats: m.buffer(16)?,
            cur: 0,
            wp,
            yf,
            seed: world.params.seed,
            kfac: world.contact,
            nx: nx as i32,
            ny: ny as i32,
            bw: wp / nx,
            bh: reach,
            nbins,
            step: world.step,
            start_step: world.step,
            steps_done: 0,
            kidx: 2,
        };
        m.write_u32(&run.flags, &[0; 4])?;
        m.write_u32(&run.stats, &[0; 4])?;
        Ok(run)
    }

    fn bins(&self) -> Result<(), String> {
        let o = self.cur;
        self.m.launch(0, &[Arg::B(&self.counts), Arg::I32(self.nbins as i32)], self.nbins)?;
        self.m.launch(
            1,
            &[
                Arg::B(&self.x.b[o]),
                Arg::B(&self.y.b[o]),
                Arg::B(&self.counts),
                Arg::B(&self.items),
                Arg::B(&self.flags),
                Arg::I64(self.bw),
                Arg::I64(self.bh),
                Arg::I32(self.nx),
                Arg::I32(self.ny),
                Arg::I32(CAP as i32),
                Arg::I32(self.n as i32),
            ],
            self.n,
        )
    }

    /// One step, enqueued, not waited for.
    pub fn step_enqueue(&mut self) -> Result<(), String> {
        self.bins()?;
        let (o, w) = (self.cur, 1 - self.cur);
        self.m.launch(
            self.kidx,
            &[
                Arg::B(&self.x.b[o]),
                Arg::B(&self.y.b[o]),
                Arg::B(&self.ux.b[o]),
                Arg::B(&self.uy.b[o]),
                Arg::B(&self.qx.b[o]),
                Arg::B(&self.qy.b[o]),
                Arg::B(&self.r),
                Arg::B(&self.w),
                Arg::B(&self.s),
                Arg::B(&self.id),
                Arg::B(&self.x.b[w]),
                Arg::B(&self.y.b[w]),
                Arg::B(&self.ux.b[w]),
                Arg::B(&self.uy.b[w]),
                Arg::B(&self.qx.b[w]),
                Arg::B(&self.qy.b[w]),
                Arg::B(&self.counts),
                Arg::B(&self.items),
                Arg::B(&self.flags),
                Arg::B(&self.stats),
                Arg::I64(self.wp),
                Arg::I64(self.yf),
                Arg::U64(self.seed),
                Arg::U64(self.step),
                Arg::I64(self.kfac),
                Arg::I64(self.bw),
                Arg::I64(self.bh),
                Arg::I32(self.nx),
                Arg::I32(self.ny),
                Arg::I32(CAP as i32),
                Arg::I32(self.n as i32),
            ],
            self.n,
        )?;
        self.cur = w;
        self.step += 1;
        self.steps_done += 1;
        Ok(())
    }

    /// `k` steps, waiting for the card now and then (nothing is moved between card and processor).
    pub fn steps(&mut self, k: u64) -> Result<(), String> {
        for i in 0..k {
            self.step_enqueue()?;
            if i % 32 == 31 {
                self.m.finish()?;
            }
        }
        self.m.finish()
    }

    /// Only the rebuilding of the bins, `k` times (for timing the share).
    pub fn bins_only(&mut self, k: u64) -> Result<(), String> {
        for i in 0..k {
            self.bins()?;
            if i % 32 == 31 {
                self.m.finish()?;
            }
        }
        self.m.finish()
    }

    /// The counts and flags, read once. Err if a capacity was exceeded.
    pub fn counts(&self) -> Result<Counts, String> {
        let mut f = [0u32; 4];
        let mut s = [0u32; 4];
        self.m.read_u32(&self.flags, &mut f)?;
        self.m.read_u32(&self.stats, &mut s)?;
        if f[0] & 1 != 0 {
            return Err(format!("a bin held more than {} pieces", CAP));
        }
        if f[0] & 2 != 0 {
            return Err("a piece had more neighbours in reach than the kernel's list holds (64)".into());
        }
        Ok(Counts { cut: s[0] as u64, coincident: s[1] as u64, too_wide: s[2] as u64 })
    }

    pub fn read_pieces(&self) -> Result<Vec<Piece>, String> {
        let n = self.n;
        let c = self.cur;
        let mut cols: Vec<Vec<i64>> = Vec::new();
        for b in [&self.x.b[c], &self.y.b[c], &self.ux.b[c], &self.uy.b[c], &self.qx.b[c], &self.qy.b[c],
                  &self.r, &self.w, &self.s, &self.id] {
            let mut v = vec![0i64; n];
            self.m.read_i64(b, &mut v)?;
            cols.push(v);
        }
        Ok((0..n)
            .map(|i| Piece {
                n: cols[9][i] as u64,
                x: cols[0][i],
                y: cols[1][i],
                r: cols[6][i],
                w: cols[7][i],
                s: cols[8][i],
                ux: cols[2][i],
                uy: cols[3][i],
                qx: cols[4][i],
                qy: cols[5][i],
                // Law L3's fields: the card computes law L2 only, so a piece comes back with
                // the default axis, no turning remainder and no adhesion.
                ax: fickle_engine::pieces::Q,
                ay: 0,
                qt: 0,
                af: 0,
                ab: 0,
                // Law L4's fields, likewise at their defaults.
                pt: 1024,
                pf: 0,
                pb: 0,
            })
            .collect())
    }

    /// The world as the engine would hold it after the steps run here.
    pub fn read_world(&self, from: &World) -> Result<World, String> {
        let mut out = from.clone();
        out.pieces = self.read_pieces()?;
        out.step = self.start_step + self.steps_done;
        Ok(out)
    }
}

// ---- the engine side -------------------------------------------------------------------

/// Ordered pairs of pieces with the same centre.
fn coincident(p: &[Piece]) -> u64 {
    let mut m: HashMap<(i64, i64), u64> = HashMap::new();
    for q in p {
        *m.entry((q.x, q.y)).or_insert(0) += 1;
    }
    m.values().map(|g| g * (g - 1)).sum()
}

#[derive(Clone)]
struct Reference {
    world: World,
    cut: u64,
    coincident: u64,
}

/// The engine run `steps` steps, one step at a time on `threads` threads, counting as it goes.
fn engine_run(w0: &World, steps: u64, threads: usize) -> Reference {
    let mut w = w0.clone();
    let cut0 = w.cut_short;
    let mut co = 0;
    for _ in 0..steps {
        co += coincident(&w.pieces);
        w.advance(threads);
    }
    let cut = w.cut_short - cut0;
    Reference { world: w, cut, coincident: co }
}

fn cached(key: &str, f: impl FnOnce() -> Reference) -> Reference {
    static C: OnceLock<Mutex<HashMap<String, Reference>>> = OnceLock::new();
    let c = C.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(r) = c.lock().unwrap().get(key) {
        return r.clone();
    }
    let r = f();
    c.lock().unwrap().insert(key.to_string(), r.clone());
    r
}

fn moved(w: &World) -> bool {
    w.pieces.iter().any(|p| p.ux != 0 || p.uy != 0)
}

/// One case of check 1: the world and the number of steps its test uses (the engine decides
/// the number where the test runs until things are still).
struct Case {
    name: String,
    world: World,
    steps: u64,
}

fn cases_list() -> Result<Vec<Case>, String> {
    let mut v = Vec::new();
    let fixed: [(&str, u64); 8] = [
        ("case1", 1),
        ("case2", 2000),
        ("case3", 1),
        ("case4_side", 1124),
        ("case4_vertical", 1124),
        ("case5", 1),
        ("slow", 32768),
        ("wide_heap", 20000),
    ];
    for (n, s) in fixed {
        v.push(Case { name: n.to_string(), world: cases::build(n)?, steps: s });
    }
    v.push(Case { name: "wide_heap_5000".into(), world: cases::build("wide_heap")?, steps: 5000 });
    for seed in 1..=8u64 {
        v.push(Case { name: format!("case6_seed{}", seed), world: cases::build_seed("case6", seed)?, steps: 1 });
    }
    // tower8: until still for 200 steps, as the test does
    {
        let w0 = cases::build("tower8")?;
        let mut w = w0.clone();
        let mut still = 0;
        while still < 200 && w.step < 100000 {
            w.advance(1);
            still = if moved(&w) { 0 } else { still + 1 };
        }
        v.push(Case { name: "tower8".into(), world: w0, steps: w.step });
    }
    // relax with the law's contact (256) and with the control (1024): the test stops when still
    for contact in [256i64, 1024] {
        let w0 = {
            let mut w = cases::build("relax")?;
            w.contact = contact;
            w
        };
        let mut w = w0.clone();
        for _ in 0..6000 {
            w.advance(1);
            if !moved(&w) {
                break;
            }
        }
        let name = if contact == 256 { "relax" } else { "relax_contact1024" };
        v.push(Case { name: name.into(), world: w0, steps: w.step });
    }
    Ok(v)
}

/// Step by step on both (the card is read back at every step, for diagnosis only); the first
/// step and piece where they differ.
pub fn diagnose(m: &Multi, w0: &World, steps: u64) -> Result<Option<String>, String> {
    let mut e = w0.clone();
    let mut run = PRun::new(m, w0)?;
    for s in 0..steps {
        e.advance(3);
        run.step_enqueue()?;
        run.m.finish()?;
        let c = run.read_pieces()?;
        for (i, (a, b)) in c.iter().zip(e.pieces.iter()).enumerate() {
            if a != b {
                return Ok(Some(format!("first difference at step {} (0-based) piece {}: card {:?} engine {:?}", s, i, a, b)));
            }
        }
    }
    Ok(None)
}

fn fp_of(b: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &x in b {
        h ^= x as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

fn line(n: u32, ok: bool, what: &str) -> bool {
    println!("check {} {} {}", n, if ok { "PASS" } else { "FAIL" }, what);
    ok
}

struct Tally {
    runs: u64,
    cut_ok: bool,
    co_ok: bool,
    cut_card: u64,
    cut_eng: u64,
    co_card: u64,
    co_eng: u64,
    wide: u64,
}

/// Run `w0` on the card for `steps`; compare with the engine's reference.
fn card_vs_engine(m: &Multi, w0: &World, steps: u64, r: &Reference, t: &mut Tally)
                  -> Result<(bool, u64, u64), String> {
    let mut run = PRun::new(m, w0)?;
    run.steps(steps)?;
    let c = run.counts()?;
    let back = run.read_world(w0)?;
    let (bc, be) = (to_bytes(&back), to_bytes(&r.world));
    t.runs += 1;
    t.cut_card += c.cut;
    t.cut_eng += r.cut;
    t.co_card += c.coincident;
    t.co_eng += r.coincident;
    t.wide += c.too_wide;
    if c.cut != r.cut {
        t.cut_ok = false;
    }
    if c.coincident != r.coincident {
        t.co_ok = false;
    }
    Ok((bc == be, fp_of(&bc), fp_of(&be)))
}

pub fn check_device(d: &cl::DeviceInfo) -> Result<bool, String> {
    println!("device {}: {}", d.index, d.name);
    let m = match Multi::new(d, SOURCE, &NAMES) {
        Ok(m) => m,
        Err(e) => {
            println!("check 1 FAIL program did not build: {}", e);
            return Ok(false);
        }
    };
    let mut all = true;
    let mut t = Tally { runs: 0, cut_ok: true, co_ok: true, cut_card: 0, cut_eng: 0, co_card: 0, co_eng: 0, wide: 0 };

    // 1
    for c in cases_list()? {
        let r = cached(&format!("case:{}", c.name), || engine_run(&c.world, c.steps, 3));
        let (same, fc, fe) = card_vs_engine(&m, &c.world, c.steps, &r, &mut t)?;
        all &= line(1, same, &format!("{} steps {} saved bytes equal: card fingerprint {:016x} engine {:016x}",
                                      c.name, c.steps, fc, fe));
        if !same {
            if let Some(s) = diagnose(&m, &c.world, c.steps.min(2000))? {
                println!("  {}", s);
            }
        }
    }

    // 2
    let heap54 = cases::build("wide_heap")?;
    let lat = cases::lattice(5000, 3 * R0, true);
    let exp = [(0xacb96ebd52d20d83u64, "heap of 54 (E004 check 13), 5,000 steps", &heap54, 5000u64, "wide_heap_5000"),
               (0xf475c7c1f9712355u64, "5,000 pieces (E004 check 13), 500 steps", &lat, 500u64, "lat5000")];
    for (want, what, w0, steps, key) in exp {
        let r = cached(key, || engine_run(w0, steps, 6));
        let (same, fc, fe) = card_vs_engine(&m, w0, steps, &r, &mut t)?;
        let ok = same && fc == want;
        all &= line(2, ok, &format!("{}: card {:016x} engine {:016x} expected {:016x}", what, fc, fe, want));
    }
    // 3
    let big = cases::heap(100_000);
    let r = cached("heap100k", || engine_run(&big, 300, 12));
    let (same, fc, fe) = card_vs_engine(&m, &big, 300, &r, &mut t)?;
    all &= line(3, same && fc == fe, &format!("100,000 pieces, 300 steps: card {:016x} engine {:016x}", fc, fe));
    if !same {
        if let Some(s) = diagnose(&m, &big, 300)? {
            println!("  {}", s);
        }
    }

    // 4: five runs in one process
    let mut fps = Vec::new();
    for _ in 0..5 {
        let mut run = PRun::new(&m, &big)?;
        run.steps(300)?;
        let c = run.counts()?;
        t.runs += 1;
        t.wide += c.too_wide;
        let back = run.read_world(&big)?;
        fps.push(fingerprint(&back));
    }
    let ok4 = fps.iter().all(|f| *f == fe);
    all &= line(4, ok4, &format!("check 3 five times in one run: {:016x?} (engine {:016x}); for two separate runs run the command twice", fps, fe));

    // 5
    all &= line(5, t.cut_ok && t.co_ok,
                &format!("over {} runs: moves cut short card {} engine {}; pairs with coincident centres card {} engine {} (each run compared)",
                         t.runs, t.cut_card, t.cut_eng, t.co_card, t.co_eng));
    // 6
    all &= line(6, t.wide == 0, &format!("products that would not fit in 64 bits, over {} runs: {}", t.runs, t.wide));
    Ok(all)
}

// ---- speed -------------------------------------------------------------------------------

pub fn bench_card(d: &cl::DeviceInfo, pieces: usize, steps: u64, settle: u64) -> Result<(), String> {
    let m = Multi::new(d, SOURCE, &NAMES)?;
    let w0 = cases::heap(pieces);
    let mut run = PRun::new(&m, &w0)?;
    run.steps(settle)?;
    let t = Instant::now();
    run.steps(steps)?;
    let ns = t.elapsed().as_nanos().max(1);
    let ups = pieces as u128 * steps as u128 * 1_000_000_000 / ns;
    let tb = Instant::now();
    run.bins_only(steps)?;
    let bns = tb.elapsed().as_nanos().max(1);
    let c = run.counts()?;
    println!("device {} pieces {} settled {} steps timed {} piece_updates_per_second {}", d.index, pieces, settle, steps, ups);
    println!("device {} ms_per_step {:.3} bins_ms_per_step {:.3} bins_share_percent {:.1} (cut {} too_wide {})",
             d.index, ns as f64 / 1e6 / steps as f64, bns as f64 / 1e6 / steps as f64,
             100.0 * bns as f64 / ns as f64, c.cut, c.too_wide);
    Ok(())
}

/// Timing only. Variants of the step kernel (`--probe NAME`); their results are never checked.
/// The probe kernel is a copy of the true kernel text with one thing changed by a #define.
pub fn bench_probe(d: &cl::DeviceInfo, pieces: usize, steps: u64, settle: u64, name: &str) -> Result<(), String> {
    let defs = match name {
        "noroot" => "#define P_NOROOT 1
",
        "nodiv" => "#define P_NODIV 1
",
        "noroot_nodiv" => "#define P_NOROOT 1
#define P_NODIV 1
",
        "gather_only" => "#define P_GATHER 1
",
        "count" => "#define P_COUNT 1
",
        "bins_only" | "true" => "",
        _ => return Err(format!("unknown probe {}", name)),
    };
    let at = SOURCE.find("__kernel void step_pieces(").ok_or("kernel not found")?;
    let src = format!("{}
{}{}", SOURCE, defs, SOURCE[at..].replacen("step_pieces", "step_probe", 1));
    let names = ["clear_bins", "fill_bins", "step_pieces", "step_probe"];
    let m = Multi::new(d, &src, &names)?;
    let w0 = cases::heap(pieces);
    let mut run = PRun::new(&m, &w0)?;
    run.steps(settle)?; // settled with the true kernel
    if name == "count" {
        m.write_u32(&run.flags, &[0; 4])?;
        run.kidx = 3;
        run.steps(1)?;
        let mut f = [0u32; 4];
        m.read_u32(&run.flags, &mut f)?;
        let n = pieces as f64;
        println!("device {} pieces {} after {} steps: neighbours examined per piece {:.2}, past the box test {:.2}, within reach {:.2}",
                 d.index, pieces, settle, f[1] as f64 / n, f[2] as f64 / n, f[3] as f64 / n);
        return Ok(());
    }
    if name == "bins_only" {
        let t = Instant::now();
        run.bins_only(steps)?;
        let ns = t.elapsed().as_nanos().max(1);
        println!("device {} probe bins_only ms_per_step {:.3}", d.index, ns as f64 / 1e6 / steps as f64);
        return Ok(());
    }
    if name != "true" {
        run.kidx = 3;
    }
    let t = Instant::now();
    run.steps(steps)?;
    let ns = t.elapsed().as_nanos().max(1);
    println!("device {} probe {} pieces {} settled {} steps timed {} ms_per_step {:.3}", d.index, name, pieces, settle, steps,
             ns as f64 / 1e6 / steps as f64);
    Ok(())
}

pub fn bench_engine(threads: usize, pieces: usize, steps: u64, settle: u64) {
    let mut w = cases::heap(pieces);
    w.run(settle, threads);
    let t = Instant::now();
    w.run(steps, threads);
    let ns = t.elapsed().as_nanos().max(1);
    let ups = pieces as u128 * steps as u128 * 1_000_000_000 / ns;
    println!("engine threads {} pieces {} settled {} steps timed {} piece_updates_per_second {}", threads, pieces, settle, steps, ups);
}

// ---- the 128-bit product ------------------------------------------------------------------

/// Scan the product (contact force times distance) over every centre distance for extreme
/// radii and stiffness, with the engine's own `pair`.
pub fn product_scan() {
    let mut best: (i128, String) = (0, String::new());
    for kfac in [256i64, 1024] {
        for (ra, rb) in [(1048576i64, 1048576i64), (1048576, 4096), (4096, 1048576), (4096, 4096), (1048576, 524288)] {
            let a = Piece { n: 0, x: 0, y: 0, r: ra, w: 0, s: 1024, ..Default::default() };
            let rsum = ra + rb;
            let mut local: (i128, i64) = (0, 0);
            for d in 1..rsum {
                let b = Piece { n: 1, x: d, y: 0, r: rb, w: 0, s: 1024, ..Default::default() };
                let ctx = Ctx { wp: 1 << 40, yf: 1 << 40, seed: 1, step: 0, kfac, flow: None };
                if let Some(p) = pair(&a, &b, &ctx) {
                    let prod = p.n as i128 * d as i128;
                    if prod > local.0 {
                        local = (prod, d);
                    }
                }
            }
            println!("contact {} r {} and {}, s 1024: largest n*|dx| = {} at distance {} (2^{:.2})", kfac, ra, rb,
                     local.0, local.1, (local.0 as f64).log2());
            if local.0 > best.0 {
                best = (local.0, format!("contact {} r {} and {} distance {}", kfac, ra, rb, local.1));
            }
        }
    }
    println!("largest {} = 2^{:.2} ({}); 64-bit limit 2^63 = {}", best.0, (best.0 as f64).log2(), best.1, i64::MAX);
}
