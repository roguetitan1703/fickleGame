//! Burnt area per year (share of land) over 40 years, 6 seeds, at three map sizes and two step lengths.
//! `cargo run --release --example fires -- [years] [name=value ...]`
use fickle_core::gen::{new_world, Options};
use fickle_core::settings::Settings;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let years: u64 = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(40);
    let mut set = Settings::default();
    set.apply(&a[2.min(a.len())..].to_vec()).unwrap();
    let configs = [(256usize, 1.0f32), (128, 1.0), (512, 1.0), (256, 0.5)];
    let seeds = [1u64, 3, 9, 14, 21, 33];
    let mut table = vec![vec![0.0f64; seeds.len()]; configs.len()];
    for (si, &seed) in seeds.iter().enumerate() {
        for (ci, &(w, dt)) in configs.iter().enumerate() {
            let mut wd = new_world(Options { seed, dt_days: dt, set: set.clone(), ..Options::default() }.sized(w));
            let b0 = wd.ledger.burnt;
            wd.run(years * wd.steps_per_year());
            let land = (0..wd.w * wd.h).filter(|&i| !wd.is_sea(i) && wd.height[i] >= wd.dials.sea).count() as f64;
            let share = (wd.ledger.burnt - b0) as f64 / land / years as f64;
            table[ci][si] = share;
            println!("seed {:>2} {}x{} dt {}: burnt {:.5} of land a year ({} cell fires)", seed, wd.w, wd.h, dt, share, wd.ledger.burnt - b0);
        }
    }
    println!("\nmean over seeds (and spread: lowest .. highest):");
    for (ci, &(w, dt)) in configs.iter().enumerate() {
        let v = &table[ci];
        let m = v.iter().sum::<f64>() / v.len() as f64;
        let lo = v.iter().cloned().fold(f64::MAX, f64::min);
        let hi = v.iter().cloned().fold(f64::MIN, f64::max);
        println!("  {}x{} dt {}: {:.5} ({:.5} .. {:.5}), {:+.0}% against 256 dt 1", w, w * 5 / 8, dt, m, lo, hi, (m / (table[0].iter().sum::<f64>() / v.len() as f64) - 1.0) * 100.0);
    }
}
