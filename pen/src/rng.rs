//! Random numbers from a hash of (seed, id, tick, purpose). Same approach as kernel/src/rng.rs on branch dish.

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

#[derive(Clone)]
pub struct Draw {
    seed: u64,
    n: u64,
}

impl Draw {
    pub fn new(world: u64, id: u64, tick: u64, purpose: u64) -> Self {
        Draw { seed: h4(world, id, tick, purpose), n: 0 }
    }
    pub fn u(&mut self) -> u64 {
        self.n += 1;
        mix(self.seed ^ mix(self.n))
    }
    pub fn f(&mut self) -> f64 {
        (self.u() >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn below(&mut self, n: usize) -> usize {
        if n == 0 {
            0
        } else {
            (self.u() % n as u64) as usize
        }
    }
}

pub mod p {
    pub const MAP: u64 = 2;
    pub const GROW: u64 = 10;
    pub const NUT: u64 = 11;
    pub const DRIFT: u64 = 20;
    pub const TIE: u64 = 21;
    pub const PUSHDIR: u64 = 22;
    pub const AGE: u64 = 23;
    // big world, A2
    pub const RAIN: u64 = 30;
    pub const LEAF: u64 = 31;
    pub const HOP: u64 = 32;
    /// docs/LOG.md E15 step 3: the materials' looks dealt at set-up (id 0 colours, id 1 smells)
    pub const LOOKS: u64 = 40;
    /// docs/LOG.md E16: the draws of a change of the world (looks dealt again; stands placed afresh, id 9000; root
    /// spots, id 9300)
    pub const CHANGE: u64 = 41;
    /// docs/LOG.md E19, sizes dealt: a kind's mass factor (id = the kind's prototype, tick 0) and a thing's (id = the
    /// thing's number, tick 1)
    pub const SIZE: u64 = 42;
    /// docs/LOG.md E20, the ground dealt: the ponds' places (id 0) and the founders' pond (id 1)
    pub const GROUND: u64 = 43;
    /// docs/LOG.md E24, the supply held: how many of a kind one growing makes, and a holder's cap (`World::held_draw`)
    pub const SUPPLY: u64 = 44;
    /// docs/LOG.md E25, shape dealt: a kind's width factor (id = the kind's prototype, tick 0), a thing's (id = the
    /// thing's number, tick 1), a fixed height's (id = its key, tick 2)
    pub const SHAPE: u64 = 45;
}
