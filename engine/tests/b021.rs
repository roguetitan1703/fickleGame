// Build B021: `fe change --adh F,B` and three more columns (adh_f, adh_b, bonds) in `fe units`.
// Tests 1 to 7 of docs/plan/builds/B021-adhesion-among-the-levels-that-can-be-changed.md.
use fickle_engine::cases::{change, new_world, units_table, Levels, NewWorld};
use fickle_engine::divide::Event;
use fickle_engine::record::{accounts, LIVING};
use fickle_engine::save::to_bytes;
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

fn adh(a: [i64; 2]) -> Levels {
    Levels { adh: Some(a), ..Levels::default() }
}

/// Test 1: only the adhesion of the pieces asked for changes.
#[test]
fn b21_test1_only_what_is_asked_changes() {
    let before = base();
    let lv = living(&before);
    assert!(lv.len() >= 12);
    let mut w = before.clone();
    change(&mut w, 8, 3, &adh([1024, 1024])).unwrap();
    let mut want = before.clone();
    let mut n = 0;
    for (c, &i) in lv.iter().enumerate() {
        if c % 8 == 3 {
            want.mk[i].adh = [1024, 1024];
            n += 1;
            assert_eq!(w.mk[i].adh, [1024, 1024]);
        } else {
            assert_eq!(w.mk[i].adh, before.mk[i].adh);
        }
    }
    assert!(n >= 2);
    assert!(to_bytes(&w) == to_bytes(&want));
    assert_eq!(w.step, before.step);
    assert_eq!(w.bonds.len(), before.bonds.len());
    assert_eq!(accounts(&w), accounts(&before));
}

/// Test 2: with the other levels.
#[test]
fn b21_test2_with_other_levels() {
    let before = base();
    let lv = living(&before);
    let mut w = before.clone();
    change(&mut w, 8, 3, &Levels { adh: Some([512, 0]), sw: Some(2048), ..Levels::default() }).unwrap();
    let mut want = before.clone();
    for (c, &i) in lv.iter().enumerate() {
        if c % 8 == 3 {
            want.mk[i].adh = [512, 0];
            want.mk[i].sw = 2048;
        }
    }
    assert!(to_bytes(&w) == to_bytes(&want));
}

/// The world of tests 3, 4 and 7: `--adh 1024,1024` on K = 2, P = 0, run until changed pieces
/// have divided.
struct T3 {
    w: World,
    changed: usize,
    unchanged: usize,
    div_c: usize,
    div_u: usize,
    joined: usize,
    /// daughters of a changed piece not joined at the step after, or of an unchanged piece joined
    wrong_bond: Vec<(u64, u64, bool)>,
    /// daughters whose adhesion is not their parent's (1,024 both, or 0 both)
    wrong_adh: Vec<(u64, u64)>,
    steps: u64,
}

fn run3() -> T3 {
    let mut w = base();
    let lv = living(&w);
    change(&mut w, 2, 0, &adh([1024, 1024])).unwrap();
    let changed: Vec<u64> = lv.iter().enumerate().filter(|(c, _)| c % 2 == 0).map(|(_, &i)| w.pieces[i].n).collect();
    let unchanged: Vec<u64> = lv.iter().enumerate().filter(|(c, _)| c % 2 == 1).map(|(_, &i)| w.pieces[i].n).collect();
    w.log_events = true;
    let mut origin: std::collections::BTreeMap<u64, u64> = std::collections::BTreeMap::new();
    for &n in changed.iter().chain(&unchanged) {
        origin.insert(n, n);
    }
    let (mut div_c, mut div_u, mut joined, mut steps) = (0, 0, 0, 0u64);
    let mut pending: Vec<(u64, u64, bool)> = Vec::new();
    let mut wrong_bond = Vec::new();
    let mut wrong_adh = Vec::new();
    let has_bond = |w: &World, a: u64, b: u64| {
        let ia = w.pieces.iter().position(|p| p.n == a);
        let ib = w.pieces.iter().position(|p| p.n == b);
        match (ia, ib) {
            (Some(x), Some(y)) => w.bonds.iter().any(|bd| (bd.i == x && bd.j == y) || (bd.i == y && bd.j == x)),
            _ => false,
        }
    };
    for _ in 0..6000 {
        w.run(1, 1);
        steps += 1;
        // the divisions of the step before are looked at in this one (the step after)
        for (a, b, is_c) in std::mem::take(&mut pending) {
            let bonded = has_bond(&w, a, b);
            if is_c && bonded {
                joined += 1;
            }
            if is_c != bonded {
                wrong_bond.push((a, b, is_c));
            }
        }
        let ev: Vec<Event> = std::mem::take(&mut w.events);
        for e in ev {
            if let Event::Divide { parent, back, .. } = e {
                let Some(&root) = origin.get(&parent) else { continue };
                origin.insert(back, root);
                let is_c = changed.contains(&root);
                if is_c {
                    div_c += 1;
                } else {
                    div_u += 1;
                }
                let want = if is_c { [1024, 1024] } else { [0, 0] };
                for n in [parent, back] {
                    let i = w.pieces.iter().position(|p| p.n == n).unwrap();
                    if w.mk[i].adh != want {
                        wrong_adh.push((parent, n));
                    }
                }
                pending.push((parent, back, is_c));
            }
        }
        if div_c >= 2 && div_u >= 1 && pending.is_empty() {
            break;
        }
    }
    T3 { w, changed: changed.len(), unchanged: unchanged.len(), div_c, div_u, joined, wrong_bond, wrong_adh, steps }
}

