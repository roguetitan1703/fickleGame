// Build B016: the constants kt, kd and kl as values of the world, and `new_world` (the command
// `fe new-world`). Tests 1 to 5 of docs/plan/builds/B016-constants-and-a-world-of-units.md.
use fickle_engine::cases::{apply_case_options, l10_build, l9_build, new_world, CaseOpts, NewWorld};
use fickle_engine::hash::fingerprint;
use fickle_engine::pieces::CELL;
use fickle_engine::save::{self, to_bytes};
use fickle_engine::world::World;

fn tmp(name: &str) -> String {
    std::fs::create_dir_all("target/b016-tmp").unwrap();
    format!("target/b016-tmp/{}", name)
}

fn has(bytes: &[u8], magic: &[u8; 4]) -> bool {
    bytes.windows(4).any(|w| w == magic)
}

/// Test 1: with the trial values no new section is saved, and `growing` of law L10 gives, after
/// 3,000 steps (one division), the bytes it gave before this build (fingerprint taken from the
/// build before: `fe case growing --law 10 --steps 3000 --record DIR --every 1000`, then `fe hash`).
#[test]
fn b16_test1_trial_values_change_nothing() {
    let mut w = l10_build("growing").unwrap();
    assert_eq!((w.kt, w.kd, w.kl), (2, 768, 1));
    w.run(3000, 1);
    let b = to_bytes(&w);
    assert!(!has(&b, b"CON1"));
    assert_eq!(w.divided, 1);
    assert_eq!(format!("{:016x}", fingerprint(&w)), "be93cb4a80ccbfe1");
    // a world with a constant that differs saves the section, and loads and saves byte for byte
    let mut w2 = l10_build("growing").unwrap();
    w2.set_constants(6, 2304, 3).unwrap();
    w2.run(10, 1);
    let b2 = to_bytes(&w2);
    assert!(has(&b2, b"CON1"));
    let p = tmp("t1.fkw");
    save::save(&w2, &p).unwrap();
    let w3 = save::load(&p).unwrap();
    assert_eq!((w3.kt, w3.kd, w3.kl), (6, 2304, 3));
    assert_eq!(to_bytes(&w3), b2);
    // one constant alone also makes the section
    for (kt, kd, kl) in [(3, 768, 1), (2, 769, 1), (2, 768, 2)] {
        let mut w4 = l10_build("growing").unwrap();
        w4.set_constants(kt, kd, kl).unwrap();
        let b4 = to_bytes(&w4);
        assert!(has(&b4, b"CON1"));
        save::save(&w4, &p).unwrap();
        assert_eq!(to_bytes(&save::load(&p).unwrap()), b4);
    }
}

/// Test 2: the case `thirds` with `kt` 6, `kd` 2,304, `kl` 3, light of 12,000,000,000 and
/// 3,000,000,000 of each oxidised form in every cell, against the lead's program
/// (`L9.py` with `L9.KT = 6`, `L7.KD = 2304`, `L7.KLN = 3`).
#[test]
fn b16_test2_thirds_with_other_constants() {
    let mut w = l9_build("thirds").unwrap();
    let o = CaseOpts { kt: Some(6), kd: Some(2304), kl: Some(3), light: Some(12_000_000_000), dissolved: Some(3_000_000_000) };
    apply_case_options(&mut w, &o).unwrap();
    let mut at = 0;
    for (steps, want) in [
        (1u64, [99926853179i64, 99926853179, 99926853180, 5417014056]),
        (30, [99805517106, 99805517101, 99805517100, 48526861927]),
        (600, [113023020517, 113023020511, 113023020517, 639022789644]),
    ] {
        w.run(steps - at, 1);
        at = steps;
        let c = &w.chem[0];
        assert_eq!([c.built[0], c.built[1], c.built[2], c.e], want, "after {} steps", steps);
        println!("after {} steps built {:?} usable energy {}", steps, c.built, c.e);
    }
    assert_eq!(w.pieces[0].r, 139_320);
    println!("radius {}", w.pieces[0].r);
}

