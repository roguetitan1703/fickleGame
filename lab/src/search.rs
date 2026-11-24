//! Searching over worlds: random sampling of the settings table, and novelty search (worlds are
//! described by a short vector of outcomes; the next worlds are mutations of the worlds whose
//! descriptors lie furthest from their neighbours in the archive).
//!
//! Novelty is measured with a nearest-neighbour archive: each descriptor number is turned into a
//! robust z-score over the archive (median and median absolute deviation, clamped to +-6), and a
//! world's novelty is its mean distance to its `K_NEAR` nearest neighbours.

use crate::archive::{self, Archive, WorldEntry};
use crate::record::{self, searchable, Spec, WorldResult};
use crate::util::{arg, LabRng};

/// Each setting is changed from its default with this chance when a world is drawn at random.
pub const P_SET: f64 = 0.05;
/// Worlds drawn at random before novelty search starts choosing (the shared starting point).
pub const START: usize = 8;
pub const K_NEAR: usize = 5;

fn round4(x: f64) -> f32 {
    if x == 0.0 {
        return 0.0;
    }
    let e = x.abs().log10().floor() as i32 - 3;
    let p = 10f64.powi(e);
    ((x / p).round() * p) as f32
}

fn draw(m: &fickle_core::settings::Meta, rng: &mut LabRng) -> f32 {
    let (a, b) = (m.min as f64, m.max as f64);
    if a > 0.0 && b / a >= 20.0 {
        round4((a.ln() + (b.ln() - a.ln()) * rng.f()).exp())
    } else {
        round4(a + (b - a) * rng.f())
    }
}

pub fn random_spec(rng: &mut LabRng, years: usize, w: usize) -> Spec {
    let code = rng.u() % 1_000_000;
    let mut set = Vec::new();
    for m in searchable() {
        if rng.f() < P_SET {
            set.push((m.name.to_string(), draw(m, rng)));
        }
    }
    Spec { code, set, years, w }
}

/// A child of a world: a new world code half the time; each setting has the random-draw chance of
/// being drawn afresh; each setting already changed is nudged (a tenth of its range) half the time
/// and put back to default a fifth of the time.
pub fn mutate(p: &Spec, rng: &mut LabRng) -> Spec {
    let mut c = p.clone();
    if rng.f() < 0.5 {
        c.code = rng.u() % 1_000_000;
    }
    let metas = searchable();
    let mut set: Vec<(String, f32)> = Vec::new();
    for m in &metas {
        let cur = p.set.iter().find(|x| x.0 == m.name).map(|x| x.1);
        let r = rng.f();
        let v = match cur {
            Some(_) if r < 0.2 => None,
            Some(v) if r < 0.7 => {
                // Box-Muller normal.
                let (u1, u2) = (rng.f().max(1e-300), rng.f());
                let n = (-2.0 * u1.ln()).sqrt() * (std::f64::consts::TAU * u2).cos();
                Some(round4((v as f64 + 0.1 * (m.max - m.min) as f64 * n).clamp(m.min as f64, m.max as f64)))
            }
            Some(v) => Some(v),
            None => None,
        };
        let v = if rng.f() < P_SET { Some(draw(m, rng)) } else { v };
        if let Some(v) = v {
            set.push((m.name.to_string(), v));
        }
    }
    c.set = set;
    c
}

/// Robust z-scores of descriptors over a set: (median, scale) per number.
pub fn norm_of(descs: &[Vec<f64>]) -> Vec<(f64, f64)> {
    let d = descs.first().map(|x| x.len()).unwrap_or(0);
    (0..d)
        .map(|j| {
            let mut v: Vec<f64> = descs.iter().map(|x| x[j]).filter(|x| x.is_finite()).collect();
            v.sort_by(|a, b| a.partial_cmp(b).unwrap());
            if v.is_empty() {
                return (0.0, 1.0);
            }
            let med = v[v.len() / 2];
            let mut a: Vec<f64> = v.iter().map(|x| (x - med).abs()).collect();
            a.sort_by(|x, y| x.partial_cmp(y).unwrap());
            let mut s = 1.4826 * a[a.len() / 2];
            if s <= 0.0 {
                s = fickle_core::discover::sd(&v);
            }
            if s <= 0.0 {
                s = 1.0;
            }
            (med, s)
        })
        .collect()
}

