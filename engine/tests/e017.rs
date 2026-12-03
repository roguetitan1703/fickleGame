// E017: division, and the end of a piece (law L10). Pass lines as in
// docs/experiments/E017-division.md. Check 1 is the other test files plus the first test here;
// check 12 is the lead's (against docs/spec/worked/L10.py).
use fickle_engine::cases::{l10_build, L10_NAMES};
use fickle_engine::divide::lifecycle;
use fickle_engine::makeup::derive_all;
use fickle_engine::pieces::{isqrt, CELL, Q};
use fickle_engine::save;
use fickle_engine::world::{World, MOVE};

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
    std::fs::create_dir_all("target/e017-tmp").unwrap();
    format!("target/e017-tmp/{}", name)
}

/// The world's first step as law L10 and L9 work it, and nothing else: the moment of division.
fn at_division(name: &str) -> World {
    let mut w = l10_build(name).unwrap();
    assert!(lifecycle(&mut w));
    derive_all(&mut w);
    w
}

#[test]
fn e17_check1_old_files_load_and_save_byte_for_byte() {
    for f in ["tests/data/e001_200.fkw", "tests/data/heap54_300.fkw"] {
        let bytes = std::fs::read(f).unwrap();
        let w = save::load(f).unwrap();
        println!("e17 c1 {} {} bytes", f, bytes.len());
        assert!(bytes == save::to_bytes(&w), "{} differs after load and save", f);
    }
}

const PX: i64 = 12 * CELL;
const PY: i64 = 12 * CELL;

#[test]
fn e17_check2_halves() {
    let w = at_division("halves");
    assert_eq!(w.pieces.len(), 2);
    let (f, b) = (&w.pieces[0], &w.pieces[1]);
    println!(
        "e17 c2 radii {} {} centres {} and {} from the parent's, built {:?} energy {} {}, numbers {} {}",
        f.r, b.r, PY - f.y, b.y - PY, w.chem[0].built, w.chem[0].e, w.chem[1].e, f.n, b.n
    );
    assert_eq!((f.r, b.r), (92_681, 92_681));
    assert_eq!((PY - f.y, b.y - PY), (38_391, 38_391));
    assert_eq!((f.x, b.x), (PX, PX));
    for c in &w.chem {
        assert_eq!(c.built, [50_000_000_000; 3]);
        assert_eq!(c.e, 200_000_000_000);
    }
    assert_eq!((f.n, b.n), (0, 1), "the front daughter has the parent's number");
}

#[test]
fn e17_check3_quarter_and_sideways() {
    let w = at_division("quarter");
    let (f, b) = (&w.pieces[0], &w.pieces[1]);
    println!("e17 c3 quarter radii {} {} centres {} ahead and {} behind", f.r, b.r, PY - f.y, b.y - PY);
    assert_eq!((f.r, b.r), (65_536, 113_511));
    assert_eq!((PY - f.y, b.y - PY), (65_536, 17_561));
    let w = at_division("sideways");
    let (f, b) = (&w.pieces[0], &w.pieces[1]);
    println!("e17 c3 sideways radii {} {} centres {} right and {} left", f.r, b.r, f.x - PX, PX - b.x);
    assert_eq!((f.r, b.r), (92_681, 92_681));
    assert_eq!((f.x - PX, PX - b.x), (38_391, 38_391));
    assert_eq!((f.y, b.y), (PY, PY));
    for c in &w.chem {
        assert_eq!(c.built, [50_000_000_000; 3]);
        assert_eq!(c.e, 200_000_000_000);
    }
}

#[test]
fn e17_check4_tiny_and_again() {
    let mut w = l10_build("tiny").unwrap();
    for step in 1..=5u64 {
        w.run(1, 1);
        assert_eq!((w.pieces.len(), w.divided, w.refused), (1, 0, step), "tiny step {}", step);
    }
    println!("e17 c4 tiny: 1 piece, no division, {} refusals in 5 steps", w.refused);
    let mut w = l10_build("again").unwrap();
    let mut got = Vec::new();
    for _ in 1..=6 {
        w.run(1, 1);
        got.push(w.pieces.len());
    }
    println!("e17 c4 again: pieces after steps 1 to 6 {:?}", got);
    assert_eq!(got, vec![2, 4, 8, 16, 32, 32]);
}

