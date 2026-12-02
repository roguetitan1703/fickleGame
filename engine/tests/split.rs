// The split timers of `fe bench-pieces --split` change no result.
use fickle_engine::cases::heap_adh;
use fickle_engine::hash::fingerprint;
use fickle_engine::pieces::SPLIT;
use std::sync::atomic::Ordering;

#[test]
fn split_timers_change_nothing() {
    for t in [1usize, 6] {
        let mut a = heap_adh(2000, 1024);
        let mut b = a.clone();
        SPLIT.store(false, Ordering::Relaxed);
        a.run(300, t);
        SPLIT.store(true, Ordering::Relaxed);
        b.run(300, t);
        SPLIT.store(false, Ordering::Relaxed);
        println!("split test threads {} bonds {} fingerprint {:016x}", t, a.bonds.len(), fingerprint(&a));
        assert!(a.bonds.len() > 0);
        assert_eq!(fingerprint(&a), fingerprint(&b));
        assert_eq!((a.formed, a.broken, a.cut_short), (b.formed, b.broken, b.cut_short));
    }
}