pub fn zs(x: &[f64], n: &[(f64, f64)]) -> Vec<f64> {
    x.iter().zip(n.iter()).map(|(v, (m, s))| if v.is_finite() { ((v - m) / s).clamp(-6.0, 6.0) } else { 6.0 }).collect()
}

pub fn dist(a: &[f64], b: &[f64]) -> f64 {
    (a.iter().zip(b.iter()).map(|(x, y)| (x - y) * (x - y)).sum::<f64>() / a.len().max(1) as f64).sqrt()
}

/// Novelty of each member: mean distance to its K nearest others.
pub fn novelty(z: &[Vec<f64>]) -> Vec<f64> {
    (0..z.len())
        .map(|i| {
            let mut d: Vec<f64> = (0..z.len()).filter(|&j| j != i).map(|j| dist(&z[i], &z[j])).collect();
            d.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let k = K_NEAR.min(d.len()).max(1);
            d.iter().take(k).sum::<f64>() / k as f64
        })
        .collect()
}

fn run_batch(specs: &[Spec]) -> Vec<Option<WorldResult>> {
    std::thread::scope(|sc| {
        let hs: Vec<_> = specs.iter().map(|s| sc.spawn(move || record::discover_world(s, true))).collect();
        hs.into_iter().map(|h| h.join().ok()).collect()
    })
}

pub fn entry(r: &WorldResult, order: usize, how: &str) -> WorldEntry {
    let mut sigs: Vec<String> = r.findings.iter().map(|f| f.signature.clone()).collect();
    sigs.sort();
    sigs.dedup();
    WorldEntry {
        code: r.spec.code,
        settings: r.spec.set.clone(),
        years: r.spec.years,
        w: r.spec.w,
        desc: r.desc.clone(),
        signatures: sigs,
        counts: archive::DETECTORS.iter().map(|d| (d.to_string(), r.findings.iter().filter(|f| f.detector == *d).count())).collect(),
        secs_run: r.secs_run,
        secs_detect: r.secs_detect,
        fingerprint: r.fingerprint,
        order,
        how: how.to_string(),
    }
}