/// Test 3: out-of-range values are refused, and nothing is changed by a refusal.
#[test]
fn b16_test3_out_of_range_refused() {
    let mut w = l10_build("growing").unwrap();
    for (kt, kd, kl) in [(0, 768, 1), (1025, 768, 1), (2, 0, 1), (2, 8193, 1), (2, 768, 0), (2, 768, 65), (-1, 768, 1)] {
        assert!(w.set_constants(kt, kd, kl).is_err(), "{} {} {}", kt, kd, kl);
        assert_eq!((w.kt, w.kd, w.kl), (2, 768, 1));
    }
    for (kt, kd, kl) in [(1, 1, 1), (1024, 8192, 64)] {
        w.set_constants(kt, kd, kl).unwrap();
    }
    let o = CaseOpts { kt: Some(0), ..Default::default() };
    assert!(apply_case_options(&mut l9_build("thirds").unwrap(), &o).is_err());
    // a saved file with a constant out of range is refused on loading
    let mut w = l10_build("growing").unwrap();
    w.set_constants(6, 2304, 3).unwrap();
    let mut b = to_bytes(&w);
    let at = b.windows(4).position(|x| x == b"CON1").unwrap() + 4;
    b[at..at + 8].copy_from_slice(&0i64.to_le_bytes());
    let p = tmp("t3.fkw");
    std::fs::write(&p, &b).unwrap();
    assert!(save::load(&p).is_err());
    // so is a section that holds only the trial values
    b[at..at + 8].copy_from_slice(&2i64.to_le_bytes());
    b[at + 8..at + 16].copy_from_slice(&768i64.to_le_bytes());
    b[at + 16..at + 24].copy_from_slice(&1i64.to_le_bytes());
    std::fs::write(&p, &b).unwrap();
    assert!(save::load(&p).is_err());
    // and new_world refuses
    let mut np = small(16, 1);
    np.kd = 9000;
    assert!(new_world(&np).is_err());
}

fn small(units: u64, seed: u64) -> NewWorld {
    NewWorld {
        width: 504,
        depth: 504,
        dissolved: 1_000_000_000,
        light: 4_000_000_000,
        kt: 2,
        kd: 768,
        kl: 1,
        ks: 16,
        t0: 64_000_000_000,
        tds: 34,
        flow: [252, 256, 16, 17, 4],
        units,
        seed,
        divide_at: 315_000_000_000,
        share: 512,
        rows: [32, 224],
        scatter: false,
        axis: fickle_engine::cases::Way::Up,
        turn: false,
    }
}

/// Test 4: the same seed gives the same file, another seed a different one, and no two units
/// lie within four radii.
#[test]
fn b16_test4_new_world_by_seed() {
    let a = to_bytes(&new_world(&small(16, 1)).unwrap());
    let b = to_bytes(&new_world(&small(16, 1)).unwrap());
    let c = to_bytes(&new_world(&small(16, 2)).unwrap());
    assert_eq!(a, b);
    assert_ne!(a, c);
    for seed in [1u64, 2, 3, 77] {
        let w = new_world(&small(16, seed)).unwrap();
        assert_eq!(w.pieces.len(), 16);
        let wp = w.wp();
        for i in 0..16 {
            let p = &w.pieces[i];
            assert!(p.y >= 32 * CELL && p.y < 224 * CELL && p.x >= 0 && p.x < wp);
            assert_eq!(p.n, i as u64);
            for j in 0..i {
                let q = &w.pieces[j];
                let dx = (p.x - q.x).abs().min(wp - (p.x - q.x).abs());
                let dy = p.y - q.y;
                let lim = 4 * p.r;
                assert!(dx * dx + dy * dy >= lim * lim, "units {} and {} of seed {} too near", j, i, seed);
            }
        }
    }
    // no units: a world without pieces
    assert!(new_world(&small(0, 1)).unwrap().pieces.is_empty());
}

/// Test 5: 504 by 504 cells with 16 units, 500 steps on 1 and on 6 threads, and saved at 250
/// steps, loaded and run on: the same saved bytes. The units divide at a little over their start,
/// so that division is in the run.
#[test]
fn b16_test5_threads_and_resume() {
    let mut np = small(16, 1);
    np.divide_at = 300_300_000_000;
    let start = new_world(&np).unwrap();
    let mut a: World = start.clone();
    a.run(500, 1);
    let mut b = start.clone();
    b.run(500, 6);
    let mut c = start.clone();
    c.run(250, 6);
    let p = tmp("t5.fkw");
    save::save(&c, &p).unwrap();
    let mut d = save::load(&p).unwrap();
    d.run(250, 1);
    let (ba, bb, bd) = (to_bytes(&a), to_bytes(&b), to_bytes(&d));
    println!("divided {} pieces {} fingerprint {:016x}", a.divided, a.pieces.len(), fingerprint(&a));
    assert!(a.divided > 0, "no division in the run: the test would not reach it");
    assert!(ba == bb, "1 and 6 threads differ");
    assert!(ba == bd, "resumed run differs");
}
