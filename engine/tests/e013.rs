// E013: self-digestion (law L7). Pass lines as in docs/experiments/E013-self-digestion.md.
// Check 1 is the other test files plus the first test here; check 12 is the lead's (against
// docs/spec/worked/L7.py).
use fickle_engine::cases::{l7_build, L7_NAMES};
use fickle_engine::save;
use fickle_engine::world::{World, DIGEST};

fn run(name: &str, steps: u64, threads: usize) -> World {
    let mut w = l7_build(name).unwrap();
    w.run(steps, threads);
    assert_eq!(w.step, steps);
    w
}

/// Built matter of element A after each of the steps listed.
fn built_a(name: &str, at: &[u64]) -> Vec<i64> {
    let mut w = l7_build(name).unwrap();
    at.iter()
        .map(|n| {
            w.run(*n - w.step, 1);
            w.chem[0].built[0]
        })
        .collect()
}

fn pool_sum(w: &World, s: u32) -> i128 {
    (0..w.pieces.len()).map(|i| w.pool(i, s) as i128).sum()
}

fn element(w: &World, k: u32) -> i128 {
    let (o, r) = (2 * k, 2 * k + 1);
    w.total(o) + w.total(r) + pool_sum(w, o) + pool_sum(w, r) + w.chem.iter().map(|c| c.built[k as usize] as i128).sum::<i128>()
}

fn reduced(w: &World) -> i128 {
    let mut t = 0i128;
    for r in [1u32, 3, 5] {
        t += w.total(r) + pool_sum(w, r);
    }
    t + w.chem.iter().map(|c| c.built.iter().sum::<i64>() as i128).sum::<i128>()
}

fn oxidant(w: &World) -> i128 {
    w.total(6) + pool_sum(w, 6)
}

fn energy(w: &World) -> i128 {
    let b: i128 = w.chem.iter().map(|c| c.built.iter().sum::<i64>() as i128).sum();
    8 * reduced(w) + b + w.chem.iter().map(|c| c.e as i128).sum::<i128>() + w.total(7)
}

fn tmp(name: &str) -> String {
    std::fs::create_dir_all("target/e013-tmp").unwrap();
    format!("target/e013-tmp/{}", name)
}

#[test]
fn e13_check1_old_files_load_and_save_byte_for_byte() {
    for f in ["tests/data/e001_200.fkw", "tests/data/heap54_300.fkw"] {
        let bytes = std::fs::read(f).unwrap();
        let w = save::load(f).unwrap();
        println!("e13 c1 {} {} bytes", f, bytes.len());
        assert!(bytes == save::to_bytes(&w), "{} differs after load and save", f);
    }
}

#[test]
fn e13_check2_dead() {
    let mut w = l7_build("dead").unwrap();
    let mut got = Vec::new();
    for n in [1u64, 1000, 3000, 10000] {
        w.run(n - w.step, 1);
        got.push(w.chem[0].built[0]);
        if n == 1 {
            assert_eq!(w.chem[0].kd, 255);
        }
    }
    println!("e13 c2 rate {} built A {:?} reduced A in the water {}", w.chem[0].kd, got, w.total(1));
    assert_eq!(got, vec![99_975_681_304, 78_410_171_747, 48_207_789_190, 8_784_641_672]);
    assert_eq!(w.total(1), 88_964_665_104);
}

#[test]
fn e13_check3_dead_wall() {
    let mut w = l7_build("dead_wall").unwrap();
    w.run(1, 1);
    assert_eq!(w.chem[0].kd, 24);
    let got = built_a("dead_wall", &[1000, 10000]);
    println!("e13 c3 rate {} built A {:?}", w.chem[0].kd, got);
    assert_eq!(got, vec![293_211_452_353, 238_626_130_452]);
}

#[test]
fn e13_check4_dead_rich() {
    let mut w = l7_build("dead_rich").unwrap();
    w.run(1, 1);
    assert_eq!(w.chem[0].kd, 511);
    let got = built_a("dead_rich", &[1000, 10000]);
    println!("e13 c4 rate {} built A {:?}", w.chem[0].kd, got);
    assert_eq!(got, vec![61_419_282_178, 763_919_095]);
}

#[test]
fn e13_check5_dead_small() {
    let w = run("dead_small", 10000, 1);
    println!("e13 c5 built {:?}", w.chem[0].built);
    assert_eq!(w.chem[0].built, [7, 9, 8]);
}

