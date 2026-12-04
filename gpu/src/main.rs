mod cl;
mod cpu;
mod flow;
mod pcs;
mod split;
mod water;

use fickle_engine::expfile;
use fickle_engine::hash::fingerprint;
use fickle_engine::world::{Params, World, MAX_AMOUNT};
use std::time::Instant;

const SOURCE: &str = include_str!("spread.cl");
static CHECKED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
const BIG: (u32, u32, u32) = (1024, 512, 8);

fn arg(args: &[String], key: &str) -> Option<String> {
    args.iter().position(|a| a == key).and_then(|i| args.get(i + 1).cloned())
}
fn num<T: std::str::FromStr>(args: &[String], key: &str) -> Result<T, String> {
    arg(args, key).ok_or(format!("missing {}", key))?.parse().map_err(|_| format!("bad {}", key))
}

fn fits(d: &cl::DeviceInfo, world_bytes: u64) -> bool {
    world_bytes <= d.max_alloc && world_bytes * 2 + (1 << 20) <= d.global_mem
}

/// A world living on the card: two buffers swapped each step.
struct Run<'a> {
    s: &'a cl::Session,
    bufs: [cl::Buffer; 2],
    num: cl::Buffer,
    cur: usize,
    w: i32,
    h: i32,
    k: i32,
    shift: i32,
    mask: i64,
    steps: u64,
}

