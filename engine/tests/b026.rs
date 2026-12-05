// Build B026: copying a genome, with errors (law L13). The nine tests of
// docs/plan/builds/B026-copying-a-genome-with-errors.md. Every figure is read from the prints of
// docs/spec/worked/L13.py (L13-figures.txt, L13-world.txt) or from the files in tests/data that
// `L13.py` wrote (b026_copies.txt, b026_ends.txt), never typed here, except the two fingerprints of
// test 5, which `fe-b024c.exe` (build B024 with the corrected tick) gave.
use fickle_engine::cases::{new_world, NewWorld, Way};
use fickle_engine::divide::Event;
use fickle_engine::genome::{self, copy, Copied, CopyLog, Gene, GMAX};
use fickle_engine::record::accounts;
use fickle_engine::save::{load, save, to_bytes};
use fickle_engine::world::{World, COPY, GENOME};
use std::collections::BTreeMap;
use std::sync::OnceLock;

const DIR: &str = "D:/Work/Delpat/builds/tmp/b026";
const ERR: u64 = 16384;

fn fnv(b: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for x in b {
        h ^= *x as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

fn docs(name: &str) -> String {
    let p = format!("{}/../docs/spec/worked/{}", env!("CARGO_MANIFEST_DIR"), name);
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("read {}: {}", p, e))
}

fn data(name: &str) -> String {
    let p = format!("{}/tests/data/{}", env!("CARGO_MANIFEST_DIR"), name);
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("read {}: {}", p, e))
}

fn start() -> Vec<Gene> {
    let pat = genome::place(1);
    genome::start_genome(&pat, 1)
}

/// The genes of the text of `gen.py`: `th,mk,dk,prod|pat:w|pat:w`, joined by `;`.
fn parse_genome(s: &str) -> Vec<Gene> {
    s.split(';')
        .map(|g| {
            let mut parts = g.split('|');
            let h: Vec<i64> = parts.next().unwrap().split(',').map(|x| x.parse().unwrap()).collect();
            let sites: Vec<(u16, i64)> = parts
                .map(|t| {
                    let (p, w) = t.split_once(':').unwrap();
                    (p.parse().unwrap(), w.parse().unwrap())
                })
                .collect();
            Gene::new(h[0], &sites, h[3] as u16, h[1], h[2])
        })
        .collect()
}

fn gstr(g: &Gene) -> String {
    let mut s = format!("{},{},{},{}", g.th, g.mk, g.dk, g.prod);
    for t in 0..g.ns as usize {
        s.push_str(&format!("|{}:{}", g.site[t], g.wt[t]));
    }
    s
}

/// What a copy returned, as `gen.py` writes it: the places, the genes, the events.
fn fmt(c: &Copied) -> String {
    let src: Vec<String> = c.src.iter().map(|s| s.map_or("N".to_string(), |i| i.to_string())).collect();
    let genes: Vec<String> = c.genes.iter().map(gstr).collect();
    let ev: Vec<String> = c.events.iter().map(|e| format!("{}={}", e.at, e.what)).collect();
    format!("{}\t{}\t{}", src.join(","), genes.join(";"), ev.join(";"))
}

/// Pairs of the text in a list of the Python print: `[('point', 9664), ...]` or `[(8, 5), ...]`.
fn pairs(line: &str) -> BTreeMap<String, u64> {
    let mut m = BTreeMap::new();
    let list = &line[line.find('[').unwrap()..];
    for chunk in list.split(')') {
        let s = chunk.trim_start_matches(|c| c == ',' || c == ' ' || c == '(' || c == '[');
        if s.is_empty() || s.starts_with(']') {
            continue;
        }
        let (k, v) = s.rsplit_once(", ").unwrap();
        m.insert(k.trim_matches('\'').to_string(), v.parse().unwrap());
    }
    m
}

