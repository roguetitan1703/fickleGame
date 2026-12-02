// E009: pieces and the water (law L4). Pass lines as in docs/experiments/E009-pieces-and-the-water.md.
// Check 1 is the other test files plus the first test here; check 18 is the lead's (against
// docs/spec/worked/L4.py).
use fickle_engine::cases::{hex19, l4_build, INSIDE, L4_NAMES, OUTSIDE, RC};
use fickle_engine::pieces::CELL;
use fickle_engine::save;
use fickle_engine::world::{World, EXCHANGE, OBSTRUCT};

const ONE: i64 = 1024;

fn run(name: &str, steps: u64, threads: usize) -> World {
    let mut w = l4_build(name).unwrap();
    w.run(steps, threads);
    assert_eq!(w.step, steps);
    w
}

fn rows(w: &World, j0: usize, j1: usize) -> i64 {
    let wd = w.params.width as usize;
    (j0..=j1).map(|j| (0..wd).map(|i| w.cells[j * wd + i]).sum::<i64>()).sum()
}

/// The amount in the cells within `d` of (cx, cy), or outside it.
fn within(w: &World, cx: i64, cy: i64, d: i64, outside: bool) -> i64 {
    let wd = w.params.width as i64;
    let mut t = 0;
    for j in 0..w.params.height as i64 {
        for i in 0..wd {
            let ex = i * CELL + CELL / 2 - cx;
            let ey = j * CELL + CELL / 2 - cy;
            if (ex * ex + ey * ey <= d * d) != outside {
                t += w.cells[(j * wd + i) as usize];
            }
        }
    }
    t
}

fn pools_of(w: &World, s: u32) -> Vec<i64> {
    (0..w.pieces.len()).map(|i| w.pool(i, s)).collect()
}

/// A piece's pool as an amount for one cell.
fn conc(w: &World, i: usize, s: u32) -> i64 {
    let r = w.pieces[i].r;
    (w.pool(i, s) * ONE) / ((r * r * 201) >> 28)
}

fn all_of(w: &World, s: u32) -> i128 {
    w.total(s) + pools_of(w, s).iter().map(|m| *m as i128).sum::<i128>()
}

fn tmp(name: &str) -> String {
    std::fs::create_dir_all("target/e009-tmp").unwrap();
    format!("target/e009-tmp/{}", name)
}

#[test]
fn e9_check1_old_files_load_and_save_byte_for_byte() {
    for f in ["tests/data/e001_200.fkw", "tests/data/heap54_300.fkw"] {
        let bytes = std::fs::read(f).unwrap();
        let w = save::load(f).unwrap();
        let back = save::to_bytes(&w);
        println!("e9 c1 {} {} bytes", f, bytes.len());
        assert!(bytes == back, "{} differs after load and save", f);
        // and through a file
        let p = tmp("old.fkw");
        save::save(&w, &p).unwrap();
        assert!(std::fs::read(&p).unwrap() == bytes);
        let _ = std::fs::remove_file(&p);
    }
    let _ = std::fs::remove_dir("target/e009-tmp");
}

#[test]
fn e9_check2_wall_of_full_passage_is_no_piece() {
    let a = run("wall1024", 2000, 1);
    let b = run("wall_none", 2000, 1);
    let mut c = l4_build("wall_none").unwrap();
    c.pieces.clear();
    c.pools.clear();
    c.run(2000, 1);
    println!("e9 c2 below {} {}", rows(&a, 14, 23), rows(&c, 14, 23));
    assert!(a.cells == b.cells, "wall of passage 1024 differs from no passage cut");
    assert!(a.cells == c.cells, "wall of passage 1024 differs from no pieces");
}

#[test]
fn e9_check3_wall_of_passage_0() {
    let w = run("wall0", 2000, 1);
    let (above, under, below) = (rows(&w, 0, 9), rows(&w, 10, 13), rows(&w, 14, 23));
    println!("e9 c3 above {} under {} below {}", above, under, below);
    assert_eq!(below, 0);
    assert_eq!(above, 243_809_524_432);
    assert_eq!(under, 12_190_475_568);
}

#[test]
fn e9_check4_walls_of_passage() {
    for (name, want) in [("wall512", 101_572_157_344i64), ("wall410", 99_492_311_088), ("wall64", 48_706_854_592)] {
        let w = run(name, 2000, 1);
        let below = rows(&w, 14, 23);
        println!("e9 c4 {} below {}", name, below);
        assert_eq!(below, want, "{}", name);
    }
}

#[test]
fn e9_check5_closed_ring() {
    let mut w = l4_build("ring0").unwrap();
    for n in [500u64, 2000] {
        w.run(n - w.step, 1);
        let (out, inn) = (within(&w, RC.0, RC.1, OUTSIDE, true), within(&w, RC.0, RC.1, INSIDE, false));
        println!("e9 c5 step {} outside {} centre {}", n, out, inn);
        assert_eq!(out, 0);
        assert_eq!(inn, 35_862_069_432);
    }
}

