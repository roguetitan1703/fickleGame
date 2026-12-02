// E012: light (law L6). Pass lines as in docs/experiments/E012-light.md. Check 1 is the other
// test files plus the first test here; check 18 is the lead's (against docs/spec/worked/L6.py).
use fickle_engine::cases::{l6_build, L6_NAMES};
use fickle_engine::save;
use fickle_engine::world::{World, LIGHT, SCATTER};

fn run(name: &str, steps: u64, threads: usize) -> World {
    let mut w = l6_build(name).unwrap();
    w.run(steps, threads);
    assert_eq!(w.step, steps);
    w
}

fn us(w: &World) -> Vec<i64> {
    w.lit.iter().map(|l| l.u()).collect()
}

fn heat_cell(w: &World, x: usize, y: usize) -> i64 {
    let cn = (w.params.width * w.params.height) as usize;
    w.cells[7 * cn + y * w.params.width as usize + x]
}

/// The mean over a row of the heat in the cells, as `L6.py` reports it.
fn heat_row(w: &World, y: usize) -> i64 {
    let wd = w.params.width as usize;
    (0..wd).map(|x| heat_cell(w, x, y)).sum::<i64>() / wd as i64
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
    std::fs::create_dir_all("target/e012-tmp").unwrap();
    format!("target/e012-tmp/{}", name)
}

#[test]
fn e12_check1_old_files_load_and_save_byte_for_byte() {
    for f in ["tests/data/e001_200.fkw", "tests/data/heap54_300.fkw"] {
        let bytes = std::fs::read(f).unwrap();
        let w = save::load(f).unwrap();
        println!("e12 c1 {} {} bytes", f, bytes.len());
        assert!(bytes == save::to_bytes(&w), "{} differs after load and save", f);
    }
}

#[test]
fn e12_check2_no_pieces() {
    let w = run("empty", 1, 1);
    let got = [heat_cell(&w, 0, 0), heat_cell(&w, 0, 31), heat_cell(&w, 0, 62), heat_cell(&w, 0, 63)];
    println!("e12 c2 rows 0, 31, 62, 63: {:?}", got);
    assert_eq!(got, [35_156_250, 15_139_128, 7_429_518, 916_784_822]);
}

#[test]
fn e12_check3_slope() {
    let w = run("empty_slant", 1, 1);
    let a = [heat_row(&w, 0), heat_row(&w, 31), heat_row(&w, 62)];
    let w = run("empty_half", 1, 1);
    let b = [heat_row(&w, 0), heat_row(&w, 31), heat_row(&w, 62)];
    println!("e12 c3 slant {:?} half {:?}", a, b);
    assert_eq!(a, [49_713_134, 15_537_594, 6_599_639]);
    assert_eq!(b, [39_310_454, 15_414_766, 7_181_326]);
}

#[test]
fn e12_check4_one_piece() {
    for (name, front) in [("one", 459_819_526i64), ("one_down", 409_902_712), ("one_side", 434_861_119)] {
        let w = run(name, 1, 1);
        println!("e12 c4 {} captured {} front {}", name, w.lit[0].u(), w.lit[0].lf);
        assert_eq!(w.lit[0].u(), 869_722_238, "{}", name);
        assert_eq!(w.lit[0].lf, front, "{}", name);
    }
}

#[test]
fn e12_check5_slant_and_opaque() {
    let w = run("one_slant", 1, 1);
    println!("e12 c5 slant captured {} front {}", w.lit[0].u(), w.lit[0].lf);
    assert_eq!(w.lit[0].u(), 1_144_709_056);
    assert_eq!(w.lit[0].lf, 600_420_044);
    let w = run("one_dark", 1, 1);
    println!("e12 c5 dark captured {} heat {} entered {}", w.lit[0].u(), w.total(7), w.entered);
    assert_eq!(w.lit[0].u(), 0);
    assert_eq!(w.total(7), 32_000_000_000);
    assert_eq!(w.entered, 32_000_000_000);
}