/// `fickle-lab search --worlds N --years Y [--random] [--w 96] [--seed 1] [--name NAME]`
pub fn search(args: &[String], out: &str, threads: usize) {
    let n: usize = arg(args, "--worlds", 100);
    let years: usize = arg(args, "--years", 150);
    let w: usize = arg(args, "--w", 96);
    let random = args.iter().any(|a| a == "--random");
    let seed: u64 = arg(args, "--seed", 1);
    let name: String = arg(args, "--name", if random { "random".to_string() } else { "novelty".to_string() });
    let dir = format!("{}/discover", out);
    std::fs::create_dir_all(&dir).unwrap();
    let path = format!("{}/{}.json", dir, name);
    // The shared starting point: the same first worlds for both modes.
    let mut start_rng = LabRng::new(seed);
    let mut rng = LabRng::new(seed ^ if random { 0x5EED_0001 } else { 0x5EED_0002 });
    let mut arc = Archive { name: name.clone(), desc_names: Vec::new(), worlds: Vec::new(), findings: Vec::new() };
    // --resume: replay the same choices, taking finished worlds from the saved archive.
    let prev = if args.iter().any(|a| a == "--resume") && std::path::Path::new(&path).exists() { Some(Archive::load(&path)) } else { None };
    let mut specs: Vec<Spec> = Vec::new();
    let mut failed = 0;
    let t0 = std::time::Instant::now();
    while arc.worlds.len() + failed < n {
        let left = n - arc.worlds.len() - failed;
        let k = threads.min(left);
        let batch: Vec<(Spec, String)> = if specs.len() < START {
            (0..k.min(START - specs.len())).map(|_| (random_spec(&mut start_rng, years, w), "start".to_string())).collect()
        } else if random {
            (0..k).map(|_| (random_spec(&mut rng, years, w), "random".to_string())).collect()
        } else {
            let norm = norm_of(&arc.worlds.iter().map(|x| x.desc.clone()).collect::<Vec<_>>());
            let z: Vec<Vec<f64>> = arc.worlds.iter().map(|x| zs(&x.desc, &norm)).collect();
            let nov = novelty(&z);
            (0..k)
                .map(|_| {
                    // Tournament of four: the most novel parent.
                    let mut best = rng.below(arc.worlds.len());
                    for _ in 0..3 {
                        let c = rng.below(arc.worlds.len());
                        if nov[c] > nov[best] {
                            best = c;
                        }
                    }
                    let p = &arc.worlds[best];
                    let ps = Spec { code: p.code, set: p.settings.clone(), years, w };
                    (mutate(&ps, &mut rng), format!("child of {} (novelty {:.2})", p.code, nov[best]))
                })
                .collect()
        };
        let only: Vec<Spec> = batch.iter().map(|b| b.0.clone()).collect();
        let done: Vec<Option<(WorldEntry, Vec<archive::Finding>)>> = only
            .iter()
            .enumerate()
            .map(|(i, sp)| {
                let p = prev.as_ref()?;
                let order = specs.len() + i + 1;
                let w = p.worlds.iter().find(|w| w.order == order && w.code == sp.code && w.settings == sp.set)?;
                let f: Vec<archive::Finding> = p.findings.iter().filter(|f| f.world == w.code && f.settings == w.settings).cloned().collect();
                Some((w.clone(), f))
            })
            .collect();
        let todo: Vec<Spec> = only.iter().zip(done.iter()).filter(|(_, d)| d.is_none()).map(|(s, _)| s.clone()).collect();
        let mut fresh = run_batch(&todo).into_iter();
        let mut res: Vec<Result<(WorldEntry, Vec<archive::Finding>), Option<WorldResult>>> = Vec::new();
        for d in done {
            res.push(match d {
                Some(x) => Ok(x),
                None => Err(fresh.next().unwrap()),
            });
        }
        for ((spec, how), r) in batch.into_iter().zip(res.into_iter()) {
            specs.push(spec.clone());
            let r = match r {
                Ok((e, f)) => {
                    println!("[{}] world {} taken from the saved archive", specs.len(), spec.code);
                    if arc.desc_names.is_empty() {
                        arc.desc_names = prev.as_ref().unwrap().desc_names.clone();
                    }
                    arc.worlds.push(e);
                    arc.findings.extend(f.into_iter());
                    continue;
                }
                Err(r) => r,
            };
            match r {
                Some(r) => {
                    if arc.desc_names.is_empty() {
                        arc.desc_names = r.desc_names.clone();
                    }
                    let e = entry(&r, specs.len(), &how);
                    println!(
                        "[{}] world {} ({} settings changed): {} findings, {} signatures, run {:.0}s detect {:.1}s; {}",
                        specs.len(),
                        spec.code,
                        spec.set.len(),
                        r.findings.len(),
                        e.signatures.len(),
                        r.secs_run,
                        r.secs_detect,
                        how
                    );
                    arc.worlds.push(e);
                    arc.findings.extend(r.findings.into_iter());
                }
                None => {
                    failed += 1;
                    println!("[{}] world {} FAILED (panicked) with {}", specs.len(), spec.code, spec.flags());
                }
            }
        }
        arc.save(&path);
    }
    let mut all: Vec<String> = arc.worlds.iter().flat_map(|w| w.signatures.iter().cloned()).collect();
    all.sort();
    all.dedup();
    println!("{}: {} worlds ({} failed), {} findings, {} distinct signatures, {:.0}s; saved {}", name, arc.worlds.len(), failed, arc.findings.len(), all.len(), t0.elapsed().as_secs_f64(), path);
}

