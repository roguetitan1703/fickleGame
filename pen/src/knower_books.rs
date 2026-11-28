//! `knower-books`: world A (decay on, food by rate) with knowers, one world, read between ticks (docs/LOG.md E12).
//! Per animal and block of 20 days: kJ eaten by food, minutes resting / handling / moving, drinks, reserve at the
//! block's end, damage taken. And the pen's books per season, by food: kJ grown, eaten, removed (decay, and things that
//! wander at the end of their life), lost as fruit spoils (sweet pulp to rotten pulp), and standing at the season's end.
//! Observation only: the world is the judge's (`situations::world_a_animals`, the reasons check on) and runs as it
//! always does.

use crate::knower::{kind_of, KINDS};
use crate::mind::{act, Target};
use crate::things::{Place, Thing};
use crate::world::*;

/// kinds of food counted (the root's, the last, is written only in a world changed to have roots)
const NK: usize = 10;
const BLOCK_DAYS: i64 = 20;
const SEASONS: [&str; 4] = ["spring", "summer", "autumn", "hard season"];

fn is_food(t: &Thing) -> bool {
    matches!(t.label, "fruit" | "nut kernel" | "tuber" | "grub" | "comb" | "hopper" | "leaf" | "berry" | "cap" | "root")
}

#[derive(Clone, Default)]
struct Cell {
    kj: [f64; NK],
    drinks: u64,
    damage: f64,
    fat_end: Option<f64>,
}

fn dmg_sum(c: &Creature) -> f64 {
    c.dmg_src.values().sum()
}