impl<'a> Run<'a> {
    fn new(s: &'a cl::Session, world: &World) -> Result<Run<'a>, String> {
        let p = &world.params;
        let n = world.cells.len();
        let bufs = [s.buffer(n)?, s.buffer(n)?];
        let num = s.buffer(p.num.len())?;
        let numv: Vec<i64> = p.num.iter().map(|v| *v as i64).collect();
        s.write(&num, &numv)?;
        if s.planes {
            s.write(&bufs[0], &world.cells)?;
        } else {
            let n = p.width as usize * p.height as usize;
            s.write(&bufs[0], &blocks_to_cells(&world.cells, n, p.species as usize))?;
        }
        Ok(Run {
            s,
            bufs,
            num,
            cur: 0,
            w: p.width as i32,
            h: p.height as i32,
            k: p.species as i32,
            shift: p.den.trailing_zeros() as i32,
            mask: (p.den - 1) as i64,
            steps: 0,
        })
    }
    fn step(&mut self) -> Result<(), String> {
        let (i, o) = (self.cur, 1 - self.cur);
        self.s.spread(&self.bufs[i], &self.bufs[o], &self.num, self.w, self.h, self.k, self.shift,
                      self.mask)?;
        self.cur = o;
        self.steps += 1;
        Ok(())
    }
    fn steps(&mut self, n: u64) -> Result<(), String> {
        for i in 0..n {
            self.step()?;
            if i % 64 == 63 {
                self.s.finish()?;
            }
        }
        self.s.finish()
    }
    fn read(&self, out: &mut [i64]) -> Result<(), String> {
        if self.s.planes {
            self.s.read(&self.bufs[self.cur], out)
        } else {
            let mut t = vec![0i64; out.len()];
            self.s.read(&self.bufs[self.cur], &mut t)?;
            let (n, k) = (self.w as usize * self.h as usize, self.k as usize);
            out.copy_from_slice(&cells_to_blocks(&t, n, k));
            Ok(())
        }
    }
}

/// Run `steps` on the card from `world`'s cells; return the world as the engine sees it.
fn card_world(s: &cl::Session, world: &World, steps: u64) -> Result<World, String> {
    let mut r = Run::new(s, world)?;
    r.steps(steps)?;
    let mut out = world.clone();
    r.read(&mut out.cells)?;
    out.step = world.step + steps;
    Ok(out)
}

fn cpu_spec(w: &World) -> cpu::Spec {
    let p = &w.params;
    cpu::Spec {
        w: p.width as usize,
        h: p.height as usize,
        k: p.species as usize,
        shift: p.den.trailing_zeros(),
        mask: (p.den - 1) as i64,
        num: p.num.iter().map(|v| *v as i64).collect(),
        checked: CHECKED.load(std::sync::atomic::Ordering::Relaxed),
    }
}

/// The world after `steps` steps on the processor, species apart, `threads` threads.
fn cpu_world(world: &World, steps: u64, threads: usize) -> World {
    let sp = cpu_spec(world);
    let bands = cpu::prepare(&world.cells, &sp, threads);
    let bands = cpu::run(bands, &sp, steps);
    let mut out = world.clone();
    out.cells = cpu::gather(&bands);
    out.step = world.step + steps;
    out
}

/// Engine order (one block per species, s*n + i) to cell order (i*k + s), for the `cell` and `one` kernels.
fn blocks_to_cells(blocks: &[i64], n: usize, k: usize) -> Vec<i64> {
    let mut t = vec![0i64; blocks.len()];
    for s in 0..k {
        for i in 0..n {
            t[i * k + s] = blocks[s * n + i];
        }
    }
    t
}

/// Cell order back to the engine's order.
fn cells_to_blocks(cells: &[i64], n: usize, k: usize) -> Vec<i64> {
    let mut t = vec![0i64; cells.len()];
    for s in 0..k {
        for i in 0..n {
            t[s * n + i] = cells[i * k + s];
        }
    }
    t
}

fn make(w: u32, h: u32, k: u32, den: u64, num: &[u64], seed: u64, fill: u64) -> Result<World, String> {
    let mut x = World::new(Params { width: w, height: h, species: k, den, num: num.to_vec(), seed })?;
    x.fill_uneven(fill)?;
    Ok(x)
}

fn big_world() -> Result<World, String> {
    make(BIG.0, BIG.1, BIG.2, 1024, &[128; 8], 5, 1_000_000_000_000)
}

fn line(n: u32, ok: bool, what: &str, fp: Option<u64>) -> bool {
    match fp {
        Some(f) => println!("check {} {} {} fingerprint {:016x}", n, if ok { "PASS" } else { "FAIL" }, what, f),
        None => println!("check {} {} {}", n, if ok { "PASS" } else { "FAIL" }, what),
    }
    ok
}

fn check_device(d: &cl::DeviceInfo, kn: &str) -> Result<bool, String> {
    println!("device {}: {}", d.index, d.name);
    let mut all = true;
    let s = match cl::Session::new(d, SOURCE, kn) {
        Ok(s) => s,
        Err(e) => {
            println!("check 1 FAIL {}", e);
            return Ok(false);
        }
    };
    all &= line(1, d.is_gpu, &format!("listed as {}, program with 64-bit integers compiled", d.name), None);

    // 2
    let c2 = make(96, 64, 2, 1024, &[128, 32], 2, 1_000_000_000_000)?;
    let f2 = fingerprint(&card_world(&s, &c2, 500)?);
    all &= line(2, f2 == 0xb6ad282e3e0168c6, "expected b6ad282e3e0168c6", Some(f2));

    // 3
    let c3 = expfile::build("../engine/exp/e001.exp")?;
    let f3 = fingerprint(&card_world(&s, &c3, 200)?);
    all &= line(3, f3 == 0xaf1a177b11c2ba3a, "expected af1a177b11c2ba3a", Some(f3));

    // 4
    let mut ok4 = true;
    'outer: for den in [8u64, 1024, 65536] {
        let mut cpu = make(48, 32, 2, den, &[den / 8, den / 8], 11, MAX_AMOUNT as u64)?;
        let mut r = Run::new(&s, &cpu)?;
        let mut buf = vec![0i64; cpu.cells.len()];
        for step in 0..300 {
            cpu.advance(3);
            r.step()?;
            r.read(&mut buf)?;
            if let Some(i) = (0..buf.len()).find(|&i| buf[i] != cpu.cells[i]) {
                println!("  mismatch den {} step {} cell {} card {} processor {}", den, step, i, buf[i],
                         cpu.cells[i]);
                ok4 = false;
                break 'outer;
            }
        }
    }
    all &= line(4, ok4, "card equals processor at every step, den 8, 1024, 65536, 300 steps", None);

