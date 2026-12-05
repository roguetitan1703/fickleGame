// Build B027: a print of what each unit holds in its pools (`fe units FILE --pools`). The four
// tests of docs/plan/builds/B027-a-print-of-what-each-unit-holds.md.
use fickle_engine::cases::{new_world, NewWorld, Way};
use fickle_engine::genome;
use fickle_engine::record::{totals_header, totals_row};
use fickle_engine::save::save;
use fickle_engine::world::World;

const DIR: &str = "D:/Work/Delpat/builds/tmp/b027";

/// FNV-1a of the output of `fe units` of the world of test 1 below, given by the program of build
/// B026 (`fe-b026.exe`) on the same saved world, before this build changed anything.
const REF_FP: u64 = 0x76db9c60922c3fd5;

fn fnv(b: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for x in b {
        h ^= *x as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

/// The world of `np()` in b024.rs and b023.rs.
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

/// The world of test 10 of b024.rs (genome_world), run 1,000 steps.
fn genome_world() -> World {
    let mut q = np();
    q.divide_at = 0;
    let mut w = genome::new_world_genome(&q).unwrap();
    w.run(1000, 1);
    w
}

/// The world of test 1 of b023.rs (`small(false)`), run 1,000 steps (no genome).
fn plain_world() -> World {
    let mut w = new_world(&np()).unwrap();
    w.run(1000, 1);
    w
}

fn units(file: &str, extra: &[&str]) -> String {
    let mut a = vec!["units", file];
    a.extend(extra);
    let o = std::process::Command::new(env!("CARGO_BIN_EXE_fe")).args(a).output().unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    String::from_utf8(o.stdout).unwrap()
}

fn saved(w: &World, name: &str) -> String {
    std::fs::create_dir_all(DIR).unwrap();
    let f = format!("{}/{}.fkw", DIR, name);
    save(w, &f).unwrap();
    f
}

fn cols(line: &str) -> Vec<&str> {
    line.split('\t').collect()
}

const NAMES: [&str; 10] = ["p_ox_a", "p_red_a", "p_ox_b", "p_red_b", "p_ox_c", "p_red_c", "p_oxidant", "w_ox_a", "w_ox_b", "w_ox_c"];

/// The lines of the print with the option, the last line taken off.
fn with_pools(f: &str) -> Vec<String> {
    let out = units(f, &["--pools"]);
    // the option may stand before the file's name too
    let o2 = std::process::Command::new(env!("CARGO_BIN_EXE_fe")).args(["units", "--pools", f]).output().unwrap();
    assert_eq!(String::from_utf8(o2.stdout).unwrap(), out);
    let mut lines: Vec<String> = out.lines().map(|l| l.to_string()).collect();
    assert!(lines.pop().unwrap().starts_with("pieces "));
    lines
}

/// Test 2 on a world: the sums of the pool columns are the world's totals.
fn pools_add_up(w: &World, name: &str) {
    let lines = with_pools(&saved(w, name));
    let head = cols(&lines[0]);
    assert_eq!(head.len(), 34);
    assert_eq!(&head[24..], &NAMES[..]);
    assert_eq!(lines.len() - 1, w.pieces.len());
    let mut sums = [0i128; 7];
    for l in &lines[1..] {
        let c = cols(l);
        assert_eq!(c.len(), 34);
        for k in 0..7 {
            sums[k] += c[24 + k].parse::<i128>().unwrap();
        }
    }
    let (h, r) = (totals_header(w), totals_row(w));
    let at = |n: &str| r[h.iter().position(|x| x == n).unwrap()];
    let want = [at("pool_ox_A"), at("pool_red_A"), at("pool_ox_B"), at("pool_red_B"), at("pool_ox_C"), at("pool_red_C"), at("oxidant_pools")];
    println!("{}: sums {:?}", name, sums);
    assert_eq!(sums, want);
    assert!(sums.iter().any(|v| *v != 0));
}

/// Test 3 on a world: the water's columns are the cell's at the unit's row and column.
fn water_is_the_cells(w: &World, name: &str) {
    let lines = with_pools(&saved(w, name));
    let mut differ = 0;
    for l in &lines[1..] {
        let c = cols(l);
        let (row, col): (u32, u32) = (c[1].parse().unwrap(), c[2].parse().unwrap());
        for (k, s) in [0u32, 2, 4].iter().enumerate() {
            assert_eq!(c[31 + k].parse::<i64>().unwrap(), w.cell(col, row, *s), "unit {} column {}", c[0], NAMES[7 + k]);
        }
        if c[31] != c[32] {
            differ += 1;
        }
    }
    println!("{}: {} units", name, lines.len() - 1);
    assert!(lines.len() > 1);
    let _ = differ;
}

/// Test 1: the print without the option is unchanged.
#[test]
fn b27_test1_the_print_without_the_option_is_unchanged() {
    let w = genome_world();
    let f = saved(&w, "g1000");
    let plain = units(&f, &[]);
    println!("b27 t1: fingerprint {:016x}", fnv(plain.as_bytes()));
    assert_eq!(fnv(plain.as_bytes()), REF_FP);
    let with = units(&f, &["--pools"]);
    let (pl, wl): (Vec<&str>, Vec<&str>) = (plain.lines().collect(), with.lines().collect());
    assert_eq!(pl.len(), wl.len());
    for (i, (a, b)) in pl.iter().zip(wl.iter()).enumerate() {
        if i == pl.len() - 1 {
            assert_eq!(a, b);
        } else {
            let c = cols(b);
            assert_eq!(c.len(), 34);
            assert_eq!(*a, c[..24].join("\t"));
        }
    }
}

/// Test 2: the pools add up.
#[test]
fn b27_test2_the_pools_add_up() {
    pools_add_up(&genome_world(), "g1000b");
}

/// Test 3: the water's columns are the cell's.
#[test]
fn b27_test3_the_waters_columns_are_the_cells() {
    water_is_the_cells(&genome_world(), "g1000c");
}

/// Test 4: a world without a genome prints too (tests 2 and 3 on it).
#[test]
fn b27_test4_a_world_without_a_genome() {
    let w = plain_world();
    pools_add_up(&w, "p1000");
    water_is_the_cells(&w, "p1000b");
}