/// Principal axes of a set of vectors by power iteration (lab maths, not the simulation).
fn pca(z: &[Vec<f64>], k: usize) -> Vec<Vec<f64>> {
    let d = z[0].len();
    let m: Vec<f64> = (0..d).map(|j| z.iter().map(|x| x[j]).sum::<f64>() / z.len() as f64).collect();
    let c: Vec<Vec<f64>> = z.iter().map(|x| x.iter().zip(m.iter()).map(|(a, b)| a - b).collect()).collect();
    let mut axes: Vec<Vec<f64>> = Vec::new();
    for a in 0..k {
        let mut v: Vec<f64> = (0..d).map(|j| 1.0 + ((j * 7 + a * 13) % 11) as f64 / 11.0).collect();
        for _ in 0..200 {
            // w = C v
            let mut w = vec![0.0; d];
            for x in &c {
                let p: f64 = x.iter().zip(v.iter()).map(|(a, b)| a * b).sum();
                for j in 0..d {
                    w[j] += p * x[j];
                }
            }
            for ax in &axes {
                let p: f64 = w.iter().zip(ax.iter()).map(|(a, b)| a * b).sum();
                for j in 0..d {
                    w[j] -= p * ax[j];
                }
            }
            let nrm = w.iter().map(|x| x * x).sum::<f64>().sqrt().max(1e-300);
            v = w.iter().map(|x| x / nrm).collect();
        }
        axes.push(v);
    }
    axes
}

pub struct Cover {
    pub signatures: usize,
    pub cells: usize,
    pub mean_nn: f64,
}

/// Compare archives: distinct signatures, and coverage of descriptor space measured two ways on
/// the pooled robust z-scores: occupied cells when the first three principal axes of the pooled
/// set are each cut into 6 equal bins over the pooled range, and the mean distance from each world
/// to its nearest neighbour within its own set.
pub fn compare(arcs: &[Archive]) -> (Vec<Cover>, String) {
    let pooled: Vec<Vec<f64>> = arcs.iter().flat_map(|a| a.worlds.iter().map(|w| w.desc.clone())).collect();
    let norm = norm_of(&pooled);
    let zp: Vec<Vec<f64>> = pooled.iter().map(|x| zs(x, &norm)).collect();
    let axes = pca(&zp, 3);
    let proj = |x: &[f64]| -> Vec<f64> { axes.iter().map(|a| a.iter().zip(x.iter()).map(|(p, q)| p * q).sum()).collect() };
    let pp: Vec<Vec<f64>> = zp.iter().map(|x| proj(x)).collect();
    let lo: Vec<f64> = (0..3).map(|k| pp.iter().map(|p| p[k]).fold(f64::MAX, f64::min)).collect();
    let hi: Vec<f64> = (0..3).map(|k| pp.iter().map(|p| p[k]).fold(f64::MIN, f64::max)).collect();
    let mut out = Vec::new();
    let mut txt = String::new();
    for a in arcs {
        let mut sigs: Vec<String> = a.worlds.iter().flat_map(|w| w.signatures.iter().cloned()).collect();
        sigs.sort();
        sigs.dedup();
        let z: Vec<Vec<f64>> = a.worlds.iter().map(|w| zs(&w.desc, &norm)).collect();
        let mut cells: Vec<[usize; 3]> = z
            .iter()
            .map(|x| {
                let p = proj(x);
                let mut c = [0usize; 3];
                for k in 0..3 {
                    c[k] = (((p[k] - lo[k]) / (hi[k] - lo[k]).max(1e-12) * 6.0) as usize).min(5);
                }
                c
            })
            .collect();
        cells.sort();
        cells.dedup();
        let nn: Vec<f64> = (0..z.len()).map(|i| (0..z.len()).filter(|&j| j != i).map(|j| dist(&z[i], &z[j])).fold(f64::MAX, f64::min)).collect();
        let mnn = nn.iter().sum::<f64>() / nn.len().max(1) as f64;
        txt.push_str(&format!("{}: {} worlds, {} distinct signatures, {} of 216 cells occupied, mean nearest-neighbour distance {:.3}\n", a.name, a.worlds.len(), sigs.len(), cells.len(), mnn));
        out.push(Cover { signatures: sigs.len(), cells: cells.len(), mean_nn: mnn });
    }
    (out, txt)
}

