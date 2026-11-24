//! Writing results to disk and assembling out/lab/report.md.

use crate::detect::{detector_name, weight, Anomaly};
use crate::sim::Sim;

pub fn save_anomalies(path: &str, list: &[Anomaly]) {
    let mut s = String::new();
    for a in list {
        s.push_str(&format!("{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n", a.detector, a.field, a.run, a.x, a.y, a.day, a.score, a.text.replace('\t', " "), a.replay));
    }
    std::fs::write(path, s).unwrap();
}

pub fn load_anomalies(path: &str) -> Vec<Anomaly> {
    let Ok(s) = std::fs::read_to_string(path) else { return Vec::new() };
    s.lines()
        .filter_map(|l| {
            let p: Vec<&str> = l.split('\t').collect();
            if p.len() < 9 {
                return None;
            }
            Some(Anomaly { detector: p[0].parse().ok()?, field: p[1].into(), run: p[2].into(), x: p[3].parse().ok()?, y: p[4].parse().ok()?, day: p[5].parse().ok()?, score: p[6].parse().ok()?, text: p[7].into(), replay: p[8].into() })
        })
        .collect()
}

/// Group anomalies of the same kind (detector, field, first word of the text) and rank the groups by
/// their worst member.
pub fn ranked(all: &[Anomaly]) -> Vec<(Anomaly, usize, Vec<String>)> {
    let mut groups: Vec<(String, Anomaly, usize, Vec<String>)> = Vec::new();
    for a in all {
        let sub = ["in time", "in space", "stuck", "runaway", "cliff", "reversal", "non-finite", "outside"].iter().find(|w| a.text.contains(**w)).cloned().unwrap_or("");
        let key = format!("{}|{}|{}", a.detector, a.field, sub);
        match groups.iter_mut().find(|g| g.0 == key) {
            Some(g) => {
                g.2 += 1;
                if g.3.len() < 400 {
                    g.3.push(a.run.clone());
                }
                if weight(a) > weight(&g.1) {
                    g.1 = a.clone();
                }
            }
            None => groups.push((key, a.clone(), 1, vec![a.run.clone()])),
        }
    }
    groups.sort_by(|a, b| weight(&b.1).partial_cmp(&weight(&a.1)).unwrap());
    groups.into_iter().map(|g| (g.1, g.2, g.3)).collect()
}

pub fn anomaly_table(list: &[(Anomaly, usize, Vec<String>)], n: usize) -> String {
    let mut s = String::from("| rank | detector | field | runs with it | worst instance | where (x,y), day | replay |\n|---|---|---|---|---|---|---|\n");
    for (k, (a, c, _)) in list.iter().take(n).enumerate() {
        s.push_str(&format!(
            "| {} | {} ({}) | {} | {} | {}: {} | ({},{}), day {} | `{}` |\n",
            k + 1,
            a.detector,
            detector_name(a.detector),
            a.field,
            c,
            a.run,
            a.text.replace('|', "/"),
            a.x,
            a.y,
            a.day,
            a.replay
        ));
    }
    s
}

/// The fixed part of the standing-water section: how the rules move water into the ground, quoted,
/// and the rates in numbers.
pub fn standing_water_rules() -> String {
    let mut s = String::new();
    s.push_str("How the rules move standing water into the ground. `core/src/plants.rs`, `fn soil`, which `grow` calls for a quarter of the rows each day (so each cell once every 4 days):\n\n```rust\n    // Standing water soaks in.\n    if wd.water[i] > 0.0 && wd.heat[i] > FREEZE {\n        let room = (1.0 - wd.moist[i]).max(0.0) * m.hold;\n        let s = wd.water[i].min(m.porosity * 4.0).min(room);\n        wd.water[i] -= s;\n        wd.moist[i] += s / m.hold;\n    }\n```\n\nand the rates, `core/src/world.rs`:\n\n```rust\n    Material { name: \"soil\", porosity: 0.0010, hold: 0.020, ... },\n    Material { name: \"sand\", porosity: 0.0030, hold: 0.007, ... },\n    Material { name: \"rock\", porosity: 0.0001, hold: 0.002, ... },\n    Material { name: \"clay\", porosity: 0.0003, hold: 0.026, ... },\n```\n\nWater leaves the soil only by evaporation from the cell itself (`core/src/flows.rs`, `fn air`, every second day, only when no water stands on the cell, only above 0 degrees, only while fullness > 0.02) and by seeping sideways to drier soil (`fn seep`, 6% of the difference every 4 days). There is no drainage downward: soil is a bucket of fixed size on top of a waterproof floor. The flow over the surface (`fn water`, every day) moves a quarter of the surface-height difference between each pair of neighbours, row by row, in a direction that alternates each day; it never reads the soil.\n\n");
    s.push_str("| ground | soaks per day (depth) | holds when full (depth) | days of soaking to fill from dry | in metres if one height unit is 8.46 km: soak per day / capacity |\n|---|---|---|---|---|\n");
    for (_, name, por, hold) in Sim::materials() {
        s.push_str(&format!("| {} | {} | {} | {:.1} | {:.2} m / {:.0} m |\n", name, por, hold, hold / por, por * 8460.0, hold * 8460.0));
    }
    s.push_str("\nThe height scale: the engine says heat falls 55 degrees per unit of height above the sea (`World::equilibrium`); real air cools about 6.5 degrees per kilometre, so one unit of height (and of water depth, which is added to height in the flow rule) is about 8.46 km. On that scale soil soaks 8.5 m a day and holds 169 m; rain in a default world (bench `rain-ground`) is about 4.2e-5 a day on land, 0.35 m a day or 129 m a year. The engine declares no units; this conversion only shows that the depths are not on any one real scale.\n\n");
    s
}
