// E014 stage F: bonds (law L3) and the turning of a piece on the card against the engine: checks F2 to
// F5 and F8 (F6 and F7 are runs: `fg life-run --adh` and `fg run --adh`; F9 is read in F6).
use super::*;
use fickle_engine::cases::{l10_build, l3_build, run_to, Schedule, L3_NAMES, R0};
use fickle_engine::pieces::Q;

const TMP: &str = "D:/Work/Delpat/builds/tmp/stage-f";

/// The same, in everything the engine's save holds and in the counters.
fn same(c: &World, e: &World) -> bool {
    to_bytes(c) == to_bytes(e)
        && (c.cut_short, c.formed, c.broken, c.divided, c.refused, c.removed, c.pieces.len(), c.bonds.len())
            == (e.cut_short, e.formed, e.broken, e.divided, e.refused, e.removed, e.pieces.len(), e.bonds.len())
        && c.free == e.free
        && c.bonds == e.bonds
}

/// The first difference between a card world and an engine world, in words.
fn first_diff(c: &World, e: &World) -> String {
    if c.pieces.len() != e.pieces.len() {
        return format!("pieces card {} engine {}", c.pieces.len(), e.pieces.len());
    }
    if let Some(i) = (0..c.pieces.len()).find(|&i| c.pieces[i] != e.pieces[i]) {
        return format!("piece {}: card {:?} engine {:?}", i, c.pieces[i], e.pieces[i]);
    }
    if c.bonds.len() != e.bonds.len() {
        return format!("bonds card {} engine {} (card {:?} engine {:?})", c.bonds.len(), e.bonds.len(), c.bonds.iter().map(|b| (b.i, b.j)).collect::<Vec<_>>(), e.bonds.iter().map(|b| (b.i, b.j)).collect::<Vec<_>>());
    }
    if let Some(i) = (0..c.bonds.len()).find(|&i| c.bonds[i] != e.bonds[i]) {
        return format!("bond {}: card {:?} engine {:?}", i, c.bonds[i], e.bonds[i]);
    }
    if (c.cut_short, c.formed, c.broken) != (e.cut_short, e.formed, e.broken) {
        return format!("counters cut/formed/broken card {:?} engine {:?}", (c.cut_short, c.formed, c.broken), (e.cut_short, e.formed, e.broken));
    }
    if c.free != e.free {
        return format!("free numbers card {:?} engine {:?}", c.free, e.free);
    }
    first_part_differing(c, e).unwrap_or_else(|| "bytes differ in a part not listed".into())
}

/// The weights of the engine's schedule applied to the card's world (the card holds them on its own).
fn with_weights(mut c: World, pw: &[i64]) -> World {
    for (i, w) in pw.iter().enumerate() {
        if i < c.pieces.len() {
            c.pieces[i].w = *w;
        }
    }
    c
}

/// The card's world at each of `steps` (ascending), in one run, with the schedule of weights.
fn card_timeline(m: &Multi, d: &cl::DeviceInfo, w0: &World, sched: &Schedule, steps: &[u64]) -> Result<(Vec<World>, u32), String> {
    let mut r = WRun::new(m, d, w0)?;
    r.prepare()?;
    let mut pw: Vec<i64> = w0.pieces.iter().map(|p| p.w).collect();
    let mut done = 0u64;
    let mut out = Vec::new();
    for &s in steps {
        loop {
            for (at, ws) in sched {
                if *at == done {
                    for (k, wt) in ws {
                        pw[*k] = *wt;
                    }
                    r.set_weights(&pw)?;
                }
            }
            if done >= s {
                break;
            }
            let next = sched.iter().map(|e| e.0).filter(|a| *a > done).min().unwrap_or(u64::MAX).min(s);
            r.steps(next - done)?;
            done = next;
        }
        out.push(with_weights(r.read_world(w0)?, &pw));
    }
    let mb = if r.bonds { r.max_bonds()? } else { 0 };
    Ok((out, mb))
}

