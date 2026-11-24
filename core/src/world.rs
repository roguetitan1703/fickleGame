//! The world's state: a grid of quantities, the dials, and the table of plant kinds.

use crate::plants::Species;
use crate::rng::Rng;

/// Ticks in a year. One tick is one day.
pub const YEAR: u64 = 360;

/// The world's settings. Everything above reacts to these with no special cases.
#[derive(Clone, Debug)]
pub struct Dials {
    /// Strength of the star. 1.0 is Earth-like.
    pub sun: f32,
    /// Hard radiation from the star. 0 is none. Raises copying errors and slows growth.
    pub radiation: f32,
    /// Share of oxygen in the air. 0.21 is Earth-like. Below about 0.16 nothing burns.
    pub oxygen: f32,
    /// Sea level, in the same units as ground height (0..1).
    pub sea: f32,
    /// Strength of the seasons. 0 is none, 1 is Earth-like.
    pub tilt: f32,
}

impl Default for Dials {
    fn default() -> Self {
        Dials { sun: 1.0, radiation: 0.0, oxygen: 0.21, sea: 0.40, tilt: 1.0 }
    }
}

/// Ground materials are rows of properties. Rules read the properties, never the name.
#[derive(Clone, Copy, Debug)]
pub struct Material {
    pub name: &'static str,
    /// How fast standing water soaks in (depth per tick).
    pub porosity: f32,
    /// How much water the soil can hold (depth).
    pub hold: f32,
    /// Nutrients released by weathering, per tick.
    pub weather: f32,
    /// Nutrients it starts with.
    pub fertile: f32,
    pub color: [u8; 3],
}

pub const MATERIALS: [Material; 4] = [
    Material { name: "soil", porosity: 0.0010, hold: 0.020, weather: 0.000010, fertile: 0.50, color: [122, 102, 72] },
    Material { name: "sand", porosity: 0.0030, hold: 0.007, weather: 0.000004, fertile: 0.12, color: [214, 196, 142] },
    Material { name: "rock", porosity: 0.0001, hold: 0.002, weather: 0.000016, fertile: 0.04, color: [134, 134, 140] },
    Material { name: "clay", porosity: 0.0003, hold: 0.026, weather: 0.000008, fertile: 0.40, color: [168, 112, 78] },
];

/// Running totals that let us check that nothing appears or vanishes.
#[derive(Clone, Debug, Default)]
pub struct Ledger {
    /// Water that entered through the sea edge or was painted in, minus water that left.
    pub water_flux: f64,
    /// Nutrients released by weathering or painted in, minus nutrients lost to air and sea.
    pub nutr_flux: f64,
    /// Cells that caught fire since the world began.
    pub burnt: u64,
    /// New plant kinds that arose by copying error.
    pub mutations: u64,
    /// Totals when the ledger was opened, to check against.
    pub water0: f64,
    pub nutr0: f64,
}

#[derive(Clone)]
pub struct World {
    pub w: usize,
    pub h: usize,
    pub tick: u64,
    pub seed: u64,
    pub rng: Rng,
    pub dials: Dials,

    // Matter and energy, one value per cell.
    pub height: Vec<f32>,
    /// Depth of water standing on the cell. Below freezing it is ice or snow: it creeps slowly and evaporates slowly.
    pub water: Vec<f32>,
    /// Temperature in degrees. Stored, so it persists, spreads and can be painted.
    pub heat: Vec<f32>,
    /// How full the soil is with water, 0..1 of what the material can hold.
    pub moist: Vec<f32>,
    /// Nutrients in the soil.
    pub nutr: Vec<f32>,
    /// Water carried in the air above the cell, as an equivalent depth.
    pub vapor: Vec<f32>,
    /// Rain that fell here recently (decays). Used for drawing and for checks.
    pub rain: Vec<f32>,
    pub mat: Vec<u8>,
    /// Latitude of each cell for sunlight: 0 pole (top), 1 warm (bottom). The row fraction bent by a fixed smooth field, set at generation.
    pub lat: Vec<f32>,

    // Life, one stand of plants per cell.
    /// Index into `species`. 0 means bare.
    pub plant: Vec<u16>,
    /// Living plant mass on the cell.
    pub bio: Vec<f32>,
    /// How strongly the cell is burning. 0 means not burning.
    pub burn: Vec<f32>,
    /// Recently burnt ground (decays). For drawing.
    pub char: Vec<f32>,
    /// Times each cell has caught fire since the world began (saturating). For observers only.
    pub fires: Vec<u16>,
    pub species: Vec<Species>,
    pub burning: Vec<u32>,
    /// Slots in `species` that no cell uses any more and can be reused.
    pub free: Vec<u16>,

    pub wind: (f32, f32),
    /// The direction the wind returns to. Set once per world.
    pub prevailing: (f32, f32),
    pub ledger: Ledger,
    pub(crate) scratch: Vec<f32>,
    pub pixels: Vec<u8>,
}

impl World {
    #[inline]
    pub fn idx(&self, x: usize, y: usize) -> usize {
        y * self.w + x
    }
    #[inline]
    pub fn is_edge(&self, i: usize) -> bool {
        let x = i % self.w;
        let y = i / self.w;
        x == 0 || y == 0 || x == self.w - 1 || y == self.h - 1
    }
    pub fn year(&self) -> f32 {
        self.tick as f32 / YEAR as f32
    }

    /// How much sunlight reaches a row, 0..~1.3. The top of the map is the pole, the bottom the equator.
    #[inline]
    pub fn insolation(&self, i: usize) -> f32 {
        self.dials.sun * (0.40 + 0.60 * self.lat[i])
    }

    /// The temperature a cell would settle at with no fire and no painting.
    #[inline]
    pub fn equilibrium(&self, i: usize, season: f32) -> f32 {
        let lat = self.lat[i];
        let above = (self.height[i] - self.dials.sea).max(0.0);
        -15.0 + 45.0 * self.insolation(i) + season * (1.0 - 0.6 * lat) - 55.0 * above
    }

    /// Season signal in degrees: positive in summer, negative in winter.
    #[inline]
    pub fn season(&self) -> f32 {
        // A year starts in spring.
        let phase = ((self.tick + YEAR / 4) % YEAR) as f32 / YEAR as f32;
        // Triangle wave instead of a sine, so results match bit for bit on every platform.
        let tri = 1.0 - 4.0 * (phase - 0.5).abs();
        11.0 * self.dials.tilt * tri
    }

    /// Advance the world by one day.
    pub fn step(&mut self) {
        crate::flows::sea_edge(self);
        crate::flows::water(self);
        if self.tick % 2 == 0 {
            crate::flows::heat(self);
            crate::flows::air(self);
        }
        crate::plants::fire(self);
        crate::plants::grow(self);
        self.tick += 1;
    }

    pub fn run(&mut self, ticks: u64) {
        for _ in 0..ticks {
            self.step();
        }
    }
}