    // 5
    let bytes = BIG.0 as u64 * BIG.1 as u64 * BIG.2 as u64 * 8;
    if !fits(d, bytes) {
        println!("check 5 and 6 skipped: world needs {} bytes, device max alloc {} global {}", bytes,
                 d.max_alloc, d.global_mem);
        return Ok(false);
    }
    let big = big_world()?;
    let mut cpu = big.clone();
    for _ in 0..500 {
        cpu.advance(6);
    }
    let fcpu = fingerprint(&cpu);
    let fcard = fingerprint(&card_world(&s, &big, 500)?);
    all &= line(5, fcard == fcpu, &format!("processor six threads {:016x}", fcpu), Some(fcard));

    // 6
    let mut fps = Vec::new();
    for _ in 0..10 {
        fps.push(fingerprint(&card_world(&s, &big, 500)?));
    }
    let ok6 = fps.iter().all(|f| *f == fps[0]);
    all &= line(6, ok6, "ten runs in one process (second half: run fg hash twice)", Some(fps[0]));
    if !ok6 {
        println!("  fingerprints {:x?}", fps);
    }
    Ok(all)
}

fn cpu_check() -> Result<bool, String> {
    let mut ok = true;
    let c1 = make(96, 64, 2, 1024, &[128, 32], 2, 1_000_000_000_000)?;
    let f1 = fingerprint(&cpu_world(&c1, 500, 1));
    ok &= line(1, f1 == 0xb6ad282e3e0168c6, "expected b6ad282e3e0168c6", Some(f1));
    let c2 = expfile::build("../engine/exp/e001.exp")?;
    let f2 = fingerprint(&cpu_world(&c2, 200, 1));
    ok &= line(2, f2 == 0xaf1a177b11c2ba3a, "expected af1a177b11c2ba3a", Some(f2));
    let big = big_world()?;
    for t in [1usize, 3, 6, 12] {
        let f = fingerprint(&cpu_world(&big, 500, t));
        ok &= line(3, f == 0xce30539dd3caa0a9, &format!("large world, {} threads, expected ce30539dd3caa0a9", t), Some(f));
    }
    Ok(ok)
}

fn pick(devs: &[cl::DeviceInfo], args: &[String]) -> Result<Vec<usize>, String> {
    if arg(args, "--device").is_some() {
        let n: usize = num(args, "--device")?;
        if n >= devs.len() {
            return Err(format!("no device {}", n));
        }
        Ok(vec![n])
    } else {
        Ok(devs.iter().filter(|d| d.is_gpu).map(|d| d.index).collect())
    }
}

