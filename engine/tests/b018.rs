// Build B018: the recorder counts the living and the wasted. Tests 1 to 5 of
// docs/plan/builds/B018-the-recorder-counts-the-living.md.
use fickle_engine::cases::{new_world, units_table, NewWorld};
use fickle_engine::observe::report_with;
use fickle_engine::record::{run_recorded, Opts, LIVING};
use fickle_engine::save;
use std::collections::BTreeMap;

fn dir(name: &str) -> String {
    let d = format!("target/b018-tmp/{}", name);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn files(d: &str) -> BTreeMap<String, Vec<u8>> {
    let mut m = BTreeMap::new();
    for e in std::fs::read_dir(d).unwrap() {
        let e = e.unwrap();
        m.insert(e.file_name().to_string_lossy().to_string(), std::fs::read(e.path()).unwrap());
    }
    m
}

fn table(d: &str, f: &str) -> (Vec<String>, Vec<Vec<String>>) {
    let t = std::fs::read_to_string(format!("{}/{}", d, f)).unwrap();
    let mut l = t.lines();
    let h = l.next().unwrap().split('\t').map(|s| s.to_string()).collect();
    (h, l.map(|r| r.split('\t').map(|s| s.to_string()).collect()).collect())
}

fn colv(h: &[String], rows: &[Vec<String>], name: &str) -> Vec<i128> {
    let c = h.iter().position(|n| n == name).unwrap_or_else(|| panic!("no column {}", name));
    rows.iter().map(|r| r[c].parse().unwrap()).collect()
}

/// The world of E022 (scale 3), `units` units of world `width` by `depth`.
fn e22(width: u32, depth: u32, units: u64, flow: [i64; 5], rows: [i64; 2]) -> NewWorld {
    NewWorld {
        width,
        depth,
        dissolved: 3_000_000_000,
        light: 12_000_000_000,
        kt: 6,
        kd: 2304,
        kl: 3,
        ks: 48,
        t0: 64_000_000_000,
        tds: 0,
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

/// The save at `step` in record `d`: `fe units`' last line gives pieces and living.
fn units_counts(d: &str, step: i128) -> (i128, i128) {
    let w = save::load(&format!("{}/save-{:010}.fkw", d, step)).unwrap();
    let t = units_table(&w);
    let last: Vec<&str> = t.lines().last().unwrap().split(' ').collect();
    assert_eq!(last[0], "pieces");
    (last[1].parse().unwrap(), last[3].parse().unwrap())
}

/// Test 4's identity on one record: pieces at the end minus living at the end equals wastes minus
/// regains minus the removals of pieces whose last line before their `remove` was a `waste`; and
/// no piece in the first record of a run starts out not living.
fn identity(d: &str) -> (usize, usize, usize) {
    let (h, rows) = table(d, "totals.tsv");
    let pieces = colv(&h, &rows, "pieces");
    let living = colv(&h, &rows, "living");
    let ev = std::fs::read_to_string(format!("{}/events.tsv", d)).unwrap();
    let mut last: BTreeMap<u64, &str> = BTreeMap::new();
    let (mut wastes, mut regains, mut removed_wasted) = (0usize, 0usize, 0usize);
    for l in ev.lines() {
        let f: Vec<&str> = l.split('\t').collect();
        match f[0] {
            "waste" => {
                wastes += 1;
                last.insert(f[2].parse().unwrap(), "waste");
                assert_eq!(f.len(), 7, "{}", l);
                assert!(f[6].parse::<i64>().unwrap() <= LIVING, "{}", l);
            }
            "regain" => {
                regains += 1;
                last.insert(f[2].parse().unwrap(), "regain");
                assert_eq!(f.len(), 7, "{}", l);
                assert!(f[6].parse::<i64>().unwrap() > LIVING, "{}", l);
            }
            "remove" => {
                if last.get(&f[2].parse().unwrap()) == Some(&"waste") {
                    removed_wasted += 1;
                }
            }
            _ => {}
        }
    }
    let end = pieces.len() - 1;
    assert_eq!(
        pieces[end] - living[end],
        wastes as i128 - regains as i128 - removed_wasted as i128,
        "pieces {} living {} wastes {} regains {} removals of wasted {}",
        pieces[end],
        living[end],
        wastes,
        regains,
        removed_wasted
    );
    (wastes, regains, removed_wasted)
}

/// No piece is made not living: in every save of the record, a piece younger than `every` steps
/// (made since the record before) holds more than `LIVING` of built matter.
fn none_made_dead(d: &str, every: u64) {
    let mut saves: Vec<String> =
        files(d).keys().filter(|n| n.starts_with("save-")).cloned().collect();
    saves.sort();
    for s in saves {
        let w = save::load(&format!("{}/{}", d, s)).unwrap();
        for (i, _p) in w.pieces.iter().enumerate() {
            let age = w.step.saturating_sub(w.mk[i].born);
            if age < every && w.step > 0 {
                let b: i64 = w.chem[i].built.iter().sum();
                assert!(b > LIVING, "{}: piece {} made {} steps ago holds {}", s, w.pieces[i].n, age, b);
            }
        }
    }
}

/// Tests 1, 2, 4 and 5 share one pair of records (the run is long).
#[test]
fn b18_tests_1_2_4_5_big_world() {
    let p = e22(504, 504, 16, FLOW, [4, 60]);
    let start = new_world(&p).unwrap();
    let steps = 3000;
    let mut plain = start.clone();
    plain.run(steps, 1);
    let mut first: Option<BTreeMap<String, Vec<u8>>> = None;
    let mut d1 = String::new();
    for t in [1usize, 6] {
        let mut w = start.clone();
        let d = dir(&format!("t1-{}", t));
        run_recorded(&mut w, steps, t, &d, &Opts { every: 100, save_every: 500, ..Default::default() }).unwrap();
        // test 1: the recorder changes nothing
        assert!(save::to_bytes(&plain) == save::to_bytes(&w), "the recorder changed the saved bytes on {} threads", t);
        let f = files(&d);
        match &first {
            None => {
                first = Some(f);
                d1 = d;
            }
            Some(g) => {
                assert_eq!(g.keys().collect::<Vec<_>>(), f.keys().collect::<Vec<_>>());
                for (k, v) in g {
                    assert!(*v == f[k], "{} differs on {} threads", k, t);
                }
                let _ = std::fs::remove_dir_all(&d);
            }
        }
    }
    // test 2
    let (h, rows) = table(&d1, "totals.tsv");
    assert_eq!(h[h.len() - 2], "living");
    assert_eq!(h[h.len() - 1], "built_living");
    let st = colv(&h, &rows, "step");
    let pc = colv(&h, &rows, "pieces");
    let lv = colv(&h, &rows, "living");
    assert_eq!(st.len() as u64, steps / 100 + 1);
    for i in 0..st.len() {
        assert!(lv[i] <= pc[i], "step {}: living {} pieces {}", st[i], lv[i], pc[i]);
        if st[i] % 500 == 0 {
            let (n, l) = units_counts(&d1, st[i]);
            assert_eq!((n, l), (pc[i], lv[i]), "step {}: record against fe units", st[i]);
        }
    }
    let (hd, rd) = table(&d1, "depth.tsv");
    assert_eq!(hd[hd.len() - 1], "living");
    let dl = colv(&hd, &rd, "living");
    let ds = colv(&hd, &rd, "step");
    for i in 0..st.len() {
        let sum: i128 = (0..rd.len()).filter(|k| ds[*k] == st[i]).map(|k| dl[k]).sum();
        assert_eq!(sum, lv[i], "depth living at step {}", st[i]);
    }
    println!("b18 t2: {} records, living {} to {}, pieces {} to {}", st.len(), lv[0], lv[lv.len() - 1], pc[0], pc[pc.len() - 1]);
    // test 4
    none_made_dead(&d1, 100);
    let (w, r, v) = identity(&d1);
    println!("b18 t4 big world: wastes {} regains {} removals of wasted {}", w, r, v);
    // test 5
    let r = report_with(&d1, None).unwrap();
    for needle in [
        "living first ",
        "built_living first ",
        "living at ten records from first to last: ",
        "quarter 1 steps 0 to 750: divisions ",
        "quarter 2 steps 750 to 1500: ",
        "quarter 3 steps 1500 to 2250: ",
        "quarter 4 steps 2250 to 3000: ",
        "median age at division ",
        "median age at waste ",
        "store of the middle living piece, rows 0 to 15 and rows 16 to 47, at the last save",
    ] {
        assert!(r.contains(needle), "report lacks {:?}\n{}", needle, r);
    }
    assert!(!r.contains("life from"));
    let r = report_with(&d1, Some(2000)).unwrap();
    assert!(r.contains("life from 2000: steps 1000, mean living "), "{}", r);
    assert!(r.contains("mean life = mean living x S / W = "), "{}", r);
    // the old lines: see b018_observe_before.txt, made by the program before this build from a
    // record of the same run (see the test below)
    let old = std::fs::read_to_string("tests/data/b018_observe_before.txt");
    if let Ok(old) = old {
        let new: Vec<&str> = r
            .lines()
            .filter(|l| !l.starts_with("living first ") && !l.starts_with("built_living first "))
            .take_while(|l| !l.starts_with("living at ten records"))
            .collect();
        let old: Vec<&str> = old.lines().collect();
        assert_eq!(new.len(), old.len());
        for (a, b) in new.iter().zip(&old) {
            assert_eq!(a, b);
        }
    }
    let _ = std::fs::remove_dir_all(&d1);
}

/// Test 3 and test 4 on a unit that starves: 24 by 24 cells, one unit, no light, kd 8192.
#[test]
fn b18_test3_a_starving_unit_wastes() {
    let mut p = e22(24, 24, 1, [0, 0, 0, 0, 0], [8, 16]);
    p.divide_at = 0;
    p.light = 0;
    p.kd = 8192;
    let mut w = new_world(&p).unwrap();
    let d = dir("t3");
    run_recorded(&mut w, 60_000, 1, &d, &Opts { every: 100, save_every: 100, ..Default::default() }).unwrap();
    let (h, rows) = table(&d, "totals.tsv");
    let st = colv(&h, &rows, "step");
    let lv = colv(&h, &rows, "living");
    let ev = std::fs::read_to_string(format!("{}/events.tsv", d)).unwrap();
    let wastes: Vec<Vec<&str>> = ev.lines().map(|l| l.split('\t').collect::<Vec<_>>()).filter(|f| f[0] == "waste").collect();
    if wastes.is_empty() {
        let mut s = String::new();
        for k in (0..=6).map(|k| k * 10_000) {
            let w = save::load(&format!("{}/save-{:010}.fkw", d, k)).unwrap();
            let b: i64 = w.chem.iter().map(|c| c.built.iter().sum::<i64>()).sum();
            s.push_str(&format!(" {}:{}", k, b));
        }
        panic!("the unit has not wasted by 60,000 steps; built matter at every 10,000 steps:{}", s);
    }
    assert_eq!(wastes.len(), 1, "waste lines {:?}", wastes);
    let ws: i128 = wastes[0][1].parse().unwrap();
    let wb: i64 = wastes[0][6].parse().unwrap();
    assert!(wb <= LIVING);
    // the first record at which built matter is at or under LIVING
    let mut first_dead = None;
    for s in &st {
        let w = save::load(&format!("{}/save-{:010}.fkw", d, s)).unwrap();
        let b: i64 = w.chem.iter().map(|c| c.built.iter().sum::<i64>()).sum();
        if b <= LIVING {
            first_dead = Some(*s);
            break;
        }
    }
    assert_eq!(first_dead, Some(ws), "waste line at {} first record at or under the line {:?}", ws, first_dead);
    for i in 0..st.len() {
        assert_eq!(lv[i], if st[i] < ws { 1 } else { 0 }, "step {}", st[i]);
    }
    println!("b18 t3: the unit wasted at step {} holding {}", ws, wb);
    // test 4
    none_made_dead(&d, 100);
    let (w, r, v) = identity(&d);
    assert_eq!((w, r), (1, 0));
    println!("b18 t4 small world: wastes {} regains {} removals of wasted {}", w, r, v);
    let _ = std::fs::remove_dir_all(&d);
}

// ---- test 6: numbers are reused (law L10 gives a new piece the lowest free number) ----

use fickle_engine::pieces::{CELL, Q};
use fickle_engine::record::run_recorded_phased;
use fickle_engine::world::World;

/// A piece like piece 0 of `w`, as `fg life-check`'s `add_like` makes it.
fn add_like(w: &mut World, x: i64, y: i64, built: [i64; 3], divide_at: i64, share: i64) {
    use fickle_engine::makeup::ONE as MONE;
    let n = w.add_made(x, y, built, MONE, [MONE; 2], [MONE; 2], 0, 0, -Q).unwrap();
    let k = w.params.species as usize;
    w.chem[n] = w.chem[0];
    w.chem[n].built = built;
    w.mk[n] = w.mk[0];
    w.mk[n].divide_at = divide_at;
    w.mk[n].share = share;
    for s in 0..k {
        w.pools[n * k + s] = w.pools[s];
    }
}

/// The case `mixed` of `fg life-check` (gpu/src/water.rs): twelve pieces of `again`'s make, the
/// even ones empty, the odd ones dividing.
fn mixed(limit: usize, divide_at: i64) -> World {
    let g = 100_000_000_000i64;
    let mut w = fickle_engine::cases::l10_build("again").unwrap();
    w.mk[0].divide_at = divide_at;
    w.pieces[0].x = 2 * CELL;
    w.pieces[0].y = 2 * CELL;
    for i in 1..12usize {
        let (x, y) = ((2 + 4 * (i % 5) as i64) * CELL, (2 + 4 * (i / 5) as i64) * CELL);
        let empty = i % 2 == 0;
        let built = if empty { [0; 3] } else { [g, g / 2 + i as i64 * 1_000_000_000, g / 4] };
        add_like(&mut w, x, y, built, if empty { 0 } else { divide_at }, [256, 512, 768][i % 3]);
    }
    w.max_pieces = limit;
    w
}

fn kill_a(w: &mut World) {
    for i in [2usize, 7] {
        if i < w.chem.len() {
            w.chem[i].built = [0; 3];
        }
    }
}

fn kill_b(w: &mut World) {
    for i in [0usize, 5, 9] {
        if i < w.chem.len() {
            w.chem[i].built = [0; 3];
        }
    }
}

/// The `waste` and `regain` lines that name a number that has a `remove` line in the same stretch
/// of steps (after the record before, up to this record; a line is dated with the step the world was at when it happened, so a stretch is the steps S-every to S-1), and the number of lines of each kind.
fn reused_lines(d: &str, every: u64) -> (usize, usize, usize) {
    let ev = std::fs::read_to_string(format!("{}/events.tsv", d)).unwrap();
    let rows: Vec<Vec<&str>> = ev.lines().map(|l| l.split('\t').collect()).collect();
    let removed: Vec<(u64, u64)> =
        rows.iter().filter(|f| f[0] == "remove").map(|f| (f[1].parse().unwrap(), f[2].parse().unwrap())).collect();
    let (mut bad, mut wastes, mut regains) = (0, 0, 0);
    for f in rows.iter().filter(|f| f[0] == "waste" || f[0] == "regain") {
        if f[0] == "waste" {
            wastes += 1;
        } else {
            regains += 1;
        }
        let (s, n): (u64, u64) = (f[1].parse().unwrap(), f[2].parse().unwrap());
        if removed.iter().any(|&(rs, rn)| rn == n && rs + every >= s && rs < s) {
            bad += 1;
        }
    }
    (bad, wastes, regains)
}

#[test]
fn b18_test6_reused_numbers() {
    let cases: [(&str, u64, Vec<(u64, fn(&mut World))>); 2] =
        [("mixed_free", 300, vec![]), ("late_kill", 60, vec![(3, kill_a as fn(&mut World)), (7, kill_b as fn(&mut World))])];
    let (mut total_bad, mut identity_ok) = (0, true);
    for (name, steps, phases) in cases {
        let mut w = mixed(65536, 100_000_000_000);
        let d = dir(&format!("t6-{}", name));
        run_recorded_phased(&mut w, steps, 1, &d, &Opts { every: 10, ..Default::default() }, &phases).unwrap();
        let (bad, wastes, regains) = reused_lines(&d, 10);
        println!("b18 t6 {}: waste lines {} regain lines {}, of them naming a number removed in the same stretch: {}", name, wastes, regains, bad);
        total_bad += bad;
        identity_ok &= std::panic::catch_unwind(|| identity(&d)).is_ok();
        let _ = std::fs::remove_dir_all(&d);
    }
    assert_eq!(total_bad, 0);
    assert!(identity_ok, "test 4's identity fails on a case");
}
