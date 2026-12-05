// Build B024: the genome and its network (law L12). Tests 1 to 14 of
// docs/plan/builds/B024-the-genome-and-its-network.md. Every figure is copied from
// docs/spec/worked/L12-figures.txt (what `python L12.py all` printed) or from L12.py.
use fickle_engine::cases::{new_world, NewWorld, Way};
use fickle_engine::divide::Event;
use fickle_engine::genome::{self, Gene, Patterns, DK0, DIV_ON, GMAX, LOG0, MK_DIV, TH_DIV};
use fickle_engine::record::accounts;
use fickle_engine::save::{load, save, to_bytes};
use fickle_engine::world::{World, DIVIDE, GENOME};
use std::collections::BTreeMap;
use std::sync::OnceLock;

const DIR: &str = "D:/Work/Delpat/builds/tmp/b024";

fn fnv(b: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for x in b {
        h ^= *x as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

/// Test 1: strength.
#[test]
fn b24_test1_strength() {
    let by: Vec<i64> = (0..8u32).map(|d| genome::strength(((1u32 << d) - 1) as u16, 0)).collect();
    assert_eq!(by, vec![1024, 256, 64, 16, 4, 1, 0, 0]);
    let some = (0..=65535u32).filter(|p| genome::strength(*p as u16, 0) > 0).count();
    let strong = (0..=65535u32).filter(|p| genome::strength(*p as u16, 0) >= 16).count();
    assert_eq!((some, strong), (6885, 697));
}

/// Test 2: the placed patterns.
#[test]
fn b24_test2_the_placed_patterns() {
    // seed: drawn again, least distance, pairs with some strength (of 276)
    for (seed, again, pairs) in [(1u64, 3u64, 24usize), (2, 2, 28), (3, 1, 25)] {
        let p = genome::place(seed);
        let al: Vec<u16> = p.reads.iter().chain(p.acts.iter()).copied().collect();
        assert_eq!(al.len(), 24);
        let mut least = 99;
        let mut some = 0;
        for i in 0..24 {
            for j in 0..i {
                let b = genome::bits(al[i], al[j]);
                least = least.min(b);
                if b <= 5 {
                    some += 1;
                }
            }
        }
        println!("b24 t2: seed {} again {} least {} pairs {}", seed, p.again, least, some);
        assert_eq!((p.again, least, some), (again, 4, pairs), "seed {}", seed);
    }
    // the 24 patterns of seed 1, as `place(1)` of L12.py returns them
    let p = genome::place(1);
    assert_eq!(p.reads, [22540, 54114, 63876, 38908, 28806, 26209, 26414, 20302, 32680, 62999, 55699, 26897, 38002]);
    assert_eq!(p.acts, [3592, 35323, 33072, 52779, 48324, 23087, 21329, 43105, 54004, 5782, 13109]);
}

/// Test 3: logarithms (and the dividing gene's basal level).
#[test]
fn b24_test3_logarithms() {
    for (v, l, r) in [(315_000_000_000i64, 2441i64, 905i64), (157_500_000_000, 2377, 841), (100_000_000_000, 2333, 797), (268_435_456, 1792, 256)] {
        assert_eq!(genome::ilog(v), l, "{}", v);
        assert_eq!(genome::clamp(genome::ilog(v) - LOG0, 0, 1024), r, "{}", v);
    }
    // th_for gives the basal level the starting genome writes as a number, and at a reading of 905
    // the dividing gene's expression is 69
    assert_eq!(genome::th_for(DK0, DIV_ON, 3, 905, MK_DIV), -14411);
    assert_eq!(TH_DIV, -14411);
    assert_eq!(TH_DIV + 16 * 905, 69);
}

/// `settle()` of L12.py: the tick's arithmetic for a bare genome in a unit whose built B grows by
/// `grow` / 65,536 a tick and whose expression is fixed at its basal levels.
fn settle(gs: &[Gene], grow: i64) -> Vec<i64> {
    let mut b: i64 = 1 << 36;
    let xs: Vec<i64> = gs.iter().map(|g| genome::clamp(g.th as i64, 0, 1024)).collect();
    let es: Vec<i64> = xs.iter().zip(gs).map(|(x, g)| x * g.mk as i64).collect();
    let tot: i64 = es.iter().sum::<i64>().max(1);
    let mut p: Vec<i64> = es.iter().map(|e| ((b as i128 * *e as i128) / tot as i128) as i64).collect();
    // L12.py runs 3,000 ticks, where B (doubling in 46 ticks) passes 2^100; here B stays inside the
    // engine's 64 bits, so the run is 1,000 ticks (B near 2^58), by when every share has long settled
    for _ in 0..1000 {
        b += ((b as i128 * grow as i128) >> 16) as i64;
        let lost: Vec<i64> = p.iter().zip(gs).map(|(q, g)| (q * g.dk as i64) >> 10).collect();
        p = genome::remake(&p, b, &xs, gs, &lost).0;
    }
    genome::shares(&p, b)
}

/// Test 4: the tick's arithmetic on a bare genome.
#[test]
fn b24_test4_the_ticks_arithmetic_on_a_bare_genome() {
    let pat = genome::place(1);
    let g0 = genome::start_genome(&pat, 1);
    let work: Vec<Gene> = g0.iter().enumerate().filter(|(i, _)| *i != 6).map(|(_, g)| *g).collect();
    let mut want = vec![128i64; 6];
    want.extend([86, 85, 85]);
    assert_eq!(settle(&work, 986), want);
    assert_eq!(settle(&work, 0), want);
    let drives6 = |gs: &[Gene], s: &[i64]| -> Vec<i64> { (0..6).map(|k| genome::drive_of(gs, s, pat.acts[k])).collect() };
    let cases: Vec<(&str, Box<dyn Fn(&mut Vec<Gene>)>, Vec<i64>, Vec<i64>)> = vec![
        ("as written", Box::new(|_: &mut Vec<Gene>| {}), want.clone(), vec![128; 6]),
        ("one bit of the first gene's product", Box::new(|g: &mut Vec<Gene>| g[0].prod ^= 1), want.clone(), vec![32, 128, 128, 129, 128, 128]),
        ("first gene's basal level 512", Box::new(|g: &mut Vec<Gene>| g[0].th = 512), vec![68, 137, 137, 137, 137, 137, 92, 91, 91], vec![68, 137, 137, 137, 137, 137]),
        ("first gene's mk 129", Box::new(|g: &mut Vec<Gene>| g[0].mk = 129), vec![129, 128, 128, 128, 128, 128, 86, 85, 85], vec![129, 128, 128, 128, 128, 128]),
        ("first gene's mk 256", Box::new(|g: &mut Vec<Gene>| g[0].mk = 256), vec![228, 114, 114, 114, 114, 114, 76, 76, 76], vec![228, 114, 114, 114, 114, 114]),
        ("first gene's decay doubled", Box::new(|g: &mut Vec<Gene>| g[0].dk = 2 * DK0 as u16), vec![108, 131, 131, 131, 131, 131, 88, 87, 87], vec![108, 131, 131, 131, 131, 131]),
        ("one spare silenced", Box::new(|g: &mut Vec<Gene>| g[6].th = 0), vec![140, 140, 140, 140, 140, 140, 0, 93, 93], vec![140; 6]),
        (
            "all three spares silenced",
            Box::new(|g: &mut Vec<Gene>| {
                for x in g[6..].iter_mut() {
                    x.th = 0;
                }
            }),
            vec![171, 171, 171, 171, 171, 171, 0, 0, 0],
            vec![171; 6],
        ),
        (
            "a tenth gene that drives nothing",
            Box::new(|g: &mut Vec<Gene>| g.push(Gene::new(1024, &[], 0, 128, DK0))),
            vec![114, 114, 114, 114, 114, 114, 76, 76, 76, 114],
            vec![114; 6],
        ),
    ];
    for (name, f, shares, drives) in cases {
        let mut gs = work.clone();
        f(&mut gs);
        let s = settle(&gs, 986);
        assert_eq!(s, shares, "{}: shares", name);
        assert_eq!(drives6(&gs, &s), drives, "{}: drives", name);
    }
}

/// What a run of law L10's `growing` by its genome shows (2,000 steps).
struct Seen {
    w: World,
    /// pieces and built matter (in thousand millions) at steps 500, 1,000, 1,500 and 2,000
    at: Vec<(usize, i128)>,
    /// the step and the built matter of the parent, in thousand millions, of each division
    divisions: Vec<(u64, i64)>,
    drives: Vec<i64>,
    shares: Vec<i64>,
    /// bounds and accounts held at every step
    kept: bool,
}

fn run_growing(light: i64, change: Option<&dyn Fn(&Patterns, u64, &mut Vec<Gene>)>) -> Seen {
    let mut w = genome::growing_by_genome(light, change);
    w.log_events = true;
    let acc0 = accounts(&w);
    let (mut at, mut divisions, mut kept) = (Vec::new(), Vec::new(), true);
    while w.step < 2000 {
        if w.step % 32 == 0 {
            // what the tick makes of the parts: no part below 0, and the parts add up to at most the built B
            let mut c = w.clone();
            genome::network(&mut c);
            kept &= genome::bounds_hold(&c);
        }
        w.run(1, 1);
        for e in std::mem::take(&mut w.events) {
            if let Event::Divide { step, bf, bb, .. } = e {
                divisions.push((step, (bf + bb) / 1_000_000_000));
            }
        }
        kept &= accounts(&w) == acc0;
        if w.step % 500 == 0 {
            let built: i128 = w.chem.iter().map(|c| c.built.iter().sum::<i64>() as i128).sum();
            at.push((w.pieces.len(), built / 1_000_000_000));
        }
    }
    let i = (0..w.pieces.len()).min_by_key(|i| w.pieces[*i].n).unwrap();
    let drives = genome::piece_drives(&w, i).to_vec();
    let shares = genome::piece_shares(&w, i);
    println!(
        "b24: at {:?} divisions {:?} drives {:?} shares {:?} spent {} cut {}",
        at, divisions, drives, shares, w.gspent, w.gcut
    );
    Seen { w, at, divisions, drives, shares, kept }
}

fn dim() -> &'static Seen {
    static R: OnceLock<Seen> = OnceLock::new();
    R.get_or_init(|| run_growing(4, None))
}

fn check(s: &Seen, at: [(usize, i128); 4], div: (u64, i64), drives: Vec<i64>, shares: Vec<i64>, spent: i64, cut: u64) {
    assert_eq!(s.at, at.to_vec());
    assert_eq!(s.divisions, vec![div]);
    assert_eq!(s.drives, drives);
    assert_eq!(s.shares, shares);
    assert_eq!((s.w.gspent, s.w.gcut), (spent, cut));
}

/// Test 5: the growing case by its genome.
#[test]
fn b24_test5_the_growing_case_by_its_genome() {
    let mut d = vec![128; 6];
    d.extend([0; 5]);
    let mut sh = vec![128; 6];
    sh.extend([0, 86, 85, 85]);
    check(dim(), [(1, 303), (1, 312), (2, 325), (2, 340)], (1216, 318), d, sh, 74_362_826_138, 1);
}

/// Test 6: a gene that drives nothing.
#[test]
fn b24_test6_a_gene_that_drives_nothing() {
    let useless = |pat: &Patterns, seed: u64, gs: &mut Vec<Gene>| gs.push(Gene::new(1024, &[], genome::spare(pat, seed, 9), 128, DK0));
    let s = run_growing(4, Some(&useless));
    let mut d = vec![114; 6];
    d.extend([0; 5]);
    let mut sh = vec![114; 6];
    sh.extend([0, 76, 75, 75, 114]);
    check(&s, [(1, 300), (1, 309), (2, 323), (2, 341)], (1344, 318), d, sh, 69_900_216_012, 1);
}

/// Test 7: the three spare genes silenced; and the bright case by its genome.
#[test]
fn b24_test7_spares_silenced_and_the_bright_case() {
    let lean = |_: &Patterns, _: u64, gs: &mut Vec<Gene>| {
        for g in gs[7..].iter_mut() {
            g.th = 0;
        }
    };
    let s = run_growing(4, Some(&lean));
    let mut d = vec![171; 6];
    d.extend([0; 5]);
    let mut sh = vec![171; 6];
    sh.extend([0, 0, 0, 0]);
    check(&s, [(1, 311), (2, 318), (2, 322), (2, 327)], (608, 313), d, sh, 66_860_957_160, 9);
    let s = run_growing(16, None);
    let mut d = vec![128; 6];
    d.extend([0; 5]);
    let mut sh = vec![128; 6];
    sh.extend([0, 86, 85, 85]);
    check(&s, [(2, 329), (2, 368), (2, 413), (2, 464)], (256, 311), d, sh, 65_138_072_300, 1);
}

/// Test 8: the accounts and the bounds, in test 5's run, at every step and every tick.
#[test]
fn b24_test8_the_accounts_and_the_bounds() {
    assert!(dim().kept, "an account changed, or a part passed its bounds, in test 5's run");
}

// The fingerprints (FNV-1a over the bytes) of the file `fe new-world` made, and of the end file of
// 3,000 steps from it, before this build (those of build B023's test 4: the same small world).
const FP_START: u64 = 0x9038903a01ad9376;
const FP_END: u64 = 0xf0ba128d4e2418c0;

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
        axis: Way::Up,
        turn: false,
    }
}

