use fickle_engine::world::{Params, World, SPREAD};
use fickle_engine::{expfile, gate, hash, picture, save};

fn arg(args: &[String], key: &str) -> Option<String> {
    args.iter()
        .position(|a| a == key)
        .and_then(|i| args.get(i + 1).cloned())
}
fn need(args: &[String], key: &str) -> Result<String, String> {
    arg(args, key).ok_or(format!("missing {}", key))
}
fn num<T: std::str::FromStr>(args: &[String], key: &str) -> Result<T, String> {
    need(args, key)?.parse().map_err(|_| format!("bad {}", key))
}

/// The two numbers after `key`.
fn arg2(args: &[String], key: &str) -> Result<Option<[i64; 2]>, String> {
    match args.iter().position(|a| a == key) {
        None => Ok(None),
        Some(i) => {
            let get = |k: usize| -> Result<i64, String> {
                args.get(i + k).and_then(|v| v.parse().ok()).ok_or(format!("bad {}", key))
            };
            Ok(Some([get(1)?, get(2)?]))
        }
    }
}

/// An optional whole number after `key`.
fn opt_i64(args: &[String], key: &str) -> Result<Option<i64>, String> {
    match arg(args, key) {
        None => Ok(None),
        Some(v) => v.parse().map(Some).map_err(|_| format!("bad {}", key)),
    }
}

/// The options of build B016 for the cases of law L9.
fn case_opts(args: &[String]) -> Result<fickle_engine::cases::CaseOpts, String> {
    Ok(fickle_engine::cases::CaseOpts {
        kt: opt_i64(args, "--kt")?,
        kd: opt_i64(args, "--kd")?,
        kl: opt_i64(args, "--kl")?,
        light: opt_i64(args, "--light")?,
        dissolved: opt_i64(args, "--dissolved")?,
    })
}

/// `fe new-world`: see `cases::new_world`. Every number has a default (the trial values and the
/// trial flow of two rolls 250 by 256), except the size.
fn new_world(args: &[String]) -> Result<(), String> {
    let get = |key: &str, d: i64| -> Result<i64, String> { Ok(opt_i64(args, key)?.unwrap_or(d)) };
    let flow = match arg(args, "--flow") {
        None => [250, 256, 16, 17, 4],
        Some(f) => {
            let v: Vec<i64> = f.split(',').map(|x| x.trim().parse::<i64>().map_err(|_| "bad --flow".to_string())).collect::<Result<_, _>>()?;
            if v.len() != 5 {
                return Err("--flow takes five numbers: cw,cd,cs,cq,nc".into());
            }
            [v[0], v[1], v[2], v[3], v[4]]
        }
    };
    let rows = match arg(args, "--rows") {
        None => [32, 224],
        Some(f) => {
            let v: Vec<i64> = f.split(',').map(|x| x.trim().parse::<i64>().map_err(|_| "bad --rows".to_string())).collect::<Result<_, _>>()?;
            if v.len() != 2 {
                return Err("--rows takes two numbers: A,B".into());
            }
            [v[0], v[1]]
        }
    };
    let axis = match arg(args, "--axis") {
        None => fickle_engine::cases::Way::Up,
        Some(a) => fickle_engine::cases::Way::parse(&a)?,
    };
    let p = fickle_engine::cases::NewWorld {
        width: num(args, "--width")?,
        depth: num(args, "--depth")?,
        dissolved: get("--dissolved", 1_000_000_000)?,
        light: get("--light", 4_000_000_000)?,
        kt: get("--kt", fickle_engine::makeup::KT)?,
        kd: get("--kd", fickle_engine::chem::KD)?,
        kl: get("--kl", 1)?,
        ks: get("--ks", 16)?,
        t0: get("--t0", 64_000_000_000)?,
        tds: get("--tds", 34)?,
        flow,
        units: get("--units", 0)? as u64,
        seed: get("--seed", 1)? as u64,
        divide_at: get("--divide-at", 315_000_000_000)?,
        share: get("--share", 512)?,
        rows,
        scatter: args.iter().any(|a| a == "--scatter"),
        axis,
        turn: args.iter().any(|a| a == "--turn"),
    };
    // law L13: --copy-errors N (1 to 65,535) needs --genome; checked before anything is made
    let copy: Option<u64> = match arg(args, "--copy-errors") {
        None => {
            if args.iter().any(|a| a == "--copy-errors") {
                return Err("--copy-errors needs a number from 1 to 65535".into());
            }
            None
        }
        Some(v) => {
            let n: u64 = v.parse().map_err(|_| format!("--copy-errors must be a whole number from 1 to 65535; got {}", v))?;
            if !(1..=65535).contains(&n) {
                return Err(format!("--copy-errors must be 1 to 65535; got {}", n));
            }
            if arg(args, "--genome").is_none() {
                return Err("--copy-errors needs --genome start".into());
            }
            Some(n)
        }
    };
    let mut w = match arg(args, "--genome") {
        None => fickle_engine::cases::new_world(&p)?,
        Some(g) => {
            if g != "start" {
                return Err(format!("--genome must be start; got {}", g));
            }
            if arg(args, "--divide-at").is_some() {
                return Err("--genome gives each unit its drive to divide: --divide-at must not be given".into());
            }
            fickle_engine::genome::new_world_genome(&p)?
        }
    };
    if let Some(n) = copy {
        fickle_engine::genome::enable_copy(&mut w, n)?;
    }
    save::save(&w, &need(args, "--out")?)
}

