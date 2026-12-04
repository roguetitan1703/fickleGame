// E014 stage R, check R1: the recorder takes the runner of a chunk as a parameter; with a runner that
// is the engine itself, in whatever pieces, every file is what `run_recorded` writes.
use fickle_engine::cases::l10_build;
use fickle_engine::record::{run_recorded, run_recorded_with, Opts};
use fickle_engine::world::World;
use std::collections::BTreeMap;

fn dir(name: &str) -> String {
    let d = format!("target/r1-tmp/{}", name);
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

#[test]
fn r1_given_runner_writes_the_same_files() {
    for case in ["again", "quarter"] {
        let o = Opts { every: 5, save_every: 10, ..Default::default() };
        let (d1, d2) = (dir(&format!("{}-a", case)), dir(&format!("{}-b", case)));
        let mut a = l10_build(case).unwrap();
        run_recorded(&mut a, 40, 1, &d1, &o).unwrap();
        let mut b = l10_build(case).unwrap();
        // a runner that runs the chunk one step at a time
        let mut one_by_one = |w: &mut World, chunk: u64| -> Result<(), String> {
            for _ in 0..chunk {
                w.run(1, 1);
            }
            Ok(())
        };
        run_recorded_with(&mut b, 40, &d2, &o, &mut one_by_one).unwrap();
        assert!(files(&d1) == files(&d2), "{}: the files differ", case);
        let n = files(&d1).len();
        println!("r1 {}: {} files equal", case, n);
        let _ = std::fs::remove_dir_all(&d1);
        let _ = std::fs::remove_dir_all(&d2);
    }
}
