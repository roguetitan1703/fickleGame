use fickle_core::gen::{new_world, Options};
fn main() {
    let mut wd = new_world(Options { seed: 21, ..Options::default() });
    let n = wd.w * wd.h;
    let mut prev = wd.clone();
    for day in 0..360 * 60 {
        wd.run(1);
        let bad = (0..n).find(|&i| !(wd.nutr[i].is_finite() && wd.diss[i].is_finite() && wd.gdiss[i].is_finite() && wd.gw[i].is_finite() && wd.water[i].is_finite()));
        if let Some(i) = bad {
            println!("day {} cell {} ({},{}) sea {}", day, i, i % wd.w, i / wd.w, wd.is_sea(i));
            for (nm, a, b) in [("nutr", &prev.nutr, &wd.nutr), ("diss", &prev.diss, &wd.diss), ("gdiss", &prev.gdiss, &wd.gdiss), ("gw", &prev.gw, &wd.gw), ("water", &prev.water, &wd.water), ("height", &prev.height, &wd.height), ("moist", &prev.moist, &wd.moist)] {
                println!("  {} {:e} -> {:e}", nm, a[i], b[i]);
            }
            return;
        }
        if day % 30 == 0 {
            prev = wd.clone();
        }
    }
    println!("clean");
}