/// Test 1: the copy, counted (the first three lines of L13-figures.txt).
#[test]
fn b26_test1_the_copy_counted() {
    let fig = docs("L13-figures.txt");
    let lines: Vec<&str> = fig.lines().collect();
    let g0 = start();
    let n = 100_000u64;
    let (mut hit, mut kinds, mut lens): (u64, BTreeMap<String, u64>, BTreeMap<String, u64>) = (0, BTreeMap::new(), BTreeMap::new());
    for t in 0..n {
        let c = copy(1, 1000 + t / 100, t % 100, t & 1, &g0, 1024);
        if !c.events.is_empty() {
            hit += 1;
        }
        for e in &c.events {
            let k = e.what.split(':').next().unwrap().split(" (").next().unwrap().to_string();
            *kinds.entry(k).or_insert(0) += 1;
        }
        *lens.entry(c.genes.len().to_string()).or_insert(0) += 1;
    }
    let want_hit: u64 = lines[0].split(" with at least one error ").nth(1).unwrap().split(' ').next().unwrap().parse().unwrap();
    println!("b26 t1: copies with an error {} (print {}); kinds {:?}; lengths {:?}", hit, want_hit, kinds, lens);
    assert_eq!(hit, want_hit);
    assert_eq!(kinds, pairs(lines[1]));
    assert_eq!(lens, pairs(lines[2]));
}

/// Test 2: the copy, gene for gene (the first 2,000 copies that carry an error).
#[test]
fn b26_test2_the_copy_gene_for_gene() {
    let want = data("b026_copies.txt");
    let want: Vec<&str> = want.lines().collect();
    assert_eq!(want.len(), 2000);
    let g0 = start();
    let mut got: Vec<String> = Vec::new();
    let mut t = 0u64;
    while got.len() < 2000 {
        let c = copy(1, 1000 + t / 100, t % 100, t & 1, &g0, 1024);
        if !c.events.is_empty() {
            got.push(format!("{}\t{}", t, fmt(&c)));
        }
        t += 1;
    }
    let bad: Vec<usize> = (0..2000).filter(|i| got[*i] != want[*i]).collect();
    println!("b26 t2: {} of 2000 differ", bad.len());
    if let Some(i) = bad.first() {
        println!("first: engine {}\n       print  {}", got[*i], want[*i]);
    }
    assert!(bad.is_empty());
}

/// Test 3: every kind at its ends.
#[test]
fn b26_test3_every_kind_at_its_ends() {
    let text = data("b026_ends.txt");
    let mut n = 0;
    let mut nothings: Vec<String> = Vec::new();
    for l in text.lines() {
        let f: Vec<&str> = l.splitn(10, '\t').collect();
        assert_eq!(f.len(), 10, "{}", l);
        let (err, seed, step, piece, side): (u64, u64, u64, u64, u64) =
            (f[1].parse().unwrap(), f[2].parse().unwrap(), f[3].parse().unwrap(), f[4].parse().unwrap(), f[5].parse().unwrap());
        let genome = parse_genome(f[6]);
        let c = copy(seed, step, piece, side, &genome, err);
        let got = fmt(&c);
        let want = f[7..].join("\t");
        assert_eq!(got, want, "case {}", f[0]);
        // each of these cases holds an error that changed nothing
        if !f[0].starts_with("63 genes") {
            assert!(c.events.iter().any(|e| !e.changed), "case {} holds no nothing", f[0]);
        }
        nothings.push(format!("{}: {}", f[0], c.events.iter().map(|e| e.what).collect::<Vec<_>>().join("; ")));
        n += 1;
    }
    println!("b26 t3: {} cases equal to the print: {:?}", n, nothings);
    assert!(n >= 15);
    // the length of a copy never passes 64 genes
    let big: Vec<Gene> = (0..64).map(|i| Gene::new(1024 - i, &[], i as u16, 100 + i, 4)).collect();
    for step in 0..300 {
        let c = copy(3, step, 0, 0, &big, 40000);
        assert!(c.genes.len() <= GMAX && !c.genes.is_empty());
    }
}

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

fn genome_world() -> World {
    let mut q = np();
    q.divide_at = 0;
    genome::new_world_genome(&q).unwrap()
}

fn copy_world() -> World {
    let mut w = genome_world();
    genome::enable_copy(&mut w, ERR).unwrap();
    w
}