/// Test 9: nothing changed by default.
#[test]
fn b24_test9_nothing_changed_by_default() {
    let mut w = new_world(&np()).unwrap();
    assert_eq!(w.processes & GENOME, 0);
    let b = to_bytes(&w);
    assert_eq!(fnv(&b), FP_START);
    w.run(3000, 1);
    assert_eq!(fnv(&to_bytes(&w)), FP_END);
}

fn genome_world() -> World {
    let mut q = np();
    q.divide_at = 0;
    genome::new_world_genome(&q).unwrap()
}

struct Big {
    w: World,
    divisions: usize,
    wrong: Vec<String>,
}

fn run_big() -> Big {
    let mut w = genome_world();
    let acc0 = accounts(&w);
    w.log_events = true;
    let (mut divisions, mut wrong) = (0, Vec::new());
    while w.step < 3000 {
        // the parts of each piece, by number, as the division in this step sees them: after the tick
        let parts = |w: &World| -> BTreeMap<u64, Vec<i64>> {
            let mut m = BTreeMap::new();
            for (i, p) in w.pieces.iter().enumerate() {
                m.insert(p.n, w.gp[i * GMAX..(i + 1) * GMAX].to_vec());
            }
            m
        };
        let before = if w.step % 32 == 0 {
            let mut c = w.clone();
            genome::network(&mut c);
            parts(&c)
        } else {
            parts(&w)
        };
        w.run(1, 1);
        let after = parts(&w);
        for e in std::mem::take(&mut w.events) {
            if let Event::Divide { step, parent, back, .. } = e {
                divisions += 1;
                for g in 0..GMAX {
                    if after[&parent][g] + after[&back][g] != before[&parent][g] {
                        wrong.push(format!("step {} parent {} gene {}", step, parent, g));
                    }
                }
            }
        }
        for g in w.gid.iter() {
            if *g as usize > w.genomes.len() || *g == 0 {
                wrong.push(format!("step {}: a piece names genome {}", w.step, g));
            }
        }
    }
    assert_eq!(acc0, accounts(&w), "an account changed over the run");
    Big { w, divisions, wrong }
}

