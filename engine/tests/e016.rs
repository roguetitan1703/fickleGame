// E016: from what a piece is made of to its properties (law L9). Pass lines as in
// docs/experiments/E016-from-make-up-to-properties.md. Check 1 is the other test files plus the
// first test here; check 8 is the lead's (against docs/spec/worked/L9.py).
use fickle_engine::cases::{l9_build, l9_free, l9_table, L9_NAMES};
use fickle_engine::makeup::{derive, RMAX, RMIN};
use fickle_engine::save;
use fickle_engine::world::{World, MAKEUP};

fn pool_sum(w: &World, s: u32) -> i128 {
    (0..w.pieces.len()).map(|i| w.pool(i, s) as i128).sum()
}

fn element(w: &World, k: u32) -> i128 {
    let (o, r) = (2 * k, 2 * k + 1);
    w.total(o) + w.total(r) + pool_sum(w, o) + pool_sum(w, r) + w.chem.iter().map(|c| c.built[k as usize] as i128).sum::<i128>()
}

fn reduced(w: &World) -> i128 {
    let mut t = 0i128;
    for r in [1u32, 3, 5] {
        t += w.total(r) + pool_sum(w, r);
    }
    t + w.chem.iter().map(|c| c.built.iter().sum::<i64>() as i128).sum::<i128>()
}

fn oxidant(w: &World) -> i128 {
    w.total(6) + pool_sum(w, 6)
}

fn energy(w: &World) -> i128 {
    let b: i128 = w.chem.iter().map(|c| c.built.iter().sum::<i64>() as i128).sum();
    8 * reduced(w) + b + w.chem.iter().map(|c| c.e as i128).sum::<i128>() + w.total(7)
}

fn tmp(name: &str) -> String {
    std::fs::create_dir_all("target/e016-tmp").unwrap();
    format!("target/e016-tmp/{}", name)
}

#[test]
fn e16_check1_old_files_load_and_save_byte_for_byte() {
    for f in ["tests/data/e001_200.fkw", "tests/data/heap54_300.fkw"] {
        let bytes = std::fs::read(f).unwrap();
        let w = save::load(f).unwrap();
        println!("e16 c1 {} {} bytes", f, bytes.len());
        assert!(bytes == save::to_bytes(&w), "{} differs after load and save", f);
    }
}

fn row(b: [i64; 3], sw: i64) -> fickle_engine::makeup::Props {
    derive(b, sw, [1024, 1024], [1024, 1024], 0)
}

#[test]
fn e16_check2_properties() {
    let g = 100_000_000_000i64;
    // the table of law L9: radius, weight, stiffness, surface, light of the two wavebands
    type Row = ([i64; 3], i64, i64, i64, i64, i64, [[i64; 3]; 2]);
    let rows: Vec<Row> = vec![
        ([g, g, g], 1024, 131_072, 810_623, 1024, 1024, [[47, 8, 31], [47, 8, 31]]),
        ([g / 2, 2 * g, g / 2], 1024, 131_072, 905_990, 574, 1024, [[95, 8, 15], [23, 8, 15]]),
        ([2 * g, g / 2, g / 2], 1024, 131_072, 1_263_618, 1024, 680, [[23, 8, 63], [23, 8, 63]]),
        ([g / 2, g / 2, 2 * g], 1024, 131_072, 262_260, 574, 680, [[23, 8, 15], [95, 8, 15]]),
        ([0, 0, 3 * g], 1024, 131_072, -286_103, 64, 0, [[0, 8, 0], [144, 8, 0]]),
        ([g / 10, g / 2, 3 * g], 1024, 143_583, -61_989, 148, 568, [[19, 8, 2], [119, 8, 2]]),
        ([g, g, g], 2048, 185_363, 810_623, 574, 682, [[23, 4, 15], [23, 4, 15]]),
        ([g, g, g], 512, 92_681, 810_623, 1024, 1024, [[95, 16, 63], [95, 16, 63]]),
        ([2 * g, 2 * g, 2 * g], 1024, 185_363, 1_621_246, 1024, 1024, [[47, 8, 31], [47, 8, 31]]),
        ([3 * g, 0, 0], 1024, 131_072, 1_716_613, 1024, 0, [[0, 8, 96], [0, 8, 96]]),
    ];
    for (b, sw, r, wt, s, smax, opt) in rows {
        let d = row(b, sw);
        println!("e16 c2 {:?} sw {}: radius {} weight {} stiffness {} surface {} light {:?}", b, sw, d.r, d.w, d.s, d.smax, d.opt);
        assert_eq!((d.r, d.w, d.s, d.smax, d.opt), (r, wt, s, smax, opt), "{:?} sw {}", b, sw);
    }
    // the fifteen make-ups of `L9.py table` are all derived without a panic; the named ones
    let table = l9_table();
    assert_eq!(table.len(), 15);
    let find = |name: &str| {
        let t = table.iter().find(|t| t.0 == name).unwrap();
        derive(t.1, t.2, t.3, [1024, 1024], t.4)
    };
    assert_eq!(find("sealed").pt, 0);
    assert_eq!(find("shut").pf, 64);
    assert_eq!(find("shut").pb, 64);
    let nothing = find("nothing");
    assert_eq!((nothing.r, nothing.w, nothing.s, nothing.opt), (4096, 0, 64, [[0; 3]; 2]));
    assert_eq!(find("speck").r, 4096);
}

