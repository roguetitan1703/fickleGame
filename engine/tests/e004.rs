use fickle_engine::cases::{build, build_seed, lattice, R0};
use fickle_engine::hash::fingerprint;
use fickle_engine::pieces::{isqrt, CELL};
use fickle_engine::world::{Params, World, MOVE, SPREAD};

fn moved(w: &World) -> bool {
    w.pieces.iter().any(|p| p.ux != 0 || p.uy != 0)
}

#[test]
fn isqrt_exact() {
    for v in [0u64, 1, 2, 3, 4, 15, 16, 17, 1 << 40, (1 << 40) - 1, 999_999_999_999, u64::MAX] {
        let r = isqrt(v) as u128;
        assert!(r * r <= v as u128 && (r + 1) * (r + 1) > v as u128, "isqrt {}", v);
    }
}

#[test]
fn e4_check1_one_step_four_pieces() {
    let mut w = build("case1").unwrap();
    w.advance(1);
    let got: Vec<(i64, i64)> = w.pieces.iter().map(|p| (p.ux, p.uy)).collect();
    println!("e4 c1 {:?}", got);
    assert_eq!(got, vec![(0, 32), (0, 64), (0, -32), (0, 0)]);
}

#[test]
fn e4_check2_weight_1000() {
    let mut w = build("slow").unwrap();
    let y0 = w.pieces[0].y;
    for _ in 0..32768 {
        w.advance(1);
    }
    println!("e4 c2 moved {}", w.pieces[0].y - y0);
    assert_eq!(w.pieces[0].y - y0, 1000);
}

#[test]
fn e4_check3_floor() {
    let mut w = build("case2").unwrap();
    let yf = w.yf();
    let mut seq = Vec::new();
    let mut worst = 0;
    for step in 1..=2000 {
        w.advance(1);
        let o = w.pieces[0].y + R0 - yf;
        worst = worst.max(o);
        if step <= 4 {
            seq.push(o);
        }
        if step == 200 || step == 2000 {
            println!("e4 c3 overlap at step {} = {}", step, o);
            assert_eq!(o, 128, "step {}", step);
        }
    }
    println!("e4 c3 first four {:?} worst {}", seq, worst);
    assert_eq!(seq, vec![32, 56, 74, 87]);
    assert!(worst <= 128);
}

#[test]
fn e4_check4_pair_overlap() {
    let mut w = build("case3").unwrap();
    w.advance(1);
    let got: Vec<(i64, i64)> = w.pieces.iter().map(|p| (p.ux, p.uy)).collect();
    println!("e4 c4 {:?}", got);
    assert_eq!(got, vec![(-7768, 0), (7768, 0)]);
}

#[test]
fn e4_check5_tower() {
    let mut w = build("tower8").unwrap();
    let mut still = 0;
    while still < 200 && w.step < 100000 {
        w.advance(1);
        still = if moved(&w) { 0 } else { still + 1 };
    }
    let p = &w.pieces;
    let yf = w.yf();
    let mut over = vec![p[0].y + R0 - yf];
    for m in 0..7 {
        over.push(2 * R0 - (p[m].y - p[m + 1].y));
    }
    println!("e4 c5 overlaps {:?} steps {}", over, w.step);
    assert_eq!(over, vec![1024, 1792, 1536, 1280, 1024, 768, 512, 256]);
    assert!(p.iter().all(|q| q.x == 32 * CELL));
}

fn sunk(name: &str) -> (i64, i64, i64) {
    let mut w = build(name).unwrap();
    for _ in 0..100 {
        w.advance(1);
    }
    let a = (w.pieces[0].y, w.pieces[1].y);
    for _ in 100..1124 {
        w.advance(1);
    }
    let b = (w.pieces[0].y, w.pieces[1].y);
    let dx = w.pieces[1].x - w.pieces[0].x;
    let dy = w.pieces[1].y - w.pieces[0].y;
    let gap = isqrt((dx * dx + dy * dy) as u64) as i64 - 2 * R0;
    println!("e4 c6 {} sunk {} and {} gap {}", name, b.0 - a.0, b.1 - a.1, gap);
    (b.0 - a.0, b.1 - a.1, gap)
}

#[test]
fn e4_check6_two_touching_sink() {
    for name in ["case4_side", "case4_vertical"] {
        let (s0, s1, gap) = sunk(name);
        assert!((39280..=39300).contains(&s0), "{} first {}", name, s0);
        assert!((39280..=39300).contains(&s1), "{} second {}", name, s1);
        assert_eq!(gap, 0, "{}", name);
    }
}

fn heap_run(steps: u64, mut each: impl FnMut(&World, u64)) -> World {
    let mut w = build("wide_heap").unwrap();
    for s in 0..steps {
        each(&w, s);
        w.advance(1);
    }
    w
}

#[test]
fn e4_check7_forces_sum() {
    let mut bad = 0;
    heap_run(20000, |w, _| {
        let (sx, sy, wall) = w.contact_sums();
        let weights: i64 = w.pieces.iter().map(|p| p.w).sum();
        if sx != 0 || sy != weights + wall {
            bad += 1;
        }
    });
    println!("e4 c7 steps with wrong sums {}", bad);
    assert_eq!(bad, 0);
}

#[test]
fn e4_check8_deepest_overlap() {
    let mut worst = 0;
    let w = heap_run(20000, |w, _| {
        worst = worst.max(w.deepest_overlap());
    });
    worst = worst.max(w.deepest_overlap());
    println!("e4 c8 deepest {} cut short {}", worst, w.cut_short);
    assert!(worst <= 16384);
    assert_eq!(w.cut_short, 0);
}

