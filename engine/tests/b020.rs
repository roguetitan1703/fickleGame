// Build B020: `fe change` (the levels of some living units in a saved world) and seven more
// columns in `fe units`. Tests 1 to 7 of docs/plan/builds/B020-change-the-levels-of-one-unit-in-eight.md.
use fickle_engine::cases::{change, l7_build, new_world, units_table, Levels, NewWorld};
use fickle_engine::divide::Event;
use fickle_engine::record::{accounts, LIVING};
use fickle_engine::save::{load, to_bytes};
use fickle_engine::world::World;
use std::sync::OnceLock;

fn np() -> NewWorld {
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
        seed: 1,
        divide_at: 315_000_000_000,
        share: 512,
        rows: [4, 60],
        scatter: false,
        axis: fickle_engine::cases::Way::Up,
        turn: false,
    }
}

/// The world of the tests, 16 units after 3,000 steps (made once).
fn base() -> World {
    static B: OnceLock<World> = OnceLock::new();
    B.get_or_init(|| {
        let mut w = new_world(&np()).unwrap();
        w.run(3000, 1);
        w
    })
    .clone()
}

fn living(w: &World) -> Vec<usize> {
    (0..w.pieces.len()).filter(|&i| w.chem[i].built.iter().sum::<i64>() > LIVING).collect()
}

const ALL: Levels = Levels { sw: Some(2048), perm: Some([64, 64]), syn: Some([64, 64, 256]), adh: None, red: None };

/// Test 1: only the pieces asked for change, and only `sw`.
#[test]
fn b20_test1_only_what_is_asked_changes() {
    let before = base();
    let lv = living(&before);
    println!("b20 t1: {} pieces, {} living, step {}", before.pieces.len(), lv.len(), before.step);
    assert!(lv.len() >= 12, "fewer than 12 living pieces");
    let mut w = before.clone();
    let text = change(&mut w, 8, 3, &Levels { sw: Some(2048), ..Levels::default() }).unwrap();
    let mut want = before.clone();
    let mut expect_lines = Vec::new();
    for (c, &i) in lv.iter().enumerate() {
        if c % 8 == 3 {
            want.mk[i].sw = 2048;
            let p = &before.pieces[i];
            expect_lines.push(format!("{}\t{}\t{}\t{}", p.n, before.mk[i].born, p.y / 1024, p.x / 1024));
        }
    }
    assert!(expect_lines.len() >= 2);
    let _ = &expect_lines;
    for (c, &i) in lv.iter().enumerate() {
        assert_eq!(w.mk[i].sw, if c % 8 == 3 { 2048 } else { before.mk[i].sw }, "piece count {}", c);
    }
    assert!(to_bytes(&w) == to_bytes(&want), "something besides sw of counts 3 and 11 changed");
    assert_eq!(w.step, before.step);
    assert_eq!(accounts(&w), accounts(&before));
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), expect_lines.len() + 1);
    for (l, e) in lines.iter().zip(&expect_lines) {
        let f: Vec<&str> = l.split('\t').collect();
        assert_eq!(f.len(), 4);
        assert_eq!(f[0], e.split('\t').next().unwrap());
        assert_eq!(f[1], e.split('\t').nth(1).unwrap());
    }
    assert_eq!(*lines.last().unwrap(), format!("changed {} of {} living", expect_lines.len(), lv.len()));
    println!("b20 t1: {}", lines.last().unwrap());
}

/// Test 2: with no level given nothing changes (in memory, and through the program on a file).
#[test]
fn b20_test2_no_level_no_change() {
    let before = base();
    let mut w = before.clone();
    let text = change(&mut w, 8, 3, &Levels::default()).unwrap();
    assert!(to_bytes(&w) == to_bytes(&before));
    assert!(text.lines().last().unwrap().starts_with("changed "));
    // through the program
    let dir = "D:/Work/Delpat/builds/tmp/b020";
    std::fs::create_dir_all(dir).unwrap();
    let (a, b) = (format!("{}/t2-in.fkw", dir), format!("{}/t2-out.fkw", dir));
    fickle_engine::save::save(&before, &a).unwrap();
    let st = std::process::Command::new(env!("CARGO_BIN_EXE_fe"))
        .args(["change", "--in", &a, "--out", &b, "--every", "8", "--phase", "3"])
        .output()
        .unwrap();
    assert!(st.status.success(), "{}", String::from_utf8_lossy(&st.stderr));
    assert!(std::fs::read(&a).unwrap() == std::fs::read(&b).unwrap(), "file bytes differ");
    let _ = std::fs::remove_file(&a);
    let _ = std::fs::remove_file(&b);
}