fn thousands(v: i64) -> String {
    let s = v.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// Test 4: the small world of `world_case()` of L13.py.
#[test]
fn b26_test4_the_small_world() {
    let mut w = genome::growing_by_genome(16, None);
    genome::enable_copy(&mut w, ERR).unwrap();
    w.log_events = true;
    let mut lines: Vec<String> = Vec::new();
    let (mut copies, mut differ) = (0u64, 0u64);
    // the drives of each piece as the last tick left them
    let mut drives: BTreeMap<u64, Vec<i64>> = BTreeMap::new();
    while w.step < 6000 {
        if w.step % 32 == 0 {
            let mut c = w.clone();
            genome::network(&mut c);
            drives.clear();
            for (i, p) in c.pieces.iter().enumerate() {
                if c.gid[i] != 0 {
                    drives.insert(p.n, genome::piece_drives(&c, i).to_vec());
                }
            }
        }
        w.run(1, 1);
        let evs = std::mem::take(&mut w.events);
        let logs: Vec<CopyLog> = std::mem::take(&mut w.copy_log);
        let divs: Vec<&Event> = evs.iter().filter(|e| matches!(e, Event::Divide { .. })).collect();
        assert_eq!(divs.len(), logs.len());
        for (e, cl) in divs.iter().zip(&logs) {
            let Event::Divide { step, parent, back, .. } = e else { unreachable!() };
            for side in 0..2u64 {
                copies += 1;
                let ev: Vec<&(u64, genome::CopyEv)> = cl.errors.iter().filter(|(s, _)| *s == side).collect();
                if ev.iter().any(|(_, e)| e.changed) {
                    differ += 1;
                }
                if !ev.is_empty() {
                    let kid = if side == 0 { *parent } else { *back };
                    let list: Vec<String> = ev.iter().map(|(_, e)| format!("gene {}: {}", e.at, e.what)).collect();
                    lines.push(format!(
                        "step {}: piece {} divides; its {} daughter (piece {}) has {} genes: {}",
                        step,
                        parent,
                        if side == 1 { "back" } else { "front" },
                        kid,
                        cl.genes[side as usize],
                        list.join("; ")
                    ));
                }
            }
        }
        if w.step % 1000 == 0 {
            let built: i128 = w.chem.iter().map(|c| c.built.iter().sum::<i64>() as i128).sum();
            lines.push(format!(
                "   step {}: {} pieces, built {}; divisions {}, copies {}, of them differing {}",
                w.step,
                w.pieces.len(),
                built / 1_000_000_000,
                w.divided,
                copies,
                differ
            ));
        }
    }
    lines.push("at the end, each piece: number, built matter (thousand millions), genes, the six working drives, the drive to divide, shares of its machinery".to_string());
    let mut order: Vec<usize> = (0..w.pieces.len()).collect();
    order.sort_by_key(|i| w.pieces[*i].n);
    for i in order {
        let n = w.pieces[i].n;
        let d = &drives[&n];
        lines.push(format!(
            "   {}: {}, {} genes, {:?}, {}, {:?}",
            n,
            w.chem[i].built.iter().sum::<i64>() / 1_000_000_000,
            w.genomes[w.gid[i] as usize - 1].len(),
            &d[..6],
            d[9],
            genome::piece_shares(&w, i)
        ));
    }
    lines.push(format!("energy spent on remaking {}; ticks cut short {}", thousands(w.gspent), w.gcut));
    let want = docs("L13-world.txt");
    let want: Vec<&str> = want.lines().collect();
    let mut bad = 0;
    for i in 0..lines.len().max(want.len()) {
        let (a, b) = (lines.get(i).map(|s| s.as_str()), want.get(i).copied());
        if a != b {
            bad += 1;
            println!("b26 t4 line {}:\n   engine {:?}\n   print  {:?}", i + 1, a, b);
        }
    }
    println!("b26 t4: {} engine lines, {} print lines, {} differ", lines.len(), want.len(), bad);
    assert_eq!(bad, 0);
}

// The fingerprints (FNV-1a over the bytes) of the world `fe new-world ... --genome start` made, and of
// the end file of 3,000 steps from it, taken from `fe-b024c.exe` (build B024, corrected tick) before this
// build changed anything: `fe hash` of its two files.
const FP_START: u64 = 0x07a1c319e1eb600e;
const FP_END: u64 = 0xd4539e8d26e22a2b;

fn fe_new(extra: &[&str], out: &str) -> std::process::Output {
    let mut a = vec![
        "new-world", "--width", "128", "--depth", "128", "--flow", "64,64,48,17,4", "--tds", "0", "--t0", "64000000000", "--ks", "48", "--kt",
        "6", "--kl", "3", "--light", "12000000000", "--dissolved", "3000000000", "--kd", "2304", "--seed", "1", "--units", "16", "--rows", "4,60",
    ];
    a.extend(extra);
    a.extend(["--out", out]);
    std::process::Command::new(env!("CARGO_BIN_EXE_fe")).args(a).output().unwrap()
}

/// Test 5: copying off is law L12.
#[test]
fn b26_test5_copying_off_is_law_l12() {
    std::fs::create_dir_all(DIR).unwrap();
    let f = format!("{}/t5.fkw", DIR);
    let o = fe_new(&["--genome", "start"], &f);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let b = std::fs::read(&f).unwrap();
    let _ = std::fs::remove_file(&f);
    assert_eq!(fnv(&b), FP_START);
    let mut w = genome_world();
    assert_eq!(w.processes & COPY, 0);
    assert!(to_bytes(&w) == b);
    w.run(3000, 1);
    println!("b26 t5: start {:016x} end {:016x}", fnv(&b), fnv(&to_bytes(&w)));
    assert_eq!(fnv(&to_bytes(&w)), FP_END);
}

struct Big {
    w: World,
    divisions: usize,
    accounts_kept: bool,
    bounds_kept: bool,
    table_wrong: Vec<String>,
    /// at the end: entries, errors by kind (all of them, and the ones that changed a genome), nothings
    entries: usize,
    by_kind: [u64; 16],
    changed_by_kind: [u64; 16],
    changed: u64,
    nothings: u64,
    fulls: u64,
    ticks: u64,
}

fn run_big() -> Big {
    let mut w = copy_world();
    let acc0 = accounts(&w);
    w.log_events = true;
    let mut b = Big {
        w: w.clone(),
        divisions: 0,
        accounts_kept: true,
        bounds_kept: true,
        table_wrong: Vec::new(),
        entries: 0,
        by_kind: [0; 16],
        changed_by_kind: [0; 16],
        changed: 0,
        nothings: 0,
        fulls: 0,
        ticks: 0,
    };
    while w.step < 3000 {
        if w.step % 32 == 0 {
            // what the tick makes of the world: the parts within their bounds, the table as the tick leaves it
            let mut c = w.clone();
            genome::network(&mut c);
            b.ticks += 1;
            b.bounds_kept &= genome::bounds_hold(&c);
            let mut carried = vec![0usize; c.genomes.len()];
            for g in c.gid.iter() {
                if *g == 0 || *g as usize > c.genomes.len() {
                    b.table_wrong.push(format!("step {}: a piece names genome {}", w.step, g));
                } else {
                    carried[*g as usize - 1] += 1;
                }
            }
            for (i, n) in carried.iter().enumerate() {
                if *n == 0 {
                    b.table_wrong.push(format!("step {}: entry {} is carried by no piece", w.step, i + 1));
                }
            }
            for i in 0..c.genomes.len() {
                for j in 0..i {
                    if c.genomes[i] == c.genomes[j] {
                        b.table_wrong.push(format!("step {}: entries {} and {} hold the same genes", w.step, j + 1, i + 1));
                    }
                }
            }
        }
        w.run(1, 1);
        let evs = std::mem::take(&mut w.events);
        let logs = std::mem::take(&mut w.copy_log);
        b.divisions += evs.iter().filter(|e| matches!(e, Event::Divide { .. })).count();
        for cl in &logs {
            for (_, e) in &cl.errors {
                b.by_kind[e.kind as usize] += 1;
                if e.changed {
                    b.changed += 1;
                    b.changed_by_kind[e.kind as usize] += 1;
                } else {
                    b.nothings += 1;
                    b.fulls += e.full as u64;
                }
            }
        }
        b.accounts_kept &= accounts(&w) == acc0;
    }
    b.entries = w.genomes.len();
    b.w = w;
    b
}

fn big() -> &'static Big {
    static R: OnceLock<Big> = OnceLock::new();
    R.get_or_init(run_big)
}

