//! The only response curves the rules may use. Each is built from sums, products and divisions
//! (and square roots for size), so results are identical on every machine.

/// Uptake that saturates as supply grows: 0 at 0, 1/2 at `k`, approaching 1.
#[inline]
pub fn saturating(x: f32, k: f32) -> f32 {
    let x = x.max(0.0);
    x / (x + k)
}

/// Tolerance bell: 1 at z = 0, 1/2 at |z| = 1, falling fast beyond. z is the distance from the
/// best value in units of the tolerance width.
#[inline]
pub fn bell(z: f32) -> f32 {
    let z2 = z * z;
    1.0 / (1.0 + z2 * z2)
}

/// A rate that rises with warmth and falls again: 0 at or below `t0`, peaks at 1 at `t_best`, and
/// falls back as 2x/(1+x^2) beyond. Built from rational pieces only.
#[inline]
pub fn warmth(t: f32, t0: f32, t_best: f32) -> f32 {
    if t <= t0 {
        return 0.0;
    }
    let x = (t - t0) / (t_best - t0);
    2.0 * x / (1.0 + x * x)
}

/// Growth that slows as a limit nears: 1 at 0, 0 at the cap and beyond.
#[inline]
pub fn room(x: f32, cap: f32) -> f32 {
    (1.0 - x / cap).clamp(0.0, 1.0)
}

/// A straight ramp from 0 at `a` to 1 at `b`, held at the ends. Used only where the old rules
/// already had a clamped straight line.
#[inline]
pub fn ramp(x: f32, a: f32, b: f32) -> f32 {
    ((x - a) / (b - a)).clamp(0.0, 1.0)
}

/// Size scaling by a power that is a whole number of quarters: x^(q/4), q from 0 to 8.
/// Body costs scale as mass^(3/4); this gives that without a general power function.
#[inline]
pub fn quarter_power(x: f32, q: u32) -> f32 {
    let x = x.max(0.0);
    let r2 = x.sqrt();
    let r4 = r2.sqrt();
    let mut out = 1.0;
    let mut q = q;
    while q >= 4 {
        out *= x;
        q -= 4;
    }
    if q >= 2 {
        out *= r2;
        q -= 2;
    }
    if q == 1 {
        out *= r4;
    }
    out
}

/// A rate per day applied over `dt` days, as a share no larger than 1.
#[inline]
pub fn share(rate: f32, dt: f32) -> f32 {
    (rate * dt).min(1.0)
}