fn run(args: &[String]) -> Result<i32, String> {
    let cmd = args.get(1).ok_or("usage: fg devices|check|hash|bench")?.as_str();
    let devs = cl::list_devices()?;
    if let Some(v) = arg(args, "--xmode") {
        water::XMODE.store(v.parse().map_err(|_| "bad --xmode")?, std::sync::atomic::Ordering::Relaxed);
    }
    cl::POISON.store(args.iter().any(|a| a == "--poison"), std::sync::atomic::Ordering::Relaxed);
    if let Some(v) = arg(args, "--only") {
        *water::ONLY.lock().unwrap() = v.split(',').map(|s| s.to_string()).collect();
    }
    CHECKED.store(args.iter().any(|a| a == "--checked"), std::sync::atomic::Ordering::Relaxed);
    let kn = match arg(args, "--kernel").as_deref() {
        None | Some("cell") => "spread",
        Some("one") => "spread_one",
        Some("planes") => "spread_planes",
        Some(o) => return Err(format!("unknown kernel {}", o)),
    };
    match cmd {
        "devices" => {
            println!("linking {}", cl::LINKING);
            for d in &devs {
                println!(
                    "device {} platform {} ({}) name {} vendor {} type {} ({}) version {} global_mem_MiB {} max_alloc_MiB {}",
                    d.index, d.platform, d.platform_name, d.name, d.vendor, d.type_bits,
                    if d.is_gpu { "GPU" } else { "not GPU" }, d.version, d.global_mem >> 20,
                    d.max_alloc >> 20
                );
            }
            Ok(0)
        }
        "check" => {
            let sel = pick(&devs, args)?;
            if sel.is_empty() {
                println!("no device of type GPU");
                return Ok(1);
            }
            let mut code = 0;
            for i in sel {
                if !check_device(&devs[i], &kn)? {
                    code = 1;
                }
            }
            Ok(code)
        }
        "hash" => {
            let sel = pick(&devs, args)?;
            for i in sel {
                let s = cl::Session::new(&devs[i], SOURCE, kn)?;
                let w = card_world(&s, &big_world()?, 500)?;
                println!("fingerprint {:016x}", fingerprint(&w));
            }
            Ok(0)
        }
        "bench" => {
            let width: u32 = num(args, "--width")?;
            let height: u32 = num(args, "--height")?;
            let k: u32 = num(args, "--species")?;
            let steps: u64 = num(args, "--steps")?;
            let sel = pick(&devs, args)?;
            for i in sel {
                let d = &devs[i];
                let bytes = width as u64 * height as u64 * k as u64 * 8;
                if !fits(d, bytes) {
                    println!("skipped: world needs {} bytes, device max alloc {} global {}", bytes,
                             d.max_alloc, d.global_mem);
                    continue;
                }
                let s = cl::Session::new(d, SOURCE, kn)?;
                let w = make(width, height, k, 1024, &vec![64; k as usize], 1, 1_000_000_000_000)?;
                let t0 = Instant::now();
                let mut r = Run::new(&s, &w)?;
                s.finish()?;
                let write_ms = t0.elapsed().as_secs_f64() * 1000.0;
                let t = Instant::now();
                r.steps(steps)?;
                let ns = t.elapsed().as_nanos().max(1);
                let ups = width as u128 * height as u128 * k as u128 * steps as u128 * 1_000_000_000 / ns;
                let mut back = vec![0i64; w.cells.len()];
                let t2 = Instant::now();
                r.read(&mut back)?;
                let read_ms = t2.elapsed().as_secs_f64() * 1000.0;
                println!("device {} updates_per_second {}", d.index, ups);
                println!("device {} write_ms {:.1} read_ms {:.1}", d.index, write_ms, read_ms);
            }
            Ok(0)
        }
        "pieces-check" => {
            let n: usize = num(args, "--device")?;
            let d = devs.get(n).ok_or(format!("no device {}", n))?;
            Ok(if pcs::check_device(d)? { 0 } else { 1 })
        }
        "pieces-bench" => {
            let pieces: usize = num(args, "--pieces")?;
            let steps: u64 = num(args, "--steps")?;
            let settle: u64 = num(args, "--settle").unwrap_or(300);
            if let Ok(t) = num::<usize>(args, "--engine-threads") {
                pcs::bench_engine(t, pieces, steps, settle);
            } else {
                let n: usize = num(args, "--device")?;
                let d = devs.get(n).ok_or(format!("no device {}", n))?;
                if let Some(name) = arg(args, "--probe") {
                    pcs::bench_probe(d, pieces, steps, settle, &name)?;
                } else {
                    pcs::bench_card(d, pieces, steps, settle)?;
                }
            }
            Ok(0)
        }
        "pieces-product" => {
            pcs::product_scan();
            Ok(0)
        }
        "water-check" => {
            let n: usize = num(args, "--device")?;
            let d = devs.get(n).ok_or(format!("no device {}", n))?;
            Ok(if water::check_device(d)? { 0 } else { 1 })
        }
        "chem-check" => {
            let n: usize = num(args, "--device")?;
            let d = devs.get(n).ok_or(format!("no device {}", n))?;
            Ok(if water::chem_check_device(d)? { 0 } else { 1 })
        }
        "life-check" => {
            // `--kt N --kd N --kl N` give every case world those constants (engine and card alike)
            if arg(args, "--kt").is_some() || arg(args, "--kd").is_some() || arg(args, "--kl").is_some() {
                *water::KCONST.lock().unwrap() = Some((num(args, "--kt")?, num(args, "--kd")?, num(args, "--kl")?));
            }
            let n: usize = num(args, "--device")?;
            let d = devs.get(n).ok_or(format!("no device {}", n))?;
            Ok(if water::life_check_device(d)? { 0 } else { 1 })
        }
        "flow-check" => {
            // E014 stage E: law L11 on the card against the engine (`--short` leaves out the runs of more than 100,000 steps)
            let n: usize = num(args, "--device")?;
            let d = devs.get(n).ok_or(format!("no device {}", n))?;
            Ok(if flow::check_device(d, args.iter().any(|a| a == "--short"))? { 0 } else { 1 })
        }
        "run" => {
            // E014 stage W: `fg run --device N --in FILE --steps N --out FILE [--times T] [--save-every M --record DIR] [--timing]`
            // stage R: `--every E` (with --record DIR) writes the files `fe run --record DIR --every E` writes;
            // `--event-places N` sets the places for a chunk's events (default water::EVENT_PLACES)
            let n: usize = num(args, "--device")?;
            let d = devs.get(n).ok_or(format!("no device {}", n))?;
            let input = arg(args, "--in").ok_or("missing --in")?;
            let out = arg(args, "--out").ok_or("missing --out")?;
            let times: usize = num(args, "--times").unwrap_or(1);
            let save_every: u64 = num(args, "--save-every").unwrap_or(0);
            // stage F: `--adh N` gives every piece that adhesion on both halves before the first step;
            // `--engine-threads T [--engine-out FILE]` runs the engine on the same world in this program and compares
            let adh: Option<i64> = match arg(args, "--adh") {
                Some(v) => Some(v.parse().map_err(|_| "bad --adh")?),
                None => None,
            };
            let eout = arg(args, "--engine-out");
            let engine = match arg(args, "--engine-threads") {
                Some(v) => Some((v.parse::<usize>().map_err(|_| "bad --engine-threads")?, eout.as_deref())),
                None => None,
            };
            let ok = water::run_saved(d, &input, num(args, "--steps")?, &out, times, save_every, arg(args, "--record").as_deref(), args.iter().any(|a| a == "--timing"), adh, engine,
                                  if arg(args, "--every").is_some() { num(args, "--every")? } else { 0 },
                                  if arg(args, "--event-places").is_some() { num(args, "--event-places")? } else { water::EVENT_PLACES })?;
            Ok(if ok { 0 } else { 1 })
        }
        "bond-check" => {
            // E014 stage F: bonds and turning on the card against the engine (checks F2 to F5 and F8)
            let n: usize = num(args, "--device")?;
            let d = devs.get(n).ok_or(format!("no device {}", n))?;
            Ok(if water::bond_check_device(d)? { 0 } else { 1 })
        }
        "life-run" => {
            // E014 stage D, D4: `fg life-run --device 0 --width 2000 --depth 1000 --species 8 --pieces 4000 --steps 3000 --times 5 --scatter --digest --light --heat --move --grow [--expect-fp HEX --expect-pieces N] [--timing]`
            let n: usize = num(args, "--device")?;
            let d = devs.get(n).ok_or(format!("no device {}", n))?;
            let bw = water::BenchWorld {
                width: num(args, "--width").unwrap_or(0),
                depth: num(args, "--depth").unwrap_or(0),
                scatter: args.iter().any(|a| a == "--scatter"),
                digest: args.iter().any(|a| a == "--digest"),
                light: args.iter().any(|a| a == "--light"),
                heat: args.iter().any(|a| a == "--heat"),
                mv: args.iter().any(|a| a == "--move"),
                grow: args.iter().any(|a| a == "--grow"),
                flow: args.iter().any(|a| a == "--flow"),
                adh: num(args, "--adh").unwrap_or(0),
            };
            let expect = match (arg(args, "--expect-fp"), arg(args, "--expect-pieces")) {
                (Some(f), Some(p)) => Some((u64::from_str_radix(&f, 16).map_err(|_| "bad --expect-fp")?, p.parse::<usize>().map_err(|_| "bad --expect-pieces")?)),
                (None, None) => None,
                _ => return Err("--expect-fp and --expect-pieces go together".into()),
            };
            let ok = water::life_run(d, num(args, "--pieces")?, num(args, "--species")?, num(args, "--steps")?, num(args, "--times")?, &bw, expect, args.iter().any(|a| a == "--timing"))?;
            Ok(if ok { 0 } else { 1 })
        }
        "chem-trace" => {
            let n: usize = num(args, "--device")?;
            let d = devs.get(n).ok_or(format!("no device {}", n))?;
            let bw = water::BenchWorld {
                width: num(args, "--width").unwrap_or(0),
                depth: num(args, "--depth").unwrap_or(0),
                scatter: args.iter().any(|a| a == "--scatter"),
                digest: args.iter().any(|a| a == "--digest"),
                light: args.iter().any(|a| a == "--light"),
                heat: args.iter().any(|a| a == "--heat"),
                mv: args.iter().any(|a| a == "--move"),
                grow: args.iter().any(|a| a == "--grow"),
                flow: args.iter().any(|a| a == "--flow"),
                adh: num(args, "--adh").unwrap_or(0),
            };
            water::chem_trace(d, num(args, "--pieces")?, num(args, "--species")?, num(args, "--steps")?, num(args, "--times")?, num(args, "--every")?, &bw)?;
            Ok(0)
        }
        "chem-repeat" => {
            let n: usize = num(args, "--device")?;
            let d = devs.get(n).ok_or(format!("no device {}", n))?;
            let bw = water::BenchWorld {
                width: num(args, "--width").unwrap_or(0),
                depth: num(args, "--depth").unwrap_or(0),
                scatter: args.iter().any(|a| a == "--scatter"),
                digest: args.iter().any(|a| a == "--digest"),
                light: args.iter().any(|a| a == "--light"),
                heat: args.iter().any(|a| a == "--heat"),
                mv: args.iter().any(|a| a == "--move"),
                grow: args.iter().any(|a| a == "--grow"),
                flow: args.iter().any(|a| a == "--flow"),
                adh: num(args, "--adh").unwrap_or(0),
            };
            Ok(if water::chem_repeat(d, num(args, "--pieces")?, num(args, "--species")?, num(args, "--steps")?, num(args, "--times")?, &bw)? { 0 } else { 1 })
        }
        "chem-bench" => {
            let n: usize = num(args, "--device")?;
            let d = devs.get(n).ok_or(format!("no device {}", n))?;
            let pieces: usize = num(args, "--pieces")?;
            let species: usize = num(args, "--species")?;
            let steps: u64 = num(args, "--steps")?;
            let bw = water::BenchWorld {
                width: num(args, "--width").unwrap_or(0),
                depth: num(args, "--depth").unwrap_or(0),
                scatter: args.iter().any(|a| a == "--scatter"),
                digest: args.iter().any(|a| a == "--digest"),
                light: args.iter().any(|a| a == "--light"),
                heat: args.iter().any(|a| a == "--heat"),
                mv: args.iter().any(|a| a == "--move"),
                grow: args.iter().any(|a| a == "--grow"),
                flow: args.iter().any(|a| a == "--flow"),
                adh: num(args, "--adh").unwrap_or(0),
            };
            if bw.width > 0 && bw.depth == 0 {
                return Err("--width needs --depth".into());
            }
            water::chem_bench(d, pieces, species, steps, &bw)?;
            Ok(0)
        }
        "water-parts" => {
            let n: usize = num(args, "--device")?;
            let d = devs.get(n).ok_or(format!("no device {}", n))?;
            let pieces: usize = num(args, "--pieces")?;
            let species: usize = num(args, "--species")?;
            let steps: u64 = num(args, "--steps")?;
            water::water_parts(d, pieces, species, steps)?;
            Ok(0)
        }
        "water-bench" => {
            let n: usize = num(args, "--device")?;
            let d = devs.get(n).ok_or(format!("no device {}", n))?;
            let pieces: usize = num(args, "--pieces")?;
            let species: usize = num(args, "--species")?;
            let steps: u64 = num(args, "--steps")?;
            water::bench(d, pieces, species, steps)?;
            Ok(0)
        }
        "split-check" => Ok(if split_check(&devs)? { 0 } else { 1 }),
        "split-bench" => {
            split_bench(&devs, args)?;
            Ok(0)
        }
        "cpu-check" => {
            Ok(if cpu_check()? { 0 } else { 1 })
        }
        "all-checks" => {
            let mut failed = 0;
            for di in 0..2usize {
                for kname in ["spread", "spread_one", "spread_planes"] {
                    println!("== check, device {}, kernel {}", di, kname);
                    match devs.get(di) {
                        None => {
                            println!("device {} is missing: FAIL", di);
                            failed += 1;
                        }
                        Some(d) => {
                            if !check_device(d, kname).unwrap_or_else(|e| {
                                println!("error: {}", e);
                                false
                            }) {
                                failed += 1;
                            }
                        }
                    }
                }
            }
            println!("== cpu-check");
            if !cpu_check().unwrap_or_else(|e| {
                println!("error: {}", e);
                false
            }) {
                failed += 1;
            }
            println!("== split-check");
            if !split_check(&devs).unwrap_or_else(|e| {
                println!("error: {}", e);
                false
            }) {
                failed += 1;
            }
            for di in 0..2usize {
                println!("== pieces-check, device {}", di);
                match devs.get(di) {
                    None => {
                        println!("device {} is missing: FAIL", di);
                        failed += 1;
                    }
                    Some(d) => {
                        if !pcs::check_device(d).unwrap_or_else(|e| {
                            println!("error: {}", e);
                            false
                        }) {
                            failed += 1;
                        }
                    }
                }
            }
            for di in 0..2usize {
                println!("== water-check, device {}", di);
                match devs.get(di) {
                    None => {
                        println!("device {} is missing: FAIL", di);
                        failed += 1;
                    }
                    Some(d) => {
                        if !water::check_device(d).unwrap_or_else(|e| {
                            println!("error: {}", e);
                            false
                        }) {
                            failed += 1;
                        }
                    }
                }
            }
            for di in 0..2usize {
                println!("== chem-check, device {}", di);
                match devs.get(di) {
                    None => {
                        println!("device {} is missing: FAIL", di);
                        failed += 1;
                    }
                    Some(d) => {
                        if !water::chem_check_device(d).unwrap_or_else(|e| {
                            println!("error: {}", e);
                            false
                        }) {
                            failed += 1;
                        }
                    }
                }
            }
            for di in 0..2usize {
                // the second device runs the short set (the three runs of more than 100,000 steps are left out)
                println!("== flow-check, device {}{}", di, if di == 0 { "" } else { " (short)" });
                match devs.get(di) {
                    None => {
                        println!("device {} is missing: FAIL", di);
                        failed += 1;
                    }
                    Some(d) => {
                        if !flow::check_device(d, di != 0).unwrap_or_else(|e| {
                            println!("error: {}", e);
                            false
                        }) {
                            failed += 1;
                        }
                    }
                }
            }
            for di in 0..2usize {
                println!("== bond-check, device {}", di);
                match devs.get(di) {
                    None => {
                        println!("device {} is missing: FAIL", di);
                        failed += 1;
                    }
                    Some(d) => {
                        if !water::bond_check_device(d).unwrap_or_else(|e| {
                            println!("error: {}", e);
                            false
                        }) {
                            failed += 1;
                        }
                    }
                }
            }
            if failed == 0 {
                println!("ALL PASS");
                Ok(0)
            } else {
                println!("FAILED {}", failed);
                Ok(1)
            }
        }
        "cpu-bench" => {
            // defaults: 2000 by 1000, 16 species, 600 steps, 6 threads
            let width: u32 = num(args, "--width").unwrap_or(2000);
            let height: u32 = num(args, "--height").unwrap_or(1000);
            let k: u32 = num(args, "--species").unwrap_or(16);
            let steps: u64 = num(args, "--steps").unwrap_or(600);
            let threads: usize = num(args, "--threads").unwrap_or(6);
            let w = make(width, height, k, 1024, &vec![64; k as usize], 1, 1_000_000_000_000)?;
            let sp = cpu_spec(&w);
            let bands = cpu::prepare(&w.cells, &sp, threads);
            let t = Instant::now();
            let bands = cpu::run(bands, &sp, steps);
            let ns = t.elapsed().as_nanos().max(1);
            let _ = cpu::gather(&bands);
            let ups = width as u128 * height as u128 * k as u128 * steps as u128 * 1_000_000_000 / ns;
            println!("updates_per_second {}", ups);
            Ok(0)
        }
        _ => Err("unknown command".into()),
    }
}

