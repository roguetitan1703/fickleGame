// E019: the circulation of the water (law L11). Pass lines as in
// docs/experiments/E019-the-circulation.md. Check 1 is the other test files plus the first test
// here; check 18 is the lead's (against docs/spec/worked/L11.py). Check 12 runs 320 single pieces
// for up to 600,000 steps each: it is its own test (`cargo test --release --test e019 check12`).
use fickle_engine::cases::{l11_alone, l11_alone_world, l11_build, L11_NAMES, R0, W0};
use fickle_engine::pieces::{isqrt, CELL, Q};
use fickle_engine::save;
use fickle_engine::world::{Params, World, CIRCULATE, MOVE, SPREAD};

const SMALL_CASES: [&str; 6] = ["uniform", "blob", "blob_still", "blob_each", "sunk", "sunk_still"];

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
    std::fs::create_dir_all("target/e019-tmp").unwrap();
    format!("target/e019-tmp/{}", name)
}

/// The centre of what is dissolved of species `s`, in 1,024ths of a cell from the first column
/// and the top row, as `centre` of `L11.py`.
fn centre(w: &World, s: usize) -> (i128, i128) {
    let wd = w.params.width as usize;
    let n = wd * w.params.height as usize;
    let t = w.total(s as u32);
    let (mut sx, mut sy) = (0i128, 0i128);
    for (k, v) in w.cells[s * n..(s + 1) * n].iter().enumerate() {
        sx += *v as i128 * (2 * (k % wd) as i128 + 1);
        sy += *v as i128 * (2 * (k / wd) as i128 + 1);
    }
    ((sx * 512).div_euclid(t), (sy * 512).div_euclid(t))
}

fn rows(w: &World, s: usize, r0: usize, r1: usize) -> i128 {
    let wd = w.params.width as usize;
    let n = wd * w.params.height as usize;
    w.cells[s * n + r0 * wd..s * n + (r1 + 1) * wd].iter().map(|v| *v as i128).sum()
}

fn run_to(w: &mut World, step: u64) {
    w.run(step - w.step, 1);
}

#[test]
fn e19_check1_old_files_load_and_save_byte_for_byte() {
    for f in ["tests/data/e001_200.fkw", "tests/data/heap54_300.fkw"] {
        let bytes = std::fs::read(f).unwrap();
        let w = save::load(f).unwrap();
        println!("e19 c1 {} {} bytes", f, bytes.len());
        assert!(bytes == save::to_bytes(&w), "{} differs after load and save", f);
    }
    // a world with a flow saves its five numbers and loads them back with the same flow
    let w = l11_build("blob").unwrap();
    let p = tmp("c1.fkw");
    save::save(&w, &p).unwrap();
    let back = save::load(&p).unwrap();
    assert_eq!((back.cw, back.cd, back.cs, back.cq, back.nc), (16, 16, 4, 13, 4));
    assert!(back.flow == w.flow && back.flow.is_some());
    assert!(std::fs::read(&p).unwrap() == save::to_bytes(&back));
    // with no flow the world saves as it did before the law: no section, no flag
    let mut still = l11_build("sunk_still").unwrap();
    assert_eq!(still.cw, 0);
    still.run(3, 1);
    assert!(!save::to_bytes(&still).windows(4).any(|b| b == b"CIR1"));
    let _ = std::fs::remove_file(&p);
    let _ = std::fs::remove_dir("target/e019-tmp");
}

fn small_world() -> World {
    World::new(Params { width: 32, height: 16, species: 8, den: 8, num: vec![1; 8], seed: 1 }).unwrap()
}

#[test]
fn e19_check2_refusals() {
    // a flow faster than a 128th of a cell a step
    let mut w = small_world();
    let e = w.set_circulation(16, 16, 0, 13, 4).unwrap_err();
    println!("e19 c2 too fast: {}", e);
    assert!(e.contains("greater than 2^(cq + nc - 7)"));
    // a cell that would give up more than half (each flow within the limit)
    let mut w = small_world();
    let e = w.set_circulation(16, 16, 4, 10, 7).unwrap_err();
    println!("e19 c2 too much from a cell: {}", e);
    assert!(e.contains("more than half"));
    // a roll width that does not divide the world into an even number of rolls
    for cw in [12i64, 32, 10] {
        let mut w = small_world();
        let e = w.set_circulation(cw, 16, 4, 13, 4).unwrap_err();
        println!("e19 c2 roll width {}: {}", cw, e);
        assert!(e.contains("even number of rolls"));
    }
    // a roll deeper than the world
    let mut w = small_world();
    let e = w.set_circulation(16, 17, 4, 13, 4).unwrap_err();
    println!("e19 c2 too deep: {}", e);
    assert!(e.contains("deeper than the world"));
    // the same numbers when they are fine
    let mut w = small_world();
    w.set_circulation(16, 16, 4, 13, 4).unwrap();
    // and a saved world whose numbers are refused is refused on loading
    let mut v = l11_build("blob").unwrap();
    v.cw = 12;
    let p = tmp("c2.fkw");
    save::save(&v, &p).unwrap();
    assert!(save::load(&p).is_err());
    let _ = std::fs::remove_file(&p);
    let _ = std::fs::remove_dir("target/e019-tmp");
}

