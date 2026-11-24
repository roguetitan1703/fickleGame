//! What holds a plant on cold high ground: `cargo run --release --example peak -- SEED YEARS CELLS`.
//! Picks the coldest planted land cell more than 1500 m above the sea (by temperature over the last
//! year, sampled every 10 days) and prints its plant's economy through the year.

use fickle_core::gen::{new_world, Options};
use fickle_core::plants::{economy, place_at, Place, year_surplus};
use fickle_core::telemetry::genes_text;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let seed: u64 = a.get(1).and_then(|v| v.parse().ok()).unwrap_or(9);
    let years: u64 = a.get(2).and_then(|v| v.parse().ok()).unwrap_or(100);
    let cells: usize = a.get(3).and_then(|v| v.parse().ok()).unwrap_or(96);
    let mut o = Options { seed, ..Options::default() }.sized(cells);
    o.set.threads = 1.0;
    let mut wd = new_world(o);
    let n = wd.w * wd.h;
    wd.run((years - 1) * wd.steps_per_year());
    let step = wd.steps_for_days(10.0);
    let k = (wd.steps_per_year() / step) as f32;
    let (mut mean, mut lo, mut hi, mut planted) = (vec![0.0f32; n], vec![f32::MAX; n], vec![f32::MIN; n], vec![0u32; n]);
    for _ in 0..k as u64 {
        wd.run(step);
        for i in 0..n {
            mean[i] += wd.heat[i] / k;
            lo[i] = lo[i].min(wd.heat[i]);
            hi[i] = hi[i].max(wd.heat[i]);
            if wd.plant[i] != 0 {
                planted[i] += 1;
            }
        }
    }
    let high: Vec<usize> = (0..n).filter(|&i| !wd.is_sea(i) && wd.water[i] < 0.12 && wd.height[i] - wd.dials.sea > 1500.0).collect();
    let cold: Vec<usize> = high.iter().cloned().filter(|&i| mean[i] < 0.0).collect();
    let cold_planted = cold.iter().filter(|&&i| planted[i] as f32 >= k).count();
    println!("seed {}, year {}: {} land cells above 1500 m, {} of them with mean temperature under 0 C, {} of those planted all year", seed, years, high.len(), cold.len(), cold_planted);
    let pick = high.iter().cloned().filter(|&i| wd.plant[i] != 0).min_by(|a, b| mean[*a].partial_cmp(&mean[*b]).unwrap());
    let Some(i) = pick else { println!("no planted cell above 1500 m"); return };
    let p = wd.plant[i] as usize;
    let sp = &wd.species[p];
    println!(
        "cell {} ({}, {}): {:.0} m above sea, material {}, temperature mean {:.1} C, coldest {:.1}, warmest {:.1} (10-day samples), soil {:.2} full, driest lately {:.2}, water table {:.1} m down, nutrients {:.3} kg/m2, standing water {:.3} m",
        i, i % wd.w, i / wd.w, wd.height[i] - wd.dials.sea, wd.mat[i], mean[i], lo[i], hi[i], wd.moist[i], wd.dry[i], wd.height[i] - wd.table(i), wd.nutr[i], wd.water[i]
    );
    println!("plant: mass {:.2} of full {:.2} kg/m2, best {:.1} C, width {:.1} C, {}", wd.bio[i], sp.cap, sp.topt, sp.twid, genes_text(sp));
    let pl = place_at(&wd, i);
    for (nm, h) in [("mean", mean[i]), ("coldest", lo[i]), ("warmest", hi[i])] {
        let q = Place { heat: h, ..pl };
        let (make, lr, _) = economy(&wd.set, sp, &q);
        let z = (h - sp.topt).abs() / sp.twid;
        println!("  at the {} temperature {:.1} C: makes {:.5} kg/m2/day, loses {:.5} /day of its mass ({:.5} kg/m2/day for a full stand), surplus {:.5}; distance from best {:.2} widths (harsh loss starts at {:.1})", nm, h, make, lr, lr * sp.cap, make - lr * sp.cap, z, wd.set.harsh_z - 0.5);
    }
    println!("  surplus over the year (the in-stand judge): {:.5} kg/m2/day", year_surplus(&wd, sp, i));
}
