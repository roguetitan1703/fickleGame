// The recorder (build plan B014). It reads the world and never writes to it: a run's saved bytes
// are the same with the recorder on and off. Every file is whole numbers, tab separated, and is
// the same byte for byte on any number of threads (nothing here depends on how the run was
// divided).
//
// Files written into the directory: run.txt, totals.tsv, depth.tsv, pieces.tsv, events.tsv,
// lineage.tsv, and a save of the world (save-STEP.fkw) at the start, at the end and every
// `save_every` steps.
use crate::chem::{HEAT as HEAT_SP, OX};
use crate::divide::Event;
use crate::pieces::CELL;
use crate::world::*;
use std::io::Write;

/// The number of bands of depth and of bins of every distribution.
pub const BANDS: usize = 32;
pub const BINS: usize = 32;
/// The distributions of `pieces.tsv`, in order.
pub const QUANTITIES: [&str; 9] = ["built", "share_A", "share_B", "share_C", "energy", "rate", "radius", "weight", "age"];
/// A piece is living when its built matter (A plus B plus C) is over this (build B018; `fe units`
/// uses the same line).
pub const LIVING: i64 = 1_000_000_000;
/// Most lines `events.tsv` may hold.
pub const EVENT_CAP: u64 = 10_000_000;

#[derive(Clone, Debug)]
pub struct Opts {
    pub every: u64,
    pub save_every: u64,
    pub event_cap: u64,
}

impl Default for Opts {
    fn default() -> Opts {
        Opts { every: 100, save_every: 0, event_cap: EVENT_CAP }
    }
}

fn pool_sum(w: &World, s: usize) -> i128 {
    let k = w.params.species as usize;
    (0..w.pieces.len()).map(|i| w.pools[i * k + s] as i128).sum()
}

fn built_sum(w: &World, k: usize) -> i128 {
    w.chem.iter().map(|c| c.built[k] as i128).sum()
}

fn element(w: &World, k: usize) -> i128 {
    let (o, r) = (2 * k, 2 * k + 1);
    w.total(o as u32) + w.total(r as u32) + pool_sum(w, o) + pool_sum(w, r) + built_sum(w, k)
}

fn reduced(w: &World) -> i128 {
    let mut t = 0i128;
    for r in [1usize, 3, 5] {
        t += w.total(r as u32) + pool_sum(w, r);
    }
    t + w.chem.iter().map(|c| c.built.iter().sum::<i64>() as i128).sum::<i128>()
}

fn oxidant_water(w: &World) -> i128 {
    w.total(OX as u32)
}

fn heat_blocks(w: &World) -> i128 {
    if w.processes & HEAT != 0 {
        w.hb.iter().map(|v| *v as i128).sum()
    } else {
        0
    }
}

fn usable(w: &World) -> i128 {
    w.chem.iter().map(|c| c.e as i128).sum()
}

/// The accounts of law L5 that never change: the three elements, the oxidant less the
/// reduced matter, and the energy (with the heat in the blocks and the heat that has left,
/// less the light that came in and stayed).
pub fn accounts(w: &World) -> [i128; 5] {
    let b: i128 = w.chem.iter().map(|c| c.built.iter().sum::<i64>() as i128).sum();
    let ox = oxidant_water(w) + pool_sum(w, OX);
    let en = 8 * reduced(w) + b + usable(w) + w.total(HEAT_SP as u32) + heat_blocks(w) + w.gone as i128 - w.light as i128;
    [element(w, 0), element(w, 1), element(w, 2), ox - reduced(w), en]
}

