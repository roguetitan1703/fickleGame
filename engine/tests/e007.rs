// E007: bonds between pieces and the turning of a piece (law L3). Pass lines as in
// docs/experiments/E007-bonds-between-pieces.md. Check 10 is the lead's; check 13 is the
// other test files.
use fickle_engine::cases::{l3_build, l3_run, run_to, R0, L3_NAMES};
use fickle_engine::hash::fingerprint;
use fickle_engine::pieces::CELL;
use fickle_engine::save;
use fickle_engine::world::World;

const S2: i64 = 2 * R0;
const THREADS: [usize; 4] = [1, 3, 6, 12];

fn height(w: &World) -> i64 {
    w.pieces.iter().map(|p| p.y).max().unwrap() - w.pieces.iter().map(|p| p.y).min().unwrap()
}

fn sunk_seven(name: &str, threads: usize) -> (World, Vec<i64>) {
    let (mut w, sched) = l3_build(name).unwrap();
    run_to(&mut w, &sched, 600, threads);
    let y0: Vec<i64> = w.pieces.iter().map(|p| p.y).collect();
    run_to(&mut w, &sched, 600 + 1024, threads);
    let sunk = w.pieces.iter().enumerate().map(|(i, p)| p.y - y0[i]).collect();
    (w, sunk)
}

#[test]
fn e7_check1_seven_sink_as_one() {
    let (w, sunk) = sunk_seven("seven_bonded", 1);
    println!("e7 c1 bonds {} broken {} sunk {:?} cut {}", w.bonds.len(), w.broken, sunk, w.cut_short);
    assert_eq!(w.bonds.len(), 12);
    assert_eq!(w.broken, 0);
    assert!(sunk.iter().all(|s| (76050..=76075).contains(s)), "{:?}", sunk);
}

#[test]
fn e7_check2_control_no_bonds() {
    let (w, sunk) = sunk_seven("seven_loose", 1);
    println!("e7 c2 bonds {} sunk {:?}", w.bonds.len(), sunk);
    assert_eq!(w.bonds.len(), 0);
    assert_eq!(w.formed, 0);
    assert!(sunk.iter().any(|s| *s != sunk[0]), "all the same: {:?}", sunk);
    assert!(*sunk.iter().min().unwrap() < 62000, "{:?}", sunk);
}

/// Steps done when the first bond breaks (None if none within the 4,002 steps of the case),
/// and the world then.
fn pull(name: &str) -> (Option<u64>, World) {
    let (mut w, sched) = l3_build(name).unwrap();
    while w.step < 4002 {
        let s = w.step + 1;
        run_to(&mut w, &sched, s, 1);
        if w.broken > 0 {
            return (Some(w.step), w);
        }
    }
    (None, w)
}

#[test]
fn e7_check3_pull_holds() {
    for (name, gap) in [("pull50", 16384), ("pull90", 29490)] {
        let (at, w) = pull(name);
        let g = (w.pieces[1].y - w.pieces[0].y) - S2;
        println!("e7 c3 {} broken at {:?} bonds {} gap {}", name, at, w.bonds.len(), g);
        assert_eq!(at, None);
        assert_eq!(w.bonds.len(), 1);
        assert_eq!(g, gap, "{}", name);
    }
}

#[test]
fn e7_check4_pull_breaks() {
    for (name, step) in [("pull110", 22), ("pull200", 8)] {
        let (at, w) = pull(name);
        println!("e7 c4 {} broken at {:?} bonds {}", name, at, w.bonds.len());
        assert_eq!(at, Some(step), "{}", name);
        assert_eq!(w.bonds.len(), 0);
    }
}

#[test]
fn e7_check5_chain_bends_and_straightens() {
    let w1 = l3_run("chain", 3001, 1);
    let sag1 = height(&w1);
    println!("e7 c5 bonds {} broken {} bend under load {}", w1.bonds.len(), w1.broken, sag1);
    assert_eq!(w1.bonds.len(), 5);
    assert_eq!(w1.broken, 0);
    assert_eq!(sag1, 289481);
    let w2 = l3_run("chain", 3001 + 20000, 1);
    let sag2 = height(&w2);
    println!("e7 c5 bonds {} broken {} bend after release {} cut {}", w2.bonds.len(), w2.broken, sag2, w2.cut_short);
    assert_eq!(w2.bonds.len(), 5);
    assert_eq!(w2.broken, 0);
    assert_eq!(sag2, 11642);
}

fn ring_heights(name: &str, threads: usize) -> (Vec<i64>, World) {
    let (mut w, sched) = l3_build(name).unwrap();
    let h0 = height(&w);
    let mut out = Vec::new();
    for k in 1..=6u64 {
        run_to(&mut w, &sched, 5000 * k, threads);
        out.push(height(&w) * 100 / h0);
    }
    (out, w)
}

#[test]
fn e7_check6_ring_holds() {
    let (out, w) = ring_heights("ring_bonded", 1);
    println!("e7 c6 heights {:?} bonds {} broken {} cut {}", out, w.bonds.len(), w.broken, w.cut_short);
    assert_eq!(out, vec![81, 74, 72, 72, 72, 72]);
    assert_eq!(w.bonds.len(), 12);
    assert_eq!(w.broken, 0);
}

#[test]
fn e7_check7_ring_control() {
    let (out, w) = ring_heights("ring_loose", 1);
    println!("e7 c7 heights {:?} bonds {}", out, w.bonds.len());
    assert!(out[5] <= 25, "{:?}", out);
}

