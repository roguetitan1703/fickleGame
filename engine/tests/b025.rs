// Build B025: `fe change` by place (--cols) and the drive to reduce (--red).
// Tests 1 to 5 of docs/plan/builds/B025-change-by-place-and-the-drive-to-reduce.md.
use fickle_engine::cases::{change, change_in, new_world, units_table, Levels, NewWorld};
use fickle_engine::pieces::CELL;
use fickle_engine::record::LIVING;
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

/// The world of the tests (the one of b020.rs): 16 units after 3,000 steps (made once).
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

const DIR: &str = "D:/Work/Delpat/builds/tmp/b025";

fn syn() -> Levels {
    Levels { syn: Some([64, 64, 256]), ..Levels::default() }
}

/// Test 1: with neither new option, `--every 8 --phase 0 --syn` gives what the earlier build gave.
#[test]
fn b25_test1_nothing_changed_by_default() {
    let before = base();
    let lv = living(&before);
    let mut w = before.clone();
    let text = change(&mut w, 8, 0, &syn()).unwrap();
    // the world and text the earlier rule gives, worked out from the world itself
    let mut want = before.clone();
    let mut lines = String::new();
    let mut n = 0;
    for (c, &i) in lv.iter().enumerate() {
        if c % 8 == 0 {
            want.chem[i].syn = [64, 64, 256];
            let p = &before.pieces[i];
            lines.push_str(&format!("{}\t{}\t{}\t{}\n", p.n, before.mk[i].born, p.y / CELL, p.x / CELL));
            n += 1;
        }
    }
    lines.push_str(&format!("changed {} of {} living\n", n, lv.len()));
    assert_eq!(text, lines);
    assert!(to_bytes(&w) == to_bytes(&want));
    let mut w2 = before.clone();
    let t2 = change_in(&mut w2, 8, 0, &syn(), None).unwrap();
    assert_eq!(t2, text);
    assert!(to_bytes(&w2) == to_bytes(&w));
    println!("b25 t1: fingerprint {:016x}", fickle_engine::hash::fingerprint(&w));
}

/// Test 2: `--red` sets the three drives of the listed pieces and nothing else.
#[test]
fn b25_test2_red() {
    let before = base();
    let lv = living(&before);
    let mut w = before.clone();
    let l = Levels { red: Some([140, 141, 142]), ..Levels::default() };
    let text = change(&mut w, 2, 1, &l).unwrap();
    let mut want = before.clone();
    let mut n = 0;
    for (c, &i) in lv.iter().enumerate() {
        if c % 2 == 1 {
            want.chem[i].red = [140, 141, 142];
            assert_eq!(w.chem[i].red, [140, 141, 142]);
            n += 1;
        } else {
            assert_eq!(w.chem[i].red, before.chem[i].red);
        }
    }
    assert!(n >= 2);
    assert!(to_bytes(&w) == to_bytes(&want), "something besides the drives of the listed pieces changed");
    assert_eq!(text.lines().last().unwrap(), format!("changed {} of {} living", n, lv.len()));
    // the text of `fe units`: 24 columns, the first 21 as before, the last three the drives
    let (t0, t1) = (units_table(&before), units_table(&w));
    let h: Vec<&str> = t1.lines().next().unwrap().split('\t').collect();
    assert_eq!(h.len(), 24);
    assert_eq!(h[21..], ["red_a", "red_b", "red_c"]);
    assert_eq!(h[..21], t0.lines().next().unwrap().split('\t').collect::<Vec<_>>()[..21]);
    let r0: Vec<Vec<&str>> = t0.lines().skip(1).filter(|l| !l.starts_with("pieces")).map(|l| l.split('\t').collect()).collect();
    let r1: Vec<Vec<&str>> = t1.lines().skip(1).filter(|l| !l.starts_with("pieces")).map(|l| l.split('\t').collect()).collect();
    assert_eq!(r0.len(), w.pieces.len());
    assert_eq!(r1.len(), w.pieces.len());
    assert_eq!(t0.lines().last(), t1.lines().last());
    for i in 0..w.pieces.len() {
        assert_eq!(r1[i].len(), 24);
        assert_eq!(r1[i][..21], r0[i][..21]);
        let listed_piece = lv.iter().position(|&j| j == i).map_or(false, |c| c % 2 == 1);
        let exp: Vec<String> = if listed_piece {
            vec!["140".into(), "141".into(), "142".into()]
        } else {
            before.chem[i].red.iter().map(|v| v.to_string()).collect()
        };
        assert_eq!(r1[i][21..], exp[..]);
    }
}

