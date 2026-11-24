//! Small deterministic random number generator (splitmix64). No platform randomness anywhere.

#[derive(Clone, Debug)]
pub struct Rng(pub u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xD1B5_4A32_D192_ED03)
    }
    #[inline]
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    /// Uniform in [0, 1).
    #[inline]
    pub fn f(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }
    /// Uniform integer in [0, n).
    #[inline]
    pub fn below(&mut self, n: usize) -> usize {
        (self.next_u64() % n.max(1) as u64) as usize
    }
    /// Roughly normal, mean 0, standard deviation 1.
    #[inline]
    pub fn normal(&mut self) -> f32 {
        (self.f() + self.f() + self.f() + self.f() - 2.0) * 1.732
    }
}

/// Splitmix64 finaliser.
#[inline]
pub fn mix64(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// What a random number is for. Each purpose gets its own numbers, so adding a draw for one
/// purpose never shifts the draws of another.
#[derive(Clone, Copy)]
#[repr(u64)]
pub enum Purpose {
    Wind = 1,
    Lightning = 2,
    Seed = 3,
    SeedWhere = 4,
    SeedTake = 5,
    CopyError = 6,
    Genes = 7,
    Vigour = 8,
    FireCatch = 9,
    Animal = 10,
    AnimalPlace = 11,
    AnimalGenes = 12,
}

/// A random number that depends only on the place and the time: (world seed, purpose, cell, step,
/// draw). The order in which cells are visited cannot change it.
#[inline]
pub fn rand(seed: u64, purpose: Purpose, cell: u64, step: u64, draw: u64) -> u64 {
    let mut z = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    z = mix64(z ^ (purpose as u64).wrapping_mul(0xD1B5_4A32_D192_ED03));
    z = mix64(z ^ cell.wrapping_mul(0xA24B_AED4_963E_E407));
    z = mix64(z ^ step.wrapping_mul(0x9FB2_1C65_1E98_DF25));
    mix64(z ^ draw.wrapping_add(0x2545_F491_4F6C_DD1D))
}

/// The same, as a number in [0, 1).
#[inline]
pub fn randf(seed: u64, purpose: Purpose, cell: u64, step: u64, draw: u64) -> f32 {
    (rand(seed, purpose, cell, step, draw) >> 40) as f32 / (1u64 << 24) as f32
}

/// Integer hash to [0, 1), used for terrain noise so that it never depends on `sin`.
#[inline]
pub fn hash2(x: i32, y: i32, seed: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x85EB_CA6B) ^ (y as u32).wrapping_mul(0xC2B2_AE35) ^ seed.wrapping_mul(0x27D4_EB2F);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    (h >> 8) as f32 / (1u32 << 24) as f32
}