/// The names of the columns of `totals.tsv` (law L12 adds `spent` and `cut` at the end when its
/// process is on).
pub fn totals_header(w: &World) -> Vec<String> {
    let mut h = vec!["step".to_string()];
    for e in ["A", "B", "C"] {
        for part in ["dis_ox", "dis_red", "pool_ox", "pool_red", "built"] {
            h.push(format!("{}_{}", part, e));
        }
    }
    for s in [
        "oxidant_water",
        "oxidant_pools",
        "energy_usable",
        "heat_held",
        "light_entered",
        "light_left",
        "heat_left",
        "pieces",
        "pieces_full",
        "divisions",
        "removals",
        "refusals",
        "held_cell",
        "held_pool",
        "scaled",
        "cut_short",
        "acct_A",
        "acct_B",
        "acct_C",
        "acct_redox",
        "acct_energy",
        "living",
        "built_living",
    ] {
        h.push(s.to_string());
    }
    if w.processes & GENOME != 0 {
        h.push("spent".to_string());
        h.push("cut".to_string());
    }
    if w.processes & COPY != 0 {
        for c in ["genomes", "errors", "nothings", "full", "longest"] {
            h.push(c.to_string());
        }
    }
    h
}

/// The built matter (A plus B plus C) of piece `i`.
fn built_of(w: &World, i: usize) -> i64 {
    w.chem[i].built.iter().sum::<i64>()
}

/// The values of one line of `totals.tsv`.
pub fn totals_row(w: &World) -> Vec<i128> {
    let mut v = vec![w.step as i128];
    for k in 0..3 {
        v.push(w.total(2 * k as u32));
        v.push(w.total(2 * k as u32 + 1));
        v.push(pool_sum(w, 2 * k));
        v.push(pool_sum(w, 2 * k + 1));
        v.push(built_sum(w, k));
    }
    v.push(oxidant_water(w));
    v.push(pool_sum(w, OX));
    v.push(usable(w));
    v.push(w.total(HEAT_SP as u32) + heat_blocks(w));
    v.push(w.entered as i128);
    v.push(w.left as i128);
    v.push(w.gone as i128);
    v.push(w.pieces.len() as i128);
    // pieces whose usable energy is above an eighth of their store (the store is 4 times the
    // built matter)
    let full = w.chem.iter().filter(|c| c.e as i128 * 8 > 4 * c.built.iter().sum::<i64>() as i128).count();
    v.push(full as i128);
    v.push(w.divided as i128);
    v.push(w.removed as i128);
    v.push(w.refused as i128);
    v.push(w.held_cell as i128);
    v.push(w.held_pool as i128);
    v.push(w.scaled as i128);
    v.push(w.cut_short as i128);
    for a in accounts(w) {
        v.push(a);
    }
    let (mut n, mut m) = (0i128, 0i128);
    for i in 0..w.pieces.len() {
        let b = built_of(w, i);
        if b > LIVING {
            n += 1;
            m += b as i128;
        }
    }
    v.push(n);
    v.push(m);
    if w.processes & GENOME != 0 {
        v.push(w.gspent as i128);
        v.push(w.gcut as i128);
    }
    if w.processes & COPY != 0 {
        let (n, longest) = crate::genome::carried(w);
        v.push(n as i128);
        v.push(w.cp_errors as i128);
        v.push(w.cp_nothings as i128);
        v.push(w.cp_full as i128);
        v.push(longest as i128);
    }
    v
}

fn bitlen(v: u64) -> usize {
    (64 - v.leading_zeros()) as usize
}

/// The bin of piece `i` in each of the `QUANTITIES`.
pub fn bins(w: &World, i: usize) -> [usize; 9] {
    let c = &w.chem[i];
    let p = &w.pieces[i];
    let t: i64 = c.built.iter().sum();
    let share = |k: usize| -> usize {
        if t == 0 {
            0
        } else {
            (((c.built[k] as i128 * 1024) / t as i128) as usize / 32).min(BINS - 1)
        }
    };
    let store = 4 * t as i128;
    let energy = if store == 0 { 0 } else { ((c.e as i128 * 1024 / store).min(1024) as usize / 32).min(BINS - 1) };
    let mag = (bitlen(p.w.unsigned_abs()) / 2).min(15);
    let weight = if p.w < 0 { 15 - mag } else { 16 + mag };
    let age = w.step.saturating_sub(w.mk[i].born);
    [
        bitlen(t as u64).saturating_sub(16).min(BINS - 1),
        share(0),
        share(1),
        share(2),
        energy,
        (c.kd.max(0) as usize / 32).min(BINS - 1),
        (p.r.max(0) as usize / 32768).min(BINS - 1),
        weight,
        bitlen(age).min(BINS - 1),
    ]
}