/// Test 3: each level alone, and the three together, on the changed pieces only.
#[test]
fn b20_test3_each_level() {
    let before = base();
    let lv = living(&before);
    let cases = [
        Levels { perm: Some([64, 64]), ..Levels::default() },
        Levels { syn: Some([64, 64, 256]), ..Levels::default() },
        Levels { sw: Some(2048), ..Levels::default() },
        ALL,
    ];
    for l in cases {
        let mut w = before.clone();
        change(&mut w, 8, 3, &l).unwrap();
        let mut want = before.clone();
        for (c, &i) in lv.iter().enumerate() {
            if c % 8 == 3 {
                if let Some(v) = l.sw {
                    want.mk[i].sw = v;
                }
                if let Some(v) = l.perm {
                    want.mk[i].perm = v;
                }
                if let Some(v) = l.syn {
                    want.chem[i].syn = v;
                }
                if let Some(v) = l.perm {
                    assert_eq!(w.mk[i].perm, v);
                }
                if let Some(v) = l.syn {
                    assert_eq!(w.chem[i].syn, v);
                }
            }
        }
        assert!(to_bytes(&w) == to_bytes(&want), "{:?}", l);
        assert_eq!(accounts(&w), accounts(&before));
    }
}

/// Test 4: daughters carry the levels of their parent.
#[test]
fn b20_test4_daughters_carry_the_levels() {
    let mut w = base();
    let lv = living(&w);
    let old: Vec<(u64, i64, [i64; 2], [i64; 3])> =
        lv.iter().map(|&i| (w.pieces[i].n, w.mk[i].sw, w.mk[i].perm, w.chem[i].syn)).collect();
    change(&mut w, 2, 0, &ALL).unwrap();
    let changed: Vec<u64> = lv.iter().enumerate().filter(|(c, _)| c % 2 == 0).map(|(_, &i)| w.pieces[i].n).collect();
    let unchanged: Vec<u64> = lv.iter().enumerate().filter(|(c, _)| c % 2 == 1).map(|(_, &i)| w.pieces[i].n).collect();
    w.log_events = true;
    // parent number -> original levels (for descendants too)
    let mut origin: std::collections::BTreeMap<u64, u64> = std::collections::BTreeMap::new();
    for &n in changed.iter().chain(&unchanged) {
        origin.insert(n, n);
    }
    let (mut div_c, mut div_u) = (0usize, 0usize);
    let mut seen_c = std::collections::BTreeSet::new();
    let mut seen_u = std::collections::BTreeSet::new();
    let mut bad = Vec::new();
    for _ in 0..6000 {
        w.run(1, 1);
        let ev: Vec<Event> = std::mem::take(&mut w.events);
        for e in ev {
            if let Event::Divide { parent, back, .. } = e {
                let Some(&root) = origin.get(&parent) else { continue };
                origin.insert(back, root);
                let is_c = changed.contains(&root);
                let first = if is_c { seen_c.insert(parent) } else { seen_u.insert(parent) };
                let _ = first;
                if is_c {
                    div_c += 1;
                } else {
                    div_u += 1;
                }
                // both daughters now (the step's end): parent and back
                for n in [parent, back] {
                    let i = w.pieces.iter().position(|p| p.n == n).unwrap();
                    let got = (w.mk[i].sw, w.mk[i].perm, w.chem[i].syn);
                    let want = if is_c {
                        (2048, [64, 64], [64, 64, 256])
                    } else {
                        let o = old.iter().find(|o| o.0 == root).unwrap();
                        (o.1, o.2, o.3)
                    };
                    // syn may move by law L10 only if the law says so; report differences
                    if got != want {
                        bad.push((is_c, parent, n, got, want));
                    }
                }
            }
        }
        if div_c >= 2 && div_u >= 1 {
            break;
        }
    }
    println!("b20 t4: changed pieces that divided {} divisions, unchanged {} divisions, mismatches {}", div_c, div_u, bad.len());
    for b in bad.iter().take(10) {
        println!("b20 t4 mismatch: {:?}", b);
    }
    assert!(div_c > 0, "no changed piece divided in 6000 steps");
    assert!(bad.is_empty(), "a level is not carried to a daughter");
}