#[test]
fn e12_check6_stack() {
    for (name, want) in [("stack", 664_731_456i64), ("stack_aside", 791_838_744), ("stack_dark", 279_897_858)] {
        let w = run(name, 1, 1);
        println!("e12 c6 {} lower captures {}", name, w.lit[1].u());
        assert_eq!(w.lit[1].u(), want, "{}", name);
    }
}

#[test]
fn e12_check7_flat() {
    let w = run("flat", 1, 1);
    println!("e12 c7 {:?}", us(&w));
    assert!(us(&w).iter().all(|u| *u == 891_023_872));
}

fn shares(w: &World) -> (i64, i64) {
    let s: Vec<i64> = w.lit.iter().map(|l| l.lf * 1000 / l.u()).collect();
    (*s.iter().min().unwrap(), *s.iter().max().unwrap())
}

#[test]
fn e12_check8_ring() {
    let w = run("ring", 1, 1);
    let u = us(&w);
    println!("e12 c8 in all {} least {} most {} front shares {:?}", u.iter().sum::<i64>(), u.iter().min().unwrap(), u.iter().max().unwrap(), shares(&w));
    assert_eq!(u.iter().sum::<i64>(), 9_481_481_122);
    assert_eq!(*u.iter().min().unwrap(), 623_861_685);
    assert_eq!(*u.iter().max().unwrap(), 933_454_164);
    assert_eq!(shares(&w), (463, 537));
}

#[test]
fn e12_check9_mixed() {
    let ring = run("ring", 1, 1);
    let mixed = run("mixed", 1, 1);
    println!("e12 c9 front shares mixed {:?} ring {:?}", shares(&mixed), shares(&ring));
    assert_eq!(us(&mixed), us(&ring));
    assert_eq!(shares(&mixed), (467, 532));
}

#[test]
fn e12_check10_dense_ring() {
    let w = run("ring_dense", 1, 1);
    let u = us(&w);
    println!("e12 c10 least {} most {} left {}", u.iter().min().unwrap(), u.iter().max().unwrap(), w.left);
    assert_eq!(*u.iter().min().unwrap(), 530_514_447);
    assert_eq!(*u.iter().max().unwrap(), 3_611_430_526);
    assert_eq!(w.left, 778_813_396);
}

#[test]
fn e12_check11_bed() {
    for (name, cap, left) in [("bed", 1_008_871_180i64, 1_657_347_258i64), ("bed_bare", 933_454_164, 0), ("bed_once", 933_454_164, 0)] {
        let w = run(name, 1, 1);
        println!("e12 c11 {} captured {} left {}", name, w.lit[0].u(), w.left);
        assert_eq!(w.lit[0].u(), cap, "{}", name);
        assert_eq!(w.left, left, "{}", name);
    }
}

#[test]
fn e12_check12_beside() {
    let w = run("beside", 1, 1);
    println!("e12 c12 beside captured {} facing the grain {}", w.lit[4].u(), w.lit[4].lf);
    assert_eq!(w.lit[4].u(), 462_872_182);
    assert_eq!(w.lit[4].lf, 231_797_390);
    let w = run("beside_bare", 1, 1);
    println!("e12 c12 bare captured {}", w.lit[4].u());
    assert_eq!(w.lit[4].u(), 402_308_336);
}

#[test]
fn e12_check13_day() {
    let mut w = l6_build("day").unwrap();
    let mut got = Vec::new();
    for n in 0..48 {
        w.run(1, 1);
        if n % 4 == 0 {
            got.push(w.lit[0].u());
        }
    }
    println!("e12 c13 {:?}", got);
    assert_eq!(
        got,
        vec![0, 0, 0, 286_177_257, 674_621_042, 869_722_238, 869_722_238, 674_187_390, 286_177_257, 0, 0, 0]
    );
}

#[test]
fn e12_check14_grow() {
    let mut w = l6_build("grow").unwrap();
    w.run(30, 1);
    println!("e12 c14 income {} built {:?} at 30", w.chem[0].income, w.chem[0].built);
    assert_eq!(w.chem[0].income, 1_866_908_339);
    assert_eq!(w.chem[0].built, [100_479_976_858; 3]);
    w.run(970, 1);
    println!("e12 c14 income {} built {:?} at 1000", w.chem[0].income, w.chem[0].built);
    assert_eq!(w.chem[0].income, 1_866_908_339);
    assert_eq!(w.chem[0].built, [124_800_725_122; 3]);
}