#[test]
fn e17_check5_empty() {
    let mut w = l10_build("empty").unwrap();
    let pools: Vec<i64> = (0..8).map(|s| w.pool(0, s)).collect();
    let el: Vec<i128> = (0..3).map(|k| element(&w, k)).collect();
    w.run(1, 1);
    println!("e17 c5 empty: pieces {} removed {} free {:?} water of oxidised A {}", w.pieces.len(), w.removed, w.free, w.total(0));
    assert_eq!((w.pieces.len(), w.removed), (0, 1));
    assert_eq!(w.free, vec![0]);
    assert_eq!(w.pools.len(), 0);
    for k in 0..3 {
        assert_eq!(element(&w, k as u32), el[k], "element {}", k);
    }
    // everything the piece held is in the water (the chemistry may move it between species
    // in the same step, but the pools of A, B and C and the oxidant have not gone)
    assert_eq!(w.total(0) + w.total(1), (pools[0] + pools[1]) as i128);
    assert_eq!(w.total(2) + w.total(3), (pools[2] + pools[3]) as i128);
    assert_eq!(w.total(4) + w.total(5), (pools[4] + pools[5]) as i128);
    // its number is given to the next piece made: a second piece divides in the step that the
    // first is removed, and the back daughter takes number 0
    // an empty piece first (number 0), then the dividing piece (number 1)
    let mut v = l10_build("empty").unwrap();
    let h = l10_build("halves").unwrap();
    let n = v.add_made(12 * CELL, 6 * CELL, [1_000_000_000_000, 0, 0], 1024, [1024; 2], [1024; 2], 0, 0, -Q).unwrap();
    v.chem[n] = h.chem[0];
    v.mk[n] = h.mk[0];
    let kk = v.params.species as usize;
    for s in 0..kk {
        v.pools[n * kk + s] = h.pools[s];
    }
    v.pieces[n].y = 12 * CELL;
    v.chem[n].built = [1_000_000_000_000 / 10; 3];
    v.run(1, 1);
    let nums: Vec<u64> = v.pieces.iter().map(|p| p.n).collect();
    println!("e17 c5 second piece: numbers after step 1 {:?}, removed {}, free {:?}", nums, v.removed, v.free);
    assert_eq!(nums, vec![0, 1]);
    assert!(v.free.is_empty());
    assert!(v.pieces[0].y > v.pieces[1].y, "the back daughter (number 0) lies behind the front one");
}

#[test]
fn e17_check6_growing() {
    let mut w = l10_build("growing").unwrap();
    w.run(1000, 1);
    let d1 = w.divided;
    w.run(500, 1);
    let d2 = w.divided;
    w.run(500, 1);
    println!("e17 c6 growing: divided by step 1000 {}, by 1500 {}, pieces at 2000 {}", d1, d2, w.pieces.len());
    assert_eq!((d1, d2), (0, 1));
    assert_eq!(w.pieces.len(), 2);
}

/// `halves` with movement on and every half adhering by `adh`, divided once: the drive to divide
/// is switched off in the step after the division, since `halves` would divide again and again
/// (it divides whenever it holds anything, down to the least a daughter may hold).
fn moving(adh: i64) -> World {
    let mut w = l10_build("halves").unwrap();
    w.mk[0].adh = [adh, adh];
    w.processes |= MOVE;
    // the first step: the division at its start
    w.run(1, 1);
    for m in w.mk.iter_mut() {
        m.divide_at = 0;
    }
    w
}

fn gap_and_line(w: &World) -> (i64, i64, i64, i64) {
    let (a, b) = (&w.pieces[0], &w.pieces[1]);
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let d = isqrt((dx * dx + dy * dy) as u64) as i64;
    (d - a.r - b.r, d, dx, dy)
}

