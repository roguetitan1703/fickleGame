//! Step 4: soil nutrients on land over time (median and mean of land cells), and the weathering
//! factor half / (half + N) they give, for choosing `weather_half`.
//! `cargo run --release --example soiln -- SEED YEARS [name=value ...]`
use fickle_core::gen::{new_world, Options};
use fickle_core::settings::Settings;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let seed: u64 = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(21);
    let years: u64 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(200);
    let mut set = Settings::default();
    set.apply(&a[3.min(a.len())..].to_vec()).expect("settings");
    let mut wd = new_world(Options { seed, set, ..Options::default() });
    let spy = wd.steps_per_year();
    let mut y = 0;
    loop {
        let n = wd.w * wd.h;
        let mut v: Vec<f32> = (0..n).filter(|&i| !wd.is_sea(i) && wd.height[i] > wd.dials.sea).map(|i| wd.nutr[i]).collect();
        v.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let mean = v.iter().map(|x| *x as f64).sum::<f64>() / v.len() as f64;
        let hf = wd.set.weather_half;
        let fac = v.iter().map(|x| (hf / (hf + x.max(0.0))) as f64).sum::<f64>() / v.len() as f64;
        println!("year {:>4}: land soil nutrients median {:.3} mean {:.3} p90 {:.3} kg/m2; mean weathering factor {:.3}", y, v[v.len() / 2], mean, v[v.len() * 9 / 10], fac);
        if y >= years {
            break;
        }
        wd.run(25 * spy);
        y += 25;
    }
}