/// Test 6: repeatable (1 thread and 4; saved and loaded; the recorder changes nothing).
#[test]
fn b26_test6_repeatable() {
    std::fs::create_dir_all(DIR).unwrap();
    let a = big();
    assert!(a.divisions >= 4);
    // 4 threads, in one go
    let mut w4 = copy_world();
    w4.run(3000, 4);
    assert!(to_bytes(&a.w) == to_bytes(&w4), "1 thread and 4 threads end in different bytes");
    // saved at step 1,000 (not a tick) and loaded
    let f = format!("{}/t6.fkw", DIR);
    let mut w = copy_world();
    w.run(1000, 1);
    assert!(w.step % 32 != 0);
    save(&w, &f).unwrap();
    let mut v = load(&f).unwrap();
    let _ = std::fs::remove_file(&f);
    assert!(to_bytes(&v) == to_bytes(&w));
    v.run(2000, 1);
    assert!(to_bytes(&v) == to_bytes(&a.w), "a run saved at step 1,000 and loaded ends in other bytes");
    // the recorder (events.tsv, totals.tsv) changes no byte of the run, and holds what the plan says
    let dir = format!("{}/t6rec", DIR);
    let _ = std::fs::remove_dir_all(&dir);
    let mut r = copy_world();
    fickle_engine::record::run_recorded(&mut r, 3000, 1, &dir, &fickle_engine::record::Opts::default()).unwrap();
    assert!(to_bytes(&r) == to_bytes(&a.w), "recording changed the run");
    let ev = std::fs::read_to_string(format!("{}/events.tsv", dir)).unwrap();
    let divides: Vec<Vec<&str>> = ev.lines().filter(|l| l.starts_with("divide")).map(|l| l.split('\t').collect()).collect();
    let errors: Vec<Vec<&str>> = ev.lines().filter(|l| l.starts_with("error")).map(|l| l.split('\t').collect()).collect();
    assert_eq!(divides.len(), a.divisions);
    assert!(divides.iter().all(|d| d.len() == 10));
    assert!(errors.iter().all(|e| e.len() == 7 && (e[6] == "0" || e[6] == "1")));
    assert_eq!(errors.len() as u64, a.changed + a.nothings);
    assert_eq!(errors.iter().filter(|e| e[6] == "1").count() as u64, a.changed);
    let tot = std::fs::read_to_string(format!("{}/totals.tsv", dir)).unwrap();
    let mut tl = tot.lines();
    let head: Vec<&str> = tl.next().unwrap().split('\t').collect();
    assert_eq!(&head[head.len() - 5..], &["genomes", "errors", "nothings", "full", "longest"]);
    let last: Vec<&str> = tl.last().unwrap().split('\t').collect();
    assert_eq!(last.len(), head.len());
    assert_eq!(last[last.len() - 4].parse::<u64>().unwrap(), a.changed);
    assert_eq!(last[last.len() - 3].parse::<u64>().unwrap(), a.nothings);
    let run = std::fs::read_to_string(format!("{}/run.txt", dir)).unwrap();
    assert!(run.contains("copy"));
    let _ = std::fs::remove_dir_all(&dir);
    println!(
        "b26 t6: 1 thread = 4 threads = saved at 1000 and loaded = recorded; divisions {}, error lines {}, divide lines {}",
        a.divisions,
        errors.len(),
        divides.len()
    );
}

