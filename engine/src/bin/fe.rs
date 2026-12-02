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
            let mut w = save::load(&need(args, "--in")?)?;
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
            for _ in 0..steps {
                w.advance(threads);
            }
            save::save(&w, &need(args, "--out")?)?;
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
            let reference = args.iter().any(|a| a == "--reference");
            let t = std::time::Instant::now();
            for _ in 0..steps {
                if reference {
                    w.advance_reference(threads);
                } else {
                    w.advance(threads);
                }
            }
            let ns = t.elapsed().as_nanos().max(1);
            let ups = width as u128 * height as u128 * k as u128 * steps as u128 * 1_000_000_000
                / ns;
            println!("updates_per_second {}", ups);
        }
        "case" => {
            let name = args.get(2).ok_or("usage: fe case NAME --steps N [--threads T]")?;
            let steps: u64 = num(args, "--steps")?;
            let threads: usize = if arg(args, "--threads").is_some() {
                num(args, "--threads")?
            } else {
                1
            };
            let mut w = fickle_engine::cases::build(name)?;
            for _ in 0..steps {
                w.advance(threads);
            }
            for p in &w.pieces {
                println!("{} {} {} {} {} {} {}", p.n, p.x, p.y, p.ux, p.uy, p.qx, p.qy);
            }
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
            let mut w = if heap {
                fickle_engine::cases::heap(n)
            } else {
                fickle_engine::cases::lattice(n, spacing, false)
            };
            let untimed = if heap { 3000 } else { 2000 };
            for _ in 0..untimed {
                w.advance(threads);
            }
            let grid0 = fickle_engine::pieces::GRID_NS.load(std::sync::atomic::Ordering::Relaxed);
            let t = std::time::Instant::now();
            for _ in 0..steps {
                w.advance(threads);
            }
            let ns = t.elapsed().as_nanos().max(1);
            let grid_ns = fickle_engine::pieces::GRID_NS.load(std::sync::atomic::Ordering::Relaxed) - grid0;
            let ups = n as u128 * steps as u128 * 1_000_000_000 / ns;
            println!("piece_updates_per_second {}", ups);
            let reach = w.reach_count() as u128 * 1000 / n as u128;
            println!("mean_neighbours_in_reach {}.{:03}", reach / 1000, reach % 1000);
            println!("deepest_overlap {}", w.deepest_overlap_grid());
            println!("moves_cut_short {}", w.cut_short);
            println!("time_split_percent neighbours {} forces_and_moves {}", grid_ns as u128 * 100 / ns, 100 - grid_ns as u128 * 100 / ns);
        }
        _ => return Err("unknown command".into()),
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let Err(e) = run(&args) {
        eprintln!("{}", e);
        std::process::exit(1);
    }
}
