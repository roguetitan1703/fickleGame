//! Diagnostics for step 3, finding 4: where the water table sits, and what the checkerboards are.
//! `cargo run --release --example diag -- SEED YEARS [name=value ...]`
use fickle_core::gen::{new_world, Options};
use fickle_core::settings::Settings;
fn pct(v: &mut Vec<f32>, p: f32) -> f32 {
    if v.is_empty() {
        return f32::NAN;
    }
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[((v.len() - 1) as f32 * p) as usize]
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let seed: u64 = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(21);
    let years: u64 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(30);
    let mut set = Settings::default();
    set.apply(&a[3.min(a.len())..].to_vec()).unwrap();
    let mut wd = new_world(Options { seed, set, ..Options::default() });
    wd.run(years * wd.steps_per_year());
    let (w, h) = (wd.w, wd.h);
    let n = w * h;
    let cut = wd.set.stream_cut;
    // Water table below the ground on land, by cell kind.
    let land: Vec<usize> = (0..n).filter(|&i| !wd.is_sea(i) && wd.height[i] > wd.dials.sea).collect();
    let mut all: Vec<f32> = land.iter().map(|&i| wd.height[i] - wd.table(i)).collect();
    let above_bed = all.iter().filter(|d| **d < cut).count() as f32 / all.len() as f32;
    let above_ground = all.iter().filter(|d| **d <= 0.0).count() as f32 / all.len() as f32;
    let riv: Vec<usize> = land.iter().copied().filter(|&i| wd.heat[i] >= wd.set.freeze && wd.water[i] > 0.08 && wd.water[i] < 1.0).collect();
    let mut rv: Vec<f32> = riv.iter().map(|&i| wd.height[i] - wd.table(i)).collect();
    let rv_bed = rv.iter().filter(|d| **d < cut).count() as f32 / rv.len().max(1) as f32;
    println!("year {}: water table depth below ground on land (m): p10 {:.1} p25 {:.1} median {:.1} p75 {:.1} p90 {:.1}", years, pct(&mut all.clone(), 0.1), pct(&mut all.clone(), 0.25), pct(&mut all.clone(), 0.5), pct(&mut all.clone(), 0.75), pct(&mut all, 0.9));
    println!("  share of land whose table is above the stream beds ({} m down): {:.0}%, above the ground: {:.0}%", cut, above_bed * 100.0, above_ground * 100.0);
    println!(
        "  river cells (fresh water 0.08-1 m): {} cells, table depth p25 {:.1} median {:.1} p75 {:.1}; {:.0}% have the table above their stream beds",
        riv.len(),
        pct(&mut rv.clone(), 0.25),
        pct(&mut rv.clone(), 0.5),
        pct(&mut rv, 0.75),
        rv_bed * 100.0
    );
    let mut sp: Vec<f32> = land.iter().copied().filter(|&i| wd.heat[i] >= wd.set.freeze && wd.water[i] >= 0.05 && wd.water_speed(i) > 0.0).map(|i| wd.water_speed(i)).collect();
    println!("  speed of moving standing water at least 0.05 m deep (m/day): {} cells, p25 {:.0} median {:.0} p75 {:.0} p90 {:.0}", sp.len(), pct(&mut sp.clone(), 0.25), pct(&mut sp.clone(), 0.5), pct(&mut sp.clone(), 0.75), pct(&mut sp, 0.9));
    // Thickness of the layer that can hold groundwater, for scale.
    println!("  (the layer that holds groundwater is {} m thick in soil, sand and clay, {} m in rock)", wd.set.soil_gw_depth, wd.set.rock_gw_depth);

    // Checkerboards over time: residual signs in 5 monthly samples, for cells alternating in all 5.
    {
        let resid = |f: &Vec<f32>| -> (Vec<f32>, Vec<bool>) {
            let (mn, mx) = f.iter().fold((f32::MAX, f32::MIN), |a, v| (a.0.min(*v), a.1.max(*v)));
            let tol = 1e-3 * (mx - mn).max(1e-12);
            let res: Vec<f32> = (0..n).map(|i| { let (x, y) = (i % w, i / w); if x == 0 || y == 0 || x == w - 1 || y == h - 1 { 0.0 } else { f[i] - 0.25 * (f[i - 1] + f[i + 1] + f[i - w] + f[i + w]) } }).collect();
            let alt = (0..n).map(|i| { let (x, y) = (i % w, i / w); x > 0 && y > 0 && x < w - 1 && y < h - 1 && res[i].abs() > tol && [i - 1, i + 1, i - w, i + w].iter().all(|&j| res[i] * res[j] < 0.0 && res[j].abs() > tol) }).collect();
            (res, alt)
        };
        let mut wd2 = wd.clone();
        for (k, name) in ["nutrients", "plant mass"].iter().enumerate() {
            let mut signs: Vec<Vec<i8>> = vec![Vec::new(); n];
            let mut all = vec![true; n];
            let mut kinds_same = vec![true; n];
            let mut w3 = wd2.clone();
            for _ in 0..5 {
                w3.run(w3.steps_for_days(30.0));
                let f = if k == 0 { w3.nutr.clone() } else { w3.bio.clone() };
                let (res, alt) = resid(&f);
                for i in 0..n {
                    all[i] &= alt[i];
                    signs[i].push(if res[i] > 0.0 { 1 } else { -1 });
                    if alt[i] {
                        kinds_same[i] &= [i - 1, i + 1, i - w, i + w].iter().all(|&j| w3.plant[j] == w3.plant[i]);
                    }
                }
            }
            let cells: Vec<usize> = (0..n).filter(|&i| all[i]).collect();
            let steady = cells.iter().filter(|&&i| signs[i].iter().all(|s| *s == signs[i][0])).count();
            let same = cells.iter().filter(|&&i| kinds_same[i]).count();
            println!("{} over 5 monthly samples: {} cells alternate in all 5; {} keep the same sign throughout (the rest flip); {} have the same plant kind as all 4 neighbours in every sample", name, cells.len(), steady, same);
        }
        wd2.tick += 0;
    }
    // Checkerboards: cells off their 4 neighbours' mean with the opposite sign to all of them.
    for (name, f) in [("nutrients", wd.nutr.clone()), ("plant mass", wd.bio.clone())] {
        let (mn, mx) = f.iter().fold((f32::MAX, f32::MIN), |a, v| (a.0.min(*v), a.1.max(*v)));
        let tol = 1e-3 * (mx - mn).max(1e-12);
        let res: Vec<f32> = (0..n)
            .map(|i| {
                let (x, y) = (i % w, i / w);
                if x == 0 || y == 0 || x == w - 1 || y == h - 1 {
                    return 0.0;
                }
                f[i] - 0.25 * (f[i - 1] + f[i + 1] + f[i - w] + f[i + w])
            })
            .collect();
        let alt: Vec<bool> = (0..n)
            .map(|i| {
                let (x, y) = (i % w, i / w);
                x > 0 && y > 0 && x < w - 1 && y < h - 1 && res[i].abs() > tol && [i - 1, i + 1, i - w, i + w].iter().all(|&j| res[i] * res[j] < 0.0 && res[j].abs() > tol)
            })
            .collect();
        let cells: Vec<usize> = (0..n).filter(|&i| alt[i]).collect();
        // Of the cells off their neighbours, how many differ in plant kind from all four, and is
        // the sign of the residual tied to the parity of x + y across the map?
        let other_kind = cells.iter().filter(|&&i| [i - 1, i + 1, i - w, i + w].iter().all(|&j| wd.plant[j] != wd.plant[i])).count();
        let same_kind = cells.iter().filter(|&&i| [i - 1, i + 1, i - w, i + w].iter().all(|&j| wd.plant[j] == wd.plant[i])).count();
        let (mut even_pos, mut even_neg, mut odd_pos, mut odd_neg) = (0, 0, 0, 0);
        for &i in &cells {
            let even = (i % w + i / w) % 2 == 0;
            match (even, res[i] > 0.0) {
                (true, true) => even_pos += 1,
                (true, false) => even_neg += 1,
                (false, true) => odd_pos += 1,
                (false, false) => odd_neg += 1,
            }
        }
        let bare_or_planted_mix = cells.iter().filter(|&&i| [i - 1, i + 1, i - w, i + w].iter().any(|&j| (wd.plant[j] == 0) != (wd.plant[i] == 0))).count();
        println!(
            "{}: {} alternating cells; {} differ in plant kind from all 4 neighbours, {} share their kind with all 4; {} have a bare/planted difference with a neighbour; sign by parity: even + {} even - {} odd + {} odd - {}",
            name,
            cells.len(),
            other_kind,
            same_kind,
            bare_or_planted_mix,
            even_pos,
            even_neg,
            odd_pos,
            odd_neg
        );
    }
}
