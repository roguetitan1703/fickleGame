//! Random numbers from a hash of (world code, id, tick, purpose). No shared stream, no platform
//! randomness. A `Draw` is a short local sequence derived from one such hash.

#[inline]
pub fn mix(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

#[inline]
pub fn h4(world: u64, id: u64, tick: u64, purpose: u64) -> u64 {
    mix(world ^ mix(id ^ mix(tick ^ mix(purpose.wrapping_mul(0x2545_F491_4F6C_DD1D)))))
}

/// A local sequence of draws for one (world, id, tick, purpose).
#[derive(Clone)]
pub struct Draw {
    seed: u64,
    n: u64,
}

impl Draw {
    pub fn new(world: u64, id: u64, tick: u64, purpose: u64) -> Self {
        Draw { seed: h4(world, id, tick, purpose), n: 0 }
    }
    #[inline]
    pub fn u(&mut self) -> u64 {
        self.n += 1;
        mix(self.seed ^ mix(self.n))
    }
    /// Uniform in [0,1).
    #[inline]
    pub fn f(&mut self) -> f64 {
        (self.u() >> 11) as f64 / (1u64 << 53) as f64
    }
    #[inline]
    pub fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.f()
    }
    #[inline]
    pub fn below(&mut self, n: usize) -> usize {
        if n == 0 {
            0
        } else {
            (self.u() % n as u64) as usize
        }
    }
    /// Roughly normal, mean 0, sd 1 (sum of four uniforms).
    #[inline]
    pub fn normal(&mut self) -> f64 {
        (self.f() + self.f() + self.f() + self.f() - 2.0) * 1.732
    }
    #[inline]
    pub fn chance(&mut self, p: f64) -> bool {
        self.f() < p
    }
    /// A value spread over decades without `pow`: mantissa 1..10 times 10^d, d in [lo, hi].
    pub fn decades(&mut self, lo: i32, hi: i32) -> f64 {
        let d = lo + self.below((hi - lo + 1) as usize) as i32;
        let mut v = self.range(1.0, 10.0);
        if d >= 0 {
            for _ in 0..d {
                v *= 10.0;
            }
        } else {
            for _ in 0..(-d) {
                v /= 10.0;
            }
        }
        v
    }
}

/// Purposes, so draws for one thing never shift another.
pub mod p {
    pub const ROLL: u64 = 1;
    pub const MAP: u64 = 2;
    pub const COPY: u64 = 3;
    pub const SEED: u64 = 5;
    pub const TIE: u64 = 6;
    pub const MEET: u64 = 7;
    pub const BIRTH: u64 = 8;
    pub const PREP: u64 = 9;
    pub const MATE: u64 = 10;
    pub const SKETCHPART: u64 = 11;
}

/// Profiling counters (ns): physiology, perceive, choose, act, learn, field day, other step work.
pub mod prof {
    use std::sync::atomic::{AtomicU64, Ordering};
    pub static T: [AtomicU64; 10] = [const { AtomicU64::new(0) }; 10];
    pub static ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    #[inline]
    pub fn on() -> bool {
        ON.load(Ordering::Relaxed)
    }
    #[inline]
    pub fn add(k: usize, t: std::time::Instant) {
        T[k].fetch_add(t.elapsed().as_nanos() as u64, Ordering::Relaxed);
    }
    pub fn get(k: usize) -> u64 {
        T[k].load(Ordering::Relaxed)
    }
}

/// Cube root by a fixed number of Newton steps (no `pow`).
pub fn cbrt(x: f64) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    let bits = x.to_bits();
    let mut y = f64::from_bits(bits / 3 + 0x2A9F_7893_782D_A1CE);
    for _ in 0..8 {
        y -= (y * y * y - x) / (3.0 * y * y);
    }
    y
}

/// weight^0.75 as sqrt(sqrt(w))^3.
#[inline]
pub fn p075(w: f64) -> f64 {
    let q = w.max(0.0).sqrt().sqrt();
    q * q * q
}