fn relax_run(contact: i64) -> (u64, u64, u64) {
    let mut w = build("relax").unwrap();
    w.contact = contact;
    let mut last: Option<i128> = None;
    let mut rises = 0;
    for _ in 0..6000 {
        let e = w.overlap_energy();
        w.advance(1);
        if let Some(l) = last {
            if e > l {
                rises += 1;
            }
        }
        last = Some(e);
        if !moved(&w) {
            break;
        }
    }
    (rises, w.cut_short, w.step)
}

#[test]
fn e4_check9_relax_stable() {
    let (rises, cut, steps) = relax_run(256);
    println!("e4 c9 rises {} cut short {} steps {}", rises, cut, steps);
    assert_eq!(rises, 0);
    assert_eq!(cut, 0);
}

#[test]
fn e4_check10_control_stiffer() {
    let (rises, cut, steps) = relax_run(1024);
    println!("e4 c10 rises {} cut short {} steps {}", rises, cut, steps);
    assert!(cut >= 1);
}

#[test]
fn e4_check11_across_the_edge() {
    let mut w = build("case5").unwrap();
    w.advance(1);
    let got: Vec<(i64, i64)> = w.pieces.iter().map(|p| (p.ux, p.uy)).collect();
    println!("e4 c11 {:?}", got);
    assert_eq!(got, vec![(-7768, 0), (7768, 0)]);
}

#[test]
fn e4_check12_same_centre() {
    let mut after = Vec::new();
    for t in [1usize, 3, 12] {
        let mut w = build("case6").unwrap();
        w.advance(t);
        let p = &w.pieces;
        assert!(p[0].x != p[1].x || p[0].y != p[1].y, "did not separate on {} threads", t);
        after.push(w.pieces.clone());
    }
    assert!(after[0] == after[1] && after[1] == after[2]);
    let mut dirs = std::collections::BTreeSet::new();
    for seed in 1..=8u64 {
        let mut w = build_seed("case6", seed).unwrap();
        w.advance(1);
        dirs.insert(w.pieces[1].ux.signum());
    }
    println!("e4 c12 directions {:?}", dirs);
    assert!(dirs.contains(&1) && dirs.contains(&-1));
}

#[test]
fn e4_check13_threads() {
    let mut fps = Vec::new();
    for t in [1usize, 2, 3, 6, 12] {
        let mut w = build("wide_heap").unwrap();
        for _ in 0..5000 {
            w.advance(t);
        }
        fps.push(fingerprint(&w));
    }
    println!("e4 c13 heap fingerprint {:016x}", fps[0]);
    assert!(fps.iter().all(|f| *f == fps[0]), "{:x?}", fps);
    let mut fps = Vec::new();
    for t in [1usize, 2, 3, 6, 12] {
        let mut w = lattice(5000, 3 * R0, true);
        for _ in 0..500 {
            w.advance(t);
        }
        fps.push(fingerprint(&w));
    }
    println!("e4 c13 5000 fingerprint {:016x}", fps[0]);
    assert!(fps.iter().all(|f| *f == fps[0]), "{:x?}", fps);
}

#[test]
fn e4_reference_matches_fast() {
    let mut a = build("wide_heap").unwrap();
    let mut b = a.clone();
    for step in 0..500 {
        a.advance(3);
        b.advance_reference(2);
        assert_eq!(a.pieces, b.pieces, "step {}", step);
    }
}

#[test]
fn e4_check15_movement_off() {
    let p = Params { width: 8, height: 8, species: 1, den: 1024, num: vec![128], seed: 1 };
    let mut a = World::new(p.clone()).unwrap();
    a.put(3, 3, 0, 1_000_000_000).unwrap();
    a.add_piece(2 * CELL, 2 * CELL, R0, 1_048_576, 1024).unwrap();
    let mut b = World::new(p).unwrap();
    b.put(3, 3, 0, 1_000_000_000).unwrap();
    a.processes = SPREAD;
    let before = a.pieces.clone();
    let mut spread_only = b.clone();
    spread_only.processes = SPREAD;
    for _ in 0..50 {
        a.advance(2);
        spread_only.advance(2);
    }
    assert_eq!(a.pieces, before);
    assert_eq!(a.cells, spread_only.cells);
    assert!(a.cells.iter().filter(|c| **c != 0).count() > 1, "matter did not spread");
    assert_eq!(a.processes & MOVE, 0);
}

// Added by the lead: a world saved with no pieces must move pieces added after it is loaded,
// and a world saved with pieces and movement off must load with movement off.
#[test]
fn e4_saved_flags_round_trip() {
    let dir = std::env::temp_dir().join("fickle-engine-tests");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("e004-flags.fkw").to_string_lossy().replace('\\', "/");
    let p = Params { width: 8, height: 8, species: 1, den: 1024, num: vec![128], seed: 1 };
    let empty = World::new(p.clone()).unwrap();
    fickle_engine::save::save(&empty, &path).unwrap();
    let mut back = fickle_engine::save::load(&path).unwrap();
    back.add_piece(2 * CELL, 2 * CELL, R0, 1_048_576, 1024).unwrap();
    back.advance(1);
    assert_eq!(back.pieces[0].uy, 32, "a piece added after loading did not move");

    let mut off = World::new(p).unwrap();
    off.add_piece(2 * CELL, 2 * CELL, R0, 1_048_576, 1024).unwrap();
    off.processes = SPREAD;
    fickle_engine::save::save(&off, &path).unwrap();
    let mut back = fickle_engine::save::load(&path).unwrap();
    assert_eq!(back.processes & MOVE, 0);
    back.advance(1);
    assert_eq!(back.pieces[0].uy, 0);
    assert_eq!(fingerprint(&back) == fingerprint(&off), false); // the step differs
}
