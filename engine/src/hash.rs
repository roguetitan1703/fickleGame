use crate::save::to_bytes;
use crate::world::World;

pub fn fingerprint(w: &World) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in to_bytes(w) {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}
