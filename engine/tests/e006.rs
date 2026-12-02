use fickle_engine::cases;
use fickle_engine::hash::fingerprint;
use fickle_engine::save;
use fickle_engine::world::{Params, World};

fn big() -> World {
    let p = Params { width: 1024, height: 512, species: 8, den: 1024, num: vec![128; 8], seed: 5 };
    let mut w = World::new(p).unwrap();
    w.fill_uneven(1_000_000_000_000).unwrap();
    w
}

#[test]
fn e6_check4_large_world() {
    for t in [1usize, 6] {
        let mut w = big();
        w.run(500, t);
        let f = fingerprint(&w);
        println!("e6 c4 threads {} fingerprint {:016x}", t, f);
        assert_eq!(f, 0xce30539dd3caa0a9);
    }
}

#[test]
fn e6_check5_run_equals_single_steps() {
    let mut fps = Vec::new();
    for t in [1usize, 3, 6, 12] {
        let mut a = cases::build("wide_heap").unwrap();
        a.fill_uneven(1_000_000_000_000).unwrap();
        assert_eq!(a.pieces.len(), 54);
        let mut b = a.clone();
        a.run(500, t);
        for _ in 0..500 {
            b.advance(t);
        }
        assert_eq!(a.step, 500);
        assert_eq!(fingerprint(&a), fingerprint(&b), "run and steps differ on {} threads", t);
        assert_eq!(a.cut_short, b.cut_short);
        fps.push(fingerprint(&a));
    }
    println!("e6 c5 fingerprint {:016x}", fps[0]);
    assert!(fps.iter().all(|f| *f == fps[0]), "{:x?}", fps);
}

fn tmp(name: &str) -> String {
    let dir = std::env::temp_dir().join("fickle-engine-tests");
    std::fs::create_dir_all(&dir).unwrap();
    dir.join(name).to_string_lossy().replace('\\', "/")
}

#[test]
fn e6_check6_old_files_round_trip() {
    for name in ["e001_200.fkw", "heap54_300.fkw"] {
        let src = format!("tests/data/{}", name);
        let w = save::load(&src).unwrap();
        let out = tmp(&format!("e006-{}", name));
        save::save(&w, &out).unwrap();
        let a = std::fs::read(&src).unwrap();
        let b = std::fs::read(&out).unwrap();
        assert!(a == b, "{} differs after load and save", name);
        println!("e6 c6 {} {} bytes identical", name, a.len());
    }
}

#[test]
fn e6_error_in_a_thread_stops_the_run() {
    for t in [1usize, 6, 12] {
        let p = Params { width: 16, height: 16, species: 1, den: 1024, num: vec![128], seed: 1 };
        let mut w = World::new(p).unwrap();
        // far above MAX_AMOUNT: nu * (a - b) overflows in the thread that owns this row
        w.cells[8 * 16 + 8] = i64::MAX / 2;
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| w.run(10, t)));
        let payload = r.expect_err("the run did not panic");
        let msg = payload
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| payload.downcast_ref::<String>().cloned())
            .unwrap_or_default();
        println!("e6 error threads {} message: {}", t, msg);
        assert!(msg.contains("overflow"), "wrong panic message: {}", msg);
    }
}
