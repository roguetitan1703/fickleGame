// E014 stage A: laws L1 and L4 (factors, the eight places, exchange) on the card, with pieces that
// do not move, compared with the engine's saved bytes and counters.
use crate::cl::{self, Arg, Buf, Multi};
use fickle_engine::cases;
use fickle_engine::pieces::CELL;
use fickle_engine::save::to_bytes;
use fickle_engine::world::{World, EXCHANGE, MOVE, OBSTRUCT, SPREAD};
use std::time::Instant;

pub const SOURCE: &str = include_str!("water.cl");
const NAMES: [&str; 6] = ["fill_int", "factors", "places", "spread_f", "copy_cells", "exchange"];
const K_FILL: usize = 0;
const K_FACTORS: usize = 1;
const K_PLACES: usize = 2;
const K_SPREAD: usize = 3;
const K_COPY: usize = 4;
const K_EXCH: usize = 5;

/// The fixed limits (checked on the card; the first two also when a world is loaded).
pub const LIMIT_CELL: i64 = 1 << 46;
pub const LIMIT_POOL: i64 = 1 << 52;

fn col(p: &[fickle_engine::pieces::Piece], f: impl Fn(&fickle_engine::pieces::Piece) -> i64) -> Vec<i64> {
    p.iter().map(f).collect()
}

/// A world living on the card. Each property in its own array; the cells and the pools are in
/// the engine's block order (species `s`, then cell or piece).
pub struct WRun<'a> {
    m: &'a Multi,
    w: usize,
    h: usize,
    k: usize,
    n: usize,
    cn: usize,
    cells: [Buf; 2],
    cur: usize,
    num: Buf,
    eas: Buf,
    px: Buf,
    py: Buf,
    pr: Buf,
    pax: Buf,
    pay: Buf,
    ppt: Buf,
    ppf: Buf,
    ppb: Buf,
    pools: Buf,
    gx: Buf,
    gy: Buf,
    cellof: Buf,
    count: Buf,
    flags: Buf,
    cnt: Buf,
    pub spreading: bool,
    pub obstruct: bool,
    pub exchange: bool,
    shift: i32,
    mask: i64,
    wp: i64,
    step0: u64,
    pub steps_done: u64,
}

pub struct Out {
    pub cells: Vec<i64>,
    pub pools: Vec<i64>,
    pub held_cell: u64,
    pub held_pool: u64,
}

