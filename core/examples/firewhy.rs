//! Why fires start or not: `cargo run --release --example firewhy -- SEED YEARS CELLS`.
//! Every 30 days, over planted land cells: how many pass each gate of `plants::ignites` (fuel, rain,
//! standing water), and at what heat they would light; and the same for the neighbours of cells that
//! are burning. Uses only what main and the plants branch share, so it builds on both.

use fickle_core::gen::{new_world, Options};
use fickle_core::plants::ignites;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let seed: u64 = a.get(1).and_then(|v| v.parse().ok()).unwrap_or(9);
    let years: u64 = a.get(2).and_then(|v| v.parse().ok()).unwrap_or(60);
    let cells: usize = a.get(3).and_then(|v| v.parse().ok()).unwrap_or(96);
    let mut o = Options { seed, ..Options::default() }.sized(cells);
    o.set.threads = 1.0;
    // Further arguments: name=value settings.
    o.set.apply(&a[4.min(a.len())..].to_vec()).expect("settings");
    let mut wd = new_world(o);
    let n = wd.w * wd.h;
    let step = wd.steps_for_days(30.0);
    let samples = years * wd.steps_per_year() / step;
    let heats = [200.0f32, 280.0, 410.0, 600.0, 1000.0];
    // Totals over samples: [cells, fuel>min, rain ok, water ok, all gates, light at each heat..., moist sum, bio sum]
    let mut all = vec![0.0f64; 6 + heats.len()];
    let mut nb = vec![0.0f64; 6 + heats.len()];
    let (mut hi_cells, mut hi_planted, mut hi_heat) = (0.0f64, 0.0f64, 0.0f64);
    let tally = |t: &mut Vec<f64>, wd: &fickle_core::World, i: usize| {
        let p = wd.plant[i] as usize;
        if p == 0 {
            return;
        }
        let s = &wd.set;
        let sp = &wd.species[p];
        t[0] += 1.0;
        if wd.bio[i] > s.fuel_min {
            t[1] += 1.0;
        }
        if wd.rain[i] < s.fire_rain {
            t[2] += 1.0;
        }
        if wd.water[i] < s.fire_wet {
            t[3] += 1.0;
        }
        if ignites(s, wd.dials.oxygen, sp, wd.bio[i], 0.0, wd.water[i], wd.rain[i], wd.moist[i], 1e9).is_some() {
            t[4] += 1.0;
        }
        for (k, h) in heats.iter().enumerate() {
            if ignites(s, wd.dials.oxygen, sp, wd.bio[i], 0.0, wd.water[i], wd.rain[i], wd.moist[i], *h).is_some() {
                t[5 + k] += 1.0;
            }
        }
        let m = t.len();
        let _ = m;
    };
    let mut moist = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
    for _ in 0..samples {
        wd.run(step);
        for i in 0..n {
            if wd.is_sea(i) || wd.water[i] >= 0.12 {
                continue;
            }
            tally(&mut all, &wd, i);
            if wd.plant[i] != 0 {
                moist.0 += wd.moist[i] as f64;
                moist.1 += wd.bio[i] as f64;
            }
            if wd.height[i] - wd.dials.sea > 1500.0 {
                hi_cells += 1.0;
                hi_heat += wd.heat[i] as f64;
                if wd.plant[i] != 0 {
                    hi_planted += 1.0;
                }
            }
        }
        for &b in &wd.burning {
            let b = b as usize;
            let (x, y) = ((b % wd.w) as isize, (b / wd.w) as isize);
            for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (1, -1), (-1, 1), (1, 1)] {
                let (nx, ny) = (x + dx, y + dy);
                if nx < 0 || ny < 0 || nx >= wd.w as isize || ny >= wd.h as isize {
                    continue;
                }
                let j = ny as usize * wd.w + nx as usize;
                if wd.burn[j] > 0.0 {
                    continue;
                }
                tally(&mut nb, &wd, j);
                if wd.plant[j] != 0 {
                    moist.2 += wd.moist[j] as f64;
                    moist.3 += wd.bio[j] as f64;
                }
            }
        }
    }
    let show = |nm: &str, t: &Vec<f64>, m: f64, b: f64| {
        let c = t[0].max(1.0);
        println!(
            "{}: {:.0} planted cell-samples; fuel over fuel_min {:.3}; recent rain under fire_rain {:.3}; standing water under fire_wet {:.3}; all three {:.3}; would light at 200 C {:.4}, 280 C {:.4}, 410 C {:.4}, 600 C {:.4}, 1000 C {:.4}; mean soil {:.3} full; mean plant mass {:.2} kg/m2",
            nm, t[0], t[1] / c, t[2] / c, t[3] / c, t[4] / c, t[5] / c, t[6] / c, t[7] / c, t[8] / c, t[9] / c, m / c, b / c
        );
    };
    println!("seed {}, {} years, map {}x{}, samples every 30 days; cells lit since year 0: {}", seed, years, wd.w, wd.h, wd.ledger.burnt);
    show("planted land", &all, moist.0, moist.1);
    show("unburnt neighbours of burning cells", &nb, moist.2, moist.3);
    println!("land over 1500 m above sea: {:.0} cell-samples, planted share {:.3}, mean temperature {:.2} C", hi_cells, hi_planted / hi_cells.max(1.0), hi_heat / hi_cells.max(1.0));
}