/// Step by step on both, the card read back at every step: the first step and what differs.
fn diagnose_steps(m: &Multi, d: &cl::DeviceInfo, w0: &World, sched: &Schedule, upto: u64) -> Result<String, String> {
    let mut e = w0.clone();
    let mut r = WRun::new(m, d, w0)?;
    r.prepare()?;
    let mut pw: Vec<i64> = w0.pieces.iter().map(|p| p.w).collect();
    let apply = |r: &WRun, pw: &mut Vec<i64>, at_step: u64| -> Result<(), String> {
        for (at, ws) in sched {
            if *at == at_step {
                for (k, wt) in ws {
                    pw[*k] = *wt;
                }
                r.set_weights(pw)?;
            }
        }
        Ok(())
    };
    apply(&r, &mut pw, 0)?;
    for s in 1..=upto {
        run_to(&mut e, sched, s, 1);
        r.steps(1)?;
        apply(&r, &mut pw, s)?;
        let c = with_weights(r.read_world(w0)?, &pw);
        if !same(&c, &e) {
            return Ok(format!("first difference at step {}: {}", s, first_diff(&c, &e)));
        }
    }
    Ok("no difference found stepwise".into())
}

struct Tally {
    pass: u32,
    fail: u32,
}

impl Tally {
    fn line(&mut self, tag: &str, ok: bool, name: &str, steps: &[u64], detail: &str) {
        let list: Vec<String> = steps.iter().map(|s| s.to_string()).collect();
        println!("bond-check {} {} {} steps {} {}", if ok { "PASS" } else { "FAIL" }, tag, name, list.join(","), detail);
        if ok {
            self.pass += 1;
        } else {
            self.fail += 1;
        }
    }
}

/// A world run on the engine and, twice, on the card; compared at every step of `steps`.
fn check_timeline(m: &Multi, d: &cl::DeviceInfo, t: &mut Tally, tag: &str, name: &str, w0: &World, sched: &Schedule, steps: &[u64], extra: &dyn Fn(&[World]) -> Result<String, String>) -> Result<(), String> {
    let mut e = w0.clone();
    let mut ew: Vec<World> = Vec::new();
    for &s in steps {
        run_to(&mut e, sched, s, 3);
        ew.push(e.clone());
    }
    let mut detail = String::new();
    let mut ok = true;
    let (c1, mb1) = match card_timeline(m, d, w0, sched, steps) {
        Ok(v) => v,
        Err(msg) => {
            t.line(tag, false, name, steps, &format!("card: {}", msg));
            return Ok(());
        }
    };
    let (c2, _) = card_timeline(m, d, w0, sched, steps)?;
    let mut last = String::new();
    for (k, &s) in steps.iter().enumerate() {
        let (b1, b2, be) = (to_bytes(&c1[k]), to_bytes(&c2[k]), to_bytes(&ew[k]));
        last = format!(
            "(card/card again/engine) bonds {}/{}/{} formed {}/{}/{} broken {}/{}/{} cut {}/{}/{} fingerprint {:016x}/{:016x}/{:016x} max_bonds_on_one_piece {}",
            c1[k].bonds.len(), c2[k].bonds.len(), ew[k].bonds.len(), c1[k].formed, c2[k].formed, ew[k].formed, c1[k].broken, c2[k].broken, ew[k].broken,
            c1[k].cut_short, c2[k].cut_short, ew[k].cut_short, fp_of(&b1), fp_of(&b2), fp_of(&be), mb1
        );
        if !(same(&c1[k], &ew[k]) && same(&c2[k], &ew[k]) && b1 == b2) {
            ok = false;
            detail = format!("; at {} steps: {}", s, first_diff(&c1[k], &ew[k]));
            detail.push_str(&format!(" ; {}", diagnose_steps(m, d, w0, sched, s.min(4000))?));
            break;
        }
    }
    if ok {
        match extra(&ew) {
            Ok(s) => detail = s,
            Err(s) => {
                ok = false;
                detail = format!("; {}", s);
            }
        }
    }
    t.line(tag, ok, name, steps, &format!("{}{}", last, detail));
    Ok(())
}