fn big() -> &'static Big {
    static R: OnceLock<Big> = OnceLock::new();
    R.get_or_init(run_big)
}

/// Test 10: a world of units with genomes.
#[test]
fn b24_test10_a_world_of_units_with_genomes() {
    let b = big();
    println!("b24 t10: divisions {} wrong {:?} pieces {}", b.divisions, b.wrong, b.w.pieces.len());
    assert!(b.divisions >= 4);
    assert!(b.wrong.is_empty());
    assert_eq!(b.w.genomes.len(), 1);
    assert_eq!(b.w.processes & GENOME, GENOME);
}

/// Test 11: repeatable on 1 and 4 threads.
#[test]
fn b24_test11_repeatable() {
    let a = big();
    let mut w = genome_world();
    w.run(3000, 4);
    assert!(to_bytes(&a.w) == to_bytes(&w));
}

/// Test 12: saved and loaded.
#[test]
fn b24_test12_saved_and_loaded() {
    std::fs::create_dir_all(DIR).unwrap();
    let f = format!("{}/t12.fkw", DIR);
    let mut w = genome_world();
    w.run(1000, 1);
    assert!(w.step % 32 != 0);
    save(&w, &f).unwrap();
    let mut v = load(&f).unwrap();
    let _ = std::fs::remove_file(&f);
    assert!(to_bytes(&v) == to_bytes(&w));
    v.run(2000, 1);
    let mut u = genome_world();
    u.run(3000, 1);
    assert!(to_bytes(&v) == to_bytes(&u));
}

