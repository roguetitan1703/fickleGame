//! Step 4 diagnosis: the simulation's river cells that lie off the land's river hints, by the
//! drainage of the cell's own main stem, its height and its depth.
use fickle_core::gen::{footprint, land_for, new_world, shape_of, Options};
fn main() {
    let seed: u64 = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(21);
    let mut wd = new_world(Options { seed, ..Options::default() });
    wd.run(wd.steps_per_year());
    let t = land_for(seed, &shape_of(&wd.set));
    let f = footprint(&t, wd.w, wd.h);
    let (w, h) = (wd.w, wd.h);
    let near = |i: usize| {
        let (x, y) = ((i % w) as isize, (i / w) as isize);
        for dy in -1..=1 {
            for dx in -1..=1 {
                let (nx, ny) = (x + dx, y + dy);
                if nx >= 0 && ny >= 0 && nx < w as isize && ny < h as isize && f.river[ny as usize * w + nx as usize] {
                    return true;
                }
            }
        }
        false
    };
    let rv: Vec<usize> = (0..w * h)
        .filter(|&i| !wd.is_sea(i) && wd.height[i] > wd.dials.sea && wd.heat[i] >= wd.set.freeze && wd.water[i] >= 0.05 && wd.water_speed(i) >= 200.0)
        .collect();
    let off: Vec<usize> = rv.iter().cloned().filter(|&i| !near(i)).collect();
    println!("river cells {}, off-hint {}", rv.len(), off.len());
    let buckets = [0.0f32, 10.0, 30.0, 60.0, 100.0, 150.0, 1e9];
    for b in 0..6 {
        let c = off.iter().filter(|&&i| f.stem_km2[i] >= buckets[b] && f.stem_km2[i] < buckets[b + 1]).count();
        let all = (0..w * h).filter(|&i| !wd.is_sea(i) && wd.height[i] > wd.dials.sea && f.stem_km2[i] >= buckets[b] && f.stem_km2[i] < buckets[b + 1]).count();
        println!("  stem {:>5}-{:>5} km2: {:>4} off-hint river cells ({} land cells in bucket)", buckets[b], buckets[b + 1], c, all);
    }
    let hb = [0.0f32, 200.0, 500.0, 1000.0, 2000.0, 1e9];
    for b in 0..5 {
        let c = off.iter().filter(|&&i| wd.height[i] >= hb[b] && wd.height[i] < hb[b + 1]).count();
        let on = rv.iter().filter(|&&i| near(i) && wd.height[i] >= hb[b] && wd.height[i] < hb[b + 1]).count();
        println!("  height {:>5}-{:>5} m: off {:>4}, on/near {:>4}", hb[b], hb[b + 1], c, on);
    }
    let lk = off.iter().filter(|&&i| f.lake_share[i] > 0.0).count();
    let deep = off.iter().filter(|&&i| wd.water[i] > 0.3).count();
    let mut sp: Vec<f32> = off.iter().map(|&i| wd.water_speed(i)).collect();
    sp.sort_by(|a, b| a.partial_cmp(b).unwrap());
    println!("  off-hint on a lake hint {}, deeper than 0.3 m {}, speed median {:.0} m/day", lk, deep, sp.get(sp.len() / 2).copied().unwrap_or(0.0));
    let mut rain: Vec<f32> = off.iter().map(|&i| wd.rain[i]).collect();
    rain.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let mut rall: Vec<f32> = (0..w * h).filter(|&i| !wd.is_sea(i) && wd.height[i] > wd.dials.sea).map(|i| wd.rain[i]).collect();
    rall.sort_by(|a, b| a.partial_cmp(b).unwrap());
    println!("  recent rain median: off-hint river cells {:.5}, all land {:.5}", rain[rain.len() / 2], rall[rall.len() / 2]);
}