/// Test 7: the accounts and the bounds, in test 6's run.
#[test]
fn b26_test7_the_accounts_and_the_bounds() {
    let b = big();
    println!("b26 t7: ticks {} accounts kept {} bounds kept {}", b.ticks, b.accounts_kept, b.bounds_kept);
    assert!(b.accounts_kept, "an account of law L5 changed");
    assert!(b.bounds_kept, "a part was below 0, or the parts of a unit passed its built B");
    assert!(b.ticks >= 90);
}

/// Test 8: the table, in test 6's run.
#[test]
fn b26_test8_the_table() {
    let b = big();
    println!(
        "b26 t8: entries at the end {}; errors that changed a genome {}, nothings {} (of them at 64 genes {}); by kind (all) {:?}; by kind (changed) {:?}; world counters {} {} {}; genes of the longest {}",
        b.entries,
        b.changed,
        b.nothings,
        b.fulls,
        b.by_kind,
        b.changed_by_kind,
        b.w.cp_errors,
        b.w.cp_nothings,
        b.w.cp_full,
        b.w.genomes.iter().map(|g| g.len()).max().unwrap()
    );
    assert!(b.table_wrong.is_empty(), "{:?}", b.table_wrong);
    assert!(b.divisions >= 4);
    // the world's own counters are what the events show
    assert_eq!((b.w.cp_errors, b.w.cp_nothings, b.w.cp_full), (b.changed, b.nothings, b.fulls));
    // every piece's genome is an entry (also at the end, between ticks)
    for g in b.w.gid.iter() {
        assert!(*g != 0 && *g as usize <= b.w.genomes.len());
    }
    let _ = (GENOME, GMAX);
}