fn fe_new(extra: &[&str], out: &str) -> std::process::Output {
    let mut a = vec![
        "new-world", "--width", "128", "--depth", "128", "--flow", "64,64,48,17,4", "--tds", "0", "--t0", "64000000000", "--ks", "48", "--kt",
        "6", "--kl", "3", "--light", "12000000000", "--dissolved", "3000000000", "--kd", "2304", "--seed", "1", "--units", "16", "--rows", "4,60",
    ];
    a.extend(extra);
    a.extend(["--out", out]);
    std::process::Command::new(env!("CARGO_BIN_EXE_fe")).args(a).output().unwrap()
}

/// Test 13: the refusals.
#[test]
fn b24_test13_refusals() {
    std::fs::create_dir_all(DIR).unwrap();
    let f = format!("{}/t13.fkw", DIR);
    let mut w = genome_world();
    w.processes &= !DIVIDE;
    save(&w, &f).unwrap();
    let e = load(&f).err().expect("a world with GENOME and without DIVIDE must not load");
    println!("b24 t13: {}", e);
    let w = genome_world();
    save(&w, &f).unwrap();
    assert!(load(&f).unwrap().processes & GENOME != 0);
    let _ = std::fs::remove_file(&f);
    // --genome start with --divide-at writes no file
    let g = format!("{}/t13-a.fkw", DIR);
    let _ = std::fs::remove_file(&g);
    let o = fe_new(&["--genome", "start", "--divide-at", "315000000000"], &g);
    println!("b24 t13: fe said {}", String::from_utf8_lossy(&o.stderr));
    assert!(!o.status.success());
    assert!(!std::path::Path::new(&g).exists());
    // --genome with any other name writes no file
    let o = fe_new(&["--genome", "other"], &g);
    println!("b24 t13: fe said {}", String::from_utf8_lossy(&o.stderr));
    assert!(!o.status.success());
    assert!(!std::path::Path::new(&g).exists());
    // --genome start alone writes the world the library makes
    let h = format!("{}/t13-b.fkw", DIR);
    let o = fe_new(&["--genome", "start"], &h);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    assert!(std::fs::read(&h).unwrap() == to_bytes(&genome_world()));
    let _ = std::fs::remove_file(&h);
}