fn in_cols(w: &World, i: usize, cols: &[(i64, i64)]) -> bool {
    let c = w.pieces[i].x / CELL;
    cols.iter().any(|&(l, h)| c >= l && c <= h)
}

fn listed(w: &World, every: usize, phase: usize, cols: &[(i64, i64)]) -> Vec<usize> {
    living(w)
        .into_iter()
        .filter(|&i| in_cols(w, i, cols))
        .enumerate()
        .filter(|(c, _)| c % every == phase)
        .map(|(_, i)| i)
        .collect()
}

/// Test 3: `--cols` with one range and with two.
#[test]
fn b25_test3_cols() {
    let before = base();
    let lv = living(&before);
    for cols in [vec![(0i64, 63i64)], vec![(0, 30), (70, 127)]] {
        for (every, phase) in [(1usize, 0usize), (2, 1), (3, 0)] {
            let mut w = before.clone();
            let l = Levels { red: Some([10, 20, 30]), ..Levels::default() };
            let text = change_in(&mut w, every as i64, phase as i64, &l, Some(&cols)).unwrap();
            let want = listed(&before, every, phase, &cols);
            let incols = lv.iter().filter(|&&i| in_cols(&before, i, &cols)).count();
            assert!(incols > 0, "no piece in the columns");
            let mut exp = before.clone();
            let mut lines = String::new();
            for &i in &want {
                exp.chem[i].red = [10, 20, 30];
                let p = &before.pieces[i];
                lines.push_str(&format!("{}\t{}\t{}\t{}\n", p.n, before.mk[i].born, p.y / CELL, p.x / CELL));
            }
            lines.push_str(&format!(
                "changed {} of {} living in the columns given ({} living in all)\n",
                want.len(),
                incols,
                lv.len()
            ));
            assert_eq!(text, lines);
            assert!(to_bytes(&w) == to_bytes(&exp));
            println!("b25 t3: {:?} every {} phase {}: {}", cols, every, phase, text.lines().last().unwrap());
        }
    }
}

/// Test 4: `--red`, `--syn` and `--cols` together.
#[test]
fn b25_test4_together() {
    let before = base();
    let cols = vec![(0i64, 40i64), (80, 100)];
    let mut w = before.clone();
    let l = Levels { red: Some([140, 141, 142]), syn: Some([7, 8, 9]), ..Levels::default() };
    change_in(&mut w, 2, 0, &l, Some(&cols)).unwrap();
    let want = listed(&before, 2, 0, &cols);
    assert!(!want.is_empty());
    let mut exp = before.clone();
    for &i in &want {
        exp.chem[i].red = [140, 141, 142];
        exp.chem[i].syn = [7, 8, 9];
    }
    assert!(to_bytes(&w) == to_bytes(&exp));
}

/// Test 5: refusals write no file (through the program).
#[test]
fn b25_test5_refusals() {
    let before = base();
    std::fs::create_dir_all(DIR).unwrap();
    let a = format!("{}/t5-in.fkw", DIR);
    fickle_engine::save::save(&before, &a).unwrap();
    let cases: Vec<(&str, Vec<&str>)> = vec![
        ("red1025", vec!["--red", "1,2,1025"]),
        ("red2", vec!["--red", "1,2"]),
        ("cols3", vec!["--cols", "1,2,3"]),
        ("colslh", vec!["--cols", "9,3"]),
        ("colsw", vec!["--cols", "0,128"]),
    ];
    for (name, extra) in cases {
        let b = format!("{}/t5-out-{}.fkw", DIR, name);
        let _ = std::fs::remove_file(&b);
        let mut args = vec!["change", "--in", &a, "--out", &b, "--every", "2", "--phase", "0"];
        args.extend(extra.iter());
        let o = std::process::Command::new(env!("CARGO_BIN_EXE_fe")).args(&args).output().unwrap();
        assert!(!o.status.success(), "{} was not refused", name);
        assert!(!std::path::Path::new(&b).exists(), "{} wrote a file", name);
        println!("b25 t5 {}: {}", name, String::from_utf8_lossy(&o.stderr).trim());
    }
    // and a good call does write
    let b = format!("{}/t5-ok.fkw", DIR);
    let o = std::process::Command::new(env!("CARGO_BIN_EXE_fe"))
        .args(["change", "--in", &a, "--out", &b, "--every", "2", "--phase", "0", "--red", "1,2,3", "--cols", "0,127"])
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let w = load(&b).unwrap();
    assert_eq!(w.chem[living(&w)[0]].red, [1, 2, 3]);
    let _ = std::fs::remove_file(&a);
    let _ = std::fs::remove_file(&b);
}