fn split_world(s0: &cl::Session, s1: &cl::Session, w: &World, h0: usize, steps: u64) -> Result<World, String> {
    let mut sp = split::Split::new(s0, s1, w, h0)?;
    sp.run(steps)?;
    sp.read()
}

fn split_sessions(devs: &[cl::DeviceInfo]) -> Result<(cl::Session, cl::Session), String> {
    if devs.len() < 2 {
        return Err("need two devices".into());
    }
    Ok((cl::Session::new(&devs[0], split::SOURCE, split::KERNEL)?,
        cl::Session::new(&devs[1], split::SOURCE, split::KERNEL)?))
}

/// Reruns the divided world against the engine, step by step, and prints the first cell that differs.
fn first_difference(s0: &cl::Session, s1: &cl::Session, w0: &World, h0: usize, steps: u64) -> Result<(), String> {
    let (wd, ht) = (w0.params.width as usize, w0.params.height as usize);
    let n = wd * ht;
    let mut eng = w0.clone();
    let mut sp = split::Split::new(s0, s1, w0, h0)?;
    for step in 0..steps {
        eng.advance(1);
        sp.run(1)?;
        let g = sp.read()?;
        if let Some(i) = (0..g.cells.len()).find(|&i| g.cells[i] != eng.cells[i]) {
            println!("  first difference (rerun) step {} species {} x {} y {} cut row {} split {} engine {}", step, i / n,
                     (i % n) % wd, (i % n) / wd, h0, g.cells[i], eng.cells[i]);
            return Ok(());
        }
    }
    println!("  rerun with the same cut: no difference in {} steps (the wrong result did not repeat)", steps);
    Ok(())
}

