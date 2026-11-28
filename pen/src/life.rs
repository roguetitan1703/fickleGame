//! `life-report`: what one animal-year of situation T2 (the big pen, 12 animals, 60 days) was made of, per ten days.
//! Observation only: it runs `run_t2_world` as T2 does, with the act log on, and reads the world; it draws nothing.

use crate::boundary;
use crate::mind::{act, NN};
use crate::situations::run_t2_world;
use crate::world::*;
use std::collections::BTreeMap;

const BLOCK_DAYS: i64 = 10;
const NEEDS: [&str; NN] = ["energy", "water", "damage", "tired", "alone", "cold", "full"];

#[derive(Default, Clone)]
struct Block {
    /// sum over minutes of animals alive at the start of the minute
    animal_min: f64,
    need_sum: [f64; NN],
    fat_sum: f64,
    cells: f64,
    alive_end: usize,
    /// minutes by act code (0..=9); take in is split into 10 eat, 11 drink, 12 other
    minutes: [f64; 13],
    counts: [f64; 13],
    meals: BTreeMap<String, f64>,
    energy_in: f64,
    /// the old mind's family (table, net): over acts begun in the block that it learned from, the sum of |believed
    /// change - the quantity its learning step was aimed at| per need, and the number of acts; [0] all such acts, [1]
    /// take-in acts that gave energy, [2] take-in acts that gave water
    guess_err: [[f64; NN]; 3],
    guesses: [f64; 3],
}

pub fn life_report(rest: &[String]) -> Result<(), String> {
    let (mut mind, mut seed, mut variant, mut out) = ("table".to_string(), 1u64, 1usize, String::new());
    let mut i = 0;
    while i + 1 < rest.len() {
        let v = rest[i + 1].clone();
        match rest[i].as_str() {
            "--mind" => mind = v,
            "--seed" => seed = v.parse().map_err(|_| "--seed N")?,
            "--variant" => {
                variant = match v.as_str() {
                    "a" => 0,
                    "b" => 1,
                    "c" => 2,
                    _ => return Err("--variant a|b|c".into()),
                }
            }
            "--out" => out = v,
            f => return Err(format!("unknown flag {}", f)),
        }
        i += 2;
    }
    if out.is_empty() {
        return Err("--out FILE".into());
    }
    let s = report_text(&mind, seed, variant)?;
    if let Some(dir) = std::path::Path::new(&out).parent() {
        if !dir.as_os_str().is_empty() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
    }
    std::fs::write(&out, s).map_err(|e| e.to_string())?;
    Ok(())
}