/// Test 14: two genomes in one world.
#[test]
fn b24_test14_two_genomes_in_one_world() {
    std::fs::create_dir_all(DIR).unwrap();
    let (f, g) = (format!("{}/t14-a.fkw", DIR), format!("{}/t14-b.fkw", DIR));
    let o = fe_new(&["--genome", "start"], &f);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let o = std::process::Command::new(env!("CARGO_BIN_EXE_fe"))
        .args(["change", "--in", f.as_str(), "--every", "2", "--phase", "0", "--gene-th", "7,0", "--out", g.as_str()])
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    // refused, with no file: a gene the genome has not, a value out of range, a world with no genome
    let h = format!("{}/t14-c.fkw", DIR);
    for args in [["--gene-th", "10,0"], ["--gene-th", "7,40000"]] {
        let _ = std::fs::remove_file(&h);
        let o = std::process::Command::new(env!("CARGO_BIN_EXE_fe"))
            .args(["change", "--in", f.as_str(), "--every", "2", "--phase", "0", args[0], args[1], "--out", h.as_str()])
            .output()
            .unwrap();
        assert!(!o.status.success() && !std::path::Path::new(&h).exists(), "{:?}", args);
    }
    let mut plain = np();
    plain.units = 4;
    save(&new_world(&plain).unwrap(), &h).unwrap();
    let out = format!("{}/t14-d.fkw", DIR);
    let _ = std::fs::remove_file(&out);
    let o = std::process::Command::new(env!("CARGO_BIN_EXE_fe"))
        .args(["change", "--in", h.as_str(), "--every", "2", "--phase", "0", "--gene-th", "7,0", "--out", out.as_str()])
        .output()
        .unwrap();
    assert!(!o.status.success() && !std::path::Path::new(&out).exists());
    let _ = std::fs::remove_file(&h);

    let w0 = load(&g).unwrap();
    assert_eq!(w0.genomes.len(), 2);
    // the genome each unit of step 0 carries, and whether it was changed
    let root_gid: BTreeMap<u64, u32> = w0.pieces.iter().enumerate().map(|(i, p)| (p.n, w0.gid[i])).collect();
    let changed: BTreeMap<u64, bool> = root_gid.iter().map(|(n, g)| (*n, *g == 2)).collect();
    assert_eq!(changed.values().filter(|c| **c).count(), 8);
    let root: BTreeMap<u64, u64> = root_gid.keys().map(|n| (*n, *n)).collect();
    let run = |threads: usize, track: bool| -> (World, BTreeMap<u64, u64>) {
        let mut w = load(&g).unwrap();
        if !track {
            w.run(3000, threads);
            return (w, BTreeMap::new());
        }
        w.log_events = true;
        let mut root = root.clone();
        let acc0 = accounts(&w);
        while w.step < 3000 {
            w.run(1, threads);
            for e in std::mem::take(&mut w.events) {
                match e {
                    Event::Divide { parent, back, .. } => {
                        let r = root[&parent];
                        root.insert(back, r);
                    }
                    Event::Remove { n, .. } => {
                        root.remove(&n);
                    }
                    Event::Refuse { .. } => {}
                }
            }
        }
        assert_eq!(acc0, accounts(&w), "an account changed over the run");
        (w, root)
    };
    let (w, root) = run(1, true);
    // The tick's shares are P / B of the tick; step 3,000 is 24 steps after the tick at 2,976, and the
    // piece's B has moved since (the unchanged units then read 129 at gene 0 to 5, from the engine's
    // run), so the shares are read as the tick makes them from the pieces as they stand at 3,000.
    let mut wt = w.clone();
    genome::network(&mut wt);
    let mut most = 0i64;
    let mut changed_n = 0;
    for (i, p) in w.pieces.iter().enumerate() {
        let r0 = root[&p.n];
        assert_eq!(w.gid[i], root_gid[&r0], "piece {} does not carry the genome of the unit {} it descends from", p.n, r0);
        let sh = genome::piece_shares(&wt, i);
        if changed[&r0] {
            changed_n += 1;
            assert!(sh[7] <= 86, "a changed unit holds {} of gene 7", sh[7]);
            most = most.max(*sh[..6].iter().max().unwrap());
        } else {
            assert!(sh[..6].iter().all(|s| *s == 127 || *s == 128), "an unchanged unit holds {:?}", sh);
        }
    }
    println!("b24 t14: pieces {} changed {} greatest working share of a changed unit {}", w.pieces.len(), changed_n, most);
    assert!(most >= 130, "no changed unit reaches 130; the greatest working share seen is {}", most);
    let (w4, _) = run(4, false);
    assert!(to_bytes(&w) == to_bytes(&w4));
    for x in [&f, &g] {
        let _ = std::fs::remove_file(x);
    }
}