fn band_of(y: i64, yf: i64) -> usize {
    (y.clamp(0, yf - 1) * BANDS as i64 / yf) as usize
}

/// The lines of `depth.tsv` for one record: a line for each band.
fn depth_lines(w: &World, evs: &[Event]) -> String {
    let (wd, ht) = (w.params.width as usize, w.params.height as usize);
    let cn = wd * ht;
    let yf = w.yf();
    let mut light = [[0i128; 2]; BANDS];
    let mut seen = [false; BANDS];
    let mut heat = [0i128; BANDS];
    let mut sp = [[0i128; 7]; BANDS];
    for j in 0..ht {
        let b = band_of(j as i64 * CELL + CELL / 2, yf);
        for s in 0..7 {
            sp[b][s] += w.cells[s * cn + j * wd..s * cn + (j + 1) * wd].iter().map(|v| *v as i128).sum::<i128>();
        }
        heat[b] += w.cells[HEAT_SP * cn + j * wd..HEAT_SP * cn + (j + 1) * wd].iter().map(|v| *v as i128).sum::<i128>();
        if !seen[b] {
            seen[b] = true;
            for s in 0..2 {
                light[b][s] = w.light_rows[s].get(j).copied().unwrap_or(0) as i128;
            }
        }
    }
    if w.processes & HEAT != 0 {
        let bw = wd >> w.hs;
        for (k, v) in w.hb.iter().enumerate() {
            let j = (k / bw) << w.hs;
            heat[band_of(j as i64 * CELL + CELL / 2, yf)] += *v as i128;
        }
    }
    let mut count = [0i128; BANDS];
    let mut built = [[0i128; 3]; BANDS];
    let mut caught = [0i128; BANDS];
    let mut alive = [0i128; BANDS];
    for (i, p) in w.pieces.iter().enumerate() {
        let b = band_of(p.y, yf);
        count[b] += 1;
        for k in 0..3 {
            built[b][k] += w.chem[i].built[k] as i128;
        }
        caught[b] += (w.lit[i].lf + w.lit[i].lb) as i128;
        if built_of(w, i) > LIVING {
            alive[b] += 1;
        }
    }
    let mut divs = [0i128; BANDS];
    let mut rems = [0i128; BANDS];
    for e in evs {
        match e {
            Event::Divide { y, .. } => divs[band_of(*y, yf)] += 1,
            Event::Remove { y, .. } => rems[band_of(*y, yf)] += 1,
            Event::Refuse { .. } => {}
        }
    }
    let mut out = String::new();
    for b in 0..BANDS {
        let mut f: Vec<i128> = vec![w.step as i128, b as i128, light[b][0], light[b][1], heat[b]];
        f.extend_from_slice(&sp[b]);
        f.extend([count[b], built[b][0], built[b][1], built[b][2], caught[b], divs[b], rems[b], alive[b]]);
        out.push_str(&join(&f));
    }
    out
}

pub fn depth_header() -> String {
    let mut h: Vec<String> = ["step", "band", "light_1", "light_2", "heat"].iter().map(|s| s.to_string()).collect();
    for s in ["A_ox", "A_red", "B_ox", "B_red", "C_ox", "C_red", "oxidant"] {
        h.push(s.to_string());
    }
    for s in ["pieces", "built_A", "built_B", "built_C", "captured", "divisions", "removals", "living"] {
        h.push(s.to_string());
    }
    h.join("\t") + "\n"
}

fn join(v: &[i128]) -> String {
    let s: Vec<String> = v.iter().map(|x| x.to_string()).collect();
    s.join("\t") + "\n"
}