fn record_opts(args: &[String]) -> Result<fickle_engine::record::Opts, String> {
    let mut o = fickle_engine::record::Opts::default();
    if arg(args, "--every").is_some() {
        o.every = num(args, "--every")?;
    }
    if arg(args, "--save-every").is_some() {
        o.save_every = num(args, "--save-every")?;
    }
    Ok(o)
}

fn run(args: &[String]) -> Result<(), String> {
    let cmd = args
        .get(1)
        .ok_or("usage: fe gate|new|run|hash|picture|bench")?
        .as_str();
    match cmd {
        "gate" => {
            let h = gate::check(&need(args, "--exp")?)?;
            println!("committed {}", h);
        }
        "new" => {
            let exp = need(args, "--exp")?;
            gate::check(&exp)?;
            let w = expfile::build(&exp)?;
            save::save(&w, &need(args, "--out")?)?;
        }
        "run" => {
            // fe run --in FILE (or fe run FILE) --steps N [--record DIR --every N --save-every M] --threads T --out FILE
            let input = match arg(args, "--in") {
                Some(f) => f,
                None => args.get(2).filter(|a| !a.starts_with("--")).cloned().ok_or("missing --in")?,
            };
            let mut w = save::load(&input)?;
            let steps: u64 = num(args, "--steps")?;
            let threads: usize = if arg(args, "--threads").is_some() {
                num(args, "--threads")?
            } else {
                1
            };
            if let Some(off) = arg(args, "--off") {
                if off == "spread" {
                    w.processes &= !SPREAD;
                } else {
                    return Err("unknown process".into());
                }
            }
            if let Some(dir) = arg(args, "--record") {
                fickle_engine::record::run_recorded(&mut w, steps, threads, &dir, &record_opts(args)?)?;
            } else {
                w.run(steps, threads);
            }
            save::save(&w, &need(args, "--out")?)?;
        }
        "new-world" => new_world(args)?,
        "change" => {
            let mut w = save::load(&need(args, "--in")?)?;
            let list = |key: &str, n: usize| -> Result<Option<Vec<i64>>, String> {
                match arg(args, key) {
                    None => Ok(None),
                    Some(f) => {
                        let v: Vec<i64> = f.split(',').map(|x| x.trim().parse::<i64>().map_err(|_| format!("bad {}", key))).collect::<Result<_, _>>()?;
                        if v.len() != n {
                            return Err(format!("{} takes {} numbers", key, n));
                        }
                        Ok(Some(v))
                    }
                }
            };
            let lv = fickle_engine::cases::Levels {
                sw: opt_i64(args, "--sw")?,
                perm: list("--perm", 2)?.map(|v| [v[0], v[1]]),
                syn: list("--syn", 3)?.map(|v| [v[0], v[1], v[2]]),
                adh: list("--adh", 2)?.map(|v| [v[0], v[1]]),
                red: list("--red", 3)?.map(|v| [v[0], v[1], v[2]]),
            };
            let cols: Option<Vec<(i64, i64)>> = match arg(args, "--cols") {
                None => None,
                Some(f) => {
                    let v: Vec<i64> = f.split(',').map(|x| x.trim().parse::<i64>().map_err(|_| "bad --cols".to_string())).collect::<Result<_, _>>()?;
                    if v.is_empty() || v.len() % 2 != 0 {
                        return Err("--cols takes pairs of numbers: l,h[,l,h...]".into());
                    }
                    Some(v.chunks(2).map(|c| (c[0], c[1])).collect())
                }
            };
            let text = fickle_engine::cases::change_in(&mut w, num(args, "--every")?, num(args, "--phase")?, &lv, cols.as_deref())?;
            if let Some(g) = arg(args, "--gene-th") {
                let v: Vec<i64> = g.split(',').map(|x| x.trim().parse::<i64>().map_err(|_| "bad --gene-th".to_string())).collect::<Result<_, _>>()?;
                if v.len() != 2 || v[0] < 0 {
                    return Err("--gene-th takes two numbers: K,V (K counted from 0)".into());
                }
                fickle_engine::genome::change_gene_th(&mut w, num(args, "--every")?, num(args, "--phase")?, v[0] as usize, v[1])?;
            }
            save::save(&w, &need(args, "--out")?)?;
            print!("{}", text);
        }
        "genome" => {
            let w = save::load(args.get(2).ok_or("usage: fe genome FILE")?)?;
            print!("{}", fickle_engine::genome::report(&w));
        }
        "units" => {
            let pools = args.iter().skip(2).any(|a| a == "--pools");
            let file = args.iter().skip(2).find(|a| a.as_str() != "--pools").ok_or("usage: fe units FILE [--pools]")?;
            let w = save::load(file)?;
            print!("{}", fickle_engine::cases::units_table_with(&w, pools));
        }
        "hash" => {
            let w = save::load(&need(args, "--in")?)?;
            println!("fingerprint {:016x}", hash::fingerprint(&w));
            println!("step {}", w.step);
            for s in 0..w.params.species {
                println!("total {} {}", s, w.total(s));
            }
            println!("min {}", w.min());
        }
        "observe" => {
            let dir = args.get(2).ok_or("usage: fe observe DIR [--expect FILE]")?;
            if let Some(f) = arg(args, "--expect") {
                let (text, ok) = fickle_engine::observe::expect(dir, &f)?;
                print!("{}", text);
                if !ok {
                    return Err("an expectation was not met".into());
                }
            } else {
                print!("{}", fickle_engine::observe::report_with(dir, opt_i64(args, "--life-from")?.map(|v| v as i128))?);
            }
        }
        "picture" if args.get(2).map_or(false, |a| !a.starts_with("--")) => {
            let dir = &args[2];
            fickle_engine::view::picture(dir, num(args, "--step")?, &need(args, "--show")?, &need(args, "--out")?)?;
        }
        "picture" => {
            let w = save::load(&need(args, "--in")?)?;
            picture::write_ppm(&w, num(args, "--species")?, &need(args, "--out")?)?;
        }
        "bench" => {
            let width: u32 = num(args, "--width")?;
            let height: u32 = num(args, "--height")?;
            let k: u32 = num(args, "--species")?;
            let steps: u64 = num(args, "--steps")?;
            let threads: usize = num(args, "--threads")?;
            let p = Params {
                width,
                height,
                species: k,
                den: 1024,
                num: vec![64; k as usize],
                seed: 1,
            };
            let mut w = World::new(p)?;
            w.fill_uneven(1_000_000_000_000)?;
            if args.iter().any(|a| a == "--obstruct") {
                w.processes |= fickle_engine::world::OBSTRUCT;
            }
            if args.iter().any(|a| a == "--chemistry") {
                w.enable_chemistry()?;
            }
            if args.iter().any(|a| a == "--light") {
                w.enable_chemistry()?;
                w.enable_light(false)?;
                w.l0 = [1_000_000_000, 1_000_000_000];
            }
            let reference = args.iter().any(|a| a == "--reference");
            let t = std::time::Instant::now();
            if reference {
                for _ in 0..steps {
                    w.advance_reference(threads);
                }
            } else {
                w.run(steps, threads);
            }
            let ns = t.elapsed().as_nanos().max(1);
            let ups = width as u128 * height as u128 * k as u128 * steps as u128 * 1_000_000_000
                / ns;
            println!("updates_per_second {}", ups);
        }
        "props" => {
            // fe props A B C [--sw N] [--perm F B] [--adh F B] [--seal N], or fe props --table
            if args.iter().any(|a| a == "--table") {
                for (name, b, sw, perm, seal) in fickle_engine::cases::l9_table() {
                    let d = fickle_engine::makeup::derive(b, sw, perm, [1024, 1024], seal);
                    println!("{}", fickle_engine::cases::props_line(name, &d));
                }
                return Ok(());
            }
            let mut b = [0i64; 3];
            for (k, v) in b.iter_mut().enumerate() {
                *v = args
                    .get(2 + k)
                    .and_then(|s| s.parse().ok())
                    .ok_or("usage: fe props A B C [--sw N] [--perm F B] [--adh F B] [--seal N]")?;
            }
            if b.iter().any(|v| *v < 0) {
                return Err("built matter must not be negative".into());
            }
            let sw: i64 = if arg(args, "--sw").is_some() { num(args, "--sw")? } else { 1024 };
            if !(1..=fickle_engine::makeup::SW_MAX).contains(&sw) {
                return Err("sw must be 1 to 4096".into());
            }
            let perm = arg2(args, "--perm")?.unwrap_or([1024, 1024]);
            let adh = arg2(args, "--adh")?.unwrap_or([1024, 1024]);
            let seal: i64 = if arg(args, "--seal").is_some() { num(args, "--seal")? } else { 0 };
            for v in perm.iter().chain(&adh).chain(std::iter::once(&seal)) {
                if !(0..=1024).contains(v) {
                    return Err("levels must be 0 to 1024".into());
                }
            }
            let d = fickle_engine::makeup::derive(b, sw, perm, adh, seal);
            println!("{}", fickle_engine::cases::props_line("props", &d));
        }
        "case" => {
            let name = args.get(2).ok_or("usage: fe case NAME --steps N [--threads T] [--law 9|10]")?;
            let steps: u64 = num(args, "--steps")?;
            let threads: usize = if arg(args, "--threads").is_some() {
                num(args, "--threads")?
            } else {
                1
            };
            if let Some(dir) = arg(args, "--record") {
                // record a world of law L9 or L10 from its first step
                let law = arg(args, "--law");
                let mut w = if law.as_deref() == Some("9") {
                    let mut w = fickle_engine::cases::l9_build(name)?;
                    fickle_engine::cases::apply_case_options(&mut w, &case_opts(args)?)?;
                    w
                } else if law.as_deref() == Some("11") {
                    fickle_engine::cases::l11_build_k(name, 8)?
                } else {
                    fickle_engine::cases::l10_build(name).or_else(|_| fickle_engine::cases::l9_build(name))?
                };
                fickle_engine::record::run_recorded(&mut w, steps, threads, &dir, &record_opts(args)?)?;
                return Ok(());
            }
            // Two names are also names of earlier laws ('empty' of L4 and L6, 'walled' of L8):
            // `--law 9` or `--law 10` picks these laws' worlds.
            let law = arg(args, "--law");
            if law.as_deref() == Some("9") {
                let mut w = fickle_engine::cases::l9_build(name)?;
                fickle_engine::cases::apply_case_options(&mut w, &case_opts(args)?)?;
                w.run(steps, threads);
                print!("{}", fickle_engine::cases::l9_dump(&w));
                return Ok(());
            }
            if law.as_deref() == Some("11") {
                let mut w = fickle_engine::cases::l11_build(name)?;
                w.run(steps, threads);
                print!("{}", fickle_engine::cases::l11_dump(&w));
                return Ok(());
            }
            if law.as_deref() == Some("10") {
                let mut w = fickle_engine::cases::l10_build(name)?;
                w.run(steps, threads);
                print!("{}", fickle_engine::cases::l10_dump(&w));
                return Ok(());
            }
            if fickle_engine::cases::L3_NAMES.contains(&name.as_str()) {
                let w = fickle_engine::cases::l3_run(name, steps, threads);
                for p in &w.pieces {
                    println!(
                        "piece {} {} {} {} {} {} {} {} {} {}",
                        p.n, p.x, p.y, p.ux, p.uy, p.qx, p.qy, p.ax, p.ay, p.qt
                    );
                }
                for b in &w.bonds {
                    let mut line = format!("bond {} {}", b.i, b.j);
                    for pl in &b.pl {
                        for v in pl {
                            line.push_str(&format!(" {}", v));
                        }
                    }
                    line.push_str(&format!(" {} {}", b.fi as u8, b.fj as u8));
                    println!("{}", line);
                }
                println!("counts formed {} broken {} cut {} step {}", w.formed, w.broken, w.cut_short, w.step);
                return Ok(());
            }
            if fickle_engine::cases::L8_NAMES.contains(&name.as_str()) {
                let mut w = fickle_engine::cases::l8_build(name)?;
                w.run(steps, threads);
                print!("{}", fickle_engine::cases::l8_dump(&w));
                return Ok(());
            }
            if fickle_engine::cases::L7_NAMES.contains(&name.as_str()) {
                let mut w = fickle_engine::cases::l7_build(name)?;
                w.run(steps, threads);
                print!("{}", fickle_engine::cases::l7_dump(&w));
                return Ok(());
            }
            if fickle_engine::cases::L6_NAMES.contains(&name.as_str()) {
                let mut w = fickle_engine::cases::l6_build(name)?;
                w.run(steps, threads);
                print!("{}", fickle_engine::cases::l6_dump(&w));
                return Ok(());
            }
            if fickle_engine::cases::L5_NAMES.contains(&name.as_str()) {
                let mut w = fickle_engine::cases::l5_build(name)?;
                w.run(steps, threads);
                print!("{}", fickle_engine::cases::l5_dump(&w));
                return Ok(());
            }
            if fickle_engine::cases::L4_NAMES.contains(&name.as_str()) {
                let mut w = fickle_engine::cases::l4_build(name)?;
                w.run(steps, threads);
                print!("{}", fickle_engine::cases::l4_dump(&w));
                return Ok(());
            }
            if fickle_engine::cases::L9_NAMES.contains(&name.as_str()) {
                let mut w = fickle_engine::cases::l9_build(name)?;
                fickle_engine::cases::apply_case_options(&mut w, &case_opts(args)?)?;
                w.run(steps, threads);
                print!("{}", fickle_engine::cases::l9_dump(&w));
                return Ok(());
            }
            if fickle_engine::cases::L10_NAMES.contains(&name.as_str()) {
                let mut w = fickle_engine::cases::l10_build(name)?;
                w.run(steps, threads);
                print!("{}", fickle_engine::cases::l10_dump(&w));
                return Ok(());
            }
            let mut w = fickle_engine::cases::build(name)?;
            w.run(steps, threads);
            for p in &w.pieces {
                println!("{} {} {} {} {} {} {}", p.n, p.x, p.y, p.ux, p.uy, p.qx, p.qy);
            }
        }
        "alone" => {
            // fe alone --flow full|small --x X --y Y --r R --w W --steps N [--record DIR]: one piece
            // of stiffness 1,024 in the world of `full()` or `small()` of docs/spec/worked/L11.py,
            // movement and the circulation only; prints its position and the moves cut short.
            let full = match need(args, "--flow")?.as_str() {
                "full" => true,
                "small" => false,
                _ => return Err("--flow must be full or small".into()),
            };
            // the recorder needs the chemistry and 8 species; without it the world is lean
            let k = if arg(args, "--record").is_some() { 8 } else { 1 };
            let mut w = fickle_engine::cases::l11_alone_k(full, num(args, "--x")?, num(args, "--y")?, num(args, "--r")?, num(args, "--w")?, k)?;
            let steps: u64 = num(args, "--steps")?;
            let threads: usize = if arg(args, "--threads").is_some() { num(args, "--threads")? } else { 1 };
            if let Some(dir) = arg(args, "--record") {
                fickle_engine::record::run_recorded(&mut w, steps, threads, &dir, &record_opts(args)?)?;
            } else {
                w.run(steps, threads);
            }
            let p = &w.pieces[0];
            println!("{} {} {}", p.x, p.y, w.cut_short);
        }
        "rest" => {
            // fe rest NAME [--threads T] [--limit N] [--still N]
            let name = args.get(2).ok_or("usage: fe rest NAME [--threads T] [--limit N]")?;
            let threads: usize = if arg(args, "--threads").is_some() { num(args, "--threads")? } else { 1 };
            let limit: u64 = if arg(args, "--limit").is_some() { num(args, "--limit")? } else { 3_000_000 };
            let still_needed: u64 = if arg(args, "--still").is_some() { num(args, "--still")? } else { 500 };
            let mut w = fickle_engine::cases::build(name)?;
            let r0 = w.pieces[0].r;
            let yf = w.yf();
            let overlaps = |w: &World| -> Vec<i64> {
                let p = &w.pieces;
                let mut v = vec![p[0].y + p[0].r - yf];
                for m in 0..p.len() - 1 {
                    v.push(p[m].r + p[m + 1].r - (p[m].y - p[m + 1].y));
                }
                v
            };
            let _ = r0;
            let mut still = 0u64;
            let mut sideways = false;
            let (mut max_over, mut max_step, mut max_at) = (i64::MIN, 0u64, 0usize);
            while still < still_needed && w.step < limit {
                w.advance(threads);
                let moved = w.pieces.iter().any(|p| p.ux != 0 || p.uy != 0);
                if w.pieces.iter().any(|p| p.ux != 0) {
                    sideways = true;
                }
                still = if moved { 0 } else { still + 1 };
                for (i, o) in overlaps(&w).iter().enumerate() {
                    if *o > max_over {
                        max_over = *o;
                        max_step = w.step;
                        max_at = i;
                    }
                }
            }
            let reason = if still >= still_needed { "rest" } else { "limit" };
            println!("stopped_at_step {} reason {}", w.step, reason);
            let o = overlaps(&w);
            println!("floor_overlap {}", o[0]);
            println!("pair_overlaps_from_bottom {:?}", &o[1..]);
            println!("largest_overlap {} at_step {} at_index {} (0 = floor)", max_over, max_step, max_at);
            let x0 = w.pieces[0].x;
            println!("sideways_movement_ever {} final_x_all_equal {}", sideways, w.pieces.iter().all(|p| p.x == x0));
            println!("moves_cut_short {}", w.cut_short);
        }
        "bench-pieces" => {
            let n: usize = num(args, "--pieces")?;
            let steps: u64 = num(args, "--steps")?;
            let threads: usize = num(args, "--threads")?;
            let spacing: i64 = if arg(args, "--spacing").is_some() {
                num(args, "--spacing")?
            } else {
                3 * 131072
            };
            let heap = args.iter().any(|a| a == "--heap");
            let bonded = args.iter().any(|a| a == "--bonded");
            let exchange = args.iter().any(|a| a == "--exchange");
            let mut w = if heap && bonded {
                fickle_engine::cases::heap_adh(n, 1024)
            } else if heap {
                fickle_engine::cases::heap(n)
            } else {
                fickle_engine::cases::lattice(n, spacing, false)
            };
            if exchange {
                let k: u32 = if arg(args, "--species").is_some() { num(args, "--species")? } else { 1 };
                w = if args.iter().any(|a| a == "--light") {
                    fickle_engine::cases::heap_light(n, k as usize)
                } else if args.iter().any(|a| a == "--chemistry") {
                    fickle_engine::cases::heap_chem(n, k as usize)
                } else {
                    fickle_engine::cases::heap_water(n, k as usize)
                };
            }
            // --width W --depth H [--scatter]: the world of the card's chem-bench (gpu/src/water.rs
            // `bench_world`): W by H cells full of dissolved matter, the pieces of the heap world
            // moved to a lattice through the top 280 rows (--scatter) or the heap shifted to the
            // bottom, held still, with no settling.
            let card = arg(args, "--width").is_some();
            if card {
                use fickle_engine::pieces::CELL;
                if !exchange {
                    return Err("--width needs --exchange".into());
                }
                let wc: usize = num(args, "--width")?;
                let hc: usize = if arg(args, "--depth").is_some() { num(args, "--depth")? } else { return Err("--width needs --depth".into()) };
                let k = w.params.species as usize;
                let old_h = w.params.height as i64;
                if args.iter().any(|a| a == "--scatter") {
                    let rows_h = hc.min(280) as u64;
                    // the least number of columns with cols * cols * rows_h >= n * wc (whole numbers)
                    let want = n as u64 * wc as u64;
                    let mut cols = (fickle_engine::pieces::isqrt(want / rows_h) as usize).max(1);
                    while (cols as u64) * (cols as u64) * rows_h < want {
                        cols += 1;
                    }
                    let rows = (n + cols - 1) / cols;
                    let (dx, dy) = (wc as i64 * CELL / cols as i64, hc.min(280) as i64 * CELL / rows as i64);
                    if dx < 4 * CELL || dy < 4 * CELL {
                        return Err(format!("{} pieces do not fit in {} x {} cells without overlap", n, wc, hc.min(280)));
                    }
                    for (i, p) in w.pieces.iter_mut().enumerate() {
                        let (c, r) = ((i % cols) as i64, (i / cols) as i64);
                        p.x = c * dx + dx / 2;
                        p.y = r * dy + dy / 2;
                    }
                } else {
                    if wc < w.params.width as usize {
                        return Err("the heap needs a width of at least the heap's".into());
                    }
                    let shift = hc as i64 - old_h;
                    if shift < 0 {
                        return Err("the heap is deeper than the world".into());
                    }
                    for p in w.pieces.iter_mut() {
                        p.y += shift * CELL;
                    }
                }
                w.params.width = wc as u32;
                w.params.height = hc as u32;
                w.cells = vec![fickle_engine::cases::BIG; wc * hc * k];
                println!("world {} x {} cells, {} species, {} pieces", wc, hc, k, n);
            }
            let untimed: u64 = if arg(args, "--settle").is_some() {
                num(args, "--settle")?
            } else if card {
                0
            } else if heap {
                3000
            } else {
                2000
            };
            if args.iter().any(|a| a == "--trace") {
                let t0 = std::time::Instant::now();
                let mut done = 0;
                while done < untimed {
                    w.run(100.min(untimed - done), threads);
                    done += 100.min(untimed - done);
                    println!(
                        "trace step {} ms {} bonds {} formed {} broken {} cut {}",
                        w.step,
                        t0.elapsed().as_millis(),
                        w.bonds.len(),
                        w.formed,
                        w.broken,
                        w.cut_short
                    );
                }
            } else {
                w.run(untimed, threads);
            }
            if exchange {
                use fickle_engine::world::*;
                w.processes = SPREAD | MOVE | OBSTRUCT | EXCHANGE;
                if card {
                    w.processes &= !MOVE; // pieces held still, as on the card
                }
                if args.iter().any(|a| a == "--chemistry" || a == "--light" || a == "--makeup") {
                    w.processes |= CHEMISTRY;
                }
                if args.iter().any(|a| a == "--digest") {
                    w.processes |= DIGEST;
                }
                if args.iter().any(|a| a == "--light") {
                    // direct light only
                    w.processes |= LIGHT;
                }
            }
            if exchange && args.iter().any(|a| a == "--heat") {
                // blocks of 8 by 8 where the world is whole blocks, else the largest that fit
                let (wd, ht) = (w.params.width as usize, w.params.height as usize);
                let hs = (0..=3u32).rev().find(|h| wd % (1 << h) == 0 && ht % (1 << h) == 0).unwrap();
                w.enable_heat(hs)?;
                w.ks = 16;
                w.tds = 0;
                println!("heat blocks of {} by {} cells", 1 << hs, 1 << hs);
            }
            if exchange && args.iter().any(|a| a == "--makeup") {
                // every piece made of 10^11 of each element, so that its radius (131,072) is the
                // heap's; its levels are the defaults
                w.mk.resize(w.pieces.len(), Default::default());
                for i in 0..n {
                    w.chem[i].built = [100_000_000_000; 3];
                    w.mk[i] = fickle_engine::makeup::Make { on: true, ..Default::default() };
                }
                w.enable_makeup()?;
                if args.iter().any(|a| a == "--divide") {
                    w.enable_divide()?; // no piece is told to divide
                }
            } else if args.iter().any(|a| a == "--divide") {
                return Err("--divide needs --makeup".into());
            }
            if card && args.iter().any(|a| a == "--move") {
                // the pieces move (the card's world holds them still)
                w.processes |= fickle_engine::world::MOVE;
            }
            if args.iter().any(|a| a == "--circulate") {
                // law L11 with the full flow (two rolls of 250 by 256 cells for every 500 across)
                if w.params.width % 500 != 0 {
                    return Err("--circulate needs a width that is a multiple of 500".into());
                }
                let f = fickle_engine::cases::L11_FULL;
                w.set_circulation(f[0], f[1], f[2], f[3], f[4])?;
                w.processes |= fickle_engine::world::CIRCULATE;
            }
            let (s0, f0, e0, m0) = water_ns();
            let (cc0, cp0) = chem_ns();
            let (lc0, ld0, ls0) = light_ns();
            let grid0 = fickle_engine::pieces::GRID_NS.load(std::sync::atomic::Ordering::Relaxed);
            let t = std::time::Instant::now();
            if let Some(dir) = arg(args, "--record") {
                let o = record_opts(args)?;
                fickle_engine::record::run_recorded(&mut w, steps, threads, &dir, &o)?;
            } else {
                w.run(steps, threads);
            }
            let ns = t.elapsed().as_nanos().max(1);
            let grid_ns = fickle_engine::pieces::GRID_NS.load(std::sync::atomic::Ordering::Relaxed) - grid0;
            let ups = n as u128 * steps as u128 * 1_000_000_000 / ns;
            println!("piece_updates_per_second {}", ups);
            println!("record_save_ms {}", fickle_engine::record::SAVE_NS.load(std::sync::atomic::Ordering::Relaxed) / 1_000_000);
            let reach = w.reach_count() as u128 * 1000 / n as u128;
            println!("mean_neighbours_in_reach {}.{:03}", reach / 1000, reach % 1000);
            println!("deepest_overlap {}", w.deepest_overlap_grid());
            println!("moves_cut_short {}", w.cut_short);
            println!("bonds {} formed {} broken {}", w.bonds.len(), w.formed, w.broken);
            if exchange {
                let (s1, f1, e1, m1) = water_ns();
                let (cc1, cp1) = chem_ns();
                let (lc1, ld1, ls1) = light_ns();
                println!(
                    "time_split_percent light_cover {} light_direct {} light_scattered {}",
                    (lc1 - lc0) as u128 * 100 / ns,
                    (ld1 - ld0) as u128 * 100 / ns,
                    (ls1 - ls0) as u128 * 100 / ns
                );
                let tot = ns;
                println!("steps_per_second_x1000 {}", steps as u128 * 1_000_000_000_000 / tot);
                println!(
                    "time_split_percent spreading {} factors {} exchange {} chemistry_cells {} chemistry_pieces {} movement {}",
                    (s1 - s0) as u128 * 100 / tot,
                    (f1 - f0) as u128 * 100 / tot,
                    (e1 - e0) as u128 * 100 / tot,
                    (cc1 - cc0) as u128 * 100 / tot,
                    (cp1 - cp0) as u128 * 100 / tot,
                    (m1 - m0) as u128 * 100 / tot
                );
            }
            println!("time_split_percent neighbours {} forces_and_moves {}", grid_ns as u128 * 100 / ns, 100 - grid_ns as u128 * 100 / ns);
        }
        _ => return Err("unknown command".into()),
    }
    Ok(())
}

fn water_ns() -> (u64, u64, u64, u64) {
    use fickle_engine::water::*;
    use std::sync::atomic::Ordering::Relaxed;
    (SPREAD_NS.load(Relaxed), FACTORS_NS.load(Relaxed), EXCHANGE_NS.load(Relaxed), MOVE_NS.load(Relaxed))
}

fn chem_ns() -> (u64, u64) {
    use std::sync::atomic::Ordering::Relaxed;
    (fickle_engine::chem::CELLS_NS.load(Relaxed), fickle_engine::chem::PIECES_NS.load(Relaxed))
}

fn light_ns() -> (u64, u64, u64) {
    use std::sync::atomic::Ordering::Relaxed;
    use fickle_engine::light::*;
    (COVER_NS.load(Relaxed), DIRECT_NS.load(Relaxed), SCATTER_NS.load(Relaxed))
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let Err(e) = run(&args) {
        eprintln!("{}", e);
        std::process::exit(1);
    }
}