#[test]
fn e19_check3_even_field_stays_even() {
    let mut w = l11_build("uniform").unwrap();
    let before: Vec<i128> = (0..8).map(|s| w.total(s)).collect();
    w.run(4000, 1);
    let (lo, hi) = (*w.cells[..512].iter().min().unwrap(), *w.cells[..512].iter().max().unwrap());
    println!("e19 c3 uniform 4000 steps: oxidised A least {} most {}", lo, hi);
    assert!(lo >= 999_999_979 && hi <= 1_000_000_020, "{} {}", lo, hi);
    for s in [0usize, 2, 4, 6] {
        let blk = &w.cells[s * 512..(s + 1) * 512];
        let (a, b) = (*blk.iter().min().unwrap(), *blk.iter().max().unwrap());
        println!("e19 c3 species {} least {} most {}", s, a, b);
        assert!(a >= 999_999_979 && b <= 1_000_000_020, "species {}", s);
    }
    for s in 0..8u32 {
        assert_eq!(w.total(s), before[s as usize], "total of species {} changed", s);
    }
}

#[test]
fn e19_check4_blob_without_spreading() {
    let want = [(160u64, (9257i128, 2619i128)), (800, (11051, 3268)), (1600, (12132, 4767)), (3200, (11382, 7885))];
    let mut w = l11_build("blob_still").unwrap();
    for (n, c) in want {
        run_to(&mut w, n);
        let got = centre(&w, 0);
        let most = *w.cells[..512].iter().max().unwrap();
        println!("e19 c4 blob_still step {}: centre {:?} fullest cell {}", n, got, most);
        assert_eq!(got, c, "centre after {} steps", n);
        if n == 160 {
            assert_eq!(most, 34_764_351_117, "fullest cell after 160 steps");
        }
    }
}

#[test]
fn e19_check5_blob_every_16_and_every_step() {
    for (name, c) in [("blob", (11728i128, 5519i128)), ("blob_each", (11726, 5520))] {
        let mut w = l11_build(name).unwrap();
        run_to(&mut w, 160);
        let got = centre(&w, 0);
        println!("e19 c5 {} step 160: centre {:?}", name, got);
        assert_eq!(got, c, "{}", name);
    }
}

#[test]
fn e19_check6_matter_in_the_lowest_rows() {
    for (name, want) in [("sunk", 5_716_980_158i128), ("sunk_still", 5_645_232_224)] {
        let mut w = l11_build(name).unwrap();
        run_to(&mut w, 200);
        let got = rows(&w, 0, 0, 3);
        println!("e19 c6 {} step 200: the top four rows hold {}", name, got);
        assert_eq!(got, want, "{}", name);
    }
}

const X0: i64 = 3_932_160;
const Y0: i64 = 8_388_608;

/// `alone(full(), ..)`: positions after each of the steps listed, and the moves cut short.
fn follow(x: i64, y: i64, r: i64, wgt: i64, at: &[u64]) -> (Vec<(i64, i64)>, u64) {
    let mut w = l11_alone(true, x, y, r, wgt).unwrap();
    let mut out = Vec::new();
    for &n in at {
        run_to(&mut w, n);
        out.push((w.pieces[0].x, w.pieces[0].y));
    }
    (out, w.cut_short)
}

#[test]
fn e19_check7_piece_of_no_weight() {
    let (p, cut) = follow(X0, Y0, R0, 0, &[1000, 165_000]);
    println!("e19 c7 no weight: {:?} cut short {}", p, cut);
    assert_eq!(p[0], (3_845_905, 8_256_620));
    assert_eq!(p[1], (4_011_235, 8_500_816));
    assert!((p[1].0 - X0).abs() < 2 * CELL && (p[1].1 - Y0).abs() < 2 * CELL, "not back within two cells");
    assert_eq!(cut, 0);
}

