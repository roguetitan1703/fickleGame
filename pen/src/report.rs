//! What is written out: summary, budget, settings, diary, trace. Kind names appear here (report text) only.

use crate::diary::{classify, ITEMS};
use crate::mind::act;
use crate::world::*;
use std::collections::BTreeMap;
use std::collections::BTreeSet;

fn verdict(b: bool) -> &'static str {
    if b {
        "pass"
    } else {
        "mismatch"
    }
}

pub fn settings_text(w: &World, days: i64) -> String {
    let mut s = String::new();
    s.push_str(&format!("seed {}\ndays {}\ntable {}\n", w.seed, days, w.tables.name));
    s.push_str(&format!("hurt_share {} (tune)\ncuriosity {} (tune)\n", w.settings.hurt_share, w.settings.curiosity));
    s.push_str(&format!("watch_trust {} (tune)\ncreatures {}\n", w.settings.watch_trust, w.settings.creatures));
    if w.big {
        s.push_str(&format!("pen {}x{} cells of 1 m (big world), two ponds of 60 cells, tick = 1 minute, 1440 ticks a day, light 06:00-18:00\n", w.gw, w.gh));
        s.push_str("year of 60 days (spring 0-14, summer 15-29, autumn 30-44, winter 45-59), season means 12, 22, 10, -2 degrees, day swing +-6 (coldest 05:00, warmest 15:00)\n");
        s.push_str("cover: tree 0.3, bush 0.15, log 0.15, stick 0.03, stone 0.05, overhang cells 0.8, thicket cells 0.5, cap 0.9; local temperature = air + 4 x cover (docs/BODY.md section 5)
");
        s.push_str("cold need (H - A) / B with H = C x (38 - T); heat-making stops at 5 x basal, damage 0.5 a day for each basal rate of shortfall; overheating loses water 1 ml per 2.43 kJ
");
        s.push_str("fat target share f_now moves with the day-length clock; hunger need = (F_t + B - fat - gut energy) / (4 B) held to 0..1, F_t = f_now x full lean x 33,500 kJ, B = day's basal kJ
");
    } else {
        s.push_str("pen 48x48 cells of 1 m, pond 60 cells, tick = 1 minute, 1440 ticks a day, light 06:00-18:00\n");
    }
    s.push_str("sense range 12 m day, 3 m night, 8 things, speed 3 cells a tick, picture 400 entries\n");
    s.push_str("body: lean mass and fat, basal 293 x M^0.75 kJ a day, water deficit, gut of dry matter (docs/BODY.md); heal 0.1/day
");
    s.push_str("spending per tick: activity k x basal (rest 1, other acts 2, moving 3 x mass/M_ref) or the heat needed, whichever is more
");
    if w.big {
        s.push_str("needs weights 1,1,2,0.6,0.5,1.5 (energy, water, damage, tired, alone, cold); comfort 70% for water; the hunger need is against the creature's fat target\n");
    } else {
        s.push_str("needs weights 1,1,2,0.6,0.5 (energy, water, damage, tired, alone); comfort 70% for energy and water\n");
    }
    s.push_str("materials:\n");
    for m in &w.tables.mats {
        s.push_str(&format!("  {} hardness {} kJ per g dry {} water {} hours {} harm {} smell {} colour {}\n", m.name, m.hardness, m.kj_dry, m.water, m.hours, m.harm, m.smell, m.colour));
    }
    s
}

pub fn budget_text(w: &World, days: i64) -> String {
    let mut s = String::new();
    for (ci, c) in w.creatures.iter().enumerate() {
        for d in 0..(days as usize).min(c.budget.len()) {
            let b = &c.budget[d];
            let mut ins = String::new();
            let mut tot = 0.0;
            for (mi, v) in b.ein.iter().enumerate() {
                if *v > 0.0 {
                    ins.push_str(&format!(" {} {:.1};", w.tables.mats[mi].name, v));
                    tot += v;
                }
            }
            s.push_str(&format!(
                "creature {} day {}: energy in kJ [{} total {:.1}] out kJ rest {:.1} moving {:.1} acts {:.1} total {:.1}; water in {:.3} L out {:.3} L{}\n",
                ci + 1,
                d + 1,
                ins,
                tot,
                b.rest,
                b.mv,
                b.act,
                b.rest + b.mv + b.act,
                b.win,
                b.wout,
                if w.big { format!("; cold burn {:.1} kJ", b.cold) } else { String::new() }
            ));
        }
    }
    s
}

fn day_of(t: i64) -> i64 {
    t / DAY
}

fn taken(w: &World, ci: usize, lo: i64, hi: i64, label_a: &str, label_b: &str) -> f64 {
    let mut n = 0.0;
    for a in w.acts.iter() {
        if a.ci as usize == ci && a.act == act::TAKEIN && day_of(a.tick) >= lo && day_of(a.tick) < hi {
            if a.took == label_a {
                n += 1.0;
            } else if a.took == label_b {
                n += 0.5;
            }
        }
    }
    n
}

fn energy_in_last_two(w: &World, days: i64) -> f64 {
    let mut s = 0.0;
    for c in &w.creatures {
        for d in (days - 2).max(0)..days {
            if let Some(b) = c.budget.get(d as usize) {
                s += b.ein.iter().sum::<f64>();
            }
        }
    }
    s
}

/// energy in per kJ of work (moving plus acts), all creatures, days 1-2 against the last 2 days
pub fn learn_figures(w: &World, days: i64) -> (f64, f64, f64) {
    let part = |lo: i64, hi: i64| -> f64 {
        let (mut e, mut work) = (0.0, 0.0);
        for c in &w.creatures {
            for d in lo..hi {
                if let Some(b) = c.budget.get(d as usize) {
                    e += b.ein.iter().sum::<f64>();
                    work += b.mv + b.act;
                }
            }
        }
        if work > 0.0 {
            e / work
        } else {
            0.0
        }
    };
    let a = part(0, 2.min(days));
    let b = part((days - 2).max(0), days);
    (a, b, if a > 0.0 { b / a } else { 0.0 })
}

/// expectation 1 figure: mean whole-day cost in kJ over creature-days the creature was alive for
pub fn mean_day_cost(w: &World, days: i64) -> f64 {
    let (mut sum, mut cnt) = (0.0, 0.0);
    for c in &w.creatures {
        for d in 0..(days as usize).min(c.budget.len()) {
            if let Some((t, _)) = c.death {
                if t / DAY <= d as i64 {
                    continue;
                }
            }
            let b = &c.budget[d];
            sum += b.rest + b.mv + b.act;
            cnt += 1.0;
        }
    }
    if cnt > 0.0 {
        sum / cnt
    } else {
        0.0
    }
}

pub fn damage_by_source(w: &World) -> BTreeMap<String, f64> {
    let mut m: BTreeMap<String, f64> = BTreeMap::new();
    for a in w.acts.iter() {
        if a.dmg > 0.0 {
            let k = if a.dmg_src == "strike" { format!("strike with {}", a.part) } else { format!("took in {}", a.dmg_src) };
            *m.entry(k).or_insert(0.0) += a.dmg;
        }
    }
    m
}

pub struct Kinds {
    pub total: usize,
    pub plain: usize,
    pub listed: usize,
    pub surprise: Vec<(String, usize, i64)>,
}

pub fn kinds_of(w: &World) -> Kinds {
    let mut k = Kinds { total: 0, plain: 0, listed: 0, surprise: vec![] };
    for (kind, r) in w.diary.kinds.iter() {
        k.total += 1;
        if kind.act == act::TAKEIN {
            k.plain += 1;
        } else if r.on_list {
            k.listed += 1;
        } else {
            k.surprise.push((r.text.clone(), r.creatures.len(), r.first_tick / DAY + 1));
        }
    }
    k
}

pub fn found_items(w: &World) -> [bool; 10] {
    let mut seen = [false; 10];
    for f in w.diary.firsts.iter() {
        if let Some(i) = f.item {
            seen[i] = true;
        }
    }
    seen
}

pub fn summary_text(w: &World, days: i64, elapsed_s: f64, other: Option<&World>, tests: &[crate::meet::TestRow]) -> String {
    let mut s = String::new();
    let n = w.creatures.len();
    s.push_str(&format!("summary: seed {} table {} days {}\n", w.seed, w.tables.name, days));
    // deaths
    let mut deaths = vec![];
    for (ci, c) in w.creatures.iter().enumerate() {
        if let Some((t, cause)) = c.death {
            deaths.push(format!("creature {} {} at day {} {:02}:{:02}", ci + 1, cause, t / DAY + 1, (t % DAY) / 60, t % 60));
        }
    }
    // 1 budget
    let (mut sum_out, mut sum_rest, mut cnt) = (0.0, 0.0, 0.0);
    for c in &w.creatures {
        for d in 0..(days as usize).min(c.budget.len()) {
            let b = &c.budget[d];
            // only whole days the creature was alive for
            if let Some((t, _)) = c.death {
                if t / DAY <= d as i64 {
                    continue;
                }
            }
            sum_out += b.rest + b.mv + b.act;
            sum_rest += b.rest;
            cnt += 1.0;
        }
    }
    let mean_out = if cnt > 0.0 { sum_out / cnt } else { 0.0 };
    let mean_rest = if cnt > 0.0 { sum_rest / cnt } else { 0.0 };
    s.push_str(&format!(
        "1 budget by hand: mean whole-day cost {:.1} kJ (range 1500-2000), mean resting part {:.1} kJ over {} creature-days: {}\n",
        mean_out,
        mean_rest,
        cnt,
        verdict(mean_out >= 1500.0 && mean_out <= 2000.0)
    ));
    // 2 live
    let hungry = w.creatures.iter().filter(|c| matches!(c.death, Some((_, "hunger")) | Some((_, "thirst")))).count();
    s.push_str(&format!("2 they live: deaths from hunger or thirst {} ({}) , all deaths [{}]: this seed {}\n", hungry, if hungry == 0 { "none" } else { "some" }, deaths.join("; "), verdict(hungry == 0)));
    // 3 learning to forage
    let (e_early, e_late, e_ratio) = learn_figures(w, days);
    s.push_str(&format!(
        "3 learning to forage: energy taken in per kJ of work (moving plus acts), all creatures together, days 1-2 against the last 2 days of the run: days 1-2 {:.4}, last 2 days {:.4}, ratio {:.3} (needs at least 1.5): {}\n",
        e_early,
        e_late,
        e_ratio,
        verdict(e_ratio >= 1.5)
    ));
    {
        let mut det = vec![];
        for ci in 0..n {
            let share = |lo: i64, hi: i64| -> (f64, usize) {
                let mut tot = 0usize;
                let mut fell = 0usize;
                for a in w.acts.iter() {
                    if a.ci as usize == ci && day_of(a.tick) >= lo && day_of(a.tick) < hi {
                        tot += 1;
                        if a.dd < -1e-9 {
                            fell += 1;
                        }
                    }
                }
                (if tot > 0 { fell as f64 / tot as f64 } else { 0.0 }, tot)
            };
            let (a, na) = share(0, 2.min(days));
            let (b, nb) = share((days - 2).max(0), days);
            det.push(format!("c{} {:.3} ({} acts) -> {:.3} ({} acts)", ci + 1, a, na, b, nb));
        }
        s.push_str(&format!("    share of meeting acts that eased a need (for information): {}\n", det.join("; ")));
    }
    // 4 one bad meal
    let mut ok4 = 0;
    let mut det = vec![];
    for ci in 0..n {
        let b = taken(w, ci, 0, days, "berry", "berry half");
        let f = taken(w, ci, 0, days, "fruit", "fruit half");
        if b <= 3.0 && f > 30.0 {
            ok4 += 1;
        }
        det.push(format!("c{} berries {:.1} fruit {:.1}", ci + 1, b, f));
    }
    s.push_str(&format!("4 one bad meal: creatures with berries <= 3 and fruit > 30: {} of {} [{}]: this seed {}\n", ok4, n, det.join("; "), verdict(ok4 >= 5)));
    // 5 play
    let mut buckets: [(f64, f64); 2] = [(0.0, 0.0); 2]; // (distinct sum, acts) for low gap, high gap
    {
        let mut sets: BTreeMap<(u8, u16, usize), BTreeSet<(u8, u8, u16)>> = BTreeMap::new();
        let mut counts: BTreeMap<(u8, u16, usize), usize> = BTreeMap::new();
        for p in w.plays.iter() {
            let b = if p.gapmax < 0.2 {
                0
            } else if p.gapmax > 0.5 {
                1
            } else {
                continue;
            };
            sets.entry((p.ci, p.day, b)).or_default().insert((p.act, p.mark, p.sf));
            *counts.entry((p.ci, p.day, b)).or_default() += 1;
        }
        for (k, set) in sets.iter() {
            buckets[k.2].0 += set.len() as f64;
            buckets[k.2].1 += counts[k] as f64;
        }
    }
    let rate = |b: (f64, f64)| if b.1 > 0.0 { 100.0 * b.0 / b.1 } else { 0.0 };
    let (low, high) = (rate(buckets[0]), rate(buckets[1]));
    s.push_str(&format!(
        "5 play: distinct (act, part, target size and feel) per 100 acts per creature-day, largest gap under 0.2: {:.2} ({} acts), over 0.5: {:.2} ({} acts), ratio {:.2} (needs 1.5): {}\n",
        low,
        buckets[0].1,
        high,
        buckets[1].1,
        if high > 0.0 { low / high } else { 0.0 },
        verdict(high > 0.0 && low >= 1.5 * high)
    ));
    // 6 fixed test
    let passed = tests.iter().filter(|t| t.pass).count();
    s.push_str(&format!("6 hand-worked meetings: {} of {} pass: {}\n", passed, tests.len(), verdict(passed == tests.len())));
    for t in tests {
        s.push_str(&format!("    {}: {} [{}]\n", t.name, t.text, verdict(t.pass)));
    }
    // 7 firsts
    let mut seen = [false; 10];
    let mut when: Vec<String> = vec![String::new(); 10];
    for f in w.diary.firsts.iter() {
        if let Some(i) = f.item {
            if !seen[i] {
                seen[i] = true;
                when[i] = format!("creature {} day {} {:02}:{:02}", f.ci + 1, f.tick / DAY + 1, (f.tick % DAY) / 60, f.tick % 60);
            }
        }
    }
    s.push_str("7 firsts expected in the diary (this seed):\n");
    for i in 0..ITEMS.len() {
        if crate::diary::undetected(i) {
            s.push_str(&format!("    {}: not detected by the program (a sequence of acts, or not a meeting act)\n", ITEMS[i]));
        } else {
            s.push_str(&format!("    {}: {}{}\n", ITEMS[i], if seen[i] { "yes, " } else { "no" }, when[i]));
        }
    }
    let ks = kinds_of(w);
    s.push_str(&format!("    kinds of habit: {}\n", ks.total));
    s.push_str(&format!("    of which plain eating or drinking: {}\n", ks.plain));
    s.push_str(&format!("    of which on the lead's list: {}\n", ks.listed));
    s.push_str(&format!("    surprise score: {}\n", ks.surprise.len()));
    for (text, nc, day) in ks.surprise.iter() {
        s.push_str(&format!("        {}; creatures with it as a habit {}; first day {}\n", text, nc, day));
    }
    // 8 differ
    let mut ways: Vec<Option<(u8, u8, &'static str)>> = vec![];
    let mut detail = vec![];
    for ci in 0..n {
        let mut cnt: BTreeMap<(u8, u8, &'static str), usize> = BTreeMap::new();
        for a in w.acts.iter() {
            if a.ci as usize != ci || !(a.broke || a.changed) {
                continue;
            }
            if a.act != act::STRIKE && a.act != act::PUSH {
                continue;
            }
            let rel = a.tlabel == "nut" || a.tlabel == "tree" || (a.tlabel == "fruit" && a.theight > 0.7);
            if !rel {
                continue;
            }
            *cnt.entry((a.act, a.mark, a.hlabel)).or_default() += 1;
        }
        let mut best: Option<((u8, u8, &'static str), usize)> = None;
        for (k, v) in cnt.iter() {
            if best.map_or(true, |b| *v > b.1) {
                best = Some((*k, *v));
            }
        }
        ways.push(best.map(|b| b.0));
        detail.push(match best {
            Some((k, v)) => format!("c{} {} mark {} holding '{}' x{}", ci + 1, act::name(k.0), k.1, k.2, v),
            None => format!("c{} none", ci + 1),
        });
    }
    let mut distinct = BTreeSet::new();
    for w2 in ways.iter().flatten() {
        distinct.insert(*w2);
    }
    s.push_str(&format!("8 creatures differ: {} distinct most-used ways among {} creatures with any [{}]: {}\n", distinct.len(), ways.iter().flatten().count(), detail.join("; "), verdict(distinct.len() >= 2)));
    // 9 not layers
    match other {
        Some(a) => {
            let eb = energy_in_last_two(w, days);
            let ea = energy_in_last_two(a, days);
            let (mut early, mut late) = (0.0, 0.0);
            for ci in 0..n {
                early += taken(w, ci, 0, 4.min(days), "berry", "berry half");
                late += taken(w, ci, 4.min(days), days, "berry", "berry half");
            }
            let er = early / (4.0f64.min(days as f64)).max(1.0);
            let lr = late / ((days - 4).max(1) as f64);
            s.push_str(&format!(
                "9 not layers (table B vs table A same seed): energy in on last two days B {:.1} kJ, A {:.1} kJ, ratio {:.3} (needs 0.6); berries per day days 1-4 {:.2}, days 5+ {:.2}: {}\n",
                eb,
                ea,
                if ea > 0.0 { eb / ea } else { 0.0 },
                er,
                lr,
                verdict(ea > 0.0 && eb / ea >= 0.6 && lr < 0.5 * er)
            ));
        }
        None => s.push_str("9 not layers: needs a table B run (run with --table B)\n"),
    }
    // 10 cost
    let us = if w.decisions > 0 { elapsed_s * 1e6 / w.decisions as f64 } else { 0.0 };
    s.push_str(&format!("10 cost: {:.2} s wall for {} days, {} decisions, {:.2} microseconds per decision (needs under 10 s for 10 days): {}\n", elapsed_s, days, w.decisions, us, verdict(elapsed_s < 10.0 * days as f64 / 10.0)));
    {
        let dm = damage_by_source(w);
        let parts: Vec<String> = dm.iter().map(|(k, v)| format!("{} {:.4}", k, v)).collect();
        s.push_str(&format!("12 damage by source, all creatures, whole run: {}\n", if parts.is_empty() { "none".to_string() } else { parts.join("; ") }));
    }
    // step 2 lines 13 to 15
    s.push_str("13 habits that are not plain eating, per kind: holders alive at the end; days (from 1) on which the first, second and third holder took it up\n");
    let rows = kind_rows(w);
    if rows.is_empty() {
        s.push_str("    none\n");
    }
    for r in rows.iter() {
        let d = |i: usize| r.ticks.get(i).map_or("-".to_string(), |t| (t / DAY + 1).to_string());
        s.push_str(&format!("    {}{}: holders {}, first {}, second {}, third {}\n", r.text, r.item.map_or(String::new(), |i| format!(" [{}]", ITEMS[i])), r.alive, d(0), d(1), d(2)));
    }
    {
        let cs = caps_stats(w);
        let per: Vec<String> = cs.iter().enumerate().map(|(i, (t, a))| format!("c{} {} ({} after its first)", i + 1, t, a)).collect();
        s.push_str(&format!("14 caps taken in, per creature: {}\n", per.join("; ")));
        s.push_str(&format!("15 deaths in the first 5 days: {} of {}\n", early_deaths(w), n));
    }
    s.push_str(&format!("picture sizes: {}\n", w.creatures.iter().map(|c| c.pic.len().to_string()).collect::<Vec<_>>().join(" ")));
    let _ = classify;
    s
}

// ---------- step 2: habits that spread, caps, early deaths ----------

pub struct KindRow {
    pub text: String,
    pub item: Option<usize>,
    /// holders still alive at the end
    pub alive: usize,
    /// ticks at which each creature that ever took the habit up did so, in order
    pub ticks: Vec<i64>,
}

/// Kinds of habit that are not plain eating, with their holders.
pub fn kind_rows(w: &World) -> Vec<KindRow> {
    let mut v = vec![];
    for (kind, r) in w.diary.kinds.iter() {
        if kind.act == act::TAKEIN {
            continue;
        }
        let mut ticks: Vec<i64> = r.creatures.values().cloned().collect();
        ticks.sort();
        let alive = r.creatures.keys().filter(|&&c| w.creatures[c as usize].alive).count();
        v.push(KindRow { text: r.text.clone(), item: r.item, alive, ticks });
    }
    v
}

/// Habits grouped for counting across seeds: a kind on the lead's list is named by its list item (kinds of the
/// same item are one group, a creature counted once at its earliest day); any other kind is named by its text.
pub fn habit_groups(w: &World) -> BTreeMap<String, BTreeMap<u8, i64>> {
    let mut m: BTreeMap<String, BTreeMap<u8, i64>> = BTreeMap::new();
    for (kind, r) in w.diary.kinds.iter() {
        if kind.act == act::TAKEIN {
            continue;
        }
        let name = match r.item {
            Some(i) => ITEMS[i].to_string(),
            None => r.text.clone(),
        };
        let g = m.entry(name).or_default();
        for (&c, &t) in r.creatures.iter() {
            let e = g.entry(c).or_insert(t);
            if t < *e {
                *e = t;
            }
        }
    }
    m
}

/// (caps taken in, caps taken in after the first) per creature
pub fn caps_stats(w: &World) -> Vec<(usize, usize)> {
    let mut v = vec![(0usize, 0usize); w.creatures.len()];
    for a in w.acts.iter() {
        if a.act == act::TAKEIN && a.took == "cap" {
            v[a.ci as usize].0 += 1;
        }
    }
    for e in v.iter_mut() {
        e.1 = e.0.saturating_sub(1);
    }
    v
}

pub fn early_deaths(w: &World) -> usize {
    w.creatures.iter().filter(|c| matches!(c.death, Some((t, cause)) if t < 5 * DAY && cause != "removed")).count()
}

/// Kinds of habit per creature alive at the end: (all kinds, kinds other than plain eating)
pub fn kinds_per_creature(w: &World) -> (f64, f64) {
    let alive = w.creatures.iter().filter(|c| c.alive).count().max(1) as f64;
    let (mut all, mut notplain) = (0.0, 0.0);
    for (kind, r) in w.diary.kinds.iter() {
        let h = r.creatures.keys().filter(|&&c| w.creatures[c as usize].alive).count() as f64;
        all += h;
        if kind.act != act::TAKEIN {
            notplain += h;
        }
    }
    (all / alive, notplain / alive)
}

/// For diary.txt: per kind of habit, the holders with the day each took it up.
pub fn holders_text(w: &World) -> String {
    let mut s = String::from("habit holders, per kind of habit (creature: day it took the habit up):\n");
    for (_, r) in w.diary.kinds.iter() {
        let hs: Vec<String> = r.creatures.iter().map(|(c, t)| format!("creature {}: day {}", c + 1, t / DAY + 1)).collect();
        s.push_str(&format!("  {}: {}\n", r.text, hs.join("; ")));
    }
    s
}