/// The life report of one world and start as text.
pub fn report_text(mind: &str, seed: u64, variant: usize) -> Result<String, String> {
    let total = YEAR * DAY;
    let nb = (YEAR / BLOCK_DAYS) as usize;
    let bl = BLOCK_DAYS * DAY;
    let mut blocks = vec![Block::default(); nb];
    let mut prev: Vec<(i32, i32, bool)> = vec![];
    {
        let mut obs = |w: &World, t: i64| {
            // the minute just ended (t-1): how far each animal that lived through it moved
            if t > 0 && !prev.is_empty() {
                let b = ((t - 1) / bl) as usize;
                for (ci, c) in w.creatures.iter().enumerate() {
                    let (px, py, pa) = prev[ci];
                    if pa {
                        blocks[b].cells += (c.x - px).abs().max((c.y - py).abs()) as f64;
                    }
                }
            }
            // the end of a block: who is alive
            if t > 0 && t % bl == 0 {
                blocks[(t / bl - 1) as usize].alive_end = w.creatures.iter().filter(|c| c.alive).count();
            }
            if t < total {
                let b = (t / bl) as usize;
                for (ci, c) in w.creatures.iter().enumerate() {
                    if c.alive {
                        let g = crate::mind::gaps(w, ci);
                        blocks[b].animal_min += 1.0;
                        for k in 0..NN {
                            blocks[b].need_sum[k] += g[k];
                        }
                        blocks[b].fat_sum += c.body.fat_mass_share();
                    }
                }
            }
            prev = w.creatures.iter().map(|c| (c.x, c.y, c.alive)).collect();
        };
        let (_log, w) = {
            let (l, w) = run_t2_world(variant, seed, &mind, Some(&mut obs));
            (l, w)
        };
        let rows = w.act_log.as_ref().ok_or("no act log")?;
        let food_name = |p: &boundary::Props| -> String {
            let (col, sm) = (p[6] as i64, p[7] as i64);
            let m = w.tables.mats.iter().find(|m| m.kj_dry > 0.0 && m.colour as i64 == col && m.smell as i64 == sm).or_else(|| w.tables.mats.iter().find(|m| m.colour as i64 == col && m.smell as i64 == sm));
            match m {
                Some(m) => m.name.to_string(),
                None => format!("({},{})", col, sm),
            }
        };
        for r in rows.iter() {
            if r.tick0 >= total {
                continue;
            }
            let eat = r.act == act::TAKEIN && r.energy_in > 0.0;
            let drink = r.act == act::TAKEIN && !eat && r.water_in > 0.0;
            let code = if r.act == act::TAKEIN {
                if eat {
                    10
                } else if drink {
                    11
                } else {
                    12
                }
            } else {
                r.act as usize
            };
            let b0 = (r.tick0 / bl) as usize;
            if let (Some(bel), Some(aim)) = (r.belief.as_ref(), r.learn_target.as_ref()) {
                let sets = [true, r.act == act::TAKEIN && r.energy_in > 0.0, r.act == act::TAKEIN && r.water_in > 0.0];
                for (j, &on) in sets.iter().enumerate() {
                    if on {
                        for k in 0..NN {
                            blocks[b0].guess_err[j][k] += (bel[k] - aim[k]).abs();
                        }
                        blocks[b0].guesses[j] += 1.0;
                    }
                }
            }
            blocks[b0].counts[code] += 1.0;
            blocks[b0].energy_in += r.energy_in;
            if eat {
                if let Some(p) = r.target.as_ref() {
                    *blocks[b0].meals.entry(food_name(p)).or_default() += 1.0;
                }
            }
            for t in r.tick0..(r.tick0 + r.minutes).min(total) {
                blocks[(t / bl) as usize].minutes[code] += 1.0;
            }
        }
        // deaths by block
        let mut deaths: Vec<Vec<String>> = vec![vec![]; nb];
        for (ci, c) in w.creatures.iter().enumerate() {
            if let Some((t, cause)) = c.death {
                let b = ((t / bl) as usize).min(nb - 1);
                let need = match cause {
                    "hunger" => "energy",
                    "thirst" => "water",
                    o => o,
                };
                deaths[b].push(format!("{}:{}@d{}", need, cause, t / DAY + 1));
                let _ = ci;
            }
        }
        let mut s = format!("life-report mind {} seed {} variant {} (T2 big pen, 12 animals, {} days)\n", mind, seed, ["a", "b", "c"][variant], YEAR);
        s.push_str("columns, tab-separated per block: block, days, alive at the block's end (of 12), animal-days lived in the block (of 120); then PER LIVING ANIMAL (each divided by the animal-days lived in the block, not by 12): cells/day, meals/day, kJ_in/day, drinks/day, then act counts per living animal per day (approach, retreat, moveon, rest, strike, push, grip, takein_eat, release, goto, takein_drink, takein_other), then act share of the minutes acted in the same order, then mean needs per living animal-minute (energy, water, damage, tired, alone, cold, full), mean fat share per living animal-minute; then food kinds (meals per living animal per day), then deaths. A block in which no animal-minute was lived has no averages.\n");
        let order = [0usize, 1, 2, 3, 4, 5, 6, 10, 8, 9, 11, 12];
        for (b, k) in blocks.iter().enumerate() {
            let mut line = format!("{}\t{}-{}\t{}\t{:.3}", b + 1, b as i64 * BLOCK_DAYS + 1, (b as i64 + 1) * BLOCK_DAYS, k.alive_end, k.animal_min / DAY as f64);
            if k.animal_min <= 0.0 {
                line.push_str(&format!("\tno animal lived in this block: no averages\t{}\n", if deaths[b].is_empty() { "none".to_string() } else { deaths[b].join(",") }));
                s.push_str(&line);
                continue;
            }
            let ad = k.animal_min / DAY as f64;
            let am = k.animal_min;
            let tot_min: f64 = k.minutes.iter().sum::<f64>().max(1e-9);
            let meals: f64 = k.meals.values().sum();
            line.push_str(&format!("\t{:.2}\t{:.3}\t{:.1}\t{:.3}", k.cells / ad, meals / ad, k.energy_in / ad, k.counts[11] / ad));
            for &c in order.iter() {
                line.push_str(&format!("\t{:.3}", k.counts[c] / ad));
            }
            for &c in order.iter() {
                line.push_str(&format!("\t{:.4}", k.minutes[c] / tot_min));
            }
            for n in 0..NN {
                line.push_str(&format!("\t{:.4}", k.need_sum[n] / am));
            }
            line.push_str(&format!("\t{:.4}", k.fat_sum / am));
            let foods: Vec<String> = k.meals.iter().map(|(n, v)| format!("{}={:.3}", n.replace(' ', "_"), v / ad)).collect();
            line.push_str(&format!("\t{}", if foods.is_empty() { "none".to_string() } else { foods.join(";") }));
            line.push_str(&format!("\t{}\n", if deaths[b].is_empty() { "none".to_string() } else { deaths[b].join(",") }));
            s.push_str(&line);
        }
        s.push_str(&format!("need order: {}\n", NEEDS.join(", ")));
        // the guessing error (the old mind's family only): what it believed the chosen act would do to each need, against
        // the very quantity its learning step for that act was aimed at (what the act did judged against resting where it
        // began, plus gamma x the look-ahead, as `finish_act` forms it for the table's `learn` and the network's step);
        // only acts it learned from (not going to a remembered place, not an act cut short by death or the run's end)
        if blocks.iter().any(|k| k.guesses[0] > 0.0) {
            s.push_str("guessing error per block: label, block, days, acts, mean |belief - learning target| per need (energy, water, damage, tired, alone, cold, full), mean of the seven; guess = every act learned from, guess_eat = take-in acts that gave energy, guess_water = take-in acts that gave water (any take-in with water_in > 0, food included)\n");
            for (j, label) in ["guess", "guess_eat", "guess_water"].iter().enumerate() {
                for (b, k) in blocks.iter().enumerate() {
                    let mut line = format!("{}\t{}\t{}-{}\t{}", label, b + 1, b as i64 * BLOCK_DAYS + 1, (b as i64 + 1) * BLOCK_DAYS, k.guesses[j]);
                    if k.guesses[j] <= 0.0 {
                        line.push_str("\tnone\n");
                        s.push_str(&line);
                        continue;
                    }
                    let n = k.guesses[j];
                    let mut sum = 0.0;
                    for i in 0..NN {
                        line.push_str(&format!("\t{:.5}", k.guess_err[j][i] / n));
                        sum += k.guess_err[j][i] / n;
                    }
                    line.push_str(&format!("\t{:.5}\n", sum / NN as f64));
                    s.push_str(&line);
                }
            }
        }
        Ok(s)
    }
}
