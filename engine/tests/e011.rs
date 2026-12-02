// E011: the chemistry (law L5). Pass lines as in docs/experiments/E011-the-chemistry.md.
// Check 1 is the other test files plus the first test here; check 18 is the lead's (against
// docs/spec/worked/L5.py).
use fickle_engine::cases::{l5_build, l5_dump, L5_NAMES};
use fickle_engine::save;
use fickle_engine::world::{World, CHEMISTRY};

fn run(name: &str, steps: u64, threads: usize) -> World {
    let mut w = l5_build(name).unwrap();
    w.run(steps, threads);
    assert_eq!(w.step, steps);
    w
}

fn cell0(w: &World, s: usize) -> i64 {
    w.cells[s * (w.params.width * w.params.height) as usize]
}

fn heat(w: &World) -> i128 {
    w.total(7)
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
    8 * reduced(w) + b + w.chem.iter().map(|c| c.e as i128).sum::<i128>() + heat(w)
}

fn potential(w: &World) -> i128 {
    w.chem.iter().map(|c| c.e as i128).sum::<i128>() + 4 * reduced(w)
}

fn tmp(name: &str) -> String {
    std::fs::create_dir_all("target/e011-tmp").unwrap();
    format!("target/e011-tmp/{}", name)
}

#[test]
fn e11_check1_old_files_load_and_save_byte_for_byte() {
    for f in ["tests/data/e001_200.fkw", "tests/data/heap54_300.fkw"] {
        let bytes = std::fs::read(f).unwrap();
        let w = save::load(f).unwrap();
        println!("e11 c1 {} {} bytes", f, bytes.len());
        assert!(bytes == save::to_bytes(&w), "{} differs after load and save", f);
    }
}

#[test]
fn e11_check2_rust() {
    let mut w = l5_build("rust").unwrap();
    let mut got = Vec::new();
    for n in [1u64, 100, 1000, 10000] {
        w.run(n - w.step, 1);
        got.push(cell0(&w, 1));
    }
    println!("e11 c2 reduced A {:?} heat {}", got, cell0(&w, 7));
    assert_eq!(got, vec![999_090_600, 916_571_306, 523_561_514, 99_072_832]);
    assert_eq!(cell0(&w, 7), 7_207_417_344);
}

#[test]
fn e11_check3_persist() {
    let w = run("persist", 10000, 1);
    let got = [cell0(&w, 1), cell0(&w, 3), cell0(&w, 5), cell0(&w, 6), cell0(&w, 7)];
    println!("e11 c3 {:?}", got);
    assert_eq!(got, [275_473_964, 724_591_559, 1_000_000_000, 65_523, 7_999_475_816]);
}

#[test]
fn e11_check4_front() {
    let w = run("front", 2000, 1);
    println!("e11 c4 reduced {} oxidised {} heat {}", w.total(1), w.total(0), heat(&w));
    assert_eq!(w.total(1), 68_514_342_624);
    assert_eq!(w.total(0), 59_485_657_376);
    assert_eq!(heat(&w), 475_885_259_008);
}

#[test]
fn e11_check5_decay() {
    let w = run("decay", 10000, 1);
    let b = &w.chem[0].built;
    println!("e11 c5 built {:?} heat {}", b, heat(&w));
    assert_eq!(*b, [54_314_976_317, 54_314_976_369, 54_314_976_331]);
    assert_eq!(heat(&w), 137_055_070_983);
    assert_eq!(heat(&w), 300_000_000_000 - b.iter().sum::<i64>() as i128, "heat is the built matter lost");
}

#[test]
fn e11_check6_decay_small() {
    let w = run("decay_small", 10000, 1);
    let pool = [w.pool(0, 1), w.pool(0, 3), w.pool(0, 5)];
    println!("e11 c6 built {:?} pool {:?}", w.chem[0].built, pool);
    assert_eq!(w.chem[0].built, [52, 61, 55]);
    assert_eq!(pool, [48, 39, 45]);
}

#[test]
fn e11_check7_light_fed() {
    let w = run("light_fed", 5000, 1);
    println!("e11 c7 built {:?} oxidant {} cut {}", w.chem[0].built, w.total(6), w.scaled);
    assert_eq!(w.chem[0].built, [271_327_104_791; 3]);
    assert_eq!(w.total(6), 512_179_016_596);
    assert_eq!(w.scaled, 1448);
}

#[test]
fn e11_check8_light_starved() {
    let w = run("light_starved", 5000, 1);
    println!("e11 c8 built {:?} heat {}", w.chem[0].built, heat(&w));
    assert_eq!(w.chem[0].built, [100_000_000_000; 3]);
    for s in [1u32, 3, 5, 6] {
        assert_eq!(w.total(s) + pool_sum(&w, s), 0, "species {}", s);
    }
    assert_eq!(heat(&w), 0);
}

#[test]
fn e11_check9_dark_fed() {
    let w = run("dark_fed", 5000, 1);
    println!("e11 c9 built {:?} oxidant {}", w.chem[0].built, w.total(6));
    assert_eq!(w.chem[0].built[0], 100_000_000_000);
    assert_eq!(w.chem[0].built[1], 146_611_415_920);
    assert_eq!(w.chem[0].built[2], 146_611_415_920);
    assert_eq!(w.total(6), 45_390_328);
}