#[test]
fn e17_check7_daughters_part() {
    let mut w = moving(0);
    {
        let (gap, d, dx, _) = gap_and_line(&w);
        println!("e17 c7 step 1 gap {} distance {} across {} bonds {}", gap, d, dx, w.bonds.len());
    }
    for step in 2..=60u64 {
        let before = w.cut_short;
        w.run(1, 1);
        if w.cut_short != before {
            println!("e17 c7 step {}: {} moves cut short", step, w.cut_short - before);
        }
        if [5, 20, 60].contains(&step) {
            let (gap, d, dx, _) = gap_and_line(&w);
            println!("e17 c7 step {} gap {} distance {} across {} bonds {}", step, gap, d, dx, w.bonds.len());
        }
    }
    let (gap, d, dx, _) = gap_and_line(&w);
    println!("e17 c7 60 steps: gap {} bonds {} formed {} cut short {}", gap, w.bonds.len(), w.formed, w.cut_short);
    assert_eq!(w.pieces.len(), 2);
    assert!(gap >= 0, "the daughters overlap by {}", -gap);
    assert_eq!((w.bonds.len(), w.formed), (0, 0), "the daughters are bonded");
    assert!(dx.abs() * 1000 <= d, "the line between the centres is not along the axis: {} across {}", dx, d);
    assert_eq!(w.cut_short, 0, "a move was cut short");
}

#[test]
fn e17_check8_daughters_bond() {
    let mut w = moving(1024);
    {
        let (gap, d, _, _) = gap_and_line(&w);
        println!("e17 c8 step 1 gap {} distance {} bonds {}", gap, d, w.bonds.len());
    }
    for step in 2..=60u64 {
        let before = w.cut_short;
        w.run(1, 1);
        if w.cut_short != before {
            println!("e17 c8 step {}: {} moves cut short", step, w.cut_short - before);
        }
        if [5, 20, 60].contains(&step) {
            let (gap, d, _, _) = gap_and_line(&w);
            println!("e17 c8 step {} gap {} distance {} bonds {}", step, gap, d, w.bonds.len());
        }
    }
    let (gap, _, _, _) = gap_and_line(&w);
    let r = w.pieces[0].r;
    println!("e17 c8 60 steps: gap {} (a sixteenth of a radius is {}) bonds {} formed {} broken {}", gap, r / 16, w.bonds.len(), w.formed, w.broken);
    assert_eq!(w.bonds.len(), 1, "the daughters are not joined by one bond");
    assert!(gap.abs() <= r / 16, "the surfaces are {} from touching", gap);
}