/// The engine's world and the card's, twice, after `st` steps with the phases applied to both.
fn check_life(m: &Multi, d: &cl::DeviceInfo, t: &mut Tally, tag: &str, name: &str, w0: &World, steps: &[u64], phases: &[Phase]) -> Result<(), String> {
    let mut ok = true;
    let mut detail = String::new();
    let mut last = String::new();
    // scattered light is not on the card: engine and card both run with it off
    let mut w0 = w0.clone();
    w0.processes &= !SCATTER;
    let w0 = &w0;
    for &st in steps {
        let res = phased(m, d, w0, st, phases).and_then(|(e, c1)| phased(m, d, w0, st, phases).map(|(_, c2)| (e, c1, c2)));
        let (e, c1, c2) = match res {
            Ok(v) => v,
            Err(msg) => {
                ok = false;
                let (e, nbr) = engine_stats(w0, st, phases);
                detail = format!("; steps {}: {} (the engine at that step: {} pieces, {} bonds, greatest number of bonds on one piece {}, greatest number of neighbours in reach of one piece {})", st, msg, e.pieces.len(), e.bonds.len(), engine_max_bonds(&e), nbr);
                break;
            }
        };
        let (b1, b2, be) = (to_bytes(&c1), to_bytes(&c2), to_bytes(&e));
        last = format!(
            "(card/card again/engine) max_bonds_on_one_piece_engine {} pieces {}/{}/{} bonds {}/{}/{} formed {}/{}/{} broken {}/{}/{} divided {}/{}/{} refused {}/{}/{} removed {}/{}/{} cut {}/{}/{} fingerprint {:016x}/{:016x}/{:016x}",
            engine_max_bonds(&e), c1.pieces.len(), c2.pieces.len(), e.pieces.len(), c1.bonds.len(), c2.bonds.len(), e.bonds.len(), c1.formed, c2.formed, e.formed, c1.broken, c2.broken, e.broken,
            c1.divided, c2.divided, e.divided, c1.refused, c2.refused, e.refused, c1.removed, c2.removed, e.removed, c1.cut_short, c2.cut_short, e.cut_short,
            fp_of(&b1), fp_of(&b2), fp_of(&be)
        );
        if !(same(&c1, &e) && same(&c2, &e) && b1 == b2) {
            ok = false;
            detail = format!("; at {} steps: {}", st, first_diff(&c1, &e));
            if phases.is_empty() {
                detail.push_str(&format!(" ; {}", diagnose_steps(m, d, w0, &Vec::new(), st.min(400))?));
            }
            break;
        }
    }
    t.line(tag, ok, name, steps, &format!("{}{}", last, detail));
    Ok(())
}

/// The greatest number of bonds one piece holds in the engine's world.
fn engine_max_bonds(e: &World) -> usize {
    let mut deg = vec![0usize; e.pieces.len()];
    for b in &e.bonds {
        deg[b.i] += 1;
        deg[b.j] += 1;
    }
    deg.into_iter().max().unwrap_or(0)
}

/// The engine alone: the world after `st` steps with the phases, and the greatest number of other
/// pieces within the reach of one piece (the card's list of neighbours holds 64).
fn engine_stats(w0: &World, st: u64, phases: &[Phase]) -> (World, usize) {
    let mut e = w0.clone();
    let mut done = 0u64;
    for (at, f) in phases {
        if *at >= st {
            continue;
        }
        e.run(*at - done, 3);
        f(&mut e);
        done = *at;
    }
    e.run(st - done, 3);
    let ctx = fickle_engine::pieces::Ctx { wp: e.wp(), yf: e.yf(), seed: e.params.seed, step: e.step, kfac: e.contact, flow: None };
    let mut worst = 0usize;
    for (i, a) in e.pieces.iter().enumerate() {
        let mut k = 0usize;
        for (j, b) in e.pieces.iter().enumerate() {
            if i != j && fickle_engine::pieces::pair(a, b, &ctx).is_some() {
                k += 1;
            }
        }
        worst = worst.max(k);
    }
    (e, worst)
}

fn two_pieces(second_x: i64) -> World {
    let (mut w, _) = l3_build("seven_loose").unwrap();
    w.pieces.clear();
    let c = CELL;
    w.add_piece_full(32 * c, 20 * c, R0, 0, 1024, 1024, 0, Q, 0).unwrap();
    w.add_piece_full(32 * c + second_x, 20 * c, R0, 0, 1024, 1024, 1024, Q, 0).unwrap();
    w
}

const PX: i64 = 12 * CELL;
const PY: i64 = 12 * CELL;

/// A dividing piece with a piece bonded to its front half (above it) and one to its back half
/// (E017's `bonded_parent`).
fn bonded_parent() -> World {
    let mut w = l10_build("halves").unwrap();
    w.processes |= MOVE;
    w.mk[0].divide_at = 0;
    let g = 100_000_000_000i64;
    for y in [PY - 131_072 - 65_536 + 20_000, PY + 131_072 + 65_536 - 20_000] {
        let n = w.add_made(PX, y, [g / 4, g / 4, g / 4], 1024, [1024; 2], [1024; 2], 0, 0, -Q).unwrap();
        w.mk[n].divide_at = 0;
    }
    w
}

fn divide_parent(w: &mut World) {
    w.mk[0].divide_at = 1;
}

fn empty_parent(w: &mut World) {
    w.chem[0].built = [0; 3];
}

