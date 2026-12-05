// Build B017: where units are placed (`fe new-world --rows A,B`) and `fe units`.
// Tests 1 to 5 of docs/plan/builds/B017-where-units-are-placed.md.
use fickle_engine::cases::{new_world, units_table, NewWorld};
use fickle_engine::hash::fingerprint;
use fickle_engine::pieces::CELL;
use fickle_engine::save::to_bytes;

fn np(width: u32, depth: u32, units: u64, flow: [i64; 5], rows: [i64; 2]) -> NewWorld {
    NewWorld {
        width,
        depth,
        dissolved: 1_000_000_000,
        light: 4_000_000_000,
        kt: 2,
        kd: 768,
        kl: 1,
        ks: 16,
        t0: 64_000_000_000,
        tds: 34,
        flow,
        units,
        seed: 1,
        divide_at: 315_000_000_000,
        share: 512,
        rows,
        scatter: false,
        axis: fickle_engine::cases::Way::Up,
        turn: false,
    }
}

const FLOW: [i64; 5] = [252, 256, 16, 17, 4];

/// Test 1: the default rows give the world of B016's test 4 (seed 1, 16 units), whose fingerprint
/// was taken before this build: `fe new-world --width 504 --depth 504 --units 16 --seed 1
/// --flow 252,256,16,17,4`, then `fe hash`.
#[test]
fn b17_test1_default_rows_change_nothing() {
    let w = new_world(&np(504, 504, 16, FLOW, [32, 224])).unwrap();
    assert_eq!(format!("{:016x}", fingerprint(&w)), "b98b288c257f95fd");
    let base = std::fs::read("D:/Work/Delpat/builds/tmp/e021/base16.fkw");
    if let Ok(b) = base {
        assert!(b == to_bytes(&w), "bytes differ from the file made before the change");
    }
}

/// Test 2: rows 8 to 40: every centre lies in them, and no two within four radii.
#[test]
fn b17_test2_rows_8_to_40() {
    let w = new_world(&np(504, 504, 16, FLOW, [8, 40])).unwrap();
    let wp = w.wp();
    assert_eq!(w.pieces.len(), 16);
    for i in 0..16 {
        let p = &w.pieces[i];
        assert!(p.y >= 8 * CELL && p.y < 40 * CELL, "unit {} row {}", i, p.y / CELL);
        for j in 0..i {
            let q = &w.pieces[j];
            let dx = (p.x - q.x).abs().min(wp - (p.x - q.x).abs());
            let dy = p.y - q.y;
            let lim = 4 * p.r;
            assert!(dx * dx + dy * dy >= lim * lim, "units {} and {} too near", j, i);
        }
    }
    // test 5: fe units on this world
    let t = units_table(&w);
    let lines: Vec<&str> = t.lines().collect();
    assert_eq!(lines.len(), 18);
    for (i, l) in lines[1..17].iter().enumerate() {
        let f: Vec<&str> = l.split('\t').collect();
        assert_eq!(f.len(), 24); // 9 columns of B017, 7 of B020, 3 of B021, 2 of B022, 3 of B025
        assert_eq!(f[0].parse::<usize>().unwrap(), i);
        assert_eq!(f[1].parse::<i64>().unwrap(), w.pieces[i].y / CELL);
        assert!((8..40).contains(&f[1].parse::<i64>().unwrap()));
    }
    assert_eq!(lines[17], "pieces 16 living 16");
}

/// Test 3: 24 by 24 cells, rows 8 to 16, one unit, no flow: 100 steps on 1 and 6 threads, the
/// same bytes.
#[test]
fn b17_test3_small_closed_world() {
    let mut p = np(24, 24, 1, [0, 0, 0, 0, 0], [8, 16]);
    p.divide_at = 0;
    let start = new_world(&p).unwrap();
    let y = start.pieces[0].y / CELL;
    assert!((8..16).contains(&y));
    let mut a = start.clone();
    a.run(100, 1);
    let mut b = start.clone();
    b.run(100, 6);
    assert!(to_bytes(&a) == to_bytes(&b), "1 and 6 threads differ");
}

/// Test 4: rows out of range are refused.
#[test]
fn b17_test4_refused() {
    assert!(new_world(&np(256, 256, 1, [0, 0, 0, 0, 0], [2, 40])).is_err());
    assert!(new_world(&np(256, 256, 1, [0, 0, 0, 0, 0], [40, 8])).is_err());
    assert!(new_world(&np(256, 256, 1, [0, 0, 0, 0, 0], [8, 254])).is_err());
    assert!(new_world(&np(256, 256, 1, [0, 0, 0, 0, 0], [8, 252])).is_ok());
}
