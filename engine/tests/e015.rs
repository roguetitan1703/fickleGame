// E015: heat (law L8). Pass lines as in docs/experiments/E015-heat.md. Check 1 is the other
// test files plus the first test here; check 13 is the lead's (against docs/spec/worked/L8.py).
use fickle_engine::cases::{l8_build, L8_NAMES};
use fickle_engine::save;
use fickle_engine::world::World;

fn run(name: &str, steps: u64, threads: usize) -> World {
    let mut w = l8_build(name).unwrap();
    w.run(steps, threads);
    assert_eq!(w.step, steps);
    w
}

fn least_most(w: &World) -> (i64, i64) {
    (*w.hb.iter().min().unwrap(), *w.hb.iter().max().unwrap())
}

fn total_hb(w: &World) -> i64 {
    w.hb.iter().sum()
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

/// Energy held (with heat in the blocks), plus heat that has left.
fn energy(w: &World) -> i128 {
    let b: i128 = w.chem.iter().map(|c| c.built.iter().sum::<i64>() as i128).sum();
    8 * reduced(w) + b + w.chem.iter().map(|c| c.e as i128).sum::<i128>() + w.total(7) + total_hb(w) as i128 + w.gone as i128
}

fn tmp(name: &str) -> String {
    std::fs::create_dir_all("target/e015-tmp").unwrap();
    format!("target/e015-tmp/{}", name)
}

#[test]
fn e15_check1_old_files_load_and_save_byte_for_byte() {
    for f in ["tests/data/e001_200.fkw", "tests/data/heap54_300.fkw"] {
        let bytes = std::fs::read(f).unwrap();
        let w = save::load(f).unwrap();
        println!("e15 c1 {} {} bytes", f, bytes.len());
        assert!(bytes == save::to_bytes(&w), "{} differs after load and save", f);
    }
}

fn still_check(name: &str, want: &[(u64, i64, i64)]) {
    let mut w = l8_build(name).unwrap();
    let mut step = 0;
    for (n, least, most) in want {
        while step < *n {
            w.run(1, 1);
            step += 1;
            assert_eq!(total_hb(&w), 64_000_000_000, "{} step {}", name, step);
        }
        println!("e15 {} step {} least {} most {}", name, n, least_most(&w).0, least_most(&w).1);
        assert_eq!(least_most(&w), (*least, *most), "{} step {}", name, n);
    }
}

#[test]
fn e15_check2_still() {
    still_check(
        "still",
        &[(10, 848_250_385, 8_160_734_181), (100, 3_996_597_230, 4_003_402_770), (1000, 3_999_999_984, 4_000_000_016)],
    );
}

#[test]
fn e15_check3_still_one() {
    still_check(
        "still_one",
        &[(10, 848_250_385, 8_160_734_181), (100, 3_996_597_230, 4_003_402_770), (1000, 3_999_999_984, 4_000_000_016)],
    );
}

#[test]
fn e15_check4_still_two() {
    still_check("still_two", &[(10, 2_052_320_478, 14_854_170_802), (1000, 7_999_999_987, 8_000_000_013)]);
}

#[test]
fn e15_check5_column_open() {
    let mut w = l8_build("column_open").unwrap();
    let mut got = Vec::new();
    for n in [1u64, 10, 100, 1000, 3000] {
        w.run(n - w.step, 1);
        got.push(w.gone);
    }
    println!("e15 c5 gone {:?}", got);
    assert_eq!(got, vec![1_000_000_000, 6_324_241_248, 21_039_223_296, 53_253_829_280, 63_478_938_656]);
}

#[test]
fn e15_check6_sun() {
    let mut w = l8_build("sun").unwrap();
    let mut got = Vec::new();
    for n in [100u64, 1000, 4000] {
        w.run(n - 1 - w.step, 1);
        let g1 = w.gone;
        w.run(1, 1);
        got.push(w.gone - g1);
    }
    println!("e15 c6 leaving in steps 100, 1000, 4000: {:?}", got);
    assert_eq!(got, vec![2_052_252_816, 12_412_060_208, 15_961_691_696]);
}

#[test]
fn e15_check7_walled() {
    let w = run("walled", 2000, 1);
    let below: i64 = (16..24).map(|j| (0..32).map(|i| w.cells[j * 32 + i]).sum::<i64>()).sum();
    let rows: Vec<i64> = (0..3).map(|j| w.hb[j * 4..(j + 1) * 4].iter().sum()).collect();
    println!("e15 c7 below the wall {} heat by row of blocks {:?}", below, rows);
    assert_eq!(below, 0);
    let (lo, hi) = (*rows.iter().min().unwrap(), *rows.iter().max().unwrap());
    assert!((hi - lo) * 1000 <= hi, "rows differ by more than 1 in 1,000");
}

#[test]
fn e15_check8_dead() {
    for (name, rate, a1, a2) in [
        ("dead_warm", 510, 61_338_054_065i64, 37_456_296_887i64),
        ("dead_cold", 127, 88_592_412_164, 78_468_041_075),
    ] {
        let mut w = l8_build(name).unwrap();
        w.run(1, 1);
        assert_eq!(w.chem[0].kd, rate, "{} rate", name);
        w.run(999, 1);
        let g1 = w.chem[0].built[0];
        w.run(1000, 1);
        let g2 = w.chem[0].built[0];
        println!("e15 c8 {} rate {} built A {} {}", name, rate, g1, g2);
        assert_eq!((g1, g2), (a1, a2), "{}", name);
    }
}

#[test]
fn e15_check9_rust() {
    for (name, a, b) in [("rust_warm", 997_271_800i64, 779_193_607i64), ("rust_cold", 999_886_325, 988_758_663)] {
        let mut w = l8_build(name).unwrap();
        w.run(1, 1);
        let g1 = w.cells[w.params.width as usize * w.params.height as usize];
        w.run(99, 1);
        let g2 = w.cells[w.params.width as usize * w.params.height as usize];
        println!("e15 c9 {} reduced A {} {}", name, g1, g2);
        assert_eq!((g1, g2), (a, b), "{}", name);
    }
}

#[test]
fn e15_check10_alive() {
    for (name, a, b) in [
        ("alive_plain", 105_113_194_766i64, 117_690_464_065i64),
        ("alive", 102_248_695_157, 102_984_998_947),
        ("alive_warm", 77_251_123_243, 63_345_001_929),
        ("alive_cold", 106_649_320_962, 123_226_029_421),
    ] {
        let mut w = l8_build(name).unwrap();
        w.run(1000, 1);
        let g1 = w.chem[0].built[0];
        w.run(1000, 1);
        let g2 = w.chem[0].built[0];
        println!("e15 c10 {} built A {} {}", name, g1, g2);
        assert_eq!((g1, g2), (a, b), "{}", name);
    }
}

#[test]
fn e15_check11_accounts() {
    for name in L8_NAMES {
        let mut w = l8_build(name).unwrap();
        let el: Vec<i128> = (0..3).map(|k| element(&w, k)).collect();
        let redox = oxidant(&w) - reduced(&w);
        let en = energy(&w) - w.light as i128;
        let cn = (w.params.width * w.params.height) as usize;
        for step in 1..=300 {
            w.run(1, 1);
            assert_eq!(w.entered - w.left, w.light, "{} step {}: light not accounted for", name, step);
            for k in 0..3 {
                assert_eq!(element(&w, k as u32), el[k], "{} element {} step {}", name, k, step);
            }
            assert_eq!(oxidant(&w) - reduced(&w), redox, "{} oxidant step {}", name, step);
            assert_eq!(energy(&w) - w.light as i128, en, "{} energy step {}", name, step);
            assert!(w.cells.iter().all(|c| *c >= 0), "{} step {} negative water", name, step);
            assert!(w.hb.iter().all(|c| *c >= 0), "{} step {} negative block", name, step);
            assert!(w.pools.iter().all(|c| *c >= 0), "{} step {} negative pool", name, step);
            assert!(w.chem.iter().all(|c| c.e >= 0 && c.built.iter().all(|b| *b >= 0)), "{} step {}", name, step);
            assert!(w.cells[7 * cn..8 * cn].iter().all(|c| *c == 0), "{} step {}: a cell holds heat", name, step);
        }
        println!("e15 c11 {} accounts kept, nothing negative, no heat in cells, for 300 steps", name);
    }
}

#[test]
fn e15_check12_threads_and_save() {
    for name in L8_NAMES {
        let mut first: Option<Vec<u8>> = None;
        for t in [1usize, 6, 12] {
            let w = run(name, 60, t);
            let b = save::to_bytes(&w);
            match &first {
                None => first = Some(b),
                Some(f) => assert!(*f == b, "{} differs on {} threads", name, t),
            }
        }
        let mut w = l8_build(name).unwrap();
        w.run(40, 1);
        let p1 = tmp(&format!("{}-a.fkw", name));
        let p2 = tmp(&format!("{}-b.fkw", name));
        save::save(&w, &p1).unwrap();
        let mut back = save::load(&p1).unwrap();
        save::save(&back, &p2).unwrap();
        assert!(std::fs::read(&p1).unwrap() == std::fs::read(&p2).unwrap(), "{} differs after load and save", name);
        w.run(20, 6);
        back.run(20, 1);
        assert!(save::to_bytes(&w) == save::to_bytes(&back), "{}: loaded world diverges", name);
        assert!(save::to_bytes(&w) == save::to_bytes(&run(name, 60, 12)), "{}: differs from the unbroken run", name);
        let _ = std::fs::remove_file(&p1);
        let _ = std::fs::remove_file(&p2);
        println!("e15 c12 {} same bytes on 1, 6 and 12 threads and after save, load, run on", name);
    }
    let _ = std::fs::remove_dir("target/e015-tmp");
}