pub fn command(rest: &[String]) -> Result<(), String> {
    let usage = "knower-books [--seed N] [--animals N] [--days D] [--reach on|off] [--yield on|off (default: as --reach)] [--mind knower|finder] [--block D (default 20)] [--look-limit M] [--readings plain|old] [--tired cost|off] [--looks dealt|fixed] [--dead body|off] [--change NAME --change-at D] [--start-day Y] [--fat-limit F] [--sizes dealt|fixed] [--ground dealt|fixed] --out FILE";
    let mut e15 = crate::situations::E15::default();
    let (mut seed, mut animals, mut days, mut out) = (11u64, 12u32, CAL_A.year, String::new());
    let (mut mind, mut bd) = (crate::knower::NAME.to_string(), BLOCK_DAYS);
    let (mut reach, mut yields): (bool, Option<bool>) = (false, None);
    let mut i = 0;
    while i < rest.len() {
        let v = rest.get(i + 1).cloned().ok_or(format!("{} needs a value; {}", rest[i], usage))?;
        if e15.flag(&rest[i], &v)? {
            i += 2;
            continue;
        }
        match rest[i].as_str() {
            "--seed" => seed = v.parse().map_err(|_| format!("--seed N, got {}", v))?,
            "--animals" => animals = v.parse::<u32>().ok().filter(|&n| (1..=12).contains(&n)).ok_or(format!("--animals N, got {}", v))?,
            "--days" => days = v.parse::<i64>().ok().filter(|&d| d >= 1).ok_or(format!("--days D, got {}", v))?,
            "--out" => out = v,
            "--reach" => reach = crate::judge::on_off("--reach", &v)?,
            "--yield" => yields = Some(crate::judge::on_off("--yield", &v)?),
            "--mind" => {
                mind = match v.as_str() {
                    "knower" | "finder" => v.clone(),
                    _ => return Err(format!("--mind knower|finder, got {}", v)),
                }
            }
            "--block" => bd = v.parse::<i64>().ok().filter(|&d| d >= 1).ok_or(format!("--block D, got {}", v))?,
            f =>return Err(format!("unknown flag {}; {}", f, usage)),
        }
        i += 2;
    }
    let yields = yields.unwrap_or(reach);
    if out.is_empty() {
        return Err(usage.to_string());
    }
    if crate::judge::touches_sealed(seed, seed) {
        return Err(format!("seed {} is one of the sealed worlds 101..130", seed));
    }
    let t0 = std::time::Instant::now();
    let text = books(seed, &mind, animals, days, reach, yields, bd, e15);
    let mut text = text;
    text.push_str(&format!("\nwall: {:.1} s\n", t0.elapsed().as_secs_f64()));
    if let Some(dir) = std::path::Path::new(&out).parent() {
        if !dir.as_os_str().is_empty() {
            std::fs::create_dir_all(dir).map_err(|e| format!("{}: {}", out, e))?;
        }
    }
    std::fs::write(&out, text.as_bytes()).map_err(|e| format!("{}: {}", out, e))?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn books(seed: u64, mind: &str, animals: u32, days: i64, reach: bool, yields: bool, bd: i64, e15: crate::situations::E15) -> String {
    let mut w = crate::situations::world_a_e15(seed, mind, true, true, animals, reach, yields, e15);
    let n = w.creatures.len();
    // the kinds written: the root's only in a world changed to have roots
    let nkw = if e15.change == CH_ROOT { NK } else { NK - 1 };
    let nb = ((days + bd - 1) / bd) as usize;
    let mut cells = vec![vec![Cell::default(); nb]; n];
    // with any E15 setting on: tiredness summed over each animal's minutes alive (after the minute), and each day's peak
    // summed over the animal's days, by block
    let e15_on = e15 != crate::situations::E15::default();
    let mut tired_sum = vec![vec![0.0f64; nb]; n];
    let mut tired_min = vec![vec![0u64; nb]; n];
    let mut tired_peak = vec![0.0f64; n];
    let mut peak_sum = vec![vec![0.0f64; nb]; n];
    let mut peak_days = vec![vec![0u64; nb]; n];
    let mut dmg0: Vec<f64> = w.creatures.iter().map(dmg_sum).collect();
    // docs/LOG.md E24: per block, summed over the animals: take-ins that gave energy, by food; handling minutes by what the
    // act in hand was aimed at (a food thing, or a thing holding one, as that food; water; any other thing or none)
    let mut times = vec![[0u64; NK]; nb];
    let mut handle = vec![[0u64; NK + 2]; nb];
    let mut grown = [[0.0; NK]; 4];
    let mut eaten = [[0.0; NK]; 4];
    let mut removed = [[0.0; NK]; 4];
    let mut rotted = [[0.0; NK]; 4];
    let mut stand_start = [[0.0; NK]; 4];
    let mut stand_end = [[0.0; NK]; 4];
    let mut seen_season = [false; 4];
    // food things not gone: id, kind, kJ as last seen
    let mut live: Vec<(u32, usize, f64)> = vec![];
    for t in w.things.iter() {
        if t.place != Place::Gone && is_food(t) {
            live.push((t.id, kind_of(&w, t), w.food_kj(t.id)));
        }
    }
    let standing = |live: &Vec<(u32, usize, f64)>| {
        let mut s = [0.0; NK];
        for &(_, k, kj) in live.iter() {
            s[k] += kj;
        }
        s
    };
    let total = days * DAY;
    for t in 0..total {
        let s = w.season(t);
        if !seen_season[s] {
            seen_season[s] = true;
            stand_start[s] = standing(&live);
        }
        if t > 0 && w.season(t - 1) != s {
            stand_end[w.season(t - 1)] = standing(&live);
        }
        let b = (t / DAY / bd) as usize;
        let n0 = w.things.len();
        let alive0: Vec<bool> = w.creatures.iter().map(|c| c.alive).collect();
        let day = (t / DAY) as usize;
        let hm0: Vec<u32> = w.creatures.iter().map(|c| c.budget.get(day).map_or(0, |b| b.mins[1])).collect();
        w.tick();
        for ci in 0..n {
            let c = &w.creatures[ci];
            if c.budget.get(day).map_or(0, |b| b.mins[1]) <= hm0[ci] {
                continue;
            }
            let col = match c.open.as_ref().map(|op| op.opt.target) {
                Some(Target::Thing(id)) => {
                    let th = &w.things[id as usize];
                    if is_food(th) {
                        kind_of(&w, th)
                    } else {
                        match w.things.iter().find(|x| (x.place == Place::Inside(id) || x.place == Place::Under(id)) && is_food(x)) {
                            Some(x) => kind_of(&w, x),
                            None => NK + 1,
                        }
                    }
                }
                Some(Target::Water(..)) => NK,
                _ => NK + 1,
            };
            handle[b][col] += 1;
        }
        if e15_on {
            for ci in 0..n {
                if !alive0[ci] {
                    continue;
                }
                let c = &w.creatures[ci];
                if c.alive {
                    tired_sum[ci][b] += c.tired;
                    tired_min[ci][b] += 1;
                    tired_peak[ci] = tired_peak[ci].max(c.tired);
                }
                if (t + 1) % DAY == 0 || !c.alive {
                    peak_sum[ci][b] += tired_peak[ci];
                    peak_days[ci][b] += 1;
                    tired_peak[ci] = 0.0;
                }
            }
        }
        // what the animals took in this minute (an act begun and resolved in this tick)
        let mut ate: Vec<u32> = vec![];
        for ci in 0..n {
            let c = &w.creatures[ci];
            if let Some(op) = c.open.as_ref() {
                if op.tick0 == t && op.opt.act == act::TAKEIN {
                    match op.opt.target {
                        Target::Thing(id) if op.energy_in > 0.0 => {
                            let k = kind_of(&w, &w.things[id as usize]);
                            eaten[s][k] += op.energy_in;
                            cells[ci][b].kj[k] += op.energy_in;
                            times[b][k] += 1;
                            ate.push(id);
                        }
                        Target::Water(..) if op.water_in > 0.0 => cells[ci][b].drinks += 1,
                        _ => {}
                    }
                }
            }
        }
        // the live list: gone (eaten, or removed), or spoiled
        live.retain_mut(|e| {
            let th = &w.things[e.0 as usize];
            if th.place == Place::Gone {
                if !ate.contains(&e.0) {
                    removed[s][e.1] += e.2;
                }
                return false;
            }
            let now = w.food_kj(e.0);
            if now != e.2 {
                rotted[s][e.1] += e.2 - now;
                e.2 = now;
            }
            true
        });
        // new food things
        for id in n0..w.things.len() {
            let th = &w.things[id];
            if !is_food(th) {
                continue;
            }
            let k = kind_of(&w, th);
            let kj = w.food_kj(id as u32);
            grown[s][k] += kj;
            if th.place != Place::Gone {
                live.push((id as u32, k, kj));
            } else if !ate.contains(&(id as u32)) {
                removed[s][k] += kj;
            }
        }
        // the end of a block
        let d1 = (t + 1) / DAY;
        if (t + 1) % DAY == 0 && (d1 % bd == 0 || d1 == days) {
            for ci in 0..n {
                let c = &w.creatures[ci];
                let dm = dmg_sum(c);
                cells[ci][b].damage = dm - dmg0[ci];
                dmg0[ci] = dm;
                if c.alive {
                    cells[ci][b].fat_end = Some(c.body.fat);
                }
            }
        }
    }
    stand_end[w.season(total - 1)] = standing(&live);
    w.finish();
    // minutes and days lived, by block, from the world's budgets
    let mut mins = vec![vec![[0u64; 3]; nb]; n];
    let mut lived = vec![vec![0u64; nb]; n];
    for ci in 0..n {
        for (d, bu) in w.creatures[ci].budget.iter().enumerate() {
            let b = d / bd as usize;
            if b >= nb {
                continue;
            }
            for j in 0..3 {
                mins[ci][b][j] += bu.mins[j] as u64;
            }
            lived[ci][b] += 1;
        }
    }
    let mut s = format!(
        "knower-books: world A, seed {}, {} {}s, {} days from year day {}; decay on; food by rate{}{}{}\n",
        seed,
        n,
        mind,
        days,
        crate::situations::A_START + e15.start_day,
        if reach { format!("; reach on (every thing and animal within reach, up to {}; then the {} nearest beyond)", REACH_A.cap, REACH_A.beyond) } else { String::new() },
        if yields { "; the knower passes over food another animal is nearer to" } else { "" },
        e15.header()
    );
    s.push_str("reserve = fat in kJ (start 22,519 kJ); damage = all damage taken in the block (it heals 0.1 a day)\n");
    // the block table: means per animal-day lived in the block
    // the finder's own counts by block, from each animal's tallies by run day: looks about, things remembered summed over
    // decisions, decisions
    let finder = mind == crate::finder::NAME;
    let mut fcount = vec![vec![[0u64; 3]; nb]; n];
    if finder {
        for ci in 0..n {
            if let Some(b) = w.creatures[ci].brain.as_ref() {
                for (code, v) in b.mind.tallies() {
                    for (j, base) in [crate::finder::T_LOOK_DAY, crate::finder::T_MEM_DAY, crate::finder::T_DEC_DAY].iter().enumerate() {
                        if code >= *base && code < *base + 1_000_000 {
                            let k = ((code - *base) as i64 / bd) as usize;
                            if k < nb {
                                fcount[ci][k][j] += v;
                            }
                        }
                    }
                }
            }
        }
    }
    s.push_str(&format!(
        "\n1. per block of {} days, per animal-day lived in it (mean over the animals): kJ eaten a day by food; minutes a day resting / handling / moving; drinks a day; reserve of the living at the block's end (mean); damage taken in the block per animal that lived in it{}\n",
        bd,
        if finder { "; things remembered per decision (mean over the decisions in the block); times it looked about a day" } else { "" }
    ));
    s.push_str(&format!("  {:<9}\t{:>5}\t{:>7}", "block", "alive", "a-days"));
    for k in KINDS[..nkw].iter() {
        s.push_str(&format!("\t{}", k));
    }
    s.push_str("\tall kJ\trest\thandle\tmove\tdrinks\treserve\tdamage");
    s.push_str(if finder { "\tremembered\tlooks" } else { "" });
    s.push_str(if e15_on { "\ttired mean\ttired peak\n" } else { "\n" });
    for b in 0..nb {
        let ad: u64 = (0..n).map(|ci| lived[ci][b]).sum();
        let a = ad.max(1) as f64;
        let alive_end = (0..n).filter(|&ci| cells[ci][b].fat_end.is_some()).count();
        let lived_in = (0..n).filter(|&ci| lived[ci][b] > 0).count().max(1) as f64;
        s.push_str(&format!("  d{}-{}\t{}\t{}", b as i64 * bd + 1, ((b as i64 + 1) * bd).min(days), alive_end, ad));
        let mut all = 0.0;
        for k in 0..nkw {
            let v: f64 = (0..n).map(|ci| cells[ci][b].kj[k]).sum::<f64>() / a;
            all += v;
            s.push_str(&format!("\t{:.0}", v));
        }
        s.push_str(&format!("\t{:.0}", all));
        for j in 0..3 {
            s.push_str(&format!("\t{:.0}", (0..n).map(|ci| mins[ci][b][j]).sum::<u64>() as f64 / a));
        }
        s.push_str(&format!("\t{:.2}", (0..n).map(|ci| cells[ci][b].drinks).sum::<u64>() as f64 / a));
        let fats: Vec<f64> = (0..n).filter_map(|ci| cells[ci][b].fat_end).collect();
        if fats.is_empty() {
            s.push_str("\t-");
        } else {
            s.push_str(&format!("\t{:.0}", fats.iter().sum::<f64>() / fats.len() as f64));
        }
        s.push_str(&format!("\t{:.4}", (0..n).map(|ci| cells[ci][b].damage).sum::<f64>() / lived_in));
        if finder {
            let looks: u64 = (0..n).map(|ci| fcount[ci][b][0]).sum();
            let mems: u64 = (0..n).map(|ci| fcount[ci][b][1]).sum();
            let decs: u64 = (0..n).map(|ci| fcount[ci][b][2]).sum();
            s.push_str(&format!("\t{:.1}\t{:.2}", mems as f64 / decs.max(1) as f64, looks as f64 / a));
        }
        if e15_on {
            let ts: f64 = (0..n).map(|ci| tired_sum[ci][b]).sum();
            let tm: u64 = (0..n).map(|ci| tired_min[ci][b]).sum();
            let ps: f64 = (0..n).map(|ci| peak_sum[ci][b]).sum();
            let pd: u64 = (0..n).map(|ci| peak_days[ci][b]).sum();
            s.push_str(&format!("\t{:.4}\t{:.4}", ts / tm.max(1) as f64, ps / pd.max(1) as f64));
        }
        s.push('\n');
    }
    if e15_on {
        s.push_str("  (tired mean: tiredness after each minute, mean over the animal-minutes lived in the block; tired peak: each animal-day's highest tiredness, mean over the animal-days)\n");
        let ts: f64 = tired_sum.iter().flatten().sum();
        let tm: u64 = tired_min.iter().flatten().sum();
        let ps: f64 = peak_sum.iter().flatten().sum();
        let pd: u64 = peak_days.iter().flatten().sum();
        s.push_str(&format!("  whole run: tiredness mean over animal-minutes {:.4}; mean of the daily peak over animal-days {:.4}\n", ts / tm.max(1) as f64, ps / pd.max(1) as f64));
        for ci in 0..n {
            let ts: f64 = tired_sum[ci].iter().sum();
            let tm: u64 = tired_min[ci].iter().sum();
            let ps: f64 = peak_sum[ci].iter().sum();
            let pd: u64 = peak_days[ci].iter().sum();
            s.push_str(&format!("    animal {}: tiredness mean {:.4}, daily peak mean {:.4} over {} days\n", ci + 1, ts / tm.max(1) as f64, ps / pd.max(1) as f64, pd));
        }
    }
    // per animal
    s.push_str("\n2. per animal and block (days lived in the block; kJ eaten a day by food in the order above; all; rest/handle/move minutes a day; drinks a day; reserve at the block's end; damage in the block):\n");
    for ci in 0..n {
        let c = &w.creatures[ci];
        let death = match c.death {
            Some((t, cause)) => format!("died of {} on day {}", cause, t / DAY + 1),
            None => "alive at the end".to_string(),
        };
        s.push_str(&format!("  animal {} ({}):\n", ci + 1, death));
        for b in 0..nb {
            if lived[ci][b] == 0 {
                continue;
            }
            let a = lived[ci][b] as f64;
            let cl = &cells[ci][b];
            let kj: Vec<String> = (0..nkw).map(|k| format!("{:.0}", cl.kj[k] / a)).collect();
            let all: f64 = cl.kj.iter().sum::<f64>() / a;
            let extra = if finder {
                let f = fcount[ci][b];
                format!("; remembered {:.1}; looks {:.2} a day", f[1] as f64 / f[2].max(1) as f64, f[0] as f64 / a)
            } else {
                String::new()
            };
            s.push_str(&format!(
                "    d{}-{}: {} d; {} = {:.0} kJ; {:.0}/{:.0}/{:.0} min; {:.2} drinks; reserve {}; damage {:.4}{}\n",
                b as i64 * bd + 1,
                ((b as i64 + 1) * bd).min(days),
                lived[ci][b],
                kj.join("/"),
                all,
                mins[ci][b][0] as f64 / a,
                mins[ci][b][1] as f64 / a,
                mins[ci][b][2] as f64 / a,
                cl.drinks as f64 / a,
                cl.fat_end.map_or("-".to_string(), |f| format!("{:.0}", f)),
                cl.damage,
                extra
            ));
        }
    }
    // the books
    s.push_str(&format!("\n3. the pen's food books per season, kJ (food things by label: fruit on the stands and on trees, rotten fruit included; other = berries and caps, both harmful). grown = food things that appeared (a nut's kernel, a tuft's tuber, a hive's comb, grubs grown in logs and under stones); eaten = taken in by the {}s; removed = gone by decay or at the end of a wandering thing's life; spoiled = energy lost as sweet pulp became rotten pulp; check = standing at the start + grown - eaten - removed - spoiled - standing at the end (0 when the books close)\n", mind));
    for k4 in 0..4 {
        if !seen_season[k4] {
            continue;
        }
        s.push_str(&format!("  {}:\n", SEASONS[k4]));
        s.push_str(&format!("    {:<12}\t{:>9}\t{:>9}\t{:>9}\t{:>9}\t{:>9}\t{:>9}\t{:>6}\n", "food", "start", "grown", "eaten", "removed", "spoiled", "end", "check"));
        let mut tot = [0.0; 6];
        for k in 0..nkw {
            let v = [stand_start[k4][k], grown[k4][k], eaten[k4][k], removed[k4][k], rotted[k4][k], stand_end[k4][k]];
            for j in 0..6 {
                tot[j] += v[j];
            }
            let chk = v[0] + v[1] - v[2] - v[3] - v[4] - v[5];
            s.push_str(&format!("    {:<12}\t{:>9.0}\t{:>9.0}\t{:>9.0}\t{:>9.0}\t{:>9.0}\t{:>9.0}\t{:>6.1}\n", KINDS[k], v[0], v[1], v[2], v[3], v[4], v[5], chk));
        }
        let chk = tot[0] + tot[1] - tot[2] - tot[3] - tot[4] - tot[5];
        s.push_str(&format!("    {:<12}\t{:>9.0}\t{:>9.0}\t{:>9.0}\t{:>9.0}\t{:>9.0}\t{:>9.0}\t{:>6.1}\n", "all", tot[0], tot[1], tot[2], tot[3], tot[4], tot[5], chk));
    }
    let mut t = vec![];
    for c in w.creatures.iter() {
        if let Some(b) = c.brain.as_ref() {
            crate::knower::add_tallies(&mut t, &b.mind.tallies());
        }
    }
    s.push_str("\n4. ");
    s.push_str(&crate::knower::tally_text(&t));
    s.push_str(&crate::finder::tally_text(&t));
    // docs/LOG.md E24
    s.push_str(&format!("\n5. per block of {} days, summed over the animals (a-days: animal-days lived in it): per food, kJ eaten / take-ins that gave energy / handling minutes with the act in hand aimed at it (a thing holding it counts as it); handling minutes at water and at any other thing or none; moving minutes\n", bd));
    for b in 0..nb {
        let ad: u64 = (0..n).map(|ci| lived[ci][b]).sum();
        s.push_str(&format!("  d{}-{}: a-days {};", b as i64 * bd + 1, ((b as i64 + 1) * bd).min(days), ad));
        for k in 0..nkw {
            let kj: f64 = (0..n).map(|ci| cells[ci][b].kj[k]).sum();
            s.push_str(&format!(" {} {:.0}/{}/{};", KINDS[k], kj, times[b][k], handle[b][k]));
        }
        let mv: u64 = (0..n).map(|ci| mins[ci][b][2]).sum();
        s.push_str(&format!(" water handling {}; other or none {}; moving {}\n", handle[b][NK], handle[b][NK + 1], mv));
    }
    s
}