#[test]
fn e17_check9_accounts() {
    for name in L10_NAMES {
        let mut w = l10_build(name).unwrap();
        let steps = if name == "growing" { 2000 } else { 300 };
        let el: Vec<i128> = (0..3).map(|k| element(&w, k)).collect();
        let redox = oxidant(&w) - reduced(&w);
        let en = energy(&w) - w.light as i128;
        for step in 1..=steps {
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
        }
        println!("e17 c9 {} accounts kept and nothing negative for {} steps ({} pieces)", name, steps, w.pieces.len());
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
    println!("e17 c10 {} same bytes and same numbers {:?} on 1, 6 and 12 threads, twice, and after save, load, run on", name, nums.unwrap().len());
}

#[test]
fn e17_check10_threads_and_save() {
    for name in L10_NAMES {
        let steps = if name == "growing" { 1600 } else { 60 };
        same_everywhere(name, &|| l10_build(name).unwrap(), steps);
    }
    // with movement on and bonds: the pieces push each other, join and part
    for (name, adh) in [("again", 0), ("again", 1024), ("halves", 1024), ("quarter", 1024)] {
        let label = format!("{}-moving-{}", name, adh);
        same_everywhere(
            &label,
            &|| {
                let mut w = l10_build(name).unwrap();
                w.mk[0].adh = [adh, adh];
                w.processes |= MOVE;
                w
            },
            40,
        );
    }
    let _ = std::fs::remove_dir("target/e017-tmp");
}

#[test]
fn e17_check11_limit_of_pieces() {
    for limit in [1usize, 2, 3, 4, 5] {
        let mut w = l10_build("again").unwrap();
        w.max_pieces = limit;
        let el: Vec<i128> = (0..3).map(|k| element(&w, k)).collect();
        let redox = oxidant(&w) - reduced(&w);
        let en = energy(&w) - w.light as i128;
        w.run(10, 1);
        println!("e17 c11 limit {}: pieces {} divided {} refused {} removed {}", limit, w.pieces.len(), w.divided, w.refused, w.removed);
        assert!(w.pieces.len() <= limit, "more pieces than the limit");
        assert_eq!(w.pieces.len() as u64, 1 + w.divided);
        assert_eq!(w.pieces.len(), limit, "the pieces fill the limit");
        assert!(w.refused > 0, "no refusals counted");
        // nothing dropped: the accounts hold, and every piece still holds what it held
        assert_eq!(oxidant(&w) - reduced(&w), redox, "oxidant");
        assert_eq!(energy(&w) - w.light as i128, en, "energy");
        assert!(w.chem.iter().all(|c| c.built.iter().sum::<i64>() > 0));
        for k in 0..3 {
            assert_eq!(element(&w, k as u32), el[k], "element {}", k);
        }
        let mut nums = numbers(&w);
        nums.dedup();
        assert_eq!(nums.len(), w.pieces.len(), "two pieces have the same number");
    }
}

// ---- what law L10 does to bonds (law L3), which the lead's program does not move ----

/// A dividing piece with a piece bonded to its front half (above it) and one to its back half.
fn bonded_parent() -> World {
    let mut w = l10_build("halves").unwrap();
    w.processes |= MOVE;
    w.mk[0].divide_at = 0;
    let g = 100_000_000_000i64;
    // the neighbours are small made pieces touching the parent above and below
    for y in [PY - 131_072 - 65_536 + 20_000, PY + 131_072 + 65_536 - 20_000] {
        let n = w.add_made(PX, y, [g / 4, g / 4, g / 4], 1024, [1024; 2], [1024; 2], 0, 0, -Q).unwrap();
        w.mk[n].divide_at = 0;
    }
    w
}

#[test]
fn e17_extra_bonds_follow_the_daughters() {
    let mut w = bonded_parent();
    w.run(5, 1);
    println!("e17 extra bonds before: {} formed {}", w.bonds.len(), w.formed);
    assert_eq!(w.bonds.len(), 2, "the neighbours are not both bonded to the parent");
    // the neighbours are numbers 1 (above) and 2 (below); the parent is number 0
    assert_eq!(numbers(&w), vec![0, 1, 2]);
    w.mk[0].divide_at = 1;
    w.run(1, 1);
    // the parent divided at the start of the step: the front daughter keeps number 0, the back
    // one is number 3
    println!("e17 extra after division: numbers {:?} bonds {:?}", numbers(&w), w.bonds.iter().map(|b| (b.i, b.j)).collect::<Vec<_>>());
    assert_eq!(numbers(&w), vec![0, 1, 2, 3]);
    assert!(w.bond_violations() == 0);
    // the bond with the neighbour above now belongs to the front daughter (index 0), the one with
    // the neighbour below to the back daughter (index 3)
    let ends: Vec<(usize, usize)> = w.bonds.iter().map(|b| (b.i, b.j)).collect();
    assert!(ends.contains(&(0, 1)), "{:?}", ends);
    assert!(ends.contains(&(2, 3)), "{:?}", ends);
    for b in &w.bonds {
        assert!(b.i < b.j);
    }
}

#[test]
fn e17_extra_bonds_of_a_removed_piece_go() {
    let mut w = bonded_parent();
    w.run(5, 1);
    assert_eq!(w.bonds.len(), 2);
    w.chem[0].built = [0; 3];
    w.run(1, 1);
    println!("e17 extra removal: numbers {:?} bonds {}", numbers(&w), w.bonds.len());
    assert_eq!(numbers(&w), vec![1, 2]);
    assert_eq!(w.free, vec![0]);
    assert!(w.bonds.is_empty(), "bonds of a removed piece are kept");
    assert!(w.bond_violations() == 0);
    // the remaining pieces keep working with their new places
    w.run(20, 1);
    assert_eq!(w.pieces.len(), 2);
}

/// What `halves` does as written (it divides again and again), with movement on: for the record.
#[test]
fn e17_extra_halves_as_written_with_movement() {
    for adh in [0i64, 1024] {
        let mut w = l10_build("halves").unwrap();
        w.mk[0].adh = [adh, adh];
        w.processes |= MOVE;
        w.run(60, 1);
        println!(
            "e17 extra halves as written, adhesion {}: 60 steps, {} pieces, {} bonds, cut short {}, divided {} refused {}",
            adh, w.pieces.len(), w.bonds.len(), w.cut_short, w.divided, w.refused
        );
    }
}
