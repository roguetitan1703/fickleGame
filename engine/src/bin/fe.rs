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
            w.run(steps, threads);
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
            if args.iter().any(|a| a == "--obstruct") {
                w.processes |= fickle_engine::world::OBSTRUCT;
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
        "case" => {
            let name = args.get(2).ok_or("usage: fe case NAME --steps N [--threads T]")?;
            let steps: u64 = num(args, "--steps")?;
            let threads: usize = if arg(args, "--threads").is_some() {
                num(args, "--threads")?
            } else {
                1
            };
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
            if fickle_engine::cases::L4_NAMES.contains(&name.as_str()) {
                let mut w = fickle_engine::cases::l4_build(name)?;
                w.run(steps, threads);
                print!("{}", fickle_engine::cases::l4_dump(&w));
                return Ok(());
            }
            let mut w = fickle_engine::cases::build(name)?;
            w.run(steps, threads);
            for p in &w.pieces {
                println!("{} {} {} {} {} {} {}", p.n, p.x, p.y, p.ux, p.uy, p.qx, p.qy);
            }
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
                w = fickle_engine::cases::heap_water(n, k as usize);
            }
            let untimed: u64 = if arg(args, "--settle").is_some() {
                num(args, "--settle")?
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
            }
            let (s0, f0, e0, m0) = water_ns();
            let grid0 = fickle_engine::pieces::GRID_NS.load(std::sync::atomic::Ordering::Relaxed);
            let split = args.iter().any(|a| a == "--split");
            if split {
                fickle_engine::pieces::SPLIT.store(true, std::sync::atomic::Ordering::Relaxed);
            }
            let t = std::time::Instant::now();
            w.run(steps, threads);
            let ns = t.elapsed().as_nanos().max(1);
            let grid_ns = fickle_engine::pieces::GRID_NS.load(std::sync::atomic::Ordering::Relaxed) - grid0;
            let ups = n as u128 * steps as u128 * 1_000_000_000 / ns;
            println!("piece_updates_per_second {}", ups);
            let reach = w.reach_count() as u128 * 1000 / n as u128;
            println!("mean_neighbours_in_reach {}.{:03}", reach / 1000, reach % 1000);
            println!("deepest_overlap {}", w.deepest_overlap_grid());
            println!("moves_cut_short {}", w.cut_short);
            println!("bonds {} formed {} broken {}", w.bonds.len(), w.formed, w.broken);
            if exchange {
                let (s1, f1, e1, m1) = water_ns();
                let tot = ns;
                println!("steps_per_second_x1000 {}", steps as u128 * 1_000_000_000_000 / tot);
                println!(
                    "time_split_percent spreading {} factors {} exchange {} movement {}",
                    (s1 - s0) as u128 * 100 / tot,
                    (f1 - f0) as u128 * 100 / tot,
                    (e1 - e0) as u128 * 100 / tot,
                    (m1 - m0) as u128 * 100 / tot
                );
            }
            if split {
                let v: Vec<u64> = fickle_engine::pieces::SPLIT_NS
                    .iter()
                    .map(|a| a.load(std::sync::atomic::Ordering::Relaxed))
                    .collect();
                let nt = threads.max(1).min(n) as u64;
                // parallel parts: mean over threads, so that they add up to wall time per step
                let ms = |x: u64, d: u64| x as f64 / d as f64 / steps as f64 / 1e6;
                let names = [
                    "a_neighbours", "b_contacts_covers", "c_bond_forces", "d_new_bond_candidates", "e_movement_turning",
                    "f1_grid_build_1thread", "f2_bond_index_1thread", "f3_copy_pieces_1thread", "f4_merge_bond_lists_1thread",
                ];
                let mut parts = Vec::new();
                for k in 0..9 {
                    parts.push(ms(v[k], if k < 5 { nt } else { 1 }));
                }
                let tot: f64 = parts.iter().sum();
                for k in 0..9 {
                    println!("split {} ms_per_step {:.3} share_percent {:.1}", names[k], parts[k], parts[k] * 100.0 / tot);
                }
                println!("split total_of_parts_ms_per_step {:.3} wall_ms_per_step {:.3}", tot, ns as f64 / steps as f64 / 1e6);
            }
            {
                let mut per = vec![0u32; n];
                for b in &w.bonds {
                    per[b.i] += 1;
                    per[b.j] += 1;
                }
                println!(
                    "bonds_per_piece least {} mean {:.3} most {}",
                    per.iter().min().unwrap(),
                    per.iter().map(|x| *x as f64).sum::<f64>() / n as f64,
                    per.iter().max().unwrap()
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

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let Err(e) = run(&args) {
        eprintln!("{}", e);
        std::process::exit(1);
    }
}
