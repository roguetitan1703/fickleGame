//! fickle-core: a deterministic world built from quantities, not types.
//!
//! No dependencies and no graphics. The same seed and the same inputs always give the same world,
//! which is what makes forking a world and sharing a world code possible.

pub mod brush;
pub mod flows;
pub mod gen;
pub mod observe;
pub mod plants;
pub mod render;
pub mod rng;
pub mod telemetry;
pub mod terrain;
pub mod world;

pub use world::{Dials, World};
