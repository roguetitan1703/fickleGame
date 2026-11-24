//! Share of what stands make that goes to upkeep: `cargo run --release --example upkeep -- SEED YEARS CELLS [name=value ...]`.
//! Runs to YEARS - 1, then over one year (every 10 days) sums over planted land cells what each
//! stand makes (as `plants::plant` works it out: full-stand making from `economy`, which includes the
//! water cap, times how full the stand is) and what it loses (`economy`'s loss share times its mass).

use fickle_core::gen::{new_world, Options};
use fickle_core::plants::{economy, place_at};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let seed: u64 = a.get(1).and_then(|v| v.parse().ok()).unwrap_or(9);
    let years: u64 = a.get(2).and_then(|v| v.parse().ok()).unwrap_or(100);
    let cells: usize = a.get(3).and_then(|v| v.parse().ok()).unwrap_or(96);
    let mut o = Options { seed, ..Options::default() }.sized(cells);
    o.set.threads = 1.0;
    o.set.apply(&a[4.min(a.len())..].to_vec()).expect("settings");
    let mut wd = new_world(o);
    wd.run((years - 1) * wd.steps_per_year());
    let step = wd.steps_for_days(10.0);
    let (mut made, mut lost, mut kept_seed) = (0.0f64, 0.0f64, 0.0f64);
    for _ in 0..(wd.steps_per_year() / step) {
        wd.run(step);
        for i in 0..wd.w * wd.h {
            let p = wd.plant[i] as usize;
            if p == 0 || wd.is_sea(i) {
                continue;
            }
            let sp = &wd.species[p];
            let (make, lr, _) = economy(&wd.set, sp, &place_at(&wd, i));
            let bio = wd.bio[i];
            let m = make * ((bio + wd.set.sprout) / sp.cap).min(1.0);
            made += m as f64;
            kept_seed += (m * wd.set.seed_spend) as f64;
            lost += (lr * bio) as f64;
        }
    }
    println!(
        "seed {}, year {}: over the year, stands made {:.4e} and lost to upkeep and harm {:.4e} (kg/m2/day summed over cells and samples): upkeep is {:.3} of making; seed takes {:.3}",
        seed, years, made, lost, lost / made.max(1e-30), kept_seed / made.max(1e-30)
    );
}