fn pieces_lines(w: &World) -> String {
    let mut h = vec![[0i128; BINS]; QUANTITIES.len()];
    for i in 0..w.pieces.len() {
        for (q, b) in bins(w, i).iter().enumerate() {
            h[q][*b] += 1;
        }
    }
    let mut out = String::new();
    for (q, name) in QUANTITIES.iter().enumerate() {
        out.push_str(&format!("{}\t{}\t{}", w.step, name, h[q].iter().map(|x| x.to_string()).collect::<Vec<_>>().join("\t")));
        out.push('\n');
    }
    out
}

pub fn pieces_header() -> String {
    let mut h = vec!["step".to_string(), "quantity".to_string()];
    for b in 0..BINS {
        h.push(format!("bin{}", b));
    }
    h.join("\t") + "\n"
}

fn append(dir: &str, name: &str, text: &str) -> Result<(), String> {
    let path = format!("{}/{}", dir, name);
    let mut f = std::fs::OpenOptions::new().append(true).create(true).open(&path).map_err(|e| format!("open {}: {}", path, e))?;
    f.write_all(text.as_bytes()).map_err(|e| format!("write {}: {}", path, e))
}

fn create(dir: &str, name: &str, text: &str) -> Result<(), String> {
    let path = format!("{}/{}", dir, name);
    std::fs::write(&path, text).map_err(|e| format!("write {}: {}", path, e))
}

fn names_of(p: u32) -> String {
    let all = [
        (SPREAD, "spread"),
        (MOVE, "move"),
        (OBSTRUCT, "obstruct"),
        (EXCHANGE, "exchange"),
        (CHEMISTRY, "chemistry"),
        (LIGHT, "light"),
        (SCATTER, "scatter"),
        (DIGEST, "digest"),
        (HEAT, "heat"),
        (MAKEUP, "makeup"),
        (DIVIDE, "divide"),
        (CIRCULATE, "circulate"),
        (TURN, "turn"),
        (GENOME, "genome"),
        (COPY, "copy"),
    ];
    all.iter().filter(|(b, _)| p & *b != 0).map(|(_, n)| *n).collect::<Vec<_>>().join(",")
}

fn run_txt(w: &World, o: &Opts, start: u64, stopped: Option<u64>, end: Option<u64>) -> String {
    let p = &w.params;
    let mut s = String::new();
    s.push_str(&format!("version\t{}\n", env!("CARGO_PKG_VERSION")));
    s.push_str(&format!("width\t{}\nheight\t{}\nspecies\t{}\nden\t{}\nseed\t{}\n", p.width, p.height, p.species, p.den, p.seed));
    s.push_str(&format!("num\t{}\n", p.num.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",")));
    s.push_str(&format!("processes\t{}\t{}\n", w.processes, names_of(w.processes)));
    s.push_str(&format!(
        "constants\tstore {} e_red {} e_bond {} kd {} tmin {} max_pieces {}\n",
        crate::chem::STORE,
        crate::chem::E_RED,
        crate::chem::E_BOND,
        w.kd,
        crate::divide::TMIN,
        w.max_pieces
    ));
    if w.kt != crate::makeup::KT || w.kl != 1 {
        s.push_str(&format!("constants_b016\tkt {} kl {}\n", w.kt, w.kl));
    }
    s.push_str(&format!("every\t{}\nsave_every\t{}\nstart_step\t{}\n", o.every, o.save_every, start));
    s.push_str(&format!("event_cap\t{}\n", o.event_cap));
    match stopped {
        Some(l) => s.push_str(&format!("events_stopped_after_lines\t{}\n", l)),
        None => s.push_str("events_stopped_after_lines\tnone\n"),
    }
    if let Some(e) = end {
        s.push_str(&format!("end_step\t{}\n", e));
    }
    s
}

/// Time spent (nanoseconds, all runs of this process) saving the world into the record.
pub static SAVE_NS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn save_world(w: &World, dir: &str) -> Result<(), String> {
    let t = std::time::Instant::now();
    let r = crate::save::save(w, &format!("{}/save-{:010}.fkw", dir, w.step));
    SAVE_NS.fetch_add(t.elapsed().as_nanos() as u64, std::sync::atomic::Ordering::Relaxed);
    r
}

