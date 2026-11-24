//! The profiling clock. Natively it reads the system clock. The browser build has no clock of its
//! own: with the `prof` feature it asks the page (an imported `env.fk_clock_ms`, the page's
//! `performance.now`), and without it it times nothing, so the normal page needs no imports.
//! Only timings read it; no rule ever does.

#[cfg(all(target_arch = "wasm32", feature = "prof"))]
#[link(wasm_import_module = "env")]
extern "C" {
    fn fk_clock_ms() -> f64;
}

/// Nanoseconds since some fixed moment, or None where there is no clock.
#[inline]
pub fn now_ns() -> Option<u64> {
    #[cfg(all(target_arch = "wasm32", feature = "prof"))]
    {
        Some((unsafe { fk_clock_ms() } * 1e6) as u64)
    }
    #[cfg(all(target_arch = "wasm32", not(feature = "prof")))]
    {
        None
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        use std::sync::OnceLock;
        static START: OnceLock<std::time::Instant> = OnceLock::new();
        Some(START.get_or_init(std::time::Instant::now).elapsed().as_nanos() as u64)
    }
}

/// Add the time since `t0` to a counter.
#[inline]
pub fn lap(t0: Option<u64>, slot: &std::sync::atomic::AtomicU64) {
    if let (Some(a), Some(b)) = (t0, now_ns()) {
        slot.fetch_add(b.saturating_sub(a), std::sync::atomic::Ordering::Relaxed);
    }
}