#[test]
fn e11_check10_dark_no_oxidant() {
    let w = run("dark_no_oxidant", 5000, 1);
    println!("e11 c10 built {:?} energy {} heat {}", w.chem[0].built, w.chem[0].e, heat(&w));
    assert_eq!(w.chem[0].built, [100_000_000_000; 3]);
    assert_eq!(w.chem[0].e, 0);
    assert_eq!(heat(&w), 0);
}

#[test]
fn e11_check11_flooded() {
    let w = run("flooded", 1000, 1);
    println!("e11 c11 energy {} heat {} light {}", w.chem[0].e, heat(&w), w.light);
    assert_eq!(w.chem[0].e, 1_200_000_000_000);
    assert_eq!(heat(&w), 98_702_971_720_824);
    assert_eq!(w.light, 100_000_000_000_000);
}

#[test]
fn e11_check12_cycle() {
    let mut w = l5_build("cycle").unwrap();
    let mut prev = potential(&w);
    let (mut e100, mut e3000) = (0, 0);
    for step in 1..=3000u64 {
        w.run(1, 1);
        let p = potential(&w);
        assert!(p <= prev, "step {}: potential rose from {} to {}", step, prev, p);
        prev = p;
        if step == 100 {
            e100 = w.chem[0].e;
        }
    }
    e3000 = e3000.max(w.chem[0].e);
    println!("e11 c12 energy at 100 {} at 3000 {} heat {}", e100, e3000, heat(&w));
    assert_eq!(e100, 38_810_315_672);
    assert_eq!(e3000, 985_868);
    assert_eq!(heat(&w), 97_075_258_468);
}

#[test]
fn e11_check13_sinking() {
    let w = run("sinking", 100, 1);
    let d = l5_dump(&w);
    let line = d.lines().find(|l| l.starts_with("water 7 ")).unwrap().to_string();
    println!("e11 c13 built {:?} {}", w.chem[0].built, line);
    assert_eq!(w.chem[0].built, [67_611_646_504, 67_611_646_504, 67_611_646_510]);
    assert_eq!(line, "water 7 97165060482 13738068515644");
}

#[test]
fn e11_check14_accounts_and_check15_nothing_negative() {
    for name in L5_NAMES {
        let mut w = l5_build(name).unwrap();
        let el: Vec<i128> = (0..3).map(|k| element(&w, k)).collect();
        let redox = oxidant(&w) - reduced(&w);
        let en = energy(&w) - w.light as i128;
        let mut pot = potential(&w);
        let mut light = w.light;
        for step in 1..=300 {
            w.run(1, 1);
            for k in 0..3 {
                assert_eq!(element(&w, k as u32), el[k], "{} element {} step {}", name, k, step);
            }
            assert_eq!(oxidant(&w) - reduced(&w), redox, "{} oxidant step {}", name, step);
            assert_eq!(energy(&w) - w.light as i128, en, "{} energy step {}", name, step);
            if w.light == light {
                assert!(potential(&w) <= pot, "{} step {}: usable energy from nothing", name, step);
            }
            pot = potential(&w);
            light = w.light;
            assert!(w.cells.iter().all(|c| *c >= 0), "{} step {} negative water", name, step);
            assert!(w.pools.iter().all(|c| *c >= 0), "{} step {} negative pool", name, step);
            assert!(w.chem.iter().all(|c| c.e >= 0 && c.built.iter().all(|b| *b >= 0)), "{} step {}", name, step);
        }
        println!("e11 c14 c15 {} accounts kept and nothing negative for 300 steps", name);
    }
}

#[test]
fn e11_check16_threads_and_save() {
    for name in L5_NAMES {
        let mut first: Option<Vec<u8>> = None;
        for t in [1usize, 6, 12] {
            let w = run(name, 60, t);
            let b = save::to_bytes(&w);
            match &first {
                None => first = Some(b),
                Some(f) => assert!(*f == b, "{} differs on {} threads", name, t),
            }
        }
        let mut w = l5_build(name).unwrap();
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
        println!("e11 c16 {} same bytes on 1, 6 and 12 threads and after save, load, run on", name);
    }
    let _ = std::fs::remove_dir("target/e011-tmp");
}

#[test]
fn e11_check17_process_off() {
    for name in ["light_fed", "dark_fed"] {
        let mut a = l5_build(name).unwrap();
        a.processes &= !CHEMISTRY;
        let mut b = a.clone();
        for c in b.chem.iter_mut() {
            *c = Default::default();
        }
        a.run(500, 1);
        b.run(500, 1);
        println!("e11 c17 {} built {:?} energy {}", name, a.chem[0].built, a.chem[0].e);
        let start = l5_build(name).unwrap();
        assert_eq!(a.chem, start.chem, "{}: chemistry off changed a piece", name);
        assert!(a.cells == b.cells, "{}: water differs", name);
        assert!(a.pools == b.pools, "{}: pools differ", name);
    }
}
