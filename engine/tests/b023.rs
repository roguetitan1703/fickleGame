// Build B023: the turning of a free piece (law L11, part (c)). Tests 1 to 8 of
// docs/plan/builds/B023-the-turning-of-a-free-piece.md.
use fickle_engine::cases::{l10_build, new_world, NewWorld, Way};
use fickle_engine::divide::Event;
use fickle_engine::pieces::Q;
use fickle_engine::record::accounts;
use fickle_engine::rnd::rnd;
use fickle_engine::save::{load, save, to_bytes};
use fickle_engine::turn::{direction, QUARTER, TAG};
use fickle_engine::world::{World, DIVIDE, TURN};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

const DIR: &str = "D:/Work/Delpat/builds/tmp/b023";

fn np(turn: bool) -> NewWorld {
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
        axis: Way::Up,
        turn,
    }
}

fn fnv(b: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for x in b {
        h ^= *x as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

/// Test 1: the table.
#[test]
fn b23_test1_the_table() {
    assert_eq!(QUARTER.len(), 17);
    let d: Vec<(i64, i64)> = (0..64).map(direction).collect();
    let set: BTreeSet<(i64, i64)> = d.iter().cloned().collect();
    assert_eq!(set.len(), 64);
    assert_eq!((d.iter().map(|v| v.0).sum::<i64>(), d.iter().map(|v| v.1).sum::<i64>()), (0, 0));
    assert_eq!((direction(0), direction(16), direction(32), direction(48)), ((Q, 0), (0, Q), (-Q, 0), (0, -Q)));
    for v in &d {
        assert!((v.0 * v.0 + v.1 * v.1 - Q * Q).abs() <= Q, "{:?}", v);
    }
    assert_eq!(d.iter().filter(|v| v.1 < 0).count(), 31);
    assert_eq!(d.iter().filter(|v| v.1 > 0).count(), 31);
    assert_eq!(d.iter().filter(|v| v.1 == 0).count(), 2);
    assert_eq!(direction(64 + 5), direction(5));
}

/// Test 2: the draws.
#[test]
fn b23_test2_the_draws() {
    let mut cnt = [0u64; 64];
    for step in 1..=100u64 {
        for n in 0..640u64 {
            cnt[(rnd(1, step, n, TAG) & 63) as usize] += 1;
        }
    }
    let (lo, hi) = (*cnt.iter().min().unwrap(), *cnt.iter().max().unwrap());
    println!("b23 t2: least {} greatest {}", lo, hi);
    assert_eq!((lo, hi), (919, 1084));
}

/// Test 3: the lead's worked case, law L10's halves with the turning.
#[test]
fn b23_test3_the_worked_case() {
    let want = [
        (1u64, 58u64, (892783698i64, -596538995i64), [(818352i64, 765104i64), (754512, 807760)]),
        (2, 57, (830013654, -681174602), [(816108, 762078), (756756, 810786)]),
    ];
    for (seed, k, axis, at) in want {
        let mut w = l10_build("halves").unwrap();
        w.params.seed = seed;
        w.processes |= TURN;
        println!("b23 t3: seed {} step at start {}", seed, w.step);
        w.log_events = true;
        w.run(1, 1);
        let div: Vec<&Event> = w.events.iter().filter(|e| matches!(e, Event::Divide { .. })).collect();
        println!("b23 t3: events {:?}", div);
        let mut seen = Vec::new();
        for p in &w.pieces {
            seen.push(((p.x, p.y), p.r, (p.ax, p.ay)));
        }
        println!("b23 t3: seed {} seen {:?}", seed, seen);
        let step = match div[0] {
            Event::Divide { step, parent, .. } => {
                assert_eq!(*parent, 0);
                *step
            }
            _ => unreachable!(),
        };
        println!("b23 t3: the draw at the division's step {} is direction {}", step, rnd(seed, step, 0, TAG) & 63);
        assert_eq!(rnd(seed, step, 0, TAG) & 63, k, "the engine's step at the division is {}", step);
        assert_eq!(w.pieces.len(), 2);
        for (i, p) in w.pieces.iter().enumerate() {
            assert_eq!((p.ax, p.ay), axis);
            assert_eq!((p.x, p.y), at[i]);
            assert_eq!(p.r, 92_681);
        }
    }
}

// The fingerprints (FNV-1a over the bytes) of the file `fe new-world` made, and of the end file
// of 3,000 steps from it, before this build, with no --turn.
const FP_START: u64 = 0x9038903a01ad9376;
const FP_END: u64 = 0xf0ba128d4e2418c0;

fn small(turn: bool) -> World {
    new_world(&np(turn)).unwrap()
}

/// Test 4: nothing changed by default.
#[test]
fn b23_test4_nothing_changed_by_default() {
    let mut w = small(false);
    assert_eq!(w.processes & TURN, 0);
    let b = to_bytes(&w);
    println!("b23 t4: start {:016x} ({} bytes)", fnv(&b), b.len());
    assert_eq!(fnv(&b), FP_START);
    w.run(3000, 1);
    let e = to_bytes(&w);
    println!("b23 t4: end {:016x} ({} bytes)", fnv(&e), e.len());
    assert_eq!(fnv(&e), FP_END);
}

struct Run {
    w: World,
    div: usize,
    /// divisions whose parent had a bond before the step, and whose parent had none
    bonded: usize,
    free: usize,
    wrong: Vec<String>,
}

/// The most law L3 may turn a bonded axis in one step, per component (2^20 of 2^30).
const TURNED: i64 = 1 << 20;

fn run_turn(adhesion: bool, steps: u64) -> Run {
    let mut w = small(true);
    if adhesion {
        for m in w.mk.iter_mut() {
            m.adh = [1024, 1024];
        }
    }
    w.log_events = true;
    let seed = w.params.seed;
    let (mut div, mut bonded, mut free) = (0, 0, 0);
    let mut wrong = Vec::new();
    for _ in 0..steps {
        // the axis and bond state of each piece, by number, before the step
        let mut before: BTreeMap<u64, ((i64, i64), bool)> = BTreeMap::new();
        for (i, p) in w.pieces.iter().enumerate() {
            let has = w.bonds.iter().any(|b| b.i == i || b.j == i);
            before.insert(p.n, ((p.ax, p.ay), has));
        }
        w.run(1, 1);
        let ev: Vec<Event> = std::mem::take(&mut w.events);
        for e in ev {
            if let Event::Divide { step, parent, back, .. } = e {
                div += 1;
                let (ax, has) = before[&parent];
                let want = if has {
                    bonded += 1;
                    ax
                } else {
                    free += 1;
                    direction(rnd(seed, step, parent, TAG))
                };
                for n in [parent, back] {
                    let i = w.pieces.iter().position(|p| p.n == n).unwrap();
                    let got = (w.pieces[i].ax, w.pieces[i].ay);
                    // A bonded piece is turned by law L3 later in the same step, so what is read
                    // after the step is the parent's axis turned a little (never a drawn one: the
                    // directions are 1e8 and more apart); a free piece holds the drawn axis exactly.
                    let near = (got.0 - want.0).abs() <= TURNED && (got.1 - want.1).abs() <= TURNED;
                    if (has && !near) || (!has && got != want) {
                        wrong.push(format!("step {} parent {} piece {} bond {} got {:?} want {:?}", step, parent, n, has, got, want));
                    }
                }
            }
        }
    }
    Run { w, div, bonded, free, wrong }
}

fn r5() -> &'static Run {
    static R: OnceLock<Run> = OnceLock::new();
    R.get_or_init(|| run_turn(false, 3000))
}

/// Test 5: free pieces take the drawn axis; the accounts hold.
#[test]
fn b23_test5_free_pieces_take_the_drawn_axis() {
    let r = r5();
    println!("b23 t5: divisions {} wrong {:?} pieces at end {}", r.div, r.wrong, r.w.pieces.len());
    assert!(r.div >= 4);
    assert!(r.wrong.is_empty());
    assert_eq!(r.free, r.div);
    println!("b23 t5: accounts {:?}", accounts(&r.w));
    assert_eq!(accounts(&small(true)), accounts(&r.w), "an account changed over the run");
}

/// Test 6: a piece with a bond keeps its axis.
#[test]
fn b23_test6_a_piece_with_a_bond_keeps_its_axis() {
    let r = run_turn(true, 3000);
    println!("b23 t6 (3000 steps): divisions {} of parents with a bond {} of parents with none {} wrong {:?}", r.div, r.bonded, r.free, r.wrong);
    if r.bonded == 0 || r.free == 0 {
        let r = run_turn(true, 6000);
        println!("b23 t6 (6000 steps): divisions {} of parents with a bond {} of parents with none {} wrong {:?}", r.div, r.bonded, r.free, r.wrong);
        assert!(r.wrong.is_empty());
        assert!(r.bonded > 0 && r.free > 0);
    } else {
        assert!(r.wrong.is_empty());
    }
}

/// Test 7: repeatable on 1 and 4 threads.
#[test]
fn b23_test7_repeatable() {
    let a = r5();
    assert!(a.w.step == 3000);
    let mut w = small(true);
    w.run(3000, 4);
    assert!(to_bytes(&a.w) == to_bytes(&w));
}

fn fe_args<'a>(divide_at: &'a str, out: &'a str) -> Vec<&'a str> {
    vec![
        "new-world", "--width", "128", "--depth", "128", "--flow", "64,64,48,17,4", "--tds", "0", "--t0", "64000000000", "--ks", "48",
        "--kt", "6", "--kl", "3", "--light", "12000000000", "--dissolved", "3000000000", "--kd", "2304", "--seed", "1", "--units", "16",
        "--rows", "4,60", "--divide-at", divide_at, "--turn", "--out", out,
    ]
}

/// Test 8: the refusals.
#[test]
fn b23_test8_refusals() {
    std::fs::create_dir_all(DIR).unwrap();
    let f = format!("{}/t8.fkw", DIR);
    let mut w = small(true);
    w.processes &= !DIVIDE;
    save(&w, &f).unwrap();
    let e = load(&f).err().expect("a world with TURN and without DIVIDE must not load");
    println!("b23 t8: {}", e);
    let w = small(true);
    save(&w, &f).unwrap();
    assert!(load(&f).unwrap().processes & TURN != 0);
    let _ = std::fs::remove_file(&f);
    // fe new-world --turn without division writes no file
    let g = format!("{}/t8-none.fkw", DIR);
    let _ = std::fs::remove_file(&g);
    let o = std::process::Command::new(env!("CARGO_BIN_EXE_fe")).args(fe_args("0", &g)).output().unwrap();
    println!("b23 t8: fe said {}", String::from_utf8_lossy(&o.stderr));
    assert!(!o.status.success());
    assert!(!std::path::Path::new(&g).exists());
    // the same line with division writes the world the library makes, with TURN on
    let h = format!("{}/t8-turn.fkw", DIR);
    let o = std::process::Command::new(env!("CARGO_BIN_EXE_fe")).args(fe_args("315000000000", &h)).output().unwrap();
    assert!(o.status.success());
    assert!(std::fs::read(&h).unwrap() == to_bytes(&small(true)));
    let _ = std::fs::remove_file(&h);
}