/// Run `steps` steps of `w` on `threads` threads, recording into `dir` every `o.every` steps.
pub fn run_recorded(w: &mut World, steps: u64, threads: usize, dir: &str, o: &Opts) -> Result<(), String> {
    run_recorded_phased(w, steps, threads, dir, o, &[])
}

/// A change made to the world once it has run to a step.
pub type Phase = (u64, fn(&mut World));

/// `run_recorded`, with `phases`: when the world reaches the step of a phase the function changes
/// it (as the life cases of the card do), between two records or at one.
pub fn run_recorded_phased(w: &mut World, steps: u64, threads: usize, dir: &str, o: &Opts, phases: &[Phase]) -> Result<(), String> {
    let mut engine = |w: &mut World, chunk: u64| -> Result<(), String> {
        let target = w.step + chunk;
        while w.step < target {
            let next = phases.iter().map(|p| p.0).filter(|a| *a > w.step && *a <= target).min().unwrap_or(target);
            w.run(next - w.step, threads);
            for (at, f) in phases {
                if *at == w.step {
                    f(w);
                }
            }
        }
        Ok(())
    };
    run_recorded_with(w, steps, dir, o, &mut engine)
}

/// What runs a chunk of the recorded run: given the world and a number of steps, it leaves the world
/// as it is that many steps later and the events of those steps (each division, removal and refusal,
/// in the engine's order) in `w.events`. The engine's own runner is the one in
/// `run_recorded_phased`; the card's is in `gpu/`.
pub type Runner<'a> = dyn FnMut(&mut World, u64) -> Result<(), String> + 'a;

