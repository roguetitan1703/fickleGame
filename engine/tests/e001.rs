use fickle_engine::hash::fingerprint;
use fickle_engine::save;
use fickle_engine::world::{Params, World};

fn params(w: u32, h: u32, k: u32, den: u64, num: &[u64], seed: u64) -> Params {
    Params { width: w, height: h, species: k, den, num: num.to_vec(), seed }
}

fn world(w: u32, h: u32, k: u32, den: u64, num: &[u64], seed: u64, fill: u64) -> World {
    let mut x = World::new(params(w, h, k, den, num, seed)).unwrap();
    x.fill_uneven(fill);
    x
}

fn c4_world() -> World {
    world(96, 64, 2, 1024, &[128, 32], 2, 1_000_000_000_000)
}

fn tmp(name: &str) -> String {
    let dir = std::env::temp_dir().join("fickle-engine-tests");
    std::fs::create_dir_all(&dir).unwrap();
    dir.join(name).to_string_lossy().replace('\\', "/")
}

#[test]
fn c1_c2_conservation_and_no_negative() {
    let mut w = world(64, 48, 3, 1024, &[128, 64, 16], 1, 1_000_000_000_000);
    let start: Vec<i128> = (0..3).map(|s| w.total(s)).collect();
    for _ in 0..1000 {
        w.advance(4);
        for s in 0..3 {
            assert_eq!(w.total(s), start[s as usize], "total changed at step {}", w.step);
        }
        assert!(w.min() >= 0, "negative at step {}", w.step);
    }
}

#[test]
fn c3_hand_worked_column() {
    let mut w = World::new(params(1, 3, 1, 8, &[1], 0)).unwrap();
    w.put(0, 0, 0, 80);
    w.advance(1);
    assert_eq!(w.cells, vec![70, 10, 0]);
    w.advance(1);
    assert_eq!(w.cells, vec![63, 16, 1]);
}

#[test]
fn c4_threads_agree() {
    let mut fps = Vec::new();
    for t in [1usize, 2, 3, 6, 12] {
        let mut w = c4_world();
        for _ in 0..500 {
            w.advance(t);
        }
        fps.push(fingerprint(&w));
    }
    println!("c4 fingerprint {:016x}", fps[0]);
    assert!(fps.iter().all(|f| *f == fps[0]), "fingerprints differ: {:x?}", fps);
}

#[test]
fn c5_save_load_resume() {
    let mut a = c4_world();
    for _ in 0..500 {
        a.advance(4);
    }
    let mut b = c4_world();
    for _ in 0..300 {
        b.advance(4);
    }
    let p = tmp("c5.fkw");
    save::save(&b, &p).unwrap();
    let mut b = save::load(&p).unwrap();
    for _ in 0..200 {
        b.advance(4);
    }
    assert_eq!(fingerprint(&a), fingerprint(&b));
}

#[test]
fn c6_processes_off() {
    let mut w = c4_world();
    w.processes = 0;
    let start = w.cells.clone();
    for _ in 0..100 {
        w.advance(4);
    }
    assert_eq!(w.cells, start);
    assert_eq!(w.step, 100);
}

#[test]
fn c7_settles() {
    let mut w = world(16, 8, 1, 8, &[1], 3, 1_000_000);
    let mut stopped = None;
    for _ in 0..2_000_000u64 {
        let before = w.cells.clone();
        w.advance(1);
        if w.cells == before {
            stopped = Some(w.step);
            break;
        }
    }
    let step = stopped.expect("did not settle within 2,000,000 steps");
    println!("c7 stopped at step {}", step);
    let (wd, ht) = (16usize, 8usize);
    for y in 0..ht {
        for x in 0..wd {
            let a = w.cells[y * wd + x];
            let r = w.cells[y * wd + (x + 1) % wd];
            assert!((a - r).abs() < 8, "horizontal pair differs by {}", (a - r).abs());
            if y + 1 < ht {
                let d = w.cells[(y + 1) * wd + x];
                assert!((a - d).abs() < 8, "vertical pair differs by {}", (a - d).abs());
            }
        }
    }
}

#[test]
fn c8_point_source() {
    let mut w = World::new(params(8, 4, 1, 8, &[1], 0)).unwrap();
    w.put(7, 1, 0, 8000);
    w.advance(1);
    let at = |x: usize, y: usize| w.cells[y * 8 + x];
    assert_eq!(at(0, 1), 1000);
    assert_eq!(at(6, 1), 1000);
    assert_eq!(at(7, 0), 1000);
    assert_eq!(at(7, 2), 1000);
    assert_eq!(at(7, 1), 4000);
    assert_eq!(w.total(0), 8000);
}

#[test]
fn c9_save_load_save_identical() {
    let mut w = c4_world();
    for _ in 0..10 {
        w.advance(2);
    }
    let p1 = tmp("c9a.fkw");
    let p2 = tmp("c9b.fkw");
    save::save(&w, &p1).unwrap();
    let l = save::load(&p1).unwrap();
    save::save(&l, &p2).unwrap();
    assert_eq!(std::fs::read(&p1).unwrap(), std::fs::read(&p2).unwrap());
}

#[test]
fn c10_no_floats_in_src() {
    fn walk(dir: &std::path::Path, bad: &mut Vec<String>) {
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                walk(&p, bad);
            } else {
                let t = std::fs::read_to_string(&p).unwrap();
                if t.contains("f32") || t.contains("f64") {
                    bad.push(p.display().to_string());
                }
            }
        }
    }
    let mut bad = Vec::new();
    walk(std::path::Path::new("src"), &mut bad);
    assert!(bad.is_empty(), "float types in {:?}", bad);
}

#[test]
fn c11_gate() {
    let p = "exp/c11-uncommitted.exp";
    std::fs::write(p, "width = 1\n").unwrap();
    let r = fickle_engine::gate::check(p);
    std::fs::remove_file(p).unwrap();
    assert!(r.is_err(), "gate passed an uncommitted file");
    let ok = fickle_engine::gate::check("exp/e001.exp");
    assert!(ok.is_ok(), "gate failed for e001.exp: {:?}", ok);
}

#[test]
fn c12_known_hash() {
    let mut w = fickle_engine::expfile::build("exp/e001.exp").unwrap();
    for _ in 0..200 {
        w.advance(1);
    }
    let got = format!("{:016x}", fingerprint(&w));
    println!("c12 fingerprint {}", got);
    let text = std::fs::read_to_string("KNOWN-HASHES.txt").unwrap();
    let want = text
        .lines()
        .find_map(|l| l.strip_prefix("e001 "))
        .expect("no e001 line")
        .trim()
        .to_string();
    assert_eq!(got, want);
}
