// E018: division, the daughters' first moves (law L10 with movement on). Pass lines as in
// docs/experiments/E018-the-daughters-first-moves.md, checks 2 to 5. Check 1 is the other test
// files. Nothing in the engine is changed for this test.
use fickle_engine::cases::l10_build;
use fickle_engine::pieces::isqrt;
use fickle_engine::save;
use fickle_engine::world::{World, MOVE};

/// `halves` or `quarter` with movement on and the adhesion of every half 0; the first step (the
/// division and the first moves) is run and the drive to divide is then switched off, as in E017's
/// check 7 (the case would otherwise divide again and again).
fn moving(name: &str) -> World {
    let mut w = l10_build(name).unwrap();
    w.mk[0].adh = [0, 0];
    w.processes |= MOVE;
    w.run(1, 1);
    for m in w.mk.iter_mut() {
        m.divide_at = 0;
    }
    w
}

fn gap_and_line(w: &World) -> (i64, i64, i64) {
    let (a, b) = (&w.pieces[0], &w.pieces[1]);
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let d = isqrt((dx * dx + dy * dy) as u64) as i64;
    (d - a.r - b.r, d, dx)
}

/// Which daughters' last move (the move of the step just run) sits exactly at the limit of an
/// eighth of the radius, in either direction.
fn at_limit(w: &World) -> Vec<usize> {
    w.pieces
        .iter()
        .enumerate()
        .filter(|(_, p)| p.ux.abs() == p.r / 8 || p.uy.abs() == p.r / 8)
        .map(|(i, _)| i)
        .collect()
}

/// For steps 1 to 60: the moves cut short in each step, and which daughters were at the limit.
fn run60(name: &str, threads: usize) -> (World, Vec<(u64, u64, Vec<usize>)>, i64) {
    let mut w = l10_build(name).unwrap();
    w.mk[0].adh = [0, 0];
    w.processes |= MOVE;
    let mut rows = Vec::new();
    let mut gap1 = 0;
    for step in 1..=60u64 {
        let before = w.cut_short;
        w.run(1, threads);
        if step == 1 {
            for m in w.mk.iter_mut() {
                m.divide_at = 0;
            }
            gap1 = gap_and_line(&w).0;
        }
        let cut = w.cut_short - before;
        if cut != 0 {
            rows.push((step, cut, at_limit(&w)));
        }
    }
    (w, rows, gap1)
}

#[test]
fn e18_check2_halves() {
    let (w, rows, gap1) = run60("halves", 1);
    println!("e18 c2 halves: moves cut short per step {:?}, gap after step 1 {}, total {}", rows, gap1, w.cut_short);
    assert_eq!(w.pieces.len(), 2);
    assert_eq!(w.cut_short, 2, "exactly 2 moves are cut short");
    assert_eq!(rows.len(), 1, "cut moves only in one step");
    assert_eq!(rows[0].0, 1, "both in step 1");
    assert_eq!(rows[0].1, 2);
    assert_eq!(rows[0].2, vec![0, 1], "one for each daughter");
}

#[test]
fn e18_check3_quarter() {
    let (w, rows, gap1) = run60("quarter", 1);
    println!("e18 c3 quarter: moves cut short per step {:?}, gap after step 1 {}, total {}", rows, gap1, w.cut_short);
    assert_eq!(w.pieces.len(), 2);
    assert_eq!(w.cut_short, 3, "exactly 3 moves are cut short");
    let steps: Vec<u64> = rows.iter().map(|r| r.0).collect();
    assert_eq!(steps, vec![1, 2, 3], "in steps 1, 2 and 3, one in each");
    for r in &rows {
        assert_eq!(r.1, 1);
        assert_eq!(r.2, vec![0], "step {}: the front daughter's, and not the back daughter's", r.0);
    }
}

#[test]
fn e18_check4_quarter_parts_cleanly() {
    let (w, _rows, gap1) = run60("quarter", 1);
    let (gap, d, dx) = gap_and_line(&w);
    println!("e18 c4 quarter: gap after step 1 {}, after 60 steps {}, bonds {} formed {}, distance {} across {}", gap1, gap, w.bonds.len(), w.formed, d, dx);
    assert_eq!(gap1, -78_960, "the gap after step 1");
    assert!(gap > -1024, "at 60 steps the gap is {}", gap);
    assert_eq!((w.bonds.len(), w.formed), (0, 0), "the daughters are bonded");
    assert!(dx.abs() * 1000 <= d, "the line between the centres is not along the axis: {} across {}", dx, d);
}

#[test]
fn e18_check5_threads() {
    for name in ["halves", "quarter"] {
        let mut first: Option<(Vec<u8>, Vec<(u64, u64, Vec<usize>)>)> = None;
        for t in [1usize, 6, 12] {
            let (w, rows, _) = run60(name, t);
            let b = save::to_bytes(&w);
            match &first {
                None => first = Some((b, rows)),
                Some((fb, fr)) => {
                    assert!(*fb == b, "{} differs on {} threads", name, t);
                    assert_eq!(*fr, rows, "{}: the moves cut short differ on {} threads", name, t);
                }
            }
        }
        println!("e18 c5 {} same bytes and same cut moves on 1, 6 and 12 threads", name);
    }
    // the helper that starts a run as E017 does is used by no check above; keep it compiled
    let _ = moving("halves");
}