fn split_check(devs: &[cl::DeviceInfo]) -> Result<bool, String> {
    let (s0, s1) = split_sessions(devs)?;
    let mut all = true;
    let c1 = make(96, 64, 2, 1024, &[128, 32], 2, 1_000_000_000_000)?;
    let f1 = fingerprint(&split_world(&s0, &s1, &c1, 32, 500)?);
    all &= line(1, f1 == 0xb6ad282e3e0168c6, "cut at the middle, expected b6ad282e3e0168c6", Some(f1));
    if f1 != 0xb6ad282e3e0168c6 {
        first_difference(&s0, &s1, &c1, 32, 500)?;
    }
    let big = big_world()?;
    let hh = BIG.1 as usize;
    for pct in [85usize, 50, 15] {
        let f = fingerprint(&split_world(&s0, &s1, &big, hh * pct / 100, 500)?);
        all &= line(2, f == 0xce30539dd3caa0a9, &format!("large world cut at {}%, expected ce30539dd3caa0a9", pct), Some(f));
        if f != 0xce30539dd3caa0a9 {
            first_difference(&s0, &s1, &big, hh * pct / 100, 500)?;
        }
    }
    let mut fps = Vec::new();
    for _ in 0..5 {
        fps.push(fingerprint(&split_world(&s0, &s1, &big, hh * 85 / 100, 500)?));
    }
    let ok3 = fps.iter().all(|f| *f == 0xce30539dd3caa0a9);
    all &= line(3, ok3, "cut at 85% five times in one process (second half: run split-check twice)", Some(fps[0]));
    if !ok3 {
        println!("  fingerprints {:x?}", fps);
    }
    Ok(all)
}