fn sums_every_step(name: &str, steps: u64) {
    let (mut w, sched) = l3_build(name).unwrap();
    let (mut bad_sum, mut bad_bond, mut bond_steps) = (0u64, 0u64, 0u64);
    while w.step < steps {
        let s = w.step;
        run_to(&mut w, &sched, s, 1); // apply this step's weights
        let (sx, sy, wall) = w.contact_sums();
        let weights: i64 = w.pieces.iter().map(|p| p.w).sum();
        if sx != 0 || sy != weights + wall {
            bad_sum += 1;
        }
        bad_bond += w.bond_violations();
        if !w.bonds.is_empty() {
            bond_steps += 1;
        }
        let s = w.step + 1;
        run_to(&mut w, &sched, s, 1);
    }
    println!("e7 c8 {} steps {} with bonds {} wrong total sums {} wrong bonds {}", name, steps, bond_steps, bad_sum, bad_bond);
    assert!(bond_steps > 0);
    assert_eq!(bad_sum, 0, "{}", name);
    assert_eq!(bad_bond, 0, "{}", name);
}

#[test]
fn e7_check8_equal_and_opposite() {
    sums_every_step("seven_bonded", 1624);
    sums_every_step("chain", 3001 + 20000);
    sums_every_step("ring_bonded", 30000);
}

#[test]
fn e7_check9_threads() {
    let cases: [(&str, u64); 8] = [
        ("seven_bonded", 1624),
        ("seven_loose", 1624),
        ("pull50", 4002),
        ("pull90", 4002),
        ("pull110", 4002),
        ("pull200", 4002),
        ("chain", 3001 + 20000),
        ("ring_bonded", 30000),
    ];
    for (name, steps) in cases.iter().chain([("ring_loose", 30000u64)].iter()) {
        let mut fps = Vec::new();
        for t in THREADS {
            fps.push(fingerprint(&l3_run(name, *steps, t)));
        }
        println!("e7 c9 {} fingerprint {:016x}", name, fps[0]);
        assert!(fps.iter().all(|f| *f == fps[0]), "{}: {:x?}", name, fps);
    }
}

fn two_pieces(second_x: i64) -> World {
    let (mut w, _) = l3_build("seven_loose").unwrap();
    w.pieces.clear();
    let c = CELL;
    w.add_piece_full(32 * c, 20 * c, R0, 0, 1024, 1024, 0, 1 << 30, 0).unwrap();
    w.add_piece_full(32 * c + second_x, 20 * c, R0, 0, 1024, 1024, 1024, 1 << 30, 0).unwrap();
    w
}

#[test]
fn e7_check11_front_and_back() {
    let mut front = two_pieces(S2);
    front.run(10, 1);
    let mut back = two_pieces(-S2);
    back.run(10, 1);
    println!("e7 c11 front bonds {} back bonds {}", front.bonds.len(), back.bonds.len());
    assert_eq!(front.bonds.len(), 1);
    assert_eq!(back.bonds.len(), 0);
    assert_eq!(back.formed, 0);
}

fn tmp(name: &str) -> String {
    std::fs::create_dir_all("target/e007-tmp").unwrap();
    format!("target/e007-tmp/{}", name)
}

#[test]
fn e7_check12_save_and_run() {
    for name in ["chain", "ring_bonded", "seven_bonded"] {
        let (mut w, sched) = l3_build(name).unwrap();
        run_to(&mut w, &sched, 1200, 1);
        assert!(!w.bonds.is_empty());
        let p1 = tmp(&format!("{}-a.fkw", name));
        let p2 = tmp(&format!("{}-b.fkw", name));
        save::save(&w, &p1).unwrap();
        let mut back = save::load(&p1).unwrap();
        save::save(&back, &p2).unwrap();
        let (a, b) = (std::fs::read(&p1).unwrap(), std::fs::read(&p2).unwrap());
        println!("e7 c12 {} saved {} bytes, {} bonds", name, a.len(), w.bonds.len());
        assert!(a == b, "{} differs after load and save", name);
        assert_eq!(back.bonds, w.bonds);
        // the loaded world goes on as the original does
        run_to(&mut w, &sched, 1300, 1);
        run_to(&mut back, &sched, 1300, 1);
        assert_eq!(fingerprint(&w), fingerprint(&back), "{} loaded world diverges", name);
        let _ = std::fs::remove_file(&p1);
        let _ = std::fs::remove_file(&p2);
    }
    let _ = std::fs::remove_dir("target/e007-tmp");
    for name in ["seven_bonded", "pull110", "chain", "ring_bonded"] {
        let mut fps = Vec::new();
        for t in THREADS {
            let (mut a, sched) = l3_build(name).unwrap();
            let mut b = a.clone();
            run_to(&mut a, &sched, 500, t);
            for s in 1..=500 {
                run_to(&mut b, &sched, s, t);
            }
            assert_eq!(a.step, 500);
            assert_eq!(fingerprint(&a), fingerprint(&b), "{}: run and steps differ on {} threads", name, t);
            assert_eq!((a.cut_short, a.formed, a.broken), (b.cut_short, b.formed, b.broken));
            fps.push(fingerprint(&a));
        }
        println!("e7 c12 {} 500-step fingerprint {:016x}", name, fps[0]);
        assert!(fps.iter().all(|f| *f == fps[0]), "{}: {:x?}", name, fps);
    }
}

#[test]
fn e7_names_all_build() {
    for n in L3_NAMES {
        assert!(l3_build(n).is_ok());
    }
}