#[test]
fn e13_check6_full() {
    let mut w = l7_build("full").unwrap();
    w.run(1, 1);
    assert_eq!(w.chem[0].kd, 0, "rate in the first step");
    let mut got = Vec::new();
    for n in [1000u64, 3000, 10000, 30000] {
        w.run(n - w.step, 1);
        got.push(w.chem[0].built[0]);
    }
    println!("e13 c6 built A {:?} energy {}", got, w.chem[0].e);
    assert_eq!(got, vec![97_515_828_410, 83_430_898_482, 30_143_849_472, 560_007_393]);
    assert_eq!(w.chem[0].e, 790_544_320);
}

#[test]
fn e13_check7_lit() {
    let got = built_a("lit", &[1000, 2000, 4000]);
    println!("e13 c7 built A {:?}", got);
    assert_eq!(got, vec![105_113_194_766, 117_690_464_065, 147_276_709_690]);
}

#[test]
fn e13_check8_dim_and_dark() {
    let got = built_a("dim", &[1000, 2000]);
    println!("e13 c8 dim built A {:?}", got);
    assert_eq!(got, vec![80_396_298_492, 65_017_750_094]);
    let got = built_a("dark", &[1000]);
    println!("e13 c8 dark built A {:?}", got);
    assert_eq!(got, vec![78_410_171_747]);
}

#[test]
fn e13_check9_accounts() {
    for name in L7_NAMES {
        let mut w = l7_build(name).unwrap();
        let el: Vec<i128> = (0..3).map(|k| element(&w, k)).collect();
        let redox = oxidant(&w) - reduced(&w);
        let en = energy(&w) - w.light as i128;
        for step in 1..=300 {
            w.run(1, 1);
            assert_eq!(w.entered - w.left, w.light, "{} step {}: light not accounted for", name, step);
            for k in 0..3 {
                assert_eq!(element(&w, k as u32), el[k], "{} element {} step {}", name, k, step);
            }
            assert_eq!(oxidant(&w) - reduced(&w), redox, "{} oxidant step {}", name, step);
            assert_eq!(energy(&w) - w.light as i128, en, "{} energy step {}", name, step);
            assert!(w.cells.iter().all(|c| *c >= 0), "{} step {} negative water", name, step);
            assert!(w.pools.iter().all(|c| *c >= 0), "{} step {} negative pool", name, step);
            assert!(w.chem.iter().all(|c| c.e >= 0 && c.built.iter().all(|b| *b >= 0)), "{} step {}", name, step);
        }
        println!("e13 c9 {} accounts kept and nothing negative for 300 steps", name);
    }
}

#[test]
fn e13_check10_threads_and_save() {
    for name in L7_NAMES {
        let mut first: Option<Vec<u8>> = None;
        for t in [1usize, 6, 12] {
            let w = run(name, 60, t);
            let b = save::to_bytes(&w);
            match &first {
                None => first = Some(b),
                Some(f) => assert!(*f == b, "{} differs on {} threads", name, t),
            }
        }
        let mut w = l7_build(name).unwrap();
        w.run(40, 1);
        let p1 = tmp(&format!("{}-a.fkw", name));
        let p2 = tmp(&format!("{}-b.fkw", name));
        save::save(&w, &p1).unwrap();
        let mut back = save::load(&p1).unwrap();
        save::save(&back, &p2).unwrap();
        assert!(std::fs::read(&p1).unwrap() == std::fs::read(&p2).unwrap(), "{} differs after load and save", name);
        w.run(40, 6);
        back.run(40, 1);
        assert!(save::to_bytes(&w) == save::to_bytes(&back), "{}: loaded world diverges", name);
        assert!(save::to_bytes(&w) == save::to_bytes(&run(name, 80, 12)), "{}: differs from the unbroken run", name);
        let _ = std::fs::remove_file(&p1);
        let _ = std::fs::remove_file(&p2);
        println!("e13 c10 {} same bytes on 1, 6 and 12 threads and after save, load, run on", name);
    }
    let _ = std::fs::remove_dir("target/e013-tmp");
}

#[test]
fn e13_check11_process_off() {
    for name in ["dead", "full"] {
        let mut w = l7_build(name).unwrap();
        w.processes &= !DIGEST;
        let start = w.chem[0];
        w.run(3000, 1);
        println!("e13 c11 {} built {:?} energy {}", name, w.chem[0].built, w.chem[0].e);
        assert_eq!(w.chem[0], start, "{}: built matter or usable energy changed", name);
    }
}
