// Build B022: `fe new-world --axis WAY` and two more columns (ax, ay) in `fe units`.
// Tests 1 to 6 of docs/plan/builds/B022-the-direction-of-the-first-units.md.
use fickle_engine::cases::{new_world, units_table, NewWorld, Way};
use fickle_engine::divide::Event;
use fickle_engine::pieces::{CELL, Q};
use fickle_engine::save::to_bytes;
use fickle_engine::world::World;

/// The division threshold used by all the tests here (the plan's value, 315e9, unless the
/// report says another).
const DIVIDE_AT: i64 = 315_000_000_000;

fn np(seed: u64, axis: Way) -> NewWorld {
    NewWorld {
        width: 128,
        depth: 128,
        dissolved: 3_000_000_000,
        light: 12_000_000_000,
        kt: 6,
        kd: 2304,
        kl: 3,
        ks: 48,
        t0: 64_000_000_000,
        tds: 0,
        flow: [64, 64, 48, 17, 4],
        units: 16,
        seed,
        divide_at: DIVIDE_AT,
        share: 512,
        rows: [4, 60],
        scatter: false,
        axis,
        turn: false,
    }
}

const DIR: &str = "D:/Work/Delpat/builds/tmp/b022";

/// `fe new-world` with the same numbers as `np`, and `extra` after them.
fn fe_new(seed: u64, out: &str, extra: &[&str]) -> std::process::Output {
    std::fs::create_dir_all(DIR).unwrap();
    let seed = seed.to_string();
    let divide_at = DIVIDE_AT.to_string();
    let mut a: Vec<&str> = vec![
        "new-world", "--width", "128", "--depth", "128", "--flow", "64,64,48,17,4", "--tds", "0", "--t0", "64000000000", "--ks", "48",
        "--kt", "6", "--kl", "3", "--light", "12000000000", "--dissolved", "3000000000", "--kd", "2304", "--seed", &seed, "--units",
        "16", "--rows", "4,60", "--divide-at", &divide_at, "--out", out,
    ];
    a.extend_from_slice(extra);
    std::process::Command::new(env!("CARGO_BIN_EXE_fe")).args(a).output().unwrap()
}

const WAYS: [(Way, (i64, i64)); 4] = [(Way::Up, (0, -Q)), (Way::Right, (Q, 0)), (Way::Down, (0, Q)), (Way::Left, (-Q, 0))];

/// Test 1: with no `--axis`, and with `--axis up`, the same file, seeds 1 and 2.
#[test]
fn b22_test1_nothing_changed_by_default() {
    for seed in [1u64, 2] {
        let (a, b) = (format!("{}/t1-{}-none.fkw", DIR, seed), format!("{}/t1-{}-up.fkw", DIR, seed));
        assert!(fe_new(seed, &a, &[]).status.success());
        assert!(fe_new(seed, &b, &["--axis", "up"]).status.success());
        let (fa, fb) = (std::fs::read(&a).unwrap(), std::fs::read(&b).unwrap());
        assert!(fa == fb, "seed {}", seed);
        // and the file is the world the library makes
        assert!(fa == to_bytes(&new_world(&np(seed, Way::Up)).unwrap()));
        let _ = std::fs::remove_file(&a);
        let _ = std::fs::remove_file(&b);
    }
}

fn cols(t: &str) -> Vec<Vec<String>> {
    t.lines().map(|l| l.split('\t').map(|s| s.to_string()).collect()).collect()
}

/// Test 2: each way gives its axis; `mixed` gives them in turn.
#[test]
fn b22_test2_each_way() {
    for (way, (ax, ay)) in WAYS {
        let w = new_world(&np(1, way)).unwrap();
        let rows = cols(&units_table(&w));
        for r in &rows[1..17] {
            assert_eq!(r[19], ax.to_string());
            assert_eq!(r[20], ay.to_string());
        }
    }
    let w = new_world(&np(1, Way::Mixed)).unwrap();
    let rows = cols(&units_table(&w));
    for (n, r) in rows[1..17].iter().enumerate() {
        let (ax, ay) = WAYS[n % 4].1;
        assert_eq!(r[0], n.to_string());
        assert_eq!((r[19].clone(), r[20].clone()), (ax.to_string(), ay.to_string()), "unit {}", n);
    }
}

