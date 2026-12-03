// B014: the recorder and the first viewer. Tests 1 to 7 of docs/plan/builds/B014-recorder-and-viewer.md.
use fickle_engine::cases::{l10_build, l9_build};
use fickle_engine::pieces::{CELL, Q};
use fickle_engine::record::{run_recorded, Opts, BINS, QUANTITIES};
use fickle_engine::save;
use fickle_engine::world::{Params, World};
use std::collections::BTreeMap;

fn dir(name: &str) -> String {
    let d = format!("target/b014-tmp/{}", name);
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

#[test]
fn b14_1_recording_changes_nothing() {
    let mut a = l10_build("growing").unwrap();
    a.run(2000, 1);
    let mut b = l10_build("growing").unwrap();
    let d = dir("t1");
    run_recorded(&mut b, 2000, 1, &d, &Opts { every: 100, ..Default::default() }).unwrap();
    println!("b14 t1 saved bytes {} with and without the recorder", save::to_bytes(&a).len());
    assert!(save::to_bytes(&a) == save::to_bytes(&b), "the recorder changed the saved bytes");
    // and with divisions and removals going on, on several threads
    for t in [1usize, 6] {
        let mut a = l10_build("again").unwrap();
        a.run(40, t);
        let mut b = l10_build("again").unwrap();
        run_recorded(&mut b, 40, t, &d, &Opts { every: 5, ..Default::default() }).unwrap();
        assert!(save::to_bytes(&a) == save::to_bytes(&b), "again on {} threads", t);
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn b14_2_files_same_on_any_threads() {
    let mut first: Option<BTreeMap<String, Vec<u8>>> = None;
    for t in [1usize, 6, 12] {
        let mut w = l10_build("growing").unwrap();
        let d = dir(&format!("t2-{}", t));
        run_recorded(&mut w, 2000, t, &d, &Opts { every: 100, save_every: 500, ..Default::default() }).unwrap();
        let f = files(&d);
        println!("b14 t2 {} threads: {} files, {} bytes", t, f.len(), f.values().map(|v| v.len()).sum::<usize>());
        match &first {
            None => first = Some(f),
            Some(g) => {
                assert_eq!(g.keys().collect::<Vec<_>>(), f.keys().collect::<Vec<_>>());
                for (k, v) in g {
                    assert!(*v == f[k], "{} differs on {} threads", k, t);
                }
            }
        }
        let _ = std::fs::remove_dir_all(&d);
    }
    // a world with divisions, removals and refusals
    let mut first: Option<BTreeMap<String, Vec<u8>>> = None;
    for t in [1usize, 6, 12] {
        let mut w = l10_build("again").unwrap();
        w.max_pieces = 20;
        let d = dir(&format!("t2b-{}", t));
        run_recorded(&mut w, 30, t, &d, &Opts { every: 3, save_every: 6, ..Default::default() }).unwrap();
        let f = files(&d);
        match &first {
            None => first = Some(f),
            Some(g) => {
                for (k, v) in g {
                    assert!(*v == f[k], "again: {} differs on {} threads", k, t);
                }
            }
        }
        let _ = std::fs::remove_dir_all(&d);
    }
}

#[test]
fn b14_3_accounts_and_pieces() {
    for (name, steps, every) in [("growing", 2000u64, 100u64), ("again", 40, 5)] {
        let mut w = l10_build(name).unwrap();
        let d = dir(&format!("t3-{}", name));
        run_recorded(&mut w, steps, 1, &d, &Opts { every, save_every: every, ..Default::default() }).unwrap();
        let (h, rows) = table(&d, "totals.tsv");
        for a in ["acct_A", "acct_B", "acct_C", "acct_redox", "acct_energy"] {
            let v = colv(&h, &rows, a);
            assert!(v.iter().all(|x| *x == v[0]), "{} {} changed", name, a);
        }
        let st = colv(&h, &rows, "step");
        let pc = colv(&h, &rows, "pieces");
        assert_eq!(st.len() as u64, steps / every + 1);
        for (s, p) in st.iter().zip(&pc) {
            let w = save::load(&format!("{}/save-{:010}.fkw", d, s)).unwrap();
            assert_eq!(w.pieces.len() as i128, *p, "{} step {}", name, s);
        }
        println!("b14 t3 {}: {} records, accounts constant, pieces {} to {}", name, st.len(), pc[0], pc[pc.len() - 1]);
        let _ = std::fs::remove_dir_all(&d);
    }
}

#[test]
fn b14_4_sums() {
    for (name, steps, every) in [("growing", 2000u64, 100u64), ("again", 40, 5)] {
        let mut w = l10_build(name).unwrap();
        let d = dir(&format!("t4-{}", name));
        run_recorded(&mut w, steps, 1, &d, &Opts { every, ..Default::default() }).unwrap();
        let (h, rows) = table(&d, "totals.tsv");
        let (dh, drows) = table(&d, "depth.tsv");
        let (ph, prows) = table(&d, "pieces.tsv");
        assert_eq!(ph.len(), 2 + BINS);
        for (k, s) in colv(&h, &rows, "step").iter().enumerate() {
            let band: Vec<&Vec<String>> = drows.iter().filter(|r| r[0].parse::<i128>().unwrap() == *s).collect();
            assert_eq!(band.len(), 32);
            let sum = |c: &str| -> i128 {
                let i = dh.iter().position(|n| n == c).unwrap();
                band.iter().map(|r| r[i].parse::<i128>().unwrap()).sum()
            };
            let tot = |c: &str| colv(&h, &rows, c)[k];
            assert_eq!(sum("pieces"), tot("pieces"), "{} step {}", name, s);
            for (e, ename) in ["A", "B", "C"].iter().enumerate() {
                assert_eq!(sum(&format!("built_{}", ename)), tot(&format!("built_{}", ename)));
                assert_eq!(sum(&format!("{}_ox", ename)), tot(&format!("dis_ox_{}", ename)));
                assert_eq!(sum(&format!("{}_red", ename)), tot(&format!("dis_red_{}", ename)));
                let _ = e;
            }
            assert_eq!(sum("oxidant"), tot("oxidant_water"));
            for q in QUANTITIES {
                let r = prows.iter().find(|r| r[0].parse::<i128>().unwrap() == *s && r[1] == q).unwrap();
                let total: i128 = r[2..].iter().map(|x| x.parse::<i128>().unwrap()).sum();
                assert_eq!(total, tot("pieces"), "{} step {} {}", name, s, q);
            }
        }
        // the divisions of the records add up to the divisions of the run
        let (_, _) = (&dh, &drows);
        let di = dh.iter().position(|n| n == "divisions").unwrap();
        let all: i128 = drows.iter().map(|r| r[di].parse::<i128>().unwrap()).sum();
        assert_eq!(all, *colv(&h, &rows, "divisions").last().unwrap());
        let _ = std::fs::remove_dir_all(&d);
    }
}

#[test]
fn b14_5_events_and_lineage() {
    let mut w = l10_build("again").unwrap();
    let d = dir("t5");
    run_recorded(&mut w, 10, 1, &d, &Opts { every: 2, ..Default::default() }).unwrap();
    let ev = std::fs::read_to_string(format!("{}/events.tsv", d)).unwrap();
    let divs = ev.lines().filter(|l| l.starts_with("divide\t")).count();
    let lin = std::fs::read_to_string(format!("{}/lineage.tsv", d)).unwrap();
    let rows: Vec<Vec<&str>> = lin.lines().skip(1).map(|l| l.split('\t').collect()).collect();
    println!("b14 t5 again: {} divisions in events.tsv, {} pieces in lineage.tsv", divs, rows.len());
    assert_eq!(divs, 31);
    assert_eq!(rows.len(), 32);
    let parent: BTreeMap<&str, &str> = rows.iter().map(|r| (r[0], r[2])).collect();
    for r in &rows {
        let mut n = r[0];
        let mut hops = 0;
        while n != "0" {
            n = parent[n];
            assert_ne!(n, "-", "piece {} does not lead back to piece 0", r[0]);
            hops += 1;
            assert!(hops < 64);
        }
    }
    let _ = std::fs::remove_dir_all(&d);
}

fn fe(args: &[&str]) -> std::process::Output {
    std::process::Command::new(env!("CARGO_BIN_EXE_fe")).args(args).output().unwrap()
}

#[test]
fn b14_6_expect() {
    let mut w = l10_build("growing").unwrap();
    let d = dir("t6");
    run_recorded(&mut w, 2000, 1, &d, &Opts { every: 100, ..Default::default() }).unwrap();
    let f = format!("{}/expect.txt", d);
    std::fs::write(&f, "pieces  at end  =  2\npieces  at 1000  >  1\n").unwrap();
    let o = fe(&["observe", &d, "--expect", &f]);
    let out = String::from_utf8_lossy(&o.stdout).to_string();
    println!("b14 t6 {}", out.replace('\n', " | "));
    assert!(!o.status.success(), "an expectation was not met but the exit was clean");
    let lines: Vec<&str> = out.lines().collect();
    assert!(lines[0].starts_with("MET") && lines[1].starts_with("NOT MET"), "{:?}", lines);
    std::fs::write(&f, "pieces  at end  =  2\ndivisions at end > 0\n").unwrap();
    let o = fe(&["observe", &d, "--expect", &f]);
    assert!(o.status.success(), "all met but the exit was an error");
    let o = fe(&["observe", &d]);
    let lines = String::from_utf8_lossy(&o.stdout).lines().count();
    println!("b14 t6 report of {} lines", lines);
    assert!(o.status.success() && lines <= 60);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn b14_7_picture() {
    let mut w = World::new(Params { width: 64, height: 48, species: 8, den: 8, num: vec![1; 8], seed: 1 }).unwrap();
    w.processes = fickle_engine::world::SPREAD;
    w.enable_chemistry().unwrap();
    w.enable_makeup().unwrap();
    for c in 0..64 * 48 {
        w.cells[c] = 1_000_000 + c as i64;
    }
    w.add_made(32 * CELL, 24 * CELL, [10_000_000_000; 3], 1024, [1024; 2], [1024; 2], 0, 0, -Q).unwrap();
    let d = dir("t7");
    run_recorded(&mut w, 3, 1, &d, &Opts { every: 1, ..Default::default() }).unwrap();
    for what in ["A_ox", "heat", "light"] {
        let out = format!("{}/p-{}.bmp", d, what);
        let o = fe(&["picture", &d, "--step", "2", "--show", what, "--out", &out]);
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
        let b = std::fs::read(&out).unwrap();
        println!("b14 t7 {}: {} bytes", what, b.len());
        assert_eq!(b.len(), 54 + 64 * 3 * 48);
        assert_eq!(&b[..2], b"BM");
    }
    let _ = std::fs::remove_dir_all(&d);
    let _ = l9_build("thirds");
}
