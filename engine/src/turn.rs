// Law L11, part (c): the turning of a free piece. The arithmetic is that of `direction` in
// docs/spec/worked/L11turn.py. The 64 directions are held as a quarter of the circle, 17 whole
// numbers (2^30 times the cosine, rounded once); the rest follow by symmetry.

/// The fourth number of the draw: the letters TURN.
pub const TAG: u64 = 0x5455_524E;

pub const QUARTER: [i64; 17] = [
    1073741824, 1068571464, 1053110176, 1027506862, 992008094, 946955747, 892783698, 830013654, 759250125, 681174602,
    596538995, 506158392, 410903207, 311690799, 209476638, 105245103, 0,
];

/// The axis at `k` 64ths of a turn from pointing right, turning toward down (y grows downward).
pub fn direction(k: u64) -> (i64, i64) {
    let k = k & 63;
    let (q, i) = (k / 16, (k % 16) as usize);
    let (c, s) = (QUARTER[i], QUARTER[16 - i]);
    match q {
        0 => (c, s),
        1 => (-s, c),
        2 => (-c, -s),
        _ => (s, -c),
    }
}