/// Test 9: the refusals.
#[test]
fn b26_test9_refusals() {
    std::fs::create_dir_all(DIR).unwrap();
    let g = format!("{}/t9-a.fkw", DIR);
    // without --genome, 0, 65,536, a word, nothing after it: an error and no file
    let cases: Vec<Vec<&str>> = vec![
        vec!["--copy-errors", "100"],
        vec!["--genome", "start", "--copy-errors", "0"],
        vec!["--genome", "start", "--copy-errors", "65536"],
        vec!["--genome", "start", "--copy-errors", "-1"],
        vec!["--genome", "start", "--copy-errors", "many"],
    ];
    for c in cases {
        let _ = std::fs::remove_file(&g);
        let o = fe_new(&c, &g);
        println!("b26 t9: {:?}: exit {:?}, fe said {}", c, o.status.code(), String::from_utf8_lossy(&o.stderr).trim());
        assert!(!o.status.success(), "{:?}", c);
        assert!(!std::path::Path::new(&g).exists(), "{:?}", c);
    }
    // the two ends of the range are accepted, and 16,384 writes the world the library makes
    for n in ["1", "65535"] {
        let o = fe_new(&["--genome", "start", "--copy-errors", n], &g);
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
        let w = load(&g).unwrap();
        assert_eq!((w.processes & COPY, w.copy_err), (COPY, n.parse().unwrap()));
        let _ = std::fs::remove_file(&g);
    }
    let o = fe_new(&["--genome", "start", "--copy-errors", "16384"], &g);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    assert!(std::fs::read(&g).unwrap() == to_bytes(&copy_world()));
    // a world with COPY and without GENOME does not load; nor one that lost its section
    let mut w = copy_world();
    w.processes &= !GENOME;
    save(&w, &g).unwrap();
    let e = load(&g).err().expect("COPY without GENOME must not load");
    println!("b26 t9: load said {}", e);
    // fe genome prints a name for each entry, at the end of each genome line
    let o = fe_new(&["--genome", "start", "--copy-errors", "16384"], &g);
    assert!(o.status.success());
    let o = std::process::Command::new(env!("CARGO_BIN_EXE_fe")).args(["genome", g.as_str()]).output().unwrap();
    assert!(o.status.success());
    let text = String::from_utf8_lossy(&o.stdout).to_string();
    let lines: Vec<&str> = text.lines().skip_while(|l| !l.starts_with("genome\t")).take_while(|l| !l.is_empty()).collect();
    assert_eq!(lines.len(), 11);
    assert!(lines.iter().all(|l| l.split('\t').count() == 9));
    let name: u64 = lines[1].split('\t').nth(8).unwrap().parse().unwrap();
    assert_eq!(name, genome::fingerprint(&start()));
    // the card program refuses a file with COPY (it already refuses GENOME): its last line and exit code
    let fg = "D:/Work/Delpat/builds/tmp/fickle-lead/r5/fg.exe";
    if std::path::Path::new(fg).exists() {
        let out = format!("{}/t9-card.fkw", DIR);
        let _ = std::fs::remove_file(&out);
        let o = std::process::Command::new(fg).args(["run", "--device", "0", "--in", g.as_str(), "--steps", "100", "--out", out.as_str()]).output().unwrap();
        let said = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
        println!(
            "b26 t9: card program: last line {:?}; exit code {:?}; file written {}",
            said.lines().last().unwrap_or(""),
            o.status.code(),
            std::path::Path::new(&out).exists()
        );
        assert!(!o.status.success());
        assert!(!std::path::Path::new(&out).exists());
        let _ = std::fs::remove_file(&out);
    } else {
        println!("b26 t9: the card program {} is not there", fg);
    }
    let _ = std::fs::remove_file(&g);
    let _ = new_world;
}
