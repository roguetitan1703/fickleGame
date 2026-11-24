//! Standing fresh water per km2 of map at the start (lakes filled from the land's hints), by map size.
use fickle_core::gen::{new_world, Options};
fn main() {
    let seed: u64 = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(21);
    for w in [128usize, 256, 512] {
        let wd = new_world(Options { seed, spin_up_days: 0, bare: true, ..Options::default() }.sized(w));
        let n = wd.w * wd.h;
        let ca = wd.book.cell_area;
        let (mut fresh, mut cells, mut land) = (0.0f64, 0usize, 0usize);
        for i in 0..n {
            if !wd.is_sea(i) && wd.height[i] >= wd.dials.sea {
                land += 1;
                if wd.water[i] > 0.0 {
                    fresh += wd.water[i] as f64 * ca;
                    cells += 1;
                }
            }
        }
        let km2 = n as f64 * ca / 1e6;
        println!("{}x{}: fresh {:.0} m3/km2 of map, lake area {:.1}% of land", wd.w, wd.h, fresh / km2, 100.0 * cells as f64 / land as f64);
    }
}
