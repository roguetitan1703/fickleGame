//! Calibration measures on generated worlds, against the step 3 targets.
//! `cargo run --release --example calib -- [years] [name=value ...]`; seeds 3, 9, 14, 21; the last
//! year of the run is measured.
use fickle_core::engine;
use fickle_core::gen::{self, new_world, Options};
use fickle_core::settings::Settings;
use fickle_core::World;

fn land(wd: &World, i: usize) -> bool {
    !wd.is_sea(i) && wd.height[i] > wd.dials.sea
}

fn river(wd: &World, i: usize) -> bool {
    land(wd, i) && wd.heat[i] >= wd.set.freeze && wd.water[i] >= 0.05 && wd.water_speed(i) >= 200.0
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let years: u64 = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(8);
    let mut set = Settings::default();
    set.apply(&a[2.min(a.len())..].to_vec()).unwrap();
    println!("seed | rain on land m/yr: all land, wetter half, driest tenth | dry land: rain < 0.25 m/yr, soil fullness < 0.15 (year mean) | summer snow line at mid-latitude (m above sea) | sea evaporation m/yr | rivers flowing all 12 months: cells, of them on drainage >= 10000 km2, largest drainage among them (km2) | wind m/day");
    for seed in [3u64, 9, 14, 21] {
        let mut wd = new_world(Options { seed, set: set.clone(), ..Options::default() });
        let n = wd.w * wd.h;
        wd.run((years - 1) * wd.steps_per_year());
        wd.hooks.trace = true;
        wd.run(1);
        for v in wd.trace_rain.iter_mut() {
            *v = 0.0;
        }
        let spm = wd.steps_for_days(30.0);
        let mut all_year = vec![true; n];
        let mut dry_soil = 0.0f64;
        let mut snow_line = f32::NAN;
        let (mut freeze_h, mut top_h) = (0.0f32, 0.0f32);
        let evap0 = wd.flow_total(engine::F_EVAP_SEA);
        let mut wind = 0.0f32;
        for month in 0..12 {
            wd.run(spm - if month == 0 { 1 } else { 0 });
            wind += (wd.wind.0.abs() + wd.wind.1.abs()) / 12.0;
            let (mut l, mut d) = (0.0, 0.0);
            for i in 0..n {
                all_year[i] &= river(&wd, i);
                if land(&wd, i) && wd.water[i] < 0.12 {
                    l += 1.0;
                    if wd.moist[i] < 0.15 {
                        d += 1.0;
                    }
                }
            }
            dry_soil += d / l / 12.0;
            // Mid-summer is day 90 of the year (the year starts in spring): month index 2 ends on day 90.
            if month == 2 {
                // Mid-latitude land in 100 m bands above the sea: the lowest band where at least half
                // the cells lie under snow or ice.
                let mut bins = vec![(0u32, 0u32); 80];
                for i in 0..n {
                    if land(&wd, i) && wd.lat[i] >= 0.4 && wd.lat[i] <= 0.6 {
                        let b = (((wd.height[i] - wd.dials.sea) / 100.0) as usize).min(79);
                        bins[b].0 += 1;
                        if wd.water[i] > 0.01 && wd.heat[i] < wd.set.freeze {
                            bins[b].1 += 1;
                        }
                    }
                }
                // Freezing height: each mid-latitude land cell's height plus how far above it the
                // air would reach freezing at the lapse rate; the mean, and the highest ground.
                let (mut fz, mut k, mut top) = (0.0f64, 0.0f64, 0.0f32);
                for i in 0..n {
                    if land(&wd, i) && wd.lat[i] >= 0.4 && wd.lat[i] <= 0.6 {
                        fz += (wd.height[i] - wd.dials.sea + (wd.heat[i] - wd.set.freeze) / wd.set.lapse) as f64;
                        k += 1.0;
                        top = top.max(wd.height[i] - wd.dials.sea);
                    }
                }
                freeze_h = (fz / k) as f32;
                top_h = top;
                for (b, (c, s)) in bins.iter().enumerate() {
                    if *c >= 3 && *s * 2 >= *c {
                        snow_line = b as f32 * 100.0;
                        break;
                    }
                }
            }
        }
        let sea_area = (0..n).filter(|&i| wd.is_sea(i)).count() as f64 * wd.book.cell_area;
        let evap = (wd.flow_total(engine::F_EVAP_SEA) - evap0) / sea_area;
        let mut rain: Vec<f32> = (0..n).filter(|&i| land(&wd, i)).map(|i| wd.trace_rain[i]).collect();
        rain.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let mean = |v: &[f32]| v.iter().map(|x| *x as f64).sum::<f64>() / v.len().max(1) as f64;
        let half = rain.len() / 2;
        let tenth = rain.len() / 10;
        let dry_rain = rain.iter().filter(|r| **r < 0.25).count() as f64 / rain.len() as f64;
        // Drainage of each map cell from the land's 1 km grid (largest under its footprint).
        let t = gen::land_for(seed, &gen::shape_of(&wd.set));
        let (nx, ny) = t.dims();
        let (sx, sy) = (nx / wd.w, ny / wd.h);
        let drain = |i: usize| {
            let (x, y) = (i % wd.w, i / wd.w);
            let mut m = 0.0f32;
            for gy in y * sy..(y + 1) * sy {
                for gx in x * sx..(x + 1) * sx {
                    m = m.max(t.drainage_km2(gx, gy));
                }
            }
            m
        };
        let ry: Vec<usize> = (0..n).filter(|&i| all_year[i]).collect();
        let big = ry.iter().filter(|&&i| drain(i) >= 10000.0).count();
        let largest = ry.iter().map(|&i| drain(i)).fold(0.0f32, f32::max);
        println!(
            "{:>4} | {:.2} {:.2} {:.3} | {:.0}% {:.0}% | {} | {:.2} | {} {} {:.0} | {:.0}",
            seed,
            mean(&rain),
            mean(&rain[half..]),
            mean(&rain[..tenth]),
            dry_rain * 100.0,
            dry_soil * 100.0,
            if snow_line.is_nan() { format!("none (freezing height {:.0}, highest ground {:.0})", freeze_h, top_h) } else { format!("{:.0} (freezing height {:.0})", snow_line, freeze_h) },
            evap,
            ry.len(),
            big,
            largest,
            wind
        );
    }
}