fn split_bench(devs: &[cl::DeviceInfo], args: &[String]) -> Result<(), String> {
    let width: u32 = num(args, "--width")?;
    let height: u32 = num(args, "--height")?;
    let k: u32 = num(args, "--species")?;
    let steps: u64 = num(args, "--steps")?;
    let share: u32 = num(args, "--share")?;
    let h0 = (height as u64 * share as u64 / 100).clamp(1, height as u64 - 1) as usize;
    let (s0, s1) = split_sessions(devs)?;
    let w = make(width, height, k, 1024, &vec![64; k as usize], 1, 1_000_000_000_000)?;
    let mut sp = split::Split::new(&s0, &s1, &w, h0)?;
    let t = Instant::now();
    sp.run(steps)?;
    let ns = t.elapsed().as_nanos().max(1);
    let ups = width as u128 * height as u128 * k as u128 * steps as u128 * 1_000_000_000 / ns;
    println!("share {} rows_on_device0 {} updates_per_second {}", share, h0, ups);
    println!("share {} exchange_ms_per_step {:.3}", share, sp.exchange_ns as f64 / 1e6 / steps as f64);
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match run(&args) {
        Ok(c) => std::process::exit(c),
        Err(e) => {
            eprintln!("{}", e);
            std::process::exit(1);
        }
    }
}