#[test]
fn e16_check3_growing() {
    let want: [(&str, [i64; 2], i64); 6] = [
        ("thirds", [104_552, 116_095], 141_219),
        ("worker", [63_338, 73_885], 128_400),
        ("walled", [190_697, 186_415], 134_843),
        ("storer", [60_278, 76_346], 145_834),
        ("swollen", [105_027, 121_619], 204_404),
        ("shut", [110_174, 122_763], 145_220),
    ];
    for (name, a, r) in want {
        let mut w = l9_build(name).unwrap();
        let mut got = [0i64; 2];
        for (k, n) in [1000u64, 2000].iter().enumerate() {
            w.run(*n - w.step, 1);
            got[k] = w.chem[0].built[0] / 1_000_000;
        }
        println!("e16 c3 {} built A in millions {:?} radius {}", name, got, w.pieces[0].r);
        assert_eq!(got, a, "{}", name);
        assert_eq!(w.pieces[0].r, r, "{} radius", name);
    }
}

#[test]
fn e16_check4_accounts() {
    for name in L9_NAMES {
        let mut w = l9_build(name).unwrap();
        let el: Vec<i128> = (0..3).map(|k| element(&w, k)).collect();
        let redox = oxidant(&w) - reduced(&w);
        let en = energy(&w) - w.light as i128;
        for step in 1..=300 {
            w.run(1, 1);
            assert_eq!(w.entered - w.left, w.light, "{} step {}: light not accounted for", name, step);
            for k in 0..3 {
                assert_eq!(element(&w, k as u32), el[k], "{} element {} step {}", name, k, step);
            }
            assert_eq!(oxidant(&w) - reduced(&w), redox, "{} oxidant step {}", name, step);
            assert_eq!(energy(&w) - w.light as i128, en, "{} energy step {}", name, step);
            assert!(w.cells.iter().all(|c| *c >= 0), "{} step {} negative water", name, step);
            assert!(w.pools.iter().all(|c| *c >= 0), "{} step {} negative pool", name, step);
            assert!(w.chem.iter().all(|c| c.e >= 0 && c.built.iter().all(|b| *b >= 0)), "{} step {}", name, step);
            assert!(w.pieces.iter().all(|p| (RMIN..=RMAX).contains(&p.r)), "{} step {}: radius out of limits", name, step);
        }
        println!("e16 c4 {} accounts kept, nothing negative, radius within limits for 300 steps", name);
    }
}

#[test]
fn e16_check5_threads_and_save() {
    for name in L9_NAMES {
        let mut first: Option<Vec<u8>> = None;
        for t in [1usize, 6, 12] {
            let mut w = l9_build(name).unwrap();
            w.run(60, t);
            let b = save::to_bytes(&w);
            match &first {
                None => first = Some(b),
                Some(f) => assert!(*f == b, "{} differs on {} threads", name, t),
            }
        }
        let mut w = l9_build(name).unwrap();
        w.run(40, 1);
        let p1 = tmp(&format!("{}-a.fkw", name));
        let p2 = tmp(&format!("{}-b.fkw", name));
        save::save(&w, &p1).unwrap();
        let mut back = save::load(&p1).unwrap();
        save::save(&back, &p2).unwrap();
        assert!(std::fs::read(&p1).unwrap() == std::fs::read(&p2).unwrap(), "{} differs after load and save", name);
        w.run(40, 6);
        back.run(40, 1);
        assert!(save::to_bytes(&w) == save::to_bytes(&back), "{}: loaded world diverges", name);
        let mut whole = l9_build(name).unwrap();
        whole.run(80, 12);
        assert!(save::to_bytes(&w) == save::to_bytes(&whole), "{}: differs from the unbroken run", name);
        let _ = std::fs::remove_file(&p1);
        let _ = std::fs::remove_file(&p2);
        println!("e16 c5 {} same bytes on 1, 6 and 12 threads and after save, load, run on", name);
    }
    let _ = std::fs::remove_dir("target/e016-tmp");
}

#[test]
fn e16_check6_process_off() {
    let mut w = l9_build("thirds").unwrap();
    w.processes &= !MAKEUP;
    let (p, c, l) = (w.pieces[0], w.chem[0], w.lit[0]);
    w.run(3000, 1);
    let (q, d, m) = (w.pieces[0], w.chem[0], w.lit[0]);
    println!("e16 c6 radius {} weight {} stiffness {} passage {} built A {}", q.r, q.w, q.s, q.pt, d.built[0]);
    assert_ne!(d.built, c.built, "the unit did not grow, so the check shows nothing");
    assert_eq!((q.r, q.w, q.s, q.pt, q.pf, q.pb, q.af, q.ab), (p.r, p.w, p.s, p.pt, p.pf, p.pb, p.af, p.ab));
    assert_eq!(d.kt, c.kt);
    assert_eq!(m.opt, l.opt);
}

#[test]
fn e16_check7_weight_moves_pieces() {
    let g = 100_000_000_000i64;
    let mut out = Vec::new();
    for (name, built) in [("thirds", [g, g, g]), ("floater", [g / 10, g / 2, 3 * g])] {
        let mut w = l9_free(built);
        let y0 = w.pieces[0].y;
        w.run(1000, 1);
        let dy = w.pieces[0].y - y0;
        println!("e16 c7 {} moved down by {} in 1000 steps (cut short {})", name, dy, w.cut_short);
        out.push(dy);
    }
    assert_eq!(out[0], 24_738, "the thirds piece is 24,738 units lower");
    assert_eq!(-out[1], 1_726, "the floater is 1,726 units higher");
}