/// `run_recorded_phased` with the runner of a chunk given. Every table and file is written here from
/// the world the runner leaves, whoever ran it.
pub fn run_recorded_with(w: &mut World, steps: u64, dir: &str, o: &Opts, runner: &mut Runner) -> Result<(), String> {
    if w.processes & CHEMISTRY == 0 {
        return Err("the recorder needs a world with the chemistry".into());
    }
    if o.every == 0 {
        return Err("--every must be at least 1".into());
    }
    if o.save_every != 0 && o.save_every % o.every != 0 {
        return Err("--save-every must be a multiple of --every".into());
    }
    std::fs::create_dir_all(dir).map_err(|e| format!("create {}: {}", dir, e))?;
    let start = w.step;
    create(dir, "run.txt", &run_txt(w, o, start, None, None))?;
    create(dir, "totals.tsv", &(totals_header(w).join("\t") + "\n"))?;
    create(dir, "depth.tsv", &depth_header())?;
    create(dir, "pieces.tsv", &pieces_header())?;
    create(dir, "events.tsv", "")?;
    // the pieces there from the start have no parent in this record
    let mut lin = String::from("number\tmade\tparent\tparent_made\n");
    for (i, p) in w.pieces.iter().enumerate() {
        lin.push_str(&format!("{}\t{}\t-\t-\n", p.n, w.mk[i].born));
    }
    create(dir, "lineage.tsv", &lin)?;
    w.log_events = true;
    w.events.clear();
    w.copy_log.clear();
    // for each piece (by number) the step it was made and whether it was living at the record before
    // (a number can pass to a new piece between two records: law L10 gives the lowest free number)
    let mut was: std::collections::BTreeMap<u64, (u64, bool)> = std::collections::BTreeMap::new();
    let note = |w: &World, was: &mut std::collections::BTreeMap<u64, (u64, bool)>, evs: &[Event]| -> Vec<(bool, u64, i64, i64, u64, i64)> {
        let mut ch = Vec::new();
        let mut now = std::collections::BTreeMap::new();
        // a number removed or given to a daughter since the record before may name a new piece
        // that was made at the very step the old one was removed (the same `born`)
        let reused: std::collections::BTreeSet<u64> = evs
            .iter()
            .filter_map(|e| match e {
                Event::Remove { n, .. } => Some(*n),
                Event::Divide { back, .. } => Some(*back),
                Event::Refuse { .. } => None,
            })
            .collect();
        let mut order: Vec<usize> = (0..w.pieces.len()).collect();
        order.sort_by_key(|i| w.pieces[*i].n);
        for i in order {
            let p = &w.pieces[i];
            let b = built_of(w, i);
            let live = b > LIVING;
            let born = w.mk[i].born;
            if let Some(&(was_born, before)) = was.get(&p.n) {
                if was_born == born && before != live && !reused.contains(&p.n) {
                    ch.push((live, p.n, p.x, p.y, w.step.saturating_sub(w.mk[i].born), b));
                }
            }
            now.insert(p.n, (born, live));
        }
        *was = now;
        ch
    };
    let record = |w: &World, evs: &[Event]| -> Result<(), String> {
        append(dir, "totals.tsv", &join(&totals_row(w)))?;
        append(dir, "depth.tsv", &depth_lines(w, evs))?;
        append(dir, "pieces.tsv", &pieces_lines(w))
    };
    let result = (|| -> Result<Option<u64>, String> {
        record(w, &[])?;
        note(w, &mut was, &[]);
        save_world(w, dir)?;
        let mut lines = 0u64;
        let mut stopped = None;
        let mut done = 0;
        while done < steps {
            let chunk = o.every.min(steps - done);
            runner(w, chunk)?;
            done += chunk;
            let evs = std::mem::take(&mut w.events);
            let mut copies = std::mem::take(&mut w.copy_log).into_iter();
            let copying = w.processes & COPY != 0;
            let mut text = String::new();
            let mut lin = String::new();
            for e in &evs {
                if let Event::Divide { step, parent, back, parent_born, .. } = e {
                    lin.push_str(&format!("{}\t{}\t{}\t{}\n", back, step, parent, parent_born));
                }
                let cur = if copying && matches!(e, Event::Divide { .. }) { copies.next() } else { None };
                if lines >= o.event_cap {
                    stopped.get_or_insert(lines);
                    continue;
                }
                lines += 1;
                match e {
                    Event::Divide { step, parent, back, x, y, bf, bb, .. } => {
                        text.push_str(&format!("divide\t{}\t{}\t{}\t{}\t{}\t{}\t{}", step, parent, back, x, y, bf, bb));
                        match cur {
                            Some(c) => {
                                text.push_str(&format!("\t{}\t{}\n", c.fp[0], c.fp[1]));
                                for (side, ev) in &c.errors {
                                    text.push_str(&format!("error\t{}\t{}\t{}\t{}\t{}\t{}\n", c.step, c.parent, side, ev.at, ev.kind, ev.changed as u8));
                                }
                            }
                            None => text.push('\n'),
                        }
                    }
                    Event::Remove { step, n, x, y, age } => text.push_str(&format!("remove\t{}\t{}\t{}\t{}\t{}\n", step, n, x, y, age)),
                    Event::Refuse { step, n } => text.push_str(&format!("refuse\t{}\t{}\n", step, n)),
                }
            }
            for (live, n, x, y, age, b) in note(w, &mut was, &evs) {
                if lines >= o.event_cap {
                    stopped.get_or_insert(lines);
                    continue;
                }
                lines += 1;
                text.push_str(&format!("{}	{}	{}	{}	{}	{}	{}
", if live { "regain" } else { "waste" }, w.step, n, x, y, age, b));
            }
            append(dir, "events.tsv", &text)?;
            append(dir, "lineage.tsv", &lin)?;
            record(w, &evs)?;
            if done == steps || (o.save_every != 0 && w.step % o.save_every == 0) {
                save_world(w, dir)?;
            }
        }
        Ok(stopped)
    })();
    w.log_events = false;
    w.events.clear();
    w.copy_log.clear();
    let stopped = result?;
    create(dir, "run.txt", &run_txt(w, o, start, stopped, Some(w.step)))
}