#[test]
fn e9_check6_ring_variants() {
    for (name, want) in [
        ("ring_gap", 14_381_815_656i64),
        ("ring_flat", 3_577_138_832),
        ("ring64", 8_704_876_264),
        ("ring410", 2_229_103_132),
    ] {
        let w = run(name, 2000, 1);
        let inn = within(&w, RC.0, RC.1, INSIDE, false);
        println!("e9 c6 {} centre {}", name, inn);
        assert_eq!(inn, want, "{}", name);
    }
}

#[test]
fn e9_check7_ring_open_inward() {
    let w = run("ring_polar", 2000, 1);
    let out = within(&w, RC.0, RC.1, OUTSIDE, true);
    let pools: i64 = pools_of(&w, 0).iter().sum();
    println!("e9 c7 outside {} pools {} (least {:?}, most {:?})", out, pools, pools_of(&w, 0).iter().min(), pools_of(&w, 0).iter().max());
    assert_eq!(out, 0);
    assert_eq!(pools, 26_961_220_688);
}

#[test]
fn e9_check8_one_piece_filling() {
    for (name, want) in [("fill", 12_410_248_776i64), ("fill_front", 12_408_465_638), ("fill_tight", 7_748_356_696)] {
        let w = run(name, 4000, 1);
        println!("e9 c8 {} pool {}", name, w.pool(0, 0));
        assert_eq!(w.pool(0, 0), want, "{}", name);
    }
}

#[test]
fn e9_check9_two_species() {
    let w = run("fill_two", 64, 1);
    println!("e9 c9 fill_two {:?}", pools_of_piece(&w));
    assert_eq!(pools_of_piece(&w), vec![7_351_983_568, 7_096_089_320]);
    let w = run("fill_ease", 64, 1);
    println!("e9 c9 fill_ease {:?}", pools_of_piece(&w));
    assert_eq!(pools_of_piece(&w), vec![7_351_983_568, 752_414_408]);
}

fn pools_of_piece(w: &World) -> Vec<i64> {
    (0..w.params.species).map(|s| w.pool(0, s)).collect()
}

#[test]
fn e9_check10_full_piece_in_empty_water() {
    for (name, want) in [("empty", [1008i64, 907, 424]), ("empty_small", [512, 4, 0])] {
        let mut w = l4_build(name).unwrap();
        let m0 = w.pool(0, 0);
        let mut got = Vec::new();
        for n in [1u64, 8, 64] {
            w.run(n - w.step, 1);
            got.push(w.pool(0, 0) * ONE / m0);
        }
        println!("e9 c10 {} left {:?} held at the pool {}", name, got, w.held_pool);
        assert_eq!(got, want.to_vec(), "{}", name);
        if name == "empty_small" {
            assert_eq!(w.held_pool, 40);
        }
    }
}

fn shell(q: i64, r: i64) -> i64 {
    q.abs().max(r.abs()).max((q + r).abs())
}

/// Pool shares in 1,024ths of the water, for the centre, the six round it and the outer twelve.
fn clump_shares(w: &World) -> [Vec<i64>; 3] {
    let mut by = [Vec::new(), Vec::new(), Vec::new()];
    for (i, (q, r)) in hex19().into_iter().enumerate() {
        by[shell(q, r) as usize].push(conc(w, i, 0) * ONE / 1_000_000_000);
    }
    by
}

#[test]
fn e9_check11_clump() {
    let on = run("clump", 200, 1);
    let off = run("clump_open", 200, 1);
    println!("e9 c11 centre pool on {} off {}", on.pool(9, 0), off.pool(9, 0));
    assert_eq!(on.pool(9, 0), 6_571_315_396);
    assert_eq!(off.pool(9, 0), 6_893_097_464);
    let w = run("clump_loose", 3000, 1);
    let by = clump_shares(&w);
    println!("e9 c11 loose {:?} {:?}-{:?} {:?}-{:?}", by[0], by[1].iter().min(), by[1].iter().max(), by[2].iter().min(), by[2].iter().max());
    assert_eq!(by[0][0], 824);
    assert_eq!((*by[2].iter().min().unwrap(), *by[2].iter().max().unwrap()), (852, 861));
    let w = run("clump_sealed", 3000, 1);
    let by = clump_shares(&w);
    println!("e9 c11 sealed {:?} {:?}-{:?} {:?}-{:?}", by[0], by[1].iter().min(), by[1].iter().max(), by[2].iter().min(), by[2].iter().max());
    assert_eq!(by[0][0], 398);
    assert!(by[1].iter().all(|v| *v == 398), "{:?}", by[1]);
    assert_eq!((*by[2].iter().min().unwrap(), *by[2].iter().max().unwrap()), (620, 753));
}