fn t3() -> &'static T3 {
    static T: OnceLock<T3> = OnceLock::new();
    T.get_or_init(run3)
}

/// Test 3: daughters carry it and stay joined.
#[test]
fn b21_test3_daughters_carry_it_and_stay_joined() {
    let t = t3();
    println!(
        "b21 t3: steps {} changed at start {} unchanged {} | divisions of changed {} of unchanged {} | changed daughters joined at the next step {} | wrong bond {:?} | adhesion mismatches {:?} | bonds at end {}",
        t.steps, t.changed, t.unchanged, t.div_c, t.div_u, t.joined, t.wrong_bond, t.wrong_adh, t.w.bonds.len()
    );
    assert!(t.div_c > 0, "no changed piece divided in 6000 steps");
    assert!(t.wrong_adh.is_empty());
    assert!(t.wrong_bond.is_empty(), "daughters of a changed piece not joined, or of an unchanged piece joined: a finding about L3 and L10");
}

/// Test 4: no bond has an unchanged piece (adhesion 0 on both halves) at either end.
#[test]
fn b21_test4_changed_and_unchanged_do_not_bond() {
    let t = t3();
    let w = &t.w;
    let mut bad = 0;
    for b in &w.bonds {
        for k in [b.i, b.j] {
            if w.mk[k].adh == [0, 0] {
                bad += 1;
            }
        }
    }
    println!("b21 t4: {} bonds at the end, bond ends with no adhesion {}", w.bonds.len(), bad);
    assert_eq!(bad, 0);
}

/// Test 5: the step runs, the accounts hold, 1 and 6 threads give the same bytes.
#[test]
fn b21_test5_step_runs_and_accounts_hold() {
    let mut w = base();
    change(&mut w, 8, 3, &adh([1024, 1024])).unwrap();
    let a0 = accounts(&w);
    let mut a = w.clone();
    a.run(2000, 1);
    let mut b = w.clone();
    b.run(2000, 6);
    assert!(to_bytes(&a) == to_bytes(&b));
    assert_eq!(accounts(&a), a0);
}

/// Test 6: the error.
#[test]
fn b21_test6_errors() {
    let before = base();
    for a in [[1025, 0], [0, 1025], [-1, 0], [0, -1]] {
        let mut w = before.clone();
        let e = change(&mut w, 8, 3, &adh(a));
        assert!(e.is_err());
        println!("b21 t6: {:?}: {}", a, e.unwrap_err());
        assert!(to_bytes(&w) == to_bytes(&before));
    }
    let dir = "D:/Work/Delpat/builds/tmp/b021";
    std::fs::create_dir_all(dir).unwrap();
    let (a, b) = (format!("{}/t6-in.fkw", dir), format!("{}/t6-out.fkw", dir));
    let _ = std::fs::remove_file(&b);
    fickle_engine::save::save(&before, &a).unwrap();
    let st = std::process::Command::new(env!("CARGO_BIN_EXE_fe"))
        .args(["change", "--in", &a, "--out", &b, "--every", "8", "--phase", "3", "--adh", "2000,0"])
        .output()
        .unwrap();
    assert!(!st.status.success());
    assert!(!std::path::Path::new(&b).exists());
    let _ = std::fs::remove_file(&a);
}

/// Test 7: `fe units`: the three new columns.
#[test]
fn b21_test7_units_columns() {
    let t = t3();
    let w = &t.w;
    let tab = units_table(w);
    let h: Vec<&str> = tab.lines().next().unwrap().split('\t').collect();
    assert_eq!(h.len(), 21);
    assert_eq!(h[16..19], ["adh_f", "adh_b", "bonds"]);
    let rows: Vec<Vec<&str>> = tab.lines().skip(1).filter(|l| !l.starts_with("pieces")).map(|l| l.split('\t').collect()).collect();
    assert_eq!(rows.len(), w.pieces.len());
    let count = |k: usize| w.bonds.iter().filter(|b| b.i == k || b.j == k).count();
    let (mut cb, mut cn, mut un) = (None, None, None);
    for k in 0..w.pieces.len() {
        assert_eq!(rows[k].len(), 21);
        assert_eq!(rows[k][16], w.mk[k].adh[0].to_string());
        assert_eq!(rows[k][17], w.mk[k].adh[1].to_string());
        assert_eq!(rows[k][18], count(k).to_string());
        if w.mk[k].adh != [0, 0] {
            if count(k) > 0 {
                cb = Some(k)
            } else {
                cn = Some(k)
            }
        } else {
            un = Some(k)
        }
    }
    println!(
        "b21 t7: changed with bond {:?}, changed without {:?}, unchanged {:?}",
        cb.map(|k| rows[k][16..].to_vec()),
        cn.map(|k| rows[k][16..].to_vec()),
        un.map(|k| rows[k][16..].to_vec())
    );
    assert!(cb.is_some() && un.is_some(), "a case is missing");
    let z = fickle_engine::cases::l7_build("dead_small").unwrap();
    let f: Vec<String> = units_table(&z).lines().nth(1).unwrap().split('\t').map(|s| s.to_string()).collect();
    assert_eq!(f.len(), 21);
    assert_eq!(f[16..18], ["0", "0"]);
}