#[test]
fn e19_check8_typical_piece() {
    let (p, cut) = follow(X0, Y0, R0, W0, &[1000, 158_000]);
    println!("e19 c8 typical: {:?} cut short {}", p, cut);
    assert_eq!(p[0], (3_845_739, 8_288_784));
    assert_eq!(p[1], (3_973_559, 8_438_619));
    assert_eq!(cut, 0);
}

#[test]
fn e19_check9_least_piece() {
    let (p, cut) = follow(X0, Y0, 4096, 0, &[20_000]);
    println!("e19 c9 least radius: {:?} cut short {}", p, cut);
    assert_eq!(p[0], (3_144_443, 5_072_258));
    assert_eq!(cut, 0);
}

#[test]
fn e19_check10_piece_near_the_edge_where_water_sinks() {
    let (p, cut) = follow(15_204_352, 15_728_640, R0, W0, &[40_000]);
    println!("e19 c10 near the sinking edge: {:?} cut short {}", p, cut);
    assert_eq!(p[0], (14_966_439, 17_058_538));
    assert!(p[0].1 >= 256 * CELL, "not below the roll");
}

#[test]
fn e19_check11_piece_that_rises() {
    let (p, cut) = follow(983_040, 8_388_608, R0, -W0, &[300_000]);
    println!("e19 c11 rising: {:?} cut short {}", p, cut);
    assert_eq!(p[0], (16_383_999, 130_988));
}

/// A piece run as `L11.py`'s `held` runs it: chunks of 10,000 steps, each started afresh (the
/// remainders of its moves are zero), until it is below row 256 or for 600,000 steps. True if kept.
fn kept(x: i64, y: i64, r: i64, wgt: i64) -> bool {
    let mut w = l11_alone(true, x, y, r, wgt).unwrap();
    for _ in 0..60 {
        w.run(10_000, 1);
        if w.pieces[0].y >= 256 * CELL {
            return false;
        }
        w.pieces[0].qx = 0;
        w.pieces[0].qy = 0;
    }
    true
}