/// Test 5: the step runs, the accounts hold, 1 and 6 threads give the same bytes.
#[test]
fn b20_test5_step_runs_and_accounts_hold() {
    let mut w = base();
    change(&mut w, 8, 3, &ALL).unwrap();
    let a0 = accounts(&w);
    let mut a = w.clone();
    a.run(2000, 1);
    let mut b = w.clone();
    b.run(2000, 6);
    assert!(to_bytes(&a) == to_bytes(&b), "1 and 6 threads differ");
    assert_eq!(accounts(&a)[..4], a0[..4]);
    assert_eq!(accounts(&a), a0);
}

/// Test 6: the errors, each with no change.
#[test]
fn b20_test6_errors() {
    let before = base();
    let sw = |v: i64| Levels { sw: Some(v), ..Levels::default() };
    let perm = |v: [i64; 2]| Levels { perm: Some(v), ..Levels::default() };
    let syn = |v: [i64; 3]| Levels { syn: Some(v), ..Levels::default() };
    let tries: Vec<(i64, i64, Levels)> = vec![
        (0, 0, sw(2048)),
        (-1, 0, sw(2048)),
        (8, 8, sw(2048)),
        (8, -1, sw(2048)),
        (8, 3, sw(0)),
        (8, 3, sw(4097)),
        (8, 3, perm([1025, 64])),
        (8, 3, perm([64, -1])),
        (8, 3, syn([64, 64, 1025])),
        (8, 3, syn([-1, 64, 64])),
    ];
    for (k, p, l) in tries {
        let mut w = before.clone();
        let e = change(&mut w, k, p, &l);
        assert!(e.is_err(), "K {} P {} {:?}", k, p, l);
        println!("b20 t6: K {} P {} {:?}: {}", k, p, l, e.unwrap_err());
        assert!(to_bytes(&w) == to_bytes(&before));
    }
    // a world without law L9
    let mut w = l7_build("dead_small").unwrap();
    assert_eq!(w.processes & fickle_engine::world::MAKEUP, 0);
    let b = to_bytes(&w);
    let e = change(&mut w, 1, 0, &ALL).unwrap_err();
    println!("b20 t6: no L9: {}", e);
    assert!(to_bytes(&w) == b);
}

/// Test 7: `fe units`: the new columns for a changed and an unchanged piece; the old as before.
#[test]
fn b20_test7_units_columns() {
    let before = base();
    let lv = living(&before);
    let mut w = before.clone();
    change(&mut w, 8, 3, &ALL).unwrap();
    let (t0, t1) = (units_table(&before), units_table(&w));
    let h: Vec<&str> = t1.lines().next().unwrap().split('\t').collect();
    assert_eq!(
        h,
        ["n", "row", "col", "built_a", "built_b", "built_c", "store", "kd", "radius", "made", "sw", "perm_f", "perm_b", "syn_a", "syn_b", "syn_c", "adh_f", "adh_b", "bonds", "ax", "ay", "red_a", "red_b", "red_c"]
    );
    let rows0: Vec<Vec<&str>> = t0.lines().skip(1).map(|l| l.split('\t').collect()).collect();
    let rows1: Vec<Vec<&str>> = t1.lines().skip(1).filter(|l| !l.starts_with("pieces")).map(|l| l.split('\t').collect()).collect();
    assert_eq!(t0.lines().last(), t1.lines().last());
    for (c, &i) in lv.iter().enumerate() {
        let r = &rows1[i];
        assert_eq!(r.len(), 24);
        assert_eq!(r[..9], rows0[i][..9]);
        assert_eq!(r[9].parse::<u64>().unwrap(), w.mk[i].born);
        if c % 8 == 3 {
            assert_eq!(r[10..16], ["2048", "64", "64", "64", "64", "256"]);
        } else {
            assert_eq!(r[10], before.mk[i].sw.to_string());
            assert_eq!(r[11], before.mk[i].perm[0].to_string());
            assert_eq!(r[12], before.mk[i].perm[1].to_string());
            assert_eq!(r[13], before.chem[i].syn[0].to_string());
        }
    }
    println!("b20 t7: changed row {:?}", rows1[lv[3]]);
    println!("b20 t7: unchanged row {:?}", rows1[lv[0]]);
    // a piece without make-up prints 0 in the new columns
    let z = l7_build("dead_small").unwrap();
    let t = units_table(&z);
    let f: Vec<&str> = t.lines().nth(1).unwrap().split('\t').collect();
    assert_eq!(f.len(), 24);
    assert_eq!(f[9..13], ["0", "0", "0", "0"]);
    let _ = load;
}