impl<'a> WRun<'a> {
    pub fn new(m: &'a Multi, d: &cl::DeviceInfo, world: &World) -> Result<WRun<'a>, String> {
        let p = &world.params;
        let (w, h, k) = (p.width as usize, p.height as usize, p.species as usize);
        let n = world.pieces.len();
        let cn = w * h;
        let procs = world.processes;
        let allowed = SPREAD | OBSTRUCT | EXCHANGE | if n == 0 { MOVE } else { 0 };
        if procs & !allowed != 0 {
            return Err(format!("stage A computes spreading, factors and exchange with pieces that do not move (processes {})", procs));
        }
        let exchange = procs & EXCHANGE != 0 && n > 0;
        let spreading = procs & SPREAD != 0;
        let obstruct = procs & OBSTRUCT != 0;
        if cn >= (1usize << 31) || n >= (1usize << 28) {
            return Err("limit: a world of 2^31 cells or 2^28 pieces is not supported".into());
        }
        let cell_bytes = (k * cn * 8) as u64;
        if cell_bytes > d.max_alloc || cell_bytes * 2 + (1 << 24) > d.global_mem {
            return Err(format!("the cells need {} bytes, device max alloc {} global {}", cell_bytes, d.max_alloc, d.global_mem));
        }
        if let Some(c) = world.cells.iter().find(|c| **c < 0 || **c > LIMIT_CELL) {
            return Err(format!("limit: a cell holds {} (limit 0 to 2^46)", c));
        }
        if exchange {
            if world.pools.len() != n * k {
                return Err("pools of the wrong length".into());
            }
            if let Some(c) = world.pools.iter().find(|c| **c < 0 || **c > LIMIT_POOL) {
                return Err(format!("limit: a pool holds {} (limit 0 to 2^52)", c));
            }
            if world.pieces.iter().any(|q| q.r < 4096 || q.r > (1 << 20)) {
                return Err("limit: radius outside 4096 to 2^20".into());
            }
        }
        let ib = |bytes: usize| m.buffer(bytes);
        let one = |data: &[i64]| -> Result<Buf, String> {
            let b = m.buffer(data.len() * 8)?;
            m.write_i64(&b, data)?;
            Ok(b)
        };
        let c0 = ib(k * cn * 8)?;
        let c1 = ib(k * cn * 8)?;
        m.write_i64(&c0, &world.cells)?;
        let numv: Vec<i64> = p.num.iter().map(|v| *v as i64).collect();
        let pools_card: Vec<i64> = if exchange {
            let mut v = vec![0i64; n * k];
            for i in 0..n {
                for s in 0..k {
                    v[s * n + i] = world.pools[i * k + s];
                }
            }
            v
        } else {
            vec![0i64; 1]
        };
        let pc = &world.pieces;
        let run = WRun {
            m,
            w,
            h,
            k,
            n,
            cn,
            cells: [c0, c1],
            cur: 0,
            num: one(&numv)?,
            eas: one(&world.ease)?,
            px: one(&col(pc, |q| q.x))?,
            py: one(&col(pc, |q| q.y))?,
            pr: one(&col(pc, |q| q.r))?,
            pax: one(&col(pc, |q| q.ax))?,
            pay: one(&col(pc, |q| q.ay))?,
            ppt: one(&col(pc, |q| q.pt as i64))?,
            ppf: one(&col(pc, |q| q.pf as i64))?,
            ppb: one(&col(pc, |q| q.pb as i64))?,
            pools: one(&pools_card)?,
            gx: ib(cn * 4)?,
            gy: ib(cn * 4)?,
            cellof: ib((n * 8).max(1) * 4)?,
            count: ib(cn * 4)?,
            flags: ib(16)?,
            cnt: ib(16)?,
            spreading,
            obstruct,
            exchange,
            shift: p.den.trailing_zeros() as i32,
            mask: (p.den - 1) as i64,
            wp: world.wp(),
            step0: world.step,
            steps_done: 0,
        };
        m.write_u32(&run.flags, &[0; 4])?;
        m.write_i64(&run.cnt, &[0; 2])?;
        Ok(run)
    }

    fn fill(&self, b: &Buf, len: usize, v: i32) -> Result<(), String> {
        self.m.launch(K_FILL, &[Arg::B(b), Arg::I32(len as i32), Arg::I32(v)], len)
    }

    /// The factors of the paths (to 1,024 where nothing touches).
    pub fn enqueue_factors(&self) -> Result<(), String> {
        self.fill(&self.gx, self.cn, 1024)?;
        self.fill(&self.gy, self.cn, 1024)?;
        if self.obstruct && self.n > 0 {
            self.m.launch(
                K_FACTORS,
                &[
                    Arg::B(&self.px),
                    Arg::B(&self.py),
                    Arg::B(&self.pr),
                    Arg::B(&self.ppt),
                    Arg::B(&self.gx),
                    Arg::B(&self.gy),
                    Arg::I32(self.w as i32),
                    Arg::I32(self.h as i32),
                    Arg::I64(self.wp),
                    Arg::I32(self.n as i32),
                ],
                self.n,
            )?;
        }
        Ok(())
    }

    /// The cell of each place and the count of places in each cell.
    pub fn enqueue_places(&self) -> Result<(), String> {
        self.fill(&self.count, self.cn, 0)?;
        if self.exchange {
            self.m.launch(
                K_PLACES,
                &[
                    Arg::B(&self.px),
                    Arg::B(&self.py),
                    Arg::B(&self.pr),
                    Arg::B(&self.pax),
                    Arg::B(&self.pay),
                    Arg::B(&self.cellof),
                    Arg::B(&self.count),
                    Arg::I32(self.w as i32),
                    Arg::I32(self.h as i32),
                    Arg::I32(self.n as i32),
                ],
                self.n,
            )?;
        }
        Ok(())
    }

    /// As the engine does at the start of a run: the factors and the places, once (the pieces
    /// do not move).
    pub fn prepare(&self) -> Result<(), String> {
        self.enqueue_factors()?;
        self.enqueue_places()?;
        self.m.finish()
    }

    pub fn enqueue_spread(&self) -> Result<(), String> {
        let (i, o) = (self.cur, 1 - self.cur);
        if self.spreading {
            self.m.launch_nd(
                K_SPREAD,
                &[
                    Arg::B(&self.cells[i]),
                    Arg::B(&self.cells[o]),
                    Arg::B(&self.num),
                    Arg::B(&self.gx),
                    Arg::B(&self.gy),
                    Arg::B(&self.flags),
                    Arg::I32(self.w as i32),
                    Arg::I32(self.h as i32),
                    Arg::I32(self.shift),
                    Arg::I64(self.mask),
                    Arg::I32(self.obstruct as i32),
                ],
                &[self.w, self.h, self.k],
            )
        } else {
            self.m.launch_nd(
                K_COPY,
                &[Arg::B(&self.cells[i]), Arg::B(&self.cells[o]), Arg::I32(self.w as i32), Arg::I32(self.h as i32)],
                &[self.w, self.h, self.k],
            )
        }
    }

    pub fn enqueue_exchange(&self) -> Result<(), String> {
        if !self.exchange {
            return Ok(());
        }
        let (i, o) = (self.cur, 1 - self.cur);
        self.m.launch_nd(
            K_EXCH,
            &[
                Arg::B(&self.cells[i]),
                Arg::B(&self.cells[o]),
                Arg::B(&self.pools),
                Arg::B(&self.cellof),
                Arg::B(&self.count),
                Arg::B(&self.pr),
                Arg::B(&self.ppf),
                Arg::B(&self.ppb),
                Arg::B(&self.eas),
                Arg::B(&self.flags),
                Arg::B(&self.cnt),
                Arg::I32(self.n as i32),
                Arg::I64(self.cn as i64),
            ],
            &[self.n, self.k],
        )
    }

    /// One step, enqueued, not waited for.
    pub fn step_enqueue(&mut self) -> Result<(), String> {
        self.enqueue_spread()?;
        self.enqueue_exchange()?;
        self.cur = 1 - self.cur;
        self.steps_done += 1;
        Ok(())
    }

    /// `k` steps; the card is waited for now and then, nothing is moved to the processor.
    pub fn steps(&mut self, k: u64) -> Result<(), String> {
        for i in 0..k {
            self.step_enqueue()?;
            if i % 32 == 31 {
                self.m.finish()?;
            }
        }
        self.m.finish()
    }

    /// The cells, pools (engine order, piece by species) and counters, read once. Err if a fixed
    /// limit was passed.
    pub fn read(&self) -> Result<Out, String> {
        let mut f = [0u32; 4];
        self.m.read_u32(&self.flags, &mut f)?;
        if f[0] & 1 != 0 {
            return Err("limit passed: a cell amount left the range 0 to 2^46".into());
        }
        if f[0] & 2 != 0 {
            return Err("limit passed: a pool left the range 0 to 2^52".into());
        }
        if f[0] & 4 != 0 {
            return Err("limit passed: a product in exchange would not fit in 63 bits".into());
        }
        let mut cells = vec![0i64; self.k * self.cn];
        self.m.read_i64(&self.cells[self.cur], &mut cells)?;
        let mut c = [0i64; 2];
        self.m.read_i64(&self.cnt, &mut c)?;
        let mut pools = Vec::new();
        if self.exchange {
            let mut t = vec![0i64; self.n * self.k];
            self.m.read_i64(&self.pools, &mut t)?;
            pools = vec![0i64; self.n * self.k];
            for s in 0..self.k {
                for i in 0..self.n {
                    pools[i * self.k + s] = t[s * self.n + i];
                }
            }
        }
        Ok(Out { cells, pools, held_cell: c[0] as u64, held_pool: c[1] as u64 })
    }

    /// The world as the engine would hold it after the steps run here.
    pub fn read_world(&self, from: &World) -> Result<World, String> {
        let o = self.read()?;
        let mut out = from.clone();
        out.cells = o.cells;
        if self.exchange {
            out.pools = o.pools;
        }
        out.held_cell = from.held_cell + o.held_cell;
        out.held_pool = from.held_pool + o.held_pool;
        out.step = self.step0 + self.steps_done;
        Ok(out)
    }
}

fn fp_of(b: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &x in b {
        h ^= x as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

/// The card's world after `steps` steps from `w0`.
fn card_world(m: &Multi, d: &cl::DeviceInfo, w0: &World, steps: u64) -> Result<World, String> {
    let mut r = WRun::new(m, d, w0)?;
    r.prepare()?;
    r.steps(steps)?;
    r.read_world(w0)
}

/// Step by step on both (the card is read back at every step, for diagnosis only): the first
/// step, and the first cell, pool or counter, that differs.
fn diagnose(m: &Multi, d: &cl::DeviceInfo, w0: &World, steps: u64) -> Result<String, String> {
    let mut e = w0.clone();
    let mut r = WRun::new(m, d, w0)?;
    r.prepare()?;
    let (w, n, k) = (w0.params.width as usize, w0.params.width as usize * w0.params.height as usize, w0.params.species as usize);
    for s in 1..=steps {
        e.run(1, 3);
        r.step_enqueue()?;
        r.m.finish()?;
        let c = r.read_world(w0)?;
        if let Some(i) = (0..c.cells.len()).find(|&i| c.cells[i] != e.cells[i]) {
            return Ok(format!(
                "first difference at step {} species {} cell x {} y {}: card {} engine {}",
                s, i / n, (i % n) % w, (i % n) / w, c.cells[i], e.cells[i]
            ));
        }
        if let Some(i) = (0..c.pools.len().min(e.pools.len())).find(|&i| c.pools[i] != e.pools[i]) {
            return Ok(format!("first difference at step {} pool of piece {} species {}: card {} engine {}", s, i / k, i % k, c.pools[i], e.pools[i]));
        }
        if c.held_cell != e.held_cell || c.held_pool != e.held_pool {
            return Ok(format!(
                "first difference at step {} in the counters: card {}/{} engine {}/{}",
                s, c.held_cell, c.held_pool, e.held_cell, e.held_pool
            ));
        }
    }
    Ok("no difference found stepwise (the saved bytes differ elsewhere)".into())
}

/// Every case of E009 with no moving piece, and the numbers of steps its test uses. 60 steps
/// (the number of E009 check 15) is added for every case.
fn cases_list() -> Vec<(&'static str, Vec<u64>)> {
    let mut v: Vec<(&'static str, Vec<u64>)> = Vec::new();
    for n in cases::L4_NAMES {
        let mut st: Vec<u64> = match n {
            "sink" | "sink_closed" => continue,
            "wall0" | "wall64" | "wall410" | "wall512" | "wall1024" | "wall_none" => vec![2000],
            "ring0" => vec![500, 2000],
            "ring_gap" | "ring_flat" | "ring64" | "ring410" | "ring_polar" => vec![2000],
            "fill" | "fill_front" | "fill_tight" => vec![4000],
            "fill_two" | "fill_ease" => vec![64],
            "empty" | "empty_small" => vec![1, 8, 64],
            "clump" | "clump_open" => vec![200],
            "clump_loose" | "clump_sealed" => vec![3000],
            "crowd" => vec![10],
            _ => vec![],
        };
        st.push(60);
        st.sort();
        st.dedup();
        v.push((n, st));
    }
    v
}

pub fn check_device(d: &cl::DeviceInfo) -> Result<bool, String> {
    println!("device {}: {}", d.index, d.name);
    let m = match Multi::new(d, SOURCE, &NAMES) {
        Ok(m) => m,
        Err(e) => {
            println!("water-check FAIL program did not build: {}", e);
            return Ok(false);
        }
    };
    let (mut pass, mut fail) = (0u32, 0u32);
    for (name, steps) in cases_list() {
        let w0 = cases::l4_build(name)?;
        let mut ok = true;
        let mut detail = String::new();
        let mut last = String::new();
        for &st in &steps {
            let mut e = w0.clone();
            e.run(st, 3);
            let c = match card_world(&m, d, &w0, st) {
                Ok(c) => c,
                Err(msg) => {
                    ok = false;
                    detail = format!("steps {}: {}", st, msg);
                    break;
                }
            };
            let (bc, be) = (to_bytes(&c), to_bytes(&e));
            let same = bc == be && c.held_cell == e.held_cell && c.held_pool == e.held_pool;
            last = format!(
                "held_cell {}/{} held_pool {}/{} fingerprint {:016x}/{:016x}",
                c.held_cell, e.held_cell, c.held_pool, e.held_pool, fp_of(&bc), fp_of(&be)
            );
            if !same {
                ok = false;
                detail = format!("steps {}: {}", st, diagnose(&m, d, &w0, st)?);
                break;
            }
        }
        let list: Vec<String> = steps.iter().map(|s| s.to_string()).collect();
        println!("water-check {} {} steps {} (card/engine) {}{}", if ok { "PASS" } else { "FAIL" }, name, list.join(","), last,
                 if ok { String::new() } else { format!(" ; {}", detail) });
        if ok {
            pass += 1;
        } else {
            fail += 1;
        }
    }
    println!("water-check device {} PASS {} FAIL {}", d.index, pass, fail);
    Ok(fail == 0)
}

// ---- speed -------------------------------------------------------------------------------

pub fn bench(d: &cl::DeviceInfo, pieces: usize, species: usize, steps: u64) -> Result<(), String> {
    let mut w = cases::heap_water(pieces, species);
    w.processes = SPREAD | OBSTRUCT | EXCHANGE; // the pieces are held still
    println!(
        "world {} x {} cells, {} species, {} pieces, passage 410, permeability 1024, pieces held still where the heap starts",
        w.params.width, w.params.height, species, pieces
    );
    // the engine, 6 threads, same session
    let mut e = w.clone();
    let t = Instant::now();
    e.run(steps, 6);
    let ens = t.elapsed().as_nanos().max(1);
    println!("engine threads 6 steps {} steps_per_second {:.3}", steps, steps as f64 * 1e9 / ens as f64);

    let m = Multi::new(d, SOURCE, &NAMES)?;
    let mut r = WRun::new(&m, d, &w)?;
    let t = Instant::now();
    r.prepare()?;
    let prep_ns = t.elapsed().as_nanos().max(1);
    let t = Instant::now();
    r.steps(steps)?;
    let ns = t.elapsed().as_nanos().max(1);
    let t = Instant::now();
    let back = r.read_world(&w)?;
    let read_ms = t.elapsed().as_secs_f64() * 1000.0;
    let same = to_bytes(&back) == to_bytes(&e) && back.held_cell == e.held_cell && back.held_pool == e.held_pool;
    println!(
        "device {} steps {} steps_per_second {:.3} ms_per_step {:.3} factors_and_places_once_ms {:.3} read_back_ms {:.1} equals_engine {} held_cell {} held_pool {}",
        d.index, steps, steps as f64 * 1e9 / ns as f64, ns as f64 / 1e6 / steps as f64, prep_ns as f64 / 1e6, read_ms, same,
        back.held_cell, back.held_pool
    );
    drop(r);

    // the share of a step: spreading alone, then the factors and places repeated
    let mut rs = WRun::new(&m, d, &w)?;
    rs.exchange = false;
    rs.prepare()?;
    let t = Instant::now();
    rs.steps(steps)?;
    let sns = t.elapsed().as_nanos().max(1);
    drop(rs);
    let rf = WRun::new(&m, d, &w)?;
    rf.prepare()?;
    let t = Instant::now();
    for i in 0..steps {
        rf.enqueue_factors()?;
        if i % 32 == 31 {
            m.finish()?;
        }
    }
    m.finish()?;
    let fns = t.elapsed().as_nanos().max(1);
    let t = Instant::now();
    for i in 0..steps {
        rf.enqueue_places()?;
        if i % 32 == 31 {
            m.finish()?;
        }
    }
    m.finish()?;
    let pns = t.elapsed().as_nanos().max(1);
    let per = |x: u128| x as f64 / 1e6 / steps as f64;
    let ex_ns = ns.saturating_sub(sns);
    let total = ns + prep_ns;
    let pc = |x: u128| 100.0 * x as f64 / total as f64;
    println!(
        "device {} share_percent_of_run spreading {:.1} exchange {:.1} factors_and_places_once {:.1}",
        d.index, pc(sns), pc(ex_ns), pc(prep_ns)
    );
    println!(
        "device {} ms_per_step spreading {:.3} exchange {:.3} (full step minus spreading); if the pieces moved, per step: factors {:.3} places {:.3}",
        d.index, per(sns), per(ex_ns), per(fns), per(pns)
    );
    let _ = CELL;
    Ok(())
}
