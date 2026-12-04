// E024: the last units of a dead piece (law L5 part (b), corrected). Pass lines as in
// docs/experiments/E024-the-last-units-of-a-dead-piece.md.
use fickle_engine::cases::l7_build;
use fickle_engine::world::World;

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

/// `dead_small` with law L10 on (the case itself runs without it).
fn dead_small_l10() -> World {
    let mut w = l7_build("dead_small").unwrap();
    w.enable_makeup().unwrap();
    w.enable_divide().unwrap();
    w.mk[0].on = true;
    w
}

#[test]
fn e24_check3_the_limit() {
    for amount in [1i64, 3, 7, 8, 9, 100] {
        let mut w = l7_build("dead_small").unwrap();
        w.chem[0].built = [amount, 0, 0];
        let el: Vec<i128> = (0..3).map(|k| element(&w, k)).collect();
        let redox = oxidant(&w) - reduced(&w);
        let en = energy(&w) - w.light as i128;
        let mut prev = amount;
        let mut steps = 0u64;
        while w.chem[0].built[0] > 0 && steps < 600_000 {
            w.run(1, 1);
            steps += 1;
            let now = w.chem[0].built[0];
            if prev < 8 {
                assert!(prev - now <= 1, "amount {} step {}: fell from {} to {}", amount, steps, prev, now);
            }
            prev = now;
            assert_eq!(w.entered - w.left, w.light, "amount {} step {}: light", amount, steps);
            for k in 0..3 {
                assert_eq!(element(&w, k as u32), el[k], "amount {} element {} step {}", amount, k, steps);
            }
            assert_eq!(oxidant(&w) - reduced(&w), redox, "amount {} oxidant step {}", amount, steps);
            assert_eq!(energy(&w) - w.light as i128, en, "amount {} energy step {}", amount, steps);
            assert!(w.cells.iter().all(|c| *c >= 0), "amount {} step {} negative water", amount, steps);
            assert!(w.pools.iter().all(|c| *c >= 0), "amount {} step {} negative pool", amount, steps);
            assert!(w.chem.iter().all(|c| c.e >= 0 && c.built.iter().all(|b| *b >= 0)), "amount {} step {}", amount, steps);
        }
        println!("e24 c3 {} units: gone after {} steps", amount, steps);
        assert_eq!(w.chem[0].built[0], 0, "amount {} not gone in 200000 steps", amount);
    }
}

#[test]
fn e24_check2_dead_small_goes_and_is_removed() {
    let mut w = dead_small_l10();
    let el: Vec<i128> = (0..3).map(|k| element(&w, k)).collect();
    let mut first = [0u64; 3];
    let mut at10k = [0i64; 3];
    let mut removed_at = 0u64;
    for step in 1..=30_000u64 {
        w.run(1, 1);
        if w.pieces.is_empty() {
            if removed_at == 0 {
                removed_at = step;
            }
            continue;
        }
        let b = w.chem[0].built;
        for k in 0..3 {
            if b[k] == 0 && first[k] == 0 {
                first[k] = step;
            }
        }
        if step == 10_000 {
            at10k = b;
        }
    }
    println!("e24 c2 built at 10000 {:?} first zero {:?} removed in step {}", at10k, first, removed_at);
    println!("e24 c2 reduced in the water {} {} {}", w.total(1), w.total(3), w.total(5));
    assert_eq!(at10k, [4, 9, 8]);
    assert_eq!(first, [14_462, 17_433, 14_433]);
    assert_eq!(removed_at, 17_434);
    assert_eq!(w.pieces.len(), 0);
    for k in 0..3 {
        assert_eq!(element(&w, k as u32), el[k]);
        assert_eq!(w.total(2 * k as u32 + 1), 100, "reduced form of element {}", k);
    }
}

fn fe(args: &[&str]) {
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_fe")).args(args).output().unwrap();
    assert!(out.status.success(), "fe {:?}: {}", args, String::from_utf8_lossy(&out.stderr));
}

fn files_of(dir: &str) -> Vec<(String, Vec<u8>)> {
    let mut v: Vec<(String, Vec<u8>)> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| {
            let e = e.unwrap();
            (e.file_name().to_string_lossy().to_string(), std::fs::read(e.path()).unwrap())
        })
        .collect();
    v.sort();
    v
}

/// Check 7: E024's world at the rate 4608 (as E022's part 2 makes it), its first 4,000 steps on
/// 1 and on 6 threads: the same saved bytes and the same recorder files.
#[test]
fn e24_check7_repeatable() {
    let base = "target/e024-tmp";
    let _ = std::fs::remove_dir_all(base);
    std::fs::create_dir_all(base).unwrap();
    let start = format!("{}/start.fkw", base);
    fe(&[
        "new-world", "--width", "504", "--depth", "504", "--flow", "252,256,16,17,4", "--tds", "0", "--t0", "64000000000",
        "--ks", "48", "--kt", "6", "--kl", "3", "--light", "12000000000", "--dissolved", "3000000000", "--kd", "4608",
        "--seed", "1", "--units", "16", "--rows", "4,60", "--divide-at", "315000000000", "--out", &start,
    ]);
    for t in ["1", "6"] {
        let (rec, end) = (format!("{}/rec{}", base, t), format!("{}/end{}.fkw", base, t));
        fe(&["run", "--in", &start, "--steps", "4000", "--record", &rec, "--every", "100", "--save-every", "2000", "--threads", t, "--out", &end]);
    }
    assert!(std::fs::read(format!("{}/end1.fkw", base)).unwrap() == std::fs::read(format!("{}/end6.fkw", base)).unwrap(), "saved bytes differ");
    let (a, b) = (files_of(&format!("{}/rec1", base)), files_of(&format!("{}/rec6", base)));
    assert!(!a.is_empty());
    assert!(a == b, "recorder files differ");
    println!("e24 c7 same saved bytes and {} recorder files on 1 and 6 threads", a.len());
    let _ = std::fs::remove_dir_all(base);
}