pub fn compare_cmd(args: &[String]) {
    let files: Vec<String> = args.iter().skip(2).filter(|a| a.ends_with(".json")).cloned().collect();
    let arcs: Vec<Archive> = files.iter().map(|f| Archive::load(f)).collect();
    let (_, txt) = compare(&arcs);
    print!("{}", txt);
}

/// `fickle-lab long --worlds 5 --years 1000`: default settings, world codes 1..=N, and the number
/// of new signatures per century.
pub fn long(args: &[String], out: &str, threads: usize) {
    let n: usize = arg(args, "--worlds", 5);
    let years: usize = arg(args, "--years", 1000);
    let w: usize = arg(args, "--w", 96);
    let dir = format!("{}/discover", out);
    std::fs::create_dir_all(&dir).unwrap();
    let codes: Vec<u64> = (0..n).map(|i| [21u64, 3, 9, 14, 77, 101, 202, 303][i % 8] + (i / 8) as u64 * 1000).collect();
    let specs: Vec<Spec> = codes.iter().map(|c| Spec { code: *c, set: Vec::new(), years, w }).collect();
    let mut arc = Archive { name: "long".into(), desc_names: Vec::new(), worlds: Vec::new(), findings: Vec::new() };
    for chunk in specs.chunks(threads.max(1)) {
        let res = std::thread::scope(|sc| {
            let hs: Vec<_> = chunk.iter().map(|s| sc.spawn(move || record::discover_world(s, false))).collect();
            hs.into_iter().map(|h| h.join().ok()).collect::<Vec<_>>()
        });
        for r in res.into_iter().flatten() {
            println!("world {}: {} findings, run {:.0}s detect {:.1}s", r.spec.code, r.findings.len(), r.secs_run, r.secs_detect);
            let e = entry(&r, arc.worlds.len() + 1, "long");
            arc.desc_names = r.desc_names.clone();
            arc.worlds.push(e);
            arc.findings.extend(r.findings.into_iter());
        }
    }
    arc.save(&format!("{}/long.json", dir));
    print!("{}", novelty_rate(&arc));
}

/// New signatures per century: per world (first time that world shows it) and pooled (first time
/// any of the worlds shows it).
pub fn novelty_rate(arc: &Archive) -> String {
    let years = arc.worlds.iter().map(|w| w.years).max().unwrap_or(0);
    let cents = (years + 99) / 100;
    let mut s = String::from("| century |");
    for w in &arc.worlds {
        s.push_str(&format!(" world {} |", w.code));
    }
    s.push_str(" pooled (new to all worlds) | findings (all worlds) |\n|---|");
    for _ in &arc.worlds {
        s.push_str("---|");
    }
    s.push_str("---|---|\n");
    let mut seen_all: Vec<String> = Vec::new();
    let mut seen_w: Vec<Vec<String>> = vec![Vec::new(); arc.worlds.len()];
    for c in 0..cents {
        s.push_str(&format!("| {} (years {}-{}) |", c + 1, c * 100 + 1, (c + 1) * 100));
        let mut pooled = 0;
        let mut nf = 0;
        let mut f_c: Vec<&archive::Finding> = arc.findings.iter().filter(|f| f.year / 100 == c).collect();
        f_c.sort_by(|a, b| a.year.cmp(&b.year));
        for (wi, w) in arc.worlds.iter().enumerate() {
            let mut k = 0;
            for f in f_c.iter().filter(|f| f.world == w.code && f.settings == w.settings) {
                nf += 1;
                if !seen_w[wi].contains(&f.signature) {
                    seen_w[wi].push(f.signature.clone());
                    k += 1;
                }
                if !seen_all.contains(&f.signature) {
                    seen_all.push(f.signature.clone());
                    pooled += 1;
                }
            }
            s.push_str(&format!(" {} |", k));
        }
        s.push_str(&format!(" {} | {} |\n", pooled, nf));
    }
    s
}