#[test]
fn e9_check12_crowd() {
    let mut w = l4_build("crowd").unwrap();
    assert_eq!(w.pieces.len(), 800);
    for _ in 0..10 {
        w.run(1, 1);
        assert!(w.cells.iter().all(|c| *c >= 0));
        assert!(w.pools.iter().all(|m| *m >= 0));
    }
    println!("e9 c12 held at the cell {} at the pool {} water {}", w.held_cell, w.held_pool, w.total(0));
    assert_eq!(w.held_cell, 12_710);
    assert_eq!(w.total(0), 24_936_861);
}

#[test]
fn e9_check13_sinking_piece() {
    let a = run("sink", 1500, 1);
    let b = run("sink_closed", 1500, 1);
    println!("e9 c13 sink {} closed {} y {}", a.pool(0, 0), b.pool(0, 0), a.pieces[0].y);
    assert_eq!(a.pool(0, 0), 2_795_189_658);
    assert_eq!(b.pool(0, 0), 2_372_637_567);
}

#[test]
fn e9_check14_totals_never_change() {
    for name in L4_NAMES {
        let mut w = l4_build(name).unwrap();
        let before: Vec<i128> = (0..w.params.species).map(|s| all_of(&w, s)).collect();
        for step in 1..=100 {
            w.run(1, 1);
            for s in 0..w.params.species {
                assert_eq!(all_of(&w, s), before[s as usize], "{} species {} step {}", name, s, step);
            }
            assert!(w.cells.iter().all(|c| *c >= 0), "{} step {} negative water", name, step);
            assert!(w.pools.iter().all(|m| *m >= 0), "{} step {} negative pool", name, step);
        }
        println!("e9 c14 {} total {:?} kept for 100 steps", name, before);
    }
}

#[test]
fn e9_check15_threads() {
    for name in L4_NAMES {
        let mut first: Option<Vec<u8>> = None;
        for t in [1usize, 6, 12] {
            let w = run(name, 60, t);
            let b = save::to_bytes(&w);
            match &first {
                None => first = Some(b),
                Some(f) => assert!(*f == b, "{} differs on {} threads", name, t),
            }
        }
        // and one step at a time against all at once, on 6 threads
        let a = run(name, 20, 6);
        let mut b = l4_build(name).unwrap();
        for _ in 0..20 {
            b.run(1, 6);
        }
        assert!(save::to_bytes(&a) == save::to_bytes(&b), "{}: run and steps differ", name);
        println!("e9 c15 {} same bytes on 1, 6 and 12 threads", name);
    }
}

#[test]
fn e9_check16_save_and_run_on() {
    for name in L4_NAMES {
        let mut w = l4_build(name).unwrap();
        w.run(40, 1);
        let p1 = tmp(&format!("{}-a.fkw", name));
        let p2 = tmp(&format!("{}-b.fkw", name));
        save::save(&w, &p1).unwrap();
        let mut back = save::load(&p1).unwrap();
        save::save(&back, &p2).unwrap();
        assert!(std::fs::read(&p1).unwrap() == std::fs::read(&p2).unwrap(), "{} differs after load and save", name);
        w.run(40, 1);
        back.run(40, 1);
        assert!(save::to_bytes(&w) == save::to_bytes(&back), "{}: loaded world diverges", name);
        let straight = run(name, 80, 1);
        assert!(save::to_bytes(&w) == save::to_bytes(&straight), "{}: differs from the unbroken run", name);
        let _ = std::fs::remove_file(&p1);
        let _ = std::fs::remove_file(&p2);
        println!("e9 c16 {} saved at 40, loaded, run to 80: same bytes as unbroken", name);
    }
    let _ = std::fs::remove_dir("target/e009-tmp");
}

#[test]
fn e9_check17_processes_off() {
    let mut a = l4_build("wall0").unwrap();
    a.processes &= !OBSTRUCT;
    a.run(2000, 1);
    let b = run("wall_none", 2000, 1);
    println!("e9 c17 wall0 with (a) off below {}", rows(&a, 14, 23));
    assert!(a.cells == b.cells);
    let mut w = l4_build("fill").unwrap();
    w.processes &= !EXCHANGE;
    w.run(500, 1);
    println!("e9 c17 fill with (b) off pools {:?}", pools_of(&w, 0));
    assert!(pools_of(&w, 0).iter().all(|m| *m == 0));
    let mut w = l4_build("wall0").unwrap();
    w.processes |= EXCHANGE;
    w.run(100, 1);
    assert!(pools_of(&w, 0).iter().all(|m| *m == 0), "pieces with permeability 0 take nothing");
}