#[test]
fn e19_check12_which_pieces_a_roll_keeps() {
    let cols = [15i64, 46, 77, 108, 139, 170, 201, 232];
    let rowsj = [16i64, 48, 80, 112, 144, 176, 208, 240];
    let kinds: [(&str, i64, i64, usize); 5] = [
        ("sinks 32", R0, W0, 43),
        ("sinks 64", 2 * R0, 4 * W0, 31),
        ("sinks 128", R0, 4 * W0, 16),
        ("sinks 256", R0, 8 * W0, 2),
        ("sinks 512", R0, 16 * W0, 0),
    ];
    let typical = ["KKKKKK..", "KKKKKKK.", "KKKKKKK.", "KKKKKKK.", "KKKKKKK.", "KKKKKK..", "KKK.....", "........"];
    for (name, r, wgt, want) in kinds {
        let jobs: Vec<(usize, i64, i64)> = rowsj.iter().flat_map(|j| cols.iter().map(move |i| (0usize, *i, *j))).collect();
        let next = std::sync::atomic::AtomicUsize::new(0);
        let results = std::sync::Mutex::new(vec![false; jobs.len()]);
        std::thread::scope(|sc| {
            for _ in 0..4 {
                sc.spawn(|| loop {
                    let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if k >= jobs.len() {
                        break;
                    }
                    let (_, i, j) = jobs[k];
                    let kp = kept(i * CELL, j * CELL, r, wgt);
                    results.lock().unwrap()[k] = kp;
                });
            }
        });
        let res = results.into_inner().unwrap();
        let count = res.iter().filter(|k| **k).count();
        let lines: Vec<String> = (0..8).map(|j| (0..8).map(|i| if res[j * 8 + i] { 'K' } else { '.' }).collect()).collect();
        println!("e19 c12 {}: kept {} of 64 {:?}", name, count, lines);
        assert_eq!(count, want, "{}", name);
        if name == "sinks 32" {
            assert_eq!(lines, typical.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        }
    }
}

/// A world of the full flow with the pieces `(x, y, adhesion)` of radius `R0` and no weight.
fn carried(pieces: &[(i64, i64, i64)]) -> World {
    let mut w = l11_alone_world(true).unwrap();
    for &(x, y, adh) in pieces {
        w.add_piece_full(x, y, R0, 0, 1024, adh, adh, Q, 0).unwrap();
    }
    w
}

fn gap(w: &World, a: usize, b: usize) -> i64 {
    let (p, q) = (&w.pieces[a], &w.pieces[b]);
    let (dx, dy) = (q.x - p.x, q.y - p.y);
    isqrt((dx * dx + dy * dy) as u64) as i64 - p.r - q.r
}

#[test]
fn e19_check16_two_touching_pieces() {
    let mut w = carried(&[(X0, Y0, 0), (X0 + 2 * R0, Y0, 0)]);
    assert_eq!(gap(&w, 0, 1), 0);
    w.run(2000, 1);
    let g = gap(&w, 0, 1);
    println!("e19 c16 after 2000 steps: gap {} cut short {} moved {:?}", g, w.cut_short, (w.pieces[0].x - X0, w.pieces[0].y - Y0));
    assert!(g.abs() <= 256, "the gap is {}", g);
    assert_eq!(w.cut_short, 0);
    assert!((w.pieces[0].x - X0).abs() > 10_000, "the pieces were not carried");
}

fn seven() -> Vec<(i64, i64, i64)> {
    let s2 = 2 * R0;
    let h866 = s2 * 866 / 1000;
    [(0, 0), (s2, 0), (-s2, 0), (s2 / 2, h866), (-s2 / 2, h866), (s2 / 2, -h866), (-s2 / 2, -h866)]
        .iter()
        .map(|(x, y)| (X0 + x, Y0 + y, 1024))
        .collect()
}

#[test]
fn e19_check17_bonded_clump_carried_once_round() {
    let mut w = carried(&seven());
    w.run(1, 1);
    assert_eq!(w.bonds.len(), 12, "the clump of seven has 12 bonds");
    let mut worst = 0i64;
    for step in 2..=165_000u64 {
        w.run(1, 1);
        if step % 5000 == 0 {
            let t = w.bonds.iter().map(|b| gap(&w, b.i, b.j).abs()).max().unwrap_or(0);
            worst = worst.max(t);
            println!("e19 c17 step {} bonds {} broken {} greatest stretch {}", step, w.bonds.len(), w.broken, t);
        }
    }
    let stretch = w.bonds.iter().map(|b| gap(&w, b.i, b.j).abs()).max().unwrap_or(0);
    println!("e19 c17 end: bonds {} broken {} cut short {} greatest stretch {} (a hundredth of a radius is {})", w.bonds.len(), w.broken, w.cut_short, stretch, R0 / 100);
    assert_eq!(w.broken, 0, "a bond broke");
    assert_eq!(w.bonds.len(), 12);
    assert_eq!(w.cut_short, 0);
    assert!(stretch <= R0 / 100, "a bond is {} from its resting length", stretch);
}

#[test]
fn e19_check13_accounts() {
    for name in SMALL_CASES {
        let mut w = l11_build(name).unwrap();
        let el: Vec<i128> = (0..3).map(|k| element(&w, k)).collect();
        let redox = oxidant(&w) - reduced(&w);
        let en = energy(&w) - w.light as i128;
        let ao = w.total(0);
        for step in 1..=700 {
            w.run(1, 1);
            for k in 0..3 {
                assert_eq!(element(&w, k as u32), el[k], "{} element {} step {}", name, k, step);
            }
            assert_eq!(oxidant(&w) - reduced(&w), redox, "{} oxidant step {}", name, step);
            assert_eq!(energy(&w) - w.light as i128, en, "{} energy step {}", name, step);
            assert_eq!(w.total(0), ao, "{} oxidised A step {}", name, step);
            assert!(w.cells.iter().all(|c| *c >= 0), "{} step {} negative water", name, step);
        }
        println!("e19 c13 {} accounts kept and nothing negative for 700 steps", name);
    }
}

fn numbers(w: &World) -> Vec<u64> {
    w.pieces.iter().map(|p| p.n).collect()
}

fn same_everywhere(name: &str, build: &dyn Fn() -> World, steps: u64) {
    let mut first: Option<Vec<u8>> = None;
    let mut nums = None;
    for t in [1usize, 6, 12] {
        let mut w = build();
        w.run(steps, t);
        let b = save::to_bytes(&w);
        match &first {
            None => {
                first = Some(b);
                nums = Some(numbers(&w));
            }
            Some(f) => {
                assert!(*f == b, "{} differs on {} threads", name, t);
                assert_eq!(nums.as_ref().unwrap(), &numbers(&w), "{} numbers differ on {} threads", name, t);
            }
        }
    }
    // the same run twice
    let mut a = build();
    a.run(steps, 6);
    assert!(Some(save::to_bytes(&a)) == first, "{}: the same run twice differs", name);
    // saved in the middle, loaded and run on
    let mut w = build();
    w.run(steps / 2, 1);
    let p1 = tmp(&format!("{}-a.fkw", name));
    let p2 = tmp(&format!("{}-b.fkw", name));
    save::save(&w, &p1).unwrap();
    let mut back = save::load(&p1).unwrap();
    save::save(&back, &p2).unwrap();
    assert!(std::fs::read(&p1).unwrap() == std::fs::read(&p2).unwrap(), "{} differs after load and save", name);
    w.run(steps - steps / 2, 6);
    back.run(steps - steps / 2, 1);
    assert!(save::to_bytes(&w) == save::to_bytes(&back), "{}: loaded world diverges", name);
    assert!(Some(save::to_bytes(&w)) == first, "{}: differs from the unbroken run", name);
    let _ = std::fs::remove_file(&p1);
    let _ = std::fs::remove_file(&p2);
    println!("e19 c14 {} same bytes on 1, 6 and 12 threads, twice, and after save, load, run on", name);
}

#[test]
fn e19_check14_threads_and_save() {
    for name in SMALL_CASES {
        same_everywhere(name, &|| l11_build(name).unwrap(), 400);
    }
    same_everywhere("deep", &|| l11_build("deep").unwrap(), 400);
    same_everywhere("alone", &|| carried(&[(X0, Y0, 0)]), 3000);
    same_everywhere("pair", &|| carried(&[(X0, Y0, 0), (X0 + 2 * R0, Y0, 0)]), 3000);
    same_everywhere("clump", &|| carried(&seven()), 3000);
    // a world that holds dissolved matter, pieces and the flow together
    same_everywhere(
        "matter-and-pieces",
        &|| {
            let mut w = l11_build("blob").unwrap();
            w.processes |= MOVE;
            for (x, y) in [(8 * CELL, 2 * CELL), (9 * CELL, 3 * CELL), (20 * CELL, 5 * CELL)] {
                w.add_piece_full(x, y, R0, W0 / 4, 1024, 0, 0, Q, 0).unwrap();
            }
            w
        },
        600,
    );
    let _ = std::fs::remove_dir("target/e019-tmp");
}

#[test]
fn e19_check15_process_off() {
    // the water is as law L1 alone leaves it
    let mut w = l11_build("blob").unwrap();
    w.processes &= !CIRCULATE;
    let mut r = World::new(w.params.clone()).unwrap();
    r.processes = SPREAD;
    r.cells = w.cells.clone();
    w.run(300, 1);
    for _ in 0..300 {
        r.advance_reference(1);
    }
    println!("e19 c15 blob with the process off, 300 steps: fullest cell {}", w.cells[..512].iter().max().unwrap());
    assert!(w.cells == r.cells, "the water differs from law L1 alone");
    // a piece of no weight does not move
    let mut p = l11_alone(true, X0, Y0, R0, 0).unwrap();
    p.processes &= !CIRCULATE;
    p.run(1000, 1);
    println!("e19 c15 piece with the process off: {:?} cut short {}", (p.pieces[0].x, p.pieces[0].y), p.cut_short);
    assert_eq!((p.pieces[0].x, p.pieces[0].y), (X0, Y0));
    assert_eq!(p.cut_short, 0);
    // the same world with the flow on does move it
    let mut q = l11_alone(true, X0, Y0, R0, 0).unwrap();
    q.run(1000, 1);
    assert_ne!((q.pieces[0].x, q.pieces[0].y), (X0, Y0));
}

#[test]
fn e19_extra_measured_deep_still_matches_the_program() {
    // `L11.py deep`: for each column 113,316,497 and 1,741,098,029 of 16,000,000,000; the world
    // is 500 columns of the same (nothing moves across)
    let mut w = l11_build("deep_still").unwrap();
    for (n, want) in [(20_000u64, 113_316_497i128), (60_000, 1_741_098_029)] {
        run_to(&mut w, n);
        let top: i128 = w.cells[..64 * 500].iter().map(|v| *v as i128).sum();
        println!("e19 deep_still step {}: the top 64 rows hold {} of {}", n, top, w.total(0));
        assert_eq!(top, want * 500, "step {}", n);
        assert_eq!(w.total(0), 16_000_000_000 * 500);
    }
}

#[test]
fn e19_names() {
    for n in L11_NAMES {
        l11_build(n).unwrap();
    }
    assert!(l11_build("nothing").is_err());
}