pub fn bond_check_device(d: &cl::DeviceInfo) -> Result<bool, String> {
    println!("device {}: bond-check", d.index);
    std::fs::create_dir_all(TMP).map_err(|e| format!("create {}: {}", TMP, e))?;
    let m = match Multi::new(d, SOURCE, &NAMES) {
        Ok(m) => m,
        Err(e) => {
            println!("bond-check FAIL program did not build: {}", e);
            return Ok(false);
        }
    };
    let only: Vec<String> = ONLY.lock().unwrap().clone();
    let want = |n: &str| only.is_empty() || only.iter().any(|o| o == n);
    let mut t = Tally { pass: 0, fail: 0 };
    // F2: the nine worlds of E007 with their schedules of weights
    for name in L3_NAMES {
        if !want(name) {
            continue;
        }
        let (w0, sched) = l3_build(name)?;
        let mut steps: Vec<u64> = vec![1, 30, 700, 3500];
        match name {
            "seven_bonded" => steps.extend([600, 1624]),
            "seven_loose" => steps.push(1624),
            "pull50" | "pull90" => steps.push(4002),
            "pull110" => steps.extend([21, 22, 4002]),
            "pull200" => steps.extend([7, 8, 4002]),
            "chain" => steps.extend([3001, 23001]),
            "ring_bonded" | "ring_loose" => steps.extend((1..=6u64).map(|k| 5000 * k)),
            _ => {}
        }
        steps.sort();
        steps.dedup();
        let brk: u64 = match name {
            "pull110" => 22,
            "pull200" => 8,
            _ => 0,
        };
        let steps_c = steps.clone();
        let check_break = move |ew: &[World]| -> Result<String, String> {
            if brk == 0 {
                return Ok(String::new());
            }
            let ix = |s: u64| steps_c.iter().position(|x| *x == s).unwrap();
            let (before, after) = (ew[ix(brk - 1)].broken, ew[ix(brk)].broken);
            if before == 0 && after > 0 {
                Ok(format!(" ; the first bond breaks at step {} (none broken after {}, {} after {})", brk, brk - 1, after, brk))
            } else {
                Err(format!("the first bond does not break at step {} (broken {} after {} steps, {} after {})", brk, before, brk - 1, after, brk))
            }
        };
        check_timeline(&m, d, &mut t, "F2", name, &w0, &sched, &steps, &check_break)?;
    }

    // F3: the two worlds of E007's check 11
    if want("front_and_back") {
        for (nm, x, nb) in [("front", 2 * R0, 1usize), ("back", -2 * R0, 0usize)] {
            let w0 = two_pieces(x);
            let steps = [10u64, 60];
            let check = move |ew: &[World]| -> Result<String, String> {
                if ew[0].bonds.len() == nb && ew[1].bonds.len() == nb {
                    Ok(format!(" ; {} bond(s) as the engine's test requires", nb))
                } else {
                    Err(format!("engine holds {} and {} bonds, the test requires {}", ew[0].bonds.len(), ew[1].bonds.len(), nb))
                }
            };
            check_timeline(&m, d, &mut t, "F3", nm, &w0, &Vec::new(), &steps, &check)?;
        }
    }

    // F4: division with bonds
    let adh = 1024;
    // the engine alone, for the record: how far the worlds that divide again and again grow with adhesion
    for name in ["halves", "quarter", "again"] {
        let n = format!("probe_{}", name);
        if only.iter().any(|o| *o == n) {
            for st in [4u64, 10, 20, 40, 60] {
                let (e, nbr) = engine_stats(&with_move(l10_build(name)?, adh), st, &[]);
                println!("probe {} at {} steps: {} pieces {} bonds greatest bonds on one piece {} greatest neighbours in reach {}", name, st, e.pieces.len(), e.bonds.len(), engine_max_bonds(&e), nbr);
            }
        }
    }
    for name in ["again", "halves", "quarter"] {
        let n = format!("{}_adh_move", name);
        if want(&n) {
            // as written, `halves` and `quarter` divide again and again and, held together by bonds, grow to a
            // clump of 1,024 and 488 pieces with up to 88 bonds on one piece (the engine, probe_* above): the
            // places for a piece's bonds are set to 96 for these two, the neighbour list of the bonded kernel
            // holds 128
            BOND_LIMIT.store(if name == "again" { 16 } else { 96 }, std::sync::atomic::Ordering::Relaxed);
            let r = check_life(&m, d, &mut t, "F4", &n, &with_move(l10_build(name)?, adh), &[1, 2, 3, 5, 10, 20, 40, 60], &[]);
            BOND_LIMIT.store(16, std::sync::atomic::Ordering::Relaxed);
            r?;
        }
    }
    for name in ["again"] {
        let n = format!("{}_adh_move_300", name);
        if want(&n) {
            check_life(&m, d, &mut t, "F4", &n, &with_move(l10_build(name)?, adh), &[100, 300], &[])?;
        }
    }
    for name in ["halves", "quarter", "sideways"] {
        let n = format!("{}_adh_move_stop", name);
        if want(&n) {
            check_life(&m, d, &mut t, "F4", &n, &with_move(l10_build(name)?, adh), &[1, 2, 3, 4, 5, 20, 60], &[(1, stop_dividing)])?;
        }
    }
    if want("bonded_parent_divides") {
        check_life(&m, d, &mut t, "F4", "bonded_parent_divides", &bonded_parent(), &[5, 6, 7, 8], &[(5, divide_parent)])?;
    }
    if want("bonded_parent_removed") {
        check_life(&m, d, &mut t, "F4", "bonded_parent_removed", &bonded_parent(), &[5, 6, 7, 30], &[(5, empty_parent)])?;
    }
    if want("mixed_move_adh") {
        check_life(&m, d, &mut t, "F4", "mixed_move_adh", &with_move(mixed(65536, 150_000_000_000), adh), &[1, 5, 60], &[])?;
    }
    if want("mixed_move_limit_adh") {
        check_life(&m, d, &mut t, "F4", "mixed_move_limit_adh", &with_move(mixed(20, 10_000_000_000), adh), &[1, 5, 60], &[])?;
    }
    if want("late_kill_adh") {
        check_life(&m, d, &mut t, "F4", "late_kill_adh", &with_move(mixed(65536, 100_000_000_000), adh), &[4, 5, 8, 9, 30, 60], &[(3, kill_a), (7, kill_b)])?;
    }

    // F5: a save with bonds loaded by `fg run` and run on
    if want("save_and_run") {
        let (mut e, sched) = l3_build("ring_bonded")?;
        run_to(&mut e, &sched, 700, 3);
        let (inp, outp) = (format!("{}/ring700.fkw", TMP), format!("{}/ring1200.fkw", TMP));
        fickle_engine::save::save(&e, &inp)?;
        let nb = e.bonds.len();
        run_to(&mut e, &sched, 1200, 3);
        let eb = to_bytes(&e);
        let _ = std::fs::remove_file(&outp);
        let ran = run_saved(d, &inp, 500, &outp, 2, 0, None, false, None, None, 0, EVENT_PLACES);
        let ok = match ran {
            Ok(r) => r && std::fs::read(&outp).map(|b| b == eb).unwrap_or(false),
            Err(msg) => {
                println!("  fg run: {}", msg);
                false
            }
        };
        t.line("F5", ok, "ring_bonded_700_then_500", &[700, 1200], &format!("({} bonds in the save; file written by `fg run` equals the engine's after 500 more steps: {}; fingerprint of the engine's {:016x})", nb, ok, fp_of(&eb)));
        let _ = std::fs::remove_file(&inp);
        let _ = std::fs::remove_file(&outp);
    }

    // F8: a world made to pass the limit of bonds on a piece
    if want("limit") {
        let (w0, _) = l3_build("seven_bonded")?;
        BOND_LIMIT.store(2, std::sync::atomic::Ordering::Relaxed);
        let r = card_world(&m, d, &w0, &w0, 60);
        let inp = format!("{}/seven.fkw", TMP);
        let outp = format!("{}/seven-out.fkw", TMP);
        let _ = std::fs::remove_file(&outp);
        fickle_engine::save::save(&w0, &inp)?;
        let r2 = run_saved(d, &inp, 60, &outp, 1, 0, None, false, None, None, 0, EVENT_PLACES);
        BOND_LIMIT.store(16, std::sync::atomic::Ordering::Relaxed);
        let wrote = std::path::Path::new(&outp).exists();
        let (m1, m2) = (r.as_ref().err().cloned().unwrap_or_default(), r2.as_ref().err().cloned().unwrap_or_default());
        let ok = r.is_err() && r2.is_err() && !wrote && m1.contains("bonds") && m2.contains("bonds");
        t.line("F8", ok, "seven_bonded_limit_2", &[60], &format!("(error from the run: \"{}\"; from `fg run`: \"{}\"; file written: {})", m1, m2, wrote));
        let _ = std::fs::remove_file(&inp);
        let _ = std::fs::remove_file(&outp);
    }

    println!("bond-check device {} PASS {} FAIL {}", d.index, t.pass, t.fail);
    Ok(t.fail == 0)
}