/// Test 3: the places, and every column but ax and ay, do not depend on the way.
#[test]
fn b22_test3_places_do_not_depend_on_the_way() {
    let strip = |t: &str| -> Vec<String> {
        t.lines()
            .map(|l| {
                if l.starts_with("pieces") {
                    l.to_string()
                } else {
                    let f: Vec<&str> = l.split('\t').collect();
                    f[..19].join("\t")
                }
            })
            .collect()
    };
    let base = strip(&units_table(&new_world(&np(1, Way::Up)).unwrap()));
    for way in [Way::Right, Way::Down, Way::Left, Way::Mixed] {
        assert_eq!(strip(&units_table(&new_world(&np(1, way)).unwrap())), base, "{:?}", way);
    }
}

/// Run the world `steps` steps with events on; for the first division, the back and front
/// daughters in the step after it.
fn first_division(way: Way, steps: u64) -> (World, usize, Option<(u64, u64)>, Option<(i64, i64, i64, i64)>) {
    let mut w = new_world(&np(1, way)).unwrap();
    w.log_events = true;
    let (mut divisions, mut first, mut after) = (0usize, None::<(u64, u64)>, None);
    let mut look: Option<(u64, u64)> = None;
    for _ in 0..steps {
        w.run(1, 1);
        if let Some((par, back)) = look.take() {
            let f = w.pieces.iter().find(|p| p.n == par).unwrap();
            let b = w.pieces.iter().find(|p| p.n == back).unwrap();
            let wp = w.wp();
            let mut dx = (f.x - b.x).rem_euclid(wp);
            if dx > wp / 2 {
                dx -= wp;
            }
            after = Some((dx, f.y - b.y, f.x - b.x, f.y));
        }
        for e in std::mem::take(&mut w.events) {
            if let Event::Divide { parent, back, .. } = e {
                divisions += 1;
                if first.is_none() {
                    first = Some((parent, back));
                    look = Some((parent, back));
                }
            }
        }
    }
    (w, divisions, first, after)
}

/// Test 4: daughters keep the axis and lie along it.
#[test]
fn b22_test4_daughters_keep_the_axis_and_lie_along_it() {
    for (way, ax, ay) in [(Way::Right, Q, 0), (Way::Down, 0, Q)] {
        let (w, divisions, first, after) = first_division(way, 3000);
        println!("b22 t4 {:?}: divisions {}, first {:?}, front minus back (dx shorter way, dy) {:?}", way, divisions, first, after);
        assert!(divisions >= 4, "{:?}: only {} divisions in 3000 steps", way, divisions);
        assert!(w.pieces.len() > 16);
        for p in &w.pieces {
            assert_eq!((p.ax, p.ay), (ax, ay), "piece {}", p.n);
        }
        let (dx, dy, _, _) = after.expect("no division");
        if way == Way::Right {
            assert!(dx > 0, "back daughter not to the left of the front: dx {}", dx);
            assert!(dy.abs() < CELL, "rows differ by {}", dy);
        } else {
            assert!(dy > 0, "back daughter not above the front: dy {}", dy);
            assert!(dx.abs() < CELL, "columns differ by {}", dx);
        }
    }
}

/// Test 5: a wrong value is an error and no file is written.
#[test]
fn b22_test5_wrong_value() {
    let f = format!("{}/t5.fkw", DIR);
    let _ = std::fs::remove_file(&f);
    let o = fe_new(1, &f, &["--axis", "sideways"]);
    assert!(!o.status.success());
    println!("b22 t5: {}", String::from_utf8_lossy(&o.stderr).trim());
    assert!(!std::path::Path::new(&f).exists());
}

/// Test 6: the heading of `fe units`.
#[test]
fn b22_test6_columns() {
    let t = units_table(&new_world(&np(1, Way::Up)).unwrap());
    let h: Vec<&str> = t.lines().next().unwrap().split('\t').collect();
    assert_eq!(h.len(), 24);
    assert_eq!(h[18..21], ["bonds", "ax", "ay"]);
}