/// Test 15: the case of `python L12.py short`: a unit whose built B fell since its last tick.
#[test]
fn b24_test15_a_unit_that_cannot_pay() {
    let mut gs: Vec<Gene> = (0..6).map(|_| Gene::new(1024, &[], 0, 128, 4)).collect();
    gs.push(Gene::new(1024, &[], 0, MK_DIV, 1024));
    gs.push(Gene::new(1024, &[], 0, 86, 4));
    gs.push(Gene::new(1024, &[], 0, 85, 4));
    gs.push(Gene::new(1024, &[], 0, 85, 4));
    let mut p: Vec<i64> = vec![11280775; 6];
    p.extend([0, 7579263, 7491136, 7491136]);
    let xs: Vec<i64> = vec![1024, 1024, 1024, 1024, 1024, 1024, 0, 1024, 1024, 1024];
    let b = 88160329i64;
    assert_eq!(p.iter().sum::<i64>(), 90_246_185);
    // (usable energy, cost taken, energy after, cut short, the parts add up to)
    let want = [(100i64, 12i64, 88i64, 0u8, 88_160_327i64), (12, 12, 0, 0, 88_160_327), (11, 0, 11, 1, 88_160_322), (9, 0, 9, 2, 88_160_321), (1, 0, 1, 1, 88_160_323), (0, 0, 0, 1, 88_160_327)];
    for (e, cost, after, cut, sum) in want {
        let (q, c, k) = genome::tick_parts(&p, b, e, &xs, &gs);
        assert_eq!((c, e - c, k, q.iter().sum::<i64>()), (cost, after, cut, sum), "usable energy {}", e);
    }
    // the loop
    let (mut n, mut third) = (0u64, 0u64);
    let tot: i64 = gs.iter().zip(&xs).map(|(g, x)| x * g.mk as i64).sum();
    let mut b0 = 90_000_000i64;
    while b0 < 90_002_000 {
        for fall in [0i64, 3, 900_000, 2_085_856] {
            let p0: Vec<i64> = gs.iter().zip(&xs).map(|(g, x)| (b0 * x * g.mk as i64) / tot).collect();
            for e in 0..40 {
                let (q, c, k) = genome::tick_parts(&p0, b0 - fall, e, &xs, &gs);
                n += 1;
                third += (k == 2) as u64;
                assert!(c <= e && q.iter().all(|v| *v >= 0) && q.iter().sum::<i64>() <= b0 - fall, "b0 {} fall {} e {}", b0, fall, e);
            }
        }
        b0 += 7;
    }
    assert_eq!((n, third), (45_760, 10));
}