#[test]
fn e12_check15_accounts() {
    for name in L6_NAMES {
        let mut w = l6_build(name).unwrap();
        let el: Vec<i128> = (0..3).map(|k| element(&w, k)).collect();
        let redox = oxidant(&w) - reduced(&w);
        let en = energy(&w) - w.light as i128;
        for step in 1..=60 {
            w.run(1, 1);
            assert_eq!(w.entered - w.left, w.light, "{} step {}: what entered is not heat plus usable energy plus what left", name, step);
            for k in 0..3 {
                assert_eq!(element(&w, k as u32), el[k], "{} element {} step {}", name, k, step);
            }
            assert_eq!(oxidant(&w) - reduced(&w), redox, "{} oxidant step {}", name, step);
            assert_eq!(energy(&w) - w.light as i128, en, "{} energy step {}", name, step);
            assert!(w.cells.iter().all(|c| *c >= 0), "{} step {} negative water", name, step);
            assert!(w.pools.iter().all(|c| *c >= 0), "{} step {} negative pool", name, step);
            assert!(w.chem.iter().all(|c| c.e >= 0 && c.built.iter().all(|b| *b >= 0)), "{} step {}", name, step);
        }
        println!("e12 c15 {} entered {} left {} kept for 60 steps", name, w.entered, w.left);
    }
}

#[test]
fn e12_check16_threads_and_save() {
    for name in L6_NAMES {
        let mut first: Option<Vec<u8>> = None;
        for t in [1usize, 6, 12] {
            let w = run(name, 30, t);
            let b = save::to_bytes(&w);
            match &first {
                None => first = Some(b),
                Some(f) => assert!(*f == b, "{} differs on {} threads", name, t),
            }
        }
        let mut w = l6_build(name).unwrap();
        w.run(10, 1);
        let p1 = tmp(&format!("{}-a.fkw", name));
        let p2 = tmp(&format!("{}-b.fkw", name));
        save::save(&w, &p1).unwrap();
        let mut back = save::load(&p1).unwrap();
        save::save(&back, &p2).unwrap();
        assert!(std::fs::read(&p1).unwrap() == std::fs::read(&p2).unwrap(), "{} differs after load and save", name);
        w.run(20, 6);
        back.run(20, 1);
        assert!(save::to_bytes(&w) == save::to_bytes(&back), "{}: loaded world diverges", name);
        assert!(save::to_bytes(&w) == save::to_bytes(&run(name, 30, 12)), "{}: differs from the unbroken run", name);
        let _ = std::fs::remove_file(&p1);
        let _ = std::fs::remove_file(&p2);
        println!("e12 c16 {} same bytes on 1, 6 and 12 threads and after save, load, run on", name);
    }
    let _ = std::fs::remove_dir("target/e012-tmp");
}

#[test]
fn e12_check17_processes_off() {
    let mut a = l6_build("grow").unwrap();
    a.processes &= !LIGHT;
    let mut b = a.clone();
    for l in b.lit.iter_mut() {
        *l = Default::default();
    }
    b.l0 = [0, 0];
    b.kw = [32, 4];
    a.run(100, 1);
    b.run(100, 1);
    println!("e12 c17 grow with light off: heat {} income {} built {:?}", a.total(7), a.chem[0].income, a.chem[0].built);
    assert_eq!(a.total(7), 0);
    assert_eq!(a.chem[0].income, 0);
    assert!(a.cells == b.cells && a.pools == b.pools && a.chem == b.chem && a.pieces == b.pieces, "differs from the world without the new fields");
    let mut w = l6_build("bed").unwrap();
    w.processes &= !SCATTER;
    w.run(1, 1);
    println!("e12 c17 bed with scattered light off: captured {}", w.lit[0].u());
    assert_eq!(w.lit[0].u(), 933_454_164);
}
