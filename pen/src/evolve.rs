//! The earlier-lives tooling (docs/CANDIDATES.md section 23.2): breed the settings of a mind over generations.
//!
//! A population of 24. Generation 1: every number drawn evenly from -0.5 to 0.5. Each generation every animal lives
//! the 12 training lives (T1a, T3a, T4b, T6a, T7a, T10a, the main animal only, on 2 seeds each drawn afresh from 11
//! to 60); its score is the mean of the life scores. The 6 best are kept (and scored again next generation); 18
//! children each take a kept parent in turn and add sigma (u1 + u2 + u3 + u4) / 2 to every number, each u even on
//! -1..1. Sigma starts at 0.3, x 0.98 a generation, not below 0.03. All draws come from one seeded generator.
//!
//! Files in the out folder: `gen-NNN.txt` (the best settings of generation NNN, one number per line, readable by
//! `--genome`), `history.txt` (one line a generation: generation, best score, mean score, sigma, the 12 seeds in life
//! order, seconds), `state.txt` (the generator and the population to be scored next, for `--resume`).
//! Threads only spread whole lives; their results are gathered in a fixed order.

use crate::breed;
use crate::rng::{h4, mix};
use crate::situations::{run_with, setups, Sit};
use crate::world::{Settings, World, DAY, YEAR};

/// Minutes of a whole pen year.
const YEAR_MIN: i64 = YEAR * DAY;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

pub const POP: usize = 24;
pub const KEEP: usize = 6;
pub const FIRST_SPAN: f64 = 0.5;
pub const SIGMA0: f64 = 0.3;
pub const SIGMA_MUL: f64 = 0.98;
pub const SIGMA_MIN: f64 = 0.03;
/// Seeds of the training lives are drawn from these, both included (1..10 tuning and 101..130 test never).
pub const SEED_LO: u64 = 11;
pub const SEED_HI: u64 = 60;
pub const SEEDS_PER_SIT: usize = 2;
/// The training situations and their variants (0 a, 1 b, 2 c).
pub const TRAIN: [(Sit, usize, &str); 6] = [(Sit::T1, 0, "T1a"), (Sit::T3, 0, "T3a"), (Sit::T4, 1, "T4b"), (Sit::T6, 0, "T6a"), (Sit::T7, 0, "T7a"), (Sit::T10, 0, "T10a")];
pub const LIVES: usize = TRAIN.len() * SEEDS_PER_SIT;
/// The purpose number of the generator's key (a hash only).
const GEN_PURPOSE: u64 = 0x0E70_17E0;

/// The one seeded generator: a counter hashed with a key; its whole state is (key, n).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Gen {
    key: u64,
    n: u64,
}

impl Gen {
    pub fn new(seed: u64) -> Gen {
        Gen { key: h4(seed, 0, 0, GEN_PURPOSE), n: 0 }
    }
    fn u(&mut self) -> u64 {
        self.n += 1;
        mix(self.key ^ mix(self.n))
    }
    /// 0 <= f < 1
    fn f(&mut self) -> f64 {
        (self.u() >> 11) as f64 / (1u64 << 53) as f64
    }
    /// even on lo..hi
    fn even(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.f()
    }
    fn below(&mut self, n: u64) -> u64 {
        self.u() % n
    }
}

/// A life's score: 1 - the mean, over every minute of the span, of the largest of the energy, water and damage needs;
/// a minute after death (a minute not in `kept`) counts 1. `kept` holds the minutes lived, from minute 0.
pub fn life_score(kept: &[[f64; 3]], span: i64) -> f64 {
    let lived = (kept.len() as i64).min(span).max(0);
    let mut sum = 0.0;
    for m in kept.iter().take(lived as usize) {
        sum += m[0].max(m[1]).max(m[2]);
    }
    sum += (span - lived) as f64;
    1.0 - sum / span as f64
}

/// The score of the life "after the change" (docs/CANDIDATES.md section 31): the same sum as `life_score` but only over
/// the `span` minutes starting at minute `from`; a minute not in `kept` (dead) counts 1.
pub fn window_score(kept: &[[f64; 3]], from: i64, span: i64) -> f64 {
    let mut sum = 0.0;
    let mut lived = 0i64;
    for m in kept.iter().skip(from.max(0) as usize).take(span as usize) {
        sum += m[0].max(m[1]).max(m[2]);
        lived += 1;
    }
    sum += (span - lived) as f64;
    1.0 - sum / span as f64
}

/// Minutes of the life after the change (section 31).
pub const AFTER_SPAN: i64 = 120;

/// The sigma of generation g (1 is the first): 0.3 x 0.98^(g - 1), not below 0.03 (by repeated multiplying).
pub fn sigma_of(g: usize) -> f64 {
    let mut s = SIGMA0;
    for _ in 1..g {
        s = (s * SIGMA_MUL).max(SIGMA_MIN);
    }
    s
}

/// A value changed in proportion to its own size: v + sigma x |v| x (u1 + u2 + u3 + u4) / 2.
fn proportional(gen: &mut Gen, v: f64, sigma: f64) -> f64 {
    let u = gen.even(-1.0, 1.0) + gen.even(-1.0, 1.0) + gen.even(-1.0, 1.0) + gen.even(-1.0, 1.0);
    v + sigma * v.abs() * u / 2.0
}

/// One generation's training lives: (situation, variant, seed), in the order of `TRAIN`, two seeds each.
/// RULE UNWRITTEN (literal reading): the two seeds are drawn separately for each situation, and the two of one
/// situation differ (a repeat is drawn again), so the 12 lives are 12 different runs.
/// Set v2 (section 31) adds, after those draws (so v1's draws are unchanged), two seeds for the life after the change
/// (T10a again, scored over the 120 minutes from the water need being set), drawn the same way (the two differ).
/// The fourth field is true for that life.
/// Set v3 (section 34.1) adds, after the v2 draws (so v1's and v2's draws are unchanged), one seed for the pen life,
/// drawn evenly from 11..60 (one draw). The fourth field is the kind of life: 0 a training life, 1 the life after the
/// change, 2 the pen life (its situation and variant are placeholders).
fn draw_lives(g: &mut Gen, v2: bool, v3: bool) -> Vec<(Sit, usize, u64, u8)> {
    let span = SEED_HI - SEED_LO + 1;
    let mut out = Vec::with_capacity(LIVES + SEEDS_PER_SIT + 1);
    let mut groups: Vec<(Sit, usize, u8)> = TRAIN.iter().map(|&(s, v, _)| (s, v, 0u8)).collect();
    if v2 {
        groups.push((Sit::T10, 0, 1));
    }
    for &(sit, v, after) in groups.iter() {
        let mut got: Vec<u64> = vec![];
        while got.len() < SEEDS_PER_SIT {
            let s = SEED_LO + g.below(span);
            if !got.contains(&s) {
                got.push(s);
            }
        }
        for s in got {
            out.push((sit, v, s, after));
        }
    }
    if v3 {
        let s = SEED_LO + g.below(span);
        out.push((Sit::T2, 0, s, 2));
    }
    out
}

/// Days of the pen life (section 34.1).
pub const PEN_DAYS: i64 = 20;
/// The weight of the pen life in an animal's total: it counts as 12 lives (one per pen animal).
pub const PEN_WEIGHT: f64 = 12.0;

/// The score of the pen life (section 34.1): the big pen as T2 start a sets it up (12 animals, the year starting at
/// day 15), all 12 animals made by `mk` (the same settings), `days` days; the mean over the 12 animals of
/// `1 - mean over the minutes of the largest of the energy, water and damage needs` (a dead minute counts 1).
/// RULE UNWRITTEN (literal reading): needs are read at the start of each tick before it runs, as `run_with` does;
/// a minute is a tick; the world's t14 switch is set on as `run_t2` does; the mean over the animals is the sum of
/// the 12 scores in animal order over 12.
pub fn score_pen(seed: u64, days: i64, make: &(dyn Fn() -> Option<Box<dyn crate::boundary::Mind>> + Sync)) -> f64 {
    let start = 15;
    let settings = Settings { big: true, creatures: 12, year_start: start, ..Settings::default() };
    let mut w = World::new_with(seed, false, settings, &[]);
    w.t14 = true;
    for ci in 0..w.creatures.len() {
        let (x, y) = (w.creatures[ci].x, w.creatures[ci].y);
        if let Some(m) = make() {
            w.creatures[ci].brain = Some(Box::new(crate::boundary::Brain::new(m, (x, y))));
        }
    }
    let n = w.creatures.len();
    let span = days * DAY;
    let mut sums = vec![0.0f64; n];
    for _ in 0..span {
        for ci in 0..n {
            sums[ci] += if w.creatures[ci].alive {
                let g = crate::mind::gaps(&w, ci);
                g[0].max(g[1]).max(g[2])
            } else {
                1.0
            };
        }
        w.tick();
    }
    let mut total = 0.0;
    for ci in 0..n {
        total += 1.0 - sums[ci] / span as f64;
    }
    total / n as f64
}

/// Set v4 (docs/LOG.md E8): world seeds of the two pen lives of one generation, drawn from 11..60 by the run's generator
/// (the two differ: a repeat is drawn again), and their starts (0 a, 1 b, 2 c): the first world's start is
/// (generation - 1) mod 3 and the second's generation mod 3, so the start rotates with the generation and differs
/// between the two worlds.
fn draw_pens(g: &mut Gen, gen_no: usize) -> [(u64, usize); 2] {
    let span = SEED_HI - SEED_LO + 1;
    let s1 = SEED_LO + g.below(span);
    let mut s2 = SEED_LO + g.below(span);
    while s2 == s1 {
        s2 = SEED_LO + g.below(span);
    }
    [(s1, (gen_no + 2) % 3), (s2, gen_no % 3)]
}

/// Set v4: pen lives per genome per generation.
pub const V4_PENS: usize = 2;
/// Set v4: the finalists (the best of the last generation) and the worlds they are scored again on, all three starts.
pub const V4_FINALISTS: usize = 6;
pub const V4_FINAL_SEEDS: (u64, u64) = (11, 20);

/// The v4 score of one pen life: the big pen as T2 sets it up for start `v` (12 animals, all made by `make`, the reasons
/// check on, as `score_pen`), the whole YEAR days; 0.7 x share of animal-days lived + 0.3 x fat kept (judge.rs).
pub fn score_pen_v4(seed: u64, v: usize, make: &(dyn Fn() -> Option<Box<dyn crate::boundary::Mind>> + Sync)) -> f64 {
    let settings = Settings { big: true, creatures: 12, year_start: crate::situations::T2_STARTS[v], ..Settings::default() };
    let mut w = World::new_with(seed, false, settings, &[]);
    w.t14 = true;
    for ci in 0..w.creatures.len() {
        let (x, y) = (w.creatures[ci].x, w.creatures[ci].y);
        if let Some(m) = make() {
            w.creatures[ci].brain = Some(Box::new(crate::boundary::Brain::new(m, (x, y))));
        }
    }
    crate::judge::v4_score(&crate::judge::pen_year(w))
}

/// Run `f` with the settings `genome` of `mind` in force on this thread: the table and net minds take them through the
/// worlds this thread makes (and net creatures get a network); other minds are made by the maker handed to `f`.
fn as_genome(mind: &str, genome: &[f64], f: impl FnOnce(&(dyn Fn() -> Option<Box<dyn crate::boundary::Mind>> + Sync)) -> f64) -> f64 {
    let table = mind == crate::boundary::TABLE;
    let net = mind == crate::net::NAME;
    if table {
        crate::mind::set_thread_genome(Some(genome));
    }
    if net {
        crate::net::set_thread_genome(Some(genome));
    }
    let mk = || if table || net { None } else { Some(breed::make_with(mind, Some(genome)).expect("a breedable mind").0) };
    let r = crate::net::with_net(net, || f(&mk));
    if table {
        crate::mind::set_thread_genome(None);
    }
    if net {
        crate::net::set_thread_genome(None);
    }
    r
}

/// The score of one life after the change: T10a's experienced animal, over the 120 minutes from the situation's switch
/// tick (the tick the water need is set).
pub fn score_after(seed: u64, make: &(dyn Fn() -> Option<Box<dyn crate::boundary::Mind>> + Sync)) -> f64 {
    let s = &setups(Sit::T10, 0, seed)[0];
    let log = run_with(s, seed, make);
    window_score(&log.kept, s.ticks[0], AFTER_SPAN)
}

/// The score of one life of a mind made by `make`.
pub fn score_life(sit: Sit, v: usize, seed: u64, make: &(dyn Fn() -> Option<Box<dyn crate::boundary::Mind>> + Sync)) -> f64 {
    let s = &setups(sit, v, seed)[0];
    let log = run_with(s, seed, make);
    life_score(&log.kept, s.end())
}

/// Run `jobs` (whole lives) over `threads`; the results in the jobs' order.
fn spread<J: Sync>(jobs: &[J], threads: usize, f: &(dyn Fn(&J) -> f64 + Sync)) -> Vec<f64> {
    let results: Mutex<Vec<f64>> = Mutex::new(vec![f64::NAN; jobs.len()]);
    let next = AtomicUsize::new(0);
    std::thread::scope(|sc| {
        for _ in 0..threads.min(jobs.len()).max(1) {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::SeqCst);
                if i >= jobs.len() {
                    break;
                }
                let r = f(&jobs[i]);
                results.lock().unwrap()[i] = r;
            });
        }
    });
    results.into_inner().unwrap()
}

pub struct EvoArgs {
    pub mind: String,
    pub seed: u64,
    pub gens: usize,
    pub out: String,
    pub threads: usize,
    pub resume: bool,
    /// docs/CANDIDATES.md section 27: start from the mind's default settings; a change of v is sigma x |v| x (u1+u2+u3+u4)/2
    pub from_default: bool,
    /// docs/CANDIDATES.md section 28.1: start from the settings in this file (one number per line); every change is
    /// proportional, as for `--from-default`. RULE UNWRITTEN: a run resumed must be given the flag again (the file is
    /// not read again on resuming; the flag only makes the children's steps proportional), as for `--from-default`.
    pub from_genome: Option<String>,
    /// docs/CANDIDATES.md section 31: training set v2 (`--lives v2`); false is v1. RULE UNWRITTEN: a run resumed must be
    /// given the flag again (the state file does not hold it, so v1's files stay bit-identical).
    pub v2: bool,
    /// docs/CANDIDATES.md section 34.1: training set v3 (`--lives v3`) = v2 plus one pen life (v3 implies v2). The same
    /// RULE UNWRITTEN as v2: a resumed run is given the flag again.
    pub v3: bool,
    /// docs/LOG.md E8: training set v4 (`--lives v4`): pen lives only, two whole years a generation, finalists scored again
    /// at the end. The same RULE UNWRITTEN as v2: a resumed run is given the flag again.
    pub v4: bool,
    /// days of the pen life (20; the check uses fewer, for speed)
    pub pen_days: i64,
    /// print a line per generation
    pub quiet: bool,
}

pub fn parse_args(rest: &[String]) -> EvoArgs {
    let mut a = EvoArgs { mind: String::new(), seed: 0, gens: 0, out: String::new(), threads: 6, resume: false, from_default: false, from_genome: None, v2: false, v3: false, v4: false, pen_days: PEN_DAYS, quiet: false };
    let mut seed_set = false;
    let mut i = 0;
    while i < rest.len() {
        let v = rest.get(i + 1).cloned().unwrap_or_default();
        match rest[i].as_str() {
            "--mind" => a.mind = v,
            "--seed" => {
                a.seed = v.parse().expect("--seed S");
                seed_set = true;
            }
            "--gens" => a.gens = v.parse().expect("--gens G"),
            "--out" => a.out = v,
            "--threads" => a.threads = v.parse::<usize>().expect("--threads N").max(1),
            "--from-genome" => a.from_genome = Some(v),
            // days of the pen life of `--lives v3` (default 20; 60 is the whole T2 year). Not stored: a resumed run must be
            // given it again, and it is not checked against the history.
            "--pen-days" => a.pen_days = v.parse::<i64>().ok().filter(|&n| n >= 1).unwrap_or_else(|| {
                eprintln!("--pen-days N (a whole number of days, 1 or more)");
                std::process::exit(2);
            }),
            "--lives" => match v.as_str() {
                "v1" => {
                    a.v2 = false;
                    a.v3 = false;
                }
                "v2" => {
                    a.v2 = true;
                    a.v3 = false;
                }
                "v3" => {
                    a.v2 = true;
                    a.v3 = true;
                }
                "v4" => {
                    a.v2 = false;
                    a.v3 = false;
                    a.v4 = true;
                }
                _ => {
                    eprintln!("--lives v1, v2, v3 or v4");
                    std::process::exit(2);
                }
            },
            "--resume" => {
                a.resume = true;
                i += 1;
                continue;
            }
            "--from-default" => {
                a.from_default = true;
                i += 1;
                continue;
            }
            _ => {
                eprintln!("unknown flag {}", rest[i]);
                std::process::exit(2);
            }
        }
        i += 2;
    }
    if a.mind.is_empty() || !seed_set || a.gens == 0 || a.out.is_empty() || (a.from_default && a.from_genome.is_some()) {
        eprintln!("evolve --mind NAME --seed S --gens G --out DIR [--threads N] [--resume] [--from-default | --from-genome FILE] [--lives v1|v2|v3|v4] [--pen-days N]");
        std::process::exit(2);
    }
    a
}

struct State {
    mind: String,
    seed: u64,
    /// generations done
    done: usize,
    gen: Gen,
    pop: Vec<Vec<f64>>,
}

fn nums(v: &[f64]) -> String {
    v.iter().map(|x| format!("{:?}", x)).collect::<Vec<_>>().join(" ")
}

fn state_text(s: &State) -> String {
    let mut t = format!("mind {}\nseed {}\ndone {}\ngen {} {}\npop {}\n", s.mind, s.seed, s.done, s.gen.key, s.gen.n, s.pop.len());
    for p in s.pop.iter() {
        t.push_str(&nums(p));
        t.push('\n');
    }
    t
}

fn state_from(t: &str) -> Result<State, String> {
    let mut lines = t.lines();
    let mut field = |name: &str| -> Result<String, String> {
        let l = lines.next().ok_or(format!("state: no {} line", name))?;
        l.strip_prefix(&format!("{} ", name)).map(|x| x.to_string()).ok_or(format!("state: expected {}, got {}", name, l))
    };
    let mind = field("mind")?;
    let seed: u64 = field("seed")?.parse().map_err(|_| "state: seed")?;
    let done: usize = field("done")?.parse().map_err(|_| "state: done")?;
    let g = field("gen")?;
    let (k, n) = g.split_once(' ').ok_or("state: gen")?;
    let gen = Gen { key: k.parse().map_err(|_| "state: gen key")?, n: n.parse().map_err(|_| "state: gen n")? };
    let np: usize = field("pop")?.parse().map_err(|_| "state: pop")?;
    let mut pop = vec![];
    for _ in 0..np {
        let l = lines.next().ok_or("state: population cut short")?;
        let v: Result<Vec<f64>, _> = l.split_whitespace().map(|x| x.parse::<f64>()).collect();
        pop.push(v.map_err(|_| "state: a bad number")?);
    }
    Ok(State { mind, seed, done, gen, pop })
}

fn write(path: &str, text: &str) -> Result<(), String> {
    std::fs::write(path, text.as_bytes()).map_err(|e| format!("write {}: {}", path, e))
}

const HISTORY_HEAD: &str = "# generation, best score, mean score, sigma, seeds (T1a T1a T3a T3a T4b T4b T6a T6a T7a T7a T10a T10a), seconds";

/// Breed. Returns the history lines written by this call.
pub fn evolve(a: &EvoArgs) -> Result<(), String> {
    let n_set = breed::settings_len(&a.mind).ok_or(format!("{} has no settings to breed", a.mind))?;
    std::fs::create_dir_all(&a.out).map_err(|e| format!("out dir {}: {}", a.out, e))?;
    let state_path = format!("{}/state.txt", a.out);
    let hist_path = format!("{}/history.txt", a.out);
    let mut st = if a.resume {
        let t = std::fs::read_to_string(&state_path).map_err(|e| format!("--resume: {}: {}", state_path, e))?;
        let st = state_from(&t)?;
        if st.mind != a.mind || st.seed != a.seed {
            return Err(format!("--resume: the state is of mind {} seed {}, not {} seed {}", st.mind, st.seed, a.mind, a.seed));
        }
        // the history keeps exactly the generations the state has done (a line written after the last state is
        // dropped; that generation is run again and gives the same line)
        let h = std::fs::read_to_string(&hist_path).unwrap_or_default();
        let mut keep = String::new();
        for l in h.lines() {
            let g = l.split_whitespace().next().and_then(|x| x.parse::<usize>().ok());
            if l.starts_with('#') || g.map_or(false, |g| g <= st.done) {
                keep.push_str(l);
                keep.push('\n');
            }
        }
        write(&hist_path, &keep)?;
        st
    } else {
        if std::path::Path::new(&hist_path).exists() || std::path::Path::new(&state_path).exists() {
            return Err(format!("{} already holds a run; use --resume or another folder", a.out));
        }
        let mut gen = Gen::new(a.seed);
        let mut pop = Vec::with_capacity(POP);
        if a.from_default || a.from_genome.is_some() {
            // animal 1 is the default (or the file's settings); each other animal is it changed with the generation 1
            // sigma. RULE UNWRITTEN (literal reading): sigma 0.3 (generation 1's), draws in animal order, number order.
            let d = match a.from_genome.as_ref() {
                Some(path) => {
                    let t = std::fs::read_to_string(path).map_err(|e| format!("--from-genome {}: {}", path, e))?;
                    let d = breed::from_text(&t).map_err(|e| format!("--from-genome {}: {}", path, e))?;
                    if d.len() != n_set {
                        return Err(format!("--from-genome {}: {} numbers, {} has {} settings", path, d.len(), a.mind, n_set));
                    }
                    d
                }
                None => breed::default_settings(&a.mind).ok_or(format!("{} has no default settings", a.mind))?,
            };
            pop.push(d.clone());
            for _ in 1..POP {
                pop.push(d.iter().map(|&x| proportional(&mut gen, x, SIGMA0)).collect());
            }
        } else {
            for _ in 0..POP {
                let v: Vec<f64> = (0..n_set).map(|_| gen.even(-FIRST_SPAN, FIRST_SPAN)).collect();
                pop.push(v);
            }
        }
        if a.v4 {
            write(&hist_path, "# generation, best score, mean score, sigma, seeds (pen world 1, pen world 2), starts (of the two worlds, a b or c), seconds\n")?;
        } else if a.v3 {
            write(&hist_path, "# generation, best score, mean score, sigma, seeds (T1a T1a T3a T3a T4b T4b T6a T6a T7a T7a T10a T10a, after-change after-change, pen), old (best animal's mean on the six v1 lives), new (on the life after the change), pen (its pen score), seconds\n")?;
        } else if a.v2 {
            write(&hist_path, "# generation, best score, mean score, sigma, seeds (T1a T1a T3a T3a T4b T4b T6a T6a T7a T7a T10a T10a, after-change after-change), old (best animal's mean on the six v1 lives), new (on the life after the change), seconds\n")?;
        } else {
            write(&hist_path, &format!("{}\n", HISTORY_HEAD))?;
        }
        State { mind: a.mind.clone(), seed: a.seed, done: 0, gen, pop }
    };
    while st.done < a.gens {
        let g = st.done + 1;
        let t0 = Instant::now();
        if a.v4 {
            let pens = draw_pens(&mut st.gen, g);
            let jobs: Vec<(usize, usize)> = (0..POP).flat_map(|i| (0..V4_PENS).map(move |l| (i, l))).collect();
            let pop = &st.pop;
            let mind = a.mind.as_str();
            let scores = spread(&jobs, a.threads, &|&(i, l): &(usize, usize)| as_genome(mind, &pop[i], |mk| score_pen_v4(pens[l].0, pens[l].1, mk)));
            let mut means = vec![0.0; POP];
            for i in 0..POP {
                let mut s = 0.0;
                for l in 0..V4_PENS {
                    s += scores[i * V4_PENS + l];
                }
                means[i] = s / V4_PENS as f64;
            }
            let mut order: Vec<usize> = (0..POP).collect();
            order.sort_by(|&x, &y| means[y].partial_cmp(&means[x]).unwrap().then(x.cmp(&y)));
            let best = means[order[0]];
            let mean = means.iter().sum::<f64>() / POP as f64;
            let sigma = sigma_of(g);
            write(&format!("{}/gen-{:03}.txt", a.out, g), &breed::to_text(&st.pop[order[0]]))?;
            let kept: Vec<Vec<f64>> = order[..KEEP].iter().map(|&i| st.pop[i].clone()).collect();
            let kept_scores: Vec<f64> = order[..KEEP].iter().map(|&i| means[i]).collect();
            let mut next = kept.clone();
            for c in 0..(POP - KEEP) {
                let parent = &kept[c % KEEP];
                let mut child = Vec::with_capacity(n_set);
                for &x in parent.iter() {
                    let u = st.gen.even(-1.0, 1.0) + st.gen.even(-1.0, 1.0) + st.gen.even(-1.0, 1.0) + st.gen.even(-1.0, 1.0);
                    if a.from_default || a.from_genome.is_some() {
                        child.push(x + sigma * x.abs() * u / 2.0);
                    } else {
                        child.push(x + sigma * u / 2.0);
                    }
                }
                next.push(child);
            }
            st.pop = next;
            st.done = g;
            let secs = t0.elapsed().as_secs_f64();
            let abc = ["a", "b", "c"];
            let line = format!("{} {:.6} {:.6} {:.6} {},{} starts {},{} {:.1}", g, best, mean, sigma, pens[0].0, pens[1].0, abc[pens[0].1], abc[pens[1].1], secs);
            let mut h = std::fs::read_to_string(&hist_path).unwrap_or_default();
            h.push_str(&line);
            h.push('\n');
            write(&hist_path, &h)?;
            let tmp = format!("{}/state.tmp", a.out);
            write(&tmp, &state_text(&st))?;
            std::fs::rename(&tmp, &state_path).map_err(|e| format!("state: {}", e))?;
            if !a.quiet {
                println!("{}", line);
            }
            if g == a.gens {
                // the six best of the last generation, each scored again on worlds 11..20, all three starts (30 lives)
                let tf = Instant::now();
                let fjobs: Vec<(usize, u64, usize)> = (0..V4_FINALISTS).flat_map(|f| (V4_FINAL_SEEDS.0..=V4_FINAL_SEEDS.1).flat_map(move |s| (0..3).map(move |v| (f, s, v)))).collect();
                let kept_ref = &kept;
                let fs = spread(&fjobs, a.threads, &|&(f, s, v): &(usize, u64, usize)| as_genome(mind, &kept_ref[f], |mk| score_pen_v4(s, v, mk)));
                let per = fjobs.len() / V4_FINALISTS;
                let mut text = String::new();
                let mut best_f = 0usize;
                let mut best_m = f64::NEG_INFINITY;
                for f in 0..V4_FINALISTS {
                    let xs = &fs[f * per..(f + 1) * per];
                    let m = xs.iter().sum::<f64>() / per as f64;
                    let lo = xs.iter().cloned().fold(f64::INFINITY, f64::min);
                    let hi = xs.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
                    text.push_str(&format!("rank {} last-generation {:.6} re-score mean {:.6} lowest {:.6} highest {:.6}\n", f + 1, kept_scores[f], m, lo, hi));
                    // the highest re-score; equal ones to the better rank
                    if m > best_m {
                        best_m = m;
                        best_f = f;
                    }
                }
                write(&format!("{}/finalists.txt", a.out), &text)?;
                write(&format!("{}/best.txt", a.out), &breed::to_text(&kept[best_f]))?;
                if !a.quiet {
                    println!("finalists: {} lives, best rank {} re-score {:.6}, {:.1} s", fjobs.len(), best_f + 1, best_m, tf.elapsed().as_secs_f64());
                }
            }
            continue;
        }
        let lives = draw_lives(&mut st.gen, a.v2, a.v3);
        let nl = lives.len();
        // every animal lives every life; jobs are (animal, life)
        let jobs: Vec<(usize, usize)> = (0..POP).flat_map(|i| (0..nl).map(move |l| (i, l))).collect();
        let pop = &st.pop;
        let mind = a.mind.as_str();
        let lives_ref = &lives;
        let pen_days = a.pen_days;
        let scores = spread(&jobs, a.threads, &|&(i, l): &(usize, usize)| {
            let (sit, v, seed, kind) = lives_ref[l];
            // the table mind is not a boundary mind: its settings go to the worlds this thread makes, and it is made as None
            let table = mind == crate::boundary::TABLE;
            // the net mind likewise (its 36 settings go to this thread's worlds), and the creatures this thread makes
            // get a network
            let net = mind == crate::net::NAME;
            if table {
                crate::mind::set_thread_genome(Some(&pop[i]));
            }
            if net {
                crate::net::set_thread_genome(Some(&pop[i]));
            }
            let mk = || if table || net { None } else { Some(breed::make_with(mind, Some(&pop[i])).expect("a breedable mind").0) };
            let r = crate::net::with_net(net, || match kind {
                1 => score_after(seed, &mk),
                2 => score_pen(seed, pen_days, &mk),
                _ => score_life(sit, v, seed, &mk),
            });
            if table {
                crate::mind::set_thread_genome(None);
            }
            if net {
                crate::net::set_thread_genome(None);
            }
            r
        });
        // each animal's mean over its lives, summed in life order; the pen life (v3) counts as 12 lives (weight 12), the
        // others 1 (a weight of 1.0 leaves the v1 and v2 sums bit-identical)
        let weight = |l: usize| if lives[l].3 == 2 { PEN_WEIGHT } else { 1.0 };
        let wsum: f64 = (0..nl).map(weight).sum();
        let mut means = vec![0.0; POP];
        for i in 0..POP {
            let mut s = 0.0;
            for l in 0..nl {
                s += scores[i * nl + l] * weight(l);
            }
            means[i] = s / wsum;
        }
        // rank: best mean first; equal means to the lower place in the population
        let mut order: Vec<usize> = (0..POP).collect();
        order.sort_by(|&x, &y| means[y].partial_cmp(&means[x]).unwrap().then(x.cmp(&y)));
        let best = means[order[0]];
        let mean = means.iter().sum::<f64>() / POP as f64;
        // RULE UNWRITTEN (literal reading): the sigma of generation g, 0.3 x 0.98^(g - 1) held at 0.03, is the one its
        // children (generation g + 1's new animals) are made with, and the one its history line shows
        let sigma = sigma_of(g);
        write(&format!("{}/gen-{:03}.txt", a.out, g), &breed::to_text(&st.pop[order[0]]))?;
        // the next population: the 6 kept, best first, then 18 children, child c from kept parent c mod 6
        let kept: Vec<Vec<f64>> = order[..KEEP].iter().map(|&i| st.pop[i].clone()).collect();
        let mut next = kept.clone();
        for c in 0..(POP - KEEP) {
            let parent = &kept[c % KEEP];
            let mut child = Vec::with_capacity(n_set);
            for &x in parent.iter() {
                let u = st.gen.even(-1.0, 1.0) + st.gen.even(-1.0, 1.0) + st.gen.even(-1.0, 1.0) + st.gen.even(-1.0, 1.0);
                if a.from_default || a.from_genome.is_some() {
                    // draws as in the plain rule (four per number), but the step is proportional to |x|
                    child.push(x + sigma * x.abs() * u / 2.0);
                } else {
                    child.push(x + sigma * u / 2.0);
                }
            }
            next.push(child);
        }
        st.pop = next;
        st.done = g;
        let secs = t0.elapsed().as_secs_f64();
        let seeds: Vec<String> = lives.iter().map(|l| l.2.to_string()).collect();
        let line = if a.v3 {
            // v3: as v2 (the new life is the two lives after the change) and the best animal's pen score
            let b = order[0];
            let old = (0..LIVES).map(|l| scores[b * nl + l]).sum::<f64>() / LIVES as f64;
            let new = (LIVES..LIVES + SEEDS_PER_SIT).map(|l| scores[b * nl + l]).sum::<f64>() / SEEDS_PER_SIT as f64;
            let pen = scores[b * nl + nl - 1];
            format!("{} {:.6} {:.6} {:.6} {} old {:.6} new {:.6} pen {:.6} {:.1}", g, best, mean, sigma, seeds.join(","), old, new, pen, secs)
        } else if a.v2 {
            // v2 only: the generation's best animal's mean on the six v1 lives alone and on the new life alone
            // (columns "old" and "new", before the seconds)
            let b = order[0];
            let old = (0..LIVES).map(|l| scores[b * nl + l]).sum::<f64>() / LIVES as f64;
            let new = (LIVES..nl).map(|l| scores[b * nl + l]).sum::<f64>() / (nl - LIVES) as f64;
            format!("{} {:.6} {:.6} {:.6} {} old {:.6} new {:.6} {:.1}", g, best, mean, sigma, seeds.join(","), old, new, secs)
        } else {
            format!("{} {:.6} {:.6} {:.6} {} {:.1}", g, best, mean, sigma, seeds.join(","), secs)
        };
        // the history line first, then the state (written whole, then put in place): a stop between the two leaves a
        // line the state has not done, which --resume drops and makes again
        let mut h = std::fs::read_to_string(&hist_path).unwrap_or_default();
        h.push_str(&line);
        h.push('\n');
        write(&hist_path, &h)?;
        let tmp = format!("{}/state.tmp", a.out);
        write(&tmp, &state_text(&st))?;
        std::fs::rename(&tmp, &state_path).map_err(|e| format!("state: {}", e))?;
        if !a.quiet {
            println!("{}", line);
        }
    }
    Ok(())
}

/// The scores of named minds (`still`, `c3`, a breedable mind with no settings given...) over the training lives of
/// one generation of a run, read from its history: (mind, mean score, the 12 scores).
pub fn yardstick(dir: &str, g: usize, minds: &[String], threads: usize) -> Result<Vec<(String, f64, Vec<f64>)>, String> {
    let h = std::fs::read_to_string(format!("{}/history.txt", dir)).map_err(|e| format!("{}/history.txt: {}", dir, e))?;
    let line = h.lines().find(|l| l.split_whitespace().next() == Some(&g.to_string())).ok_or(format!("no generation {} in the history", g))?;
    let seeds: Vec<u64> = line.split_whitespace().nth(4).ok_or("history line")?.split(',').map(|x| x.parse().unwrap()).collect();
    if seeds.len() != LIVES {
        return Err("history line: not 12 seeds".into());
    }
    let lives: Vec<(Sit, usize, u64)> = (0..LIVES).map(|l| (TRAIN[l / SEEDS_PER_SIT].0, TRAIN[l / SEEDS_PER_SIT].1, seeds[l])).collect();
    let mut out = vec![];
    for m in minds.iter() {
        if !crate::boundary::known(m) {
            return Err(format!("unknown mind {}", m));
        }
        let name = m.as_str();
        let scores = spread(&lives, threads, &|&(sit, v, seed): &(Sit, usize, u64)| {
            let mk = || if crate::boundary::in_world(name) { None } else { crate::boundary::make(name) };
            crate::net::with_net(name == crate::net::NAME, || score_life(sit, v, seed, &mk))
        });
        let mean = scores.iter().sum::<f64>() / LIVES as f64;
        out.push((m.clone(), mean, scores));
    }
    Ok(out)
}

/// `evolve-check`: the same seed twice gives the same history for 2 generations; a run resumed after generation 1
/// gives the same generation 2; the life score of an animal dead from minute 0 is 0 and matches a hand sum on a tiny
/// made-up log; settings text gives back the same bits. Uses `dir` for its runs and removes it at the end.
pub fn selfcheck(dir: &str, threads: usize) -> (String, bool) {
    let mut out = String::from("evolve checks (docs/CANDIDATES.md section 23.2)\n");
    let mut all = true;
    let mut line = |out: &mut String, ok: bool, text: String| {
        all &= ok;
        out.push_str(&format!("{}: {}\n", if ok { "pass" } else { "FAIL" }, text));
    };
    // life score
    let dead0 = life_score(&[], 5000);
    line(&mut out, dead0 == 0.0, format!("an animal dead from minute 0 scores {} (0 expected)", dead0));
    let tiny = [[0.1, 0.2, 0.0], [0.3, 0.1, 0.5], [0.0, 0.0, 0.0], [0.7, 0.2, 0.4]];
    // by hand: the largest each minute 0.2, 0.5, 0, 0.7 = 1.4; one dead minute of a span of 5: 1; 1 - 2.4 / 5 = 0.52
    let got = life_score(&tiny, 5);
    line(&mut out, (got - 0.52).abs() < 1e-12, format!("tiny log (4 minutes lived of 5): {} (0.52 by hand)", got));
    let whole = life_score(&[[0.0; 3]; 10], 10);
    line(&mut out, whole == 1.0, format!("all needs 0 for the whole span scores {} (1 expected)", whole));
    // settings text round trip
    let mut g = Gen::new(99);
    let v: Vec<f64> = (0..1000).map(|i| g.even(-3.0, 3.0) * if i % 7 == 0 { 1e-9 } else { 1.0 }).chain([0.1, -0.0, 1e300, 5e-324, 1.0 / 3.0]).collect();
    let back = breed::from_text(&breed::to_text(&v)).unwrap_or_default();
    let same_bits = back.len() == v.len() && back.iter().zip(v.iter()).all(|(a, b)| a.to_bits() == b.to_bits());
    line(&mut out, same_bits, format!("settings text gives back the same bits for {} numbers", v.len()));
    // the table mind's genome: its default through text and back is held to its ranges unchanged, and equals the default tune
    {
        let def = breed::default_settings("table").unwrap_or_default();
        let back = breed::from_text(&breed::to_text(&def)).unwrap_or_default();
        let t = crate::mind::Tune::from_slice(&back);
        let ok = def.len() == crate::mind::N_TUNE && breed::settings_len("table") == Some(def.len()) && t == crate::mind::Tune::default_for(&Settings::default());
        line(&mut out, ok, format!("table genome: {} settings, the default through text and back is the default tune: {}", def.len(), ok));
    }
    // the net mind's genome (docs/CANDIDATES.md section 37): 36 settings, the table's 33 then the three of its own; the
    // default through text and back gives the same bits, the default tune and the default extras
    {
        let def = breed::default_settings("net").unwrap_or_default();
        let back = breed::from_text(&breed::to_text(&def)).unwrap_or_default();
        let n = crate::mind::N_TUNE;
        let ok = def.len() == n + crate::net::N_EXTRA
            && breed::settings_len("net") == Some(def.len())
            && back.len() == def.len()
            && back.iter().zip(def.iter()).all(|(a, b)| a.to_bits() == b.to_bits())
            && crate::mind::Tune::from_slice(&back[..n]) == crate::mind::Tune::default_for(&Settings::default())
            && crate::net::extra_from_slice(&back[n..]) == crate::net::EXTRA_DEFAULT
            && def[n..] == crate::net::EXTRA_DEFAULT[..];
        line(&mut out, ok, format!("net genome: {} settings, the default through text and back is the default tune and extras {:?}: {}", def.len(), crate::net::EXTRA_DEFAULT, ok));
    }
    // runs: generator seed 4242 (a generator seed, not a world seed; world seeds are drawn from 11..60)
    // set v4 (docs/LOG.md E8): the score of a pen year by hand
    {
        use crate::judge::{v4_score, PenYear};
        let full = (YEAR_MIN, 22_519.0);
        let mk_py = |lived: i64, fat0: f64, fat_end: f64, alive: bool| PenYear {
            alive_at: [0; 3],
            lived: vec![lived; 12],
            fat0: vec![fat0; 12],
            fat_end: vec![fat_end; 12],
            alive_end: vec![alive; 12],
            causes: vec![if alive { None } else { Some(("hunger", "-")) }; 12],
        };
        let all_kept = v4_score(&mk_py(full.0, full.1, full.1, true));
        let fatter = v4_score(&mk_py(full.0, full.1, 2.0 * full.1, true));
        // (an animal that dies in minute 0 lived 0 whole minutes: judge.rs)
        let dead0 = v4_score(&mk_py(0, full.1, full.1, false));
        // half the year lived, half the fat kept, all alive: 0.7 x 0.5 + 0.3 x 0.5 = 0.5
        let half = v4_score(&mk_py(full.0 / 2, full.1, full.1 / 2.0, true));
        line(&mut out, all_kept == 1.0 && fatter == 1.0, format!("v4 score of a pen year where nobody dies and fat is kept: {} (fatter than at the start: {}) (1 expected)", all_kept, fatter));
        line(&mut out, dead0 == 0.0, format!("v4 score of a pen year where all die at minute 0: {} (0 expected)", dead0));
        line(&mut out, (half - 0.5).abs() < 1e-12, format!("v4 score with half the minutes lived and half the fat kept: {} (0.5 by hand)", half));
        // judge: the same text for 1 and for 4 threads (seeds 61..62, table)
        let tj = Instant::now();
        let j1 = crate::judge::judge_text("table", "none", 61, 62, 1, None);
        let j4 = crate::judge::judge_text("table", "none", 61, 62, 4, None);
        let same = matches!((&j1, &j4), (Ok(a), Ok(b)) if a == b);
        line(&mut out, same, format!("judge, table, seeds 61..62: the same text for 1 and 4 threads: {} ({:.1} s)", same, tj.elapsed().as_secs_f64()));
    }
    let mk = |sub: &str, gens: usize, resume: bool| EvoArgs { mind: "n1".into(), seed: 4242, gens, out: format!("{}/{}", dir, sub), threads, resume, from_default: false, from_genome: None, v2: false, v3: false, v4: false, pen_days: PEN_DAYS, quiet: true };
    let mkd = |sub: &str, gens: usize, resume: bool| EvoArgs { mind: "c3c".into(), seed: 4242, gens, out: format!("{}/{}", dir, sub), threads, resume, from_default: true, from_genome: None, v2: false, v3: false, v4: false, pen_days: PEN_DAYS, quiet: true };
    let _ = std::fs::remove_dir_all(dir);
    let t0 = Instant::now();
    let r = evolve(&mk("a", 2, false)).and_then(|_| evolve(&mk("b", 2, false))).and_then(|_| evolve(&mk("c", 1, false))).and_then(|_| evolve(&mk("c", 2, true)));
    if let Err(e) = r {
        line(&mut out, false, format!("runs: {}", e));
        return (out, false);
    }
    let hist = |sub: &str| -> Vec<String> {
        // every column but the seconds
        std::fs::read_to_string(format!("{}/{}/history.txt", dir, sub))
            .unwrap_or_default()
            .lines()
            .map(|l| {
                let mut f: Vec<&str> = l.split_whitespace().collect();
                if !l.starts_with('#') {
                    f.pop();
                }
                f.join(" ")
            })
            .collect()
    };
    let file = |sub: &str, name: &str| std::fs::read(format!("{}/{}/{}", dir, sub, name)).unwrap_or_default();
    let (ha, hb, hc) = (hist("a"), hist("b"), hist("c"));
    let files_ab = ["gen-001.txt", "gen-002.txt", "state.txt"].iter().all(|n| !file("a", n).is_empty() && file("a", n) == file("b", n));
    line(&mut out, ha.len() == 3 && ha == hb && files_ab, format!("same seed twice, 2 generations: histories equal {} (lines {:?}), best settings and state equal {}", ha == hb, ha, files_ab));
    let files_ac = ["gen-001.txt", "gen-002.txt", "state.txt"].iter().all(|n| file("a", n) == file("c", n));
    line(&mut out, ha == hc && files_ac, format!("resumed after generation 1: history equal {}, best settings and state equal {}", ha == hc, files_ac));
    // --from-default (section 27): c3c, same seed twice, and resumed after generation 1
    let rd = evolve(&mkd("da", 2, false)).and_then(|_| evolve(&mkd("db", 2, false))).and_then(|_| evolve(&mkd("dc", 1, false))).and_then(|_| evolve(&mkd("dc", 2, true)));
    match rd {
        Err(e) => line(&mut out, false, format!("--from-default runs: {}", e)),
        Ok(()) => {
            let (da, db, dc) = (hist("da"), hist("db"), hist("dc"));
            let fl = ["gen-001.txt", "gen-002.txt", "state.txt"];
            let same_ab = fl.iter().all(|n| !file("da", n).is_empty() && file("da", n) == file("db", n));
            let same_ac = fl.iter().all(|n| file("da", n) == file("dc", n));
            line(&mut out, da.len() == 3 && da == db && same_ab, format!("--from-default, c3c, same seed twice: histories equal {}, files equal {}", da == db, same_ab));
            line(&mut out, da == dc && same_ac, format!("--from-default, c3c, resumed after generation 1: history equal {}, files equal {}", da == dc, same_ac));
            let st = state_from(&String::from_utf8_lossy(&file("da", "state.txt"))).ok();
            let def = breed::default_settings("c3c").unwrap_or_default();
            let first = std::fs::read_to_string(format!("{}/da/gen-001.txt", dir)).ok().and_then(|t| breed::from_text(&t).ok()).unwrap_or_default();
            // animal 1 of generation 1 is the default: the generation-1 best, if it is animal 1, equals it; the population
            // after generation 1 has the kept six first, so check instead that the state's numbers are finite and as many as the settings
            line(&mut out, st.map_or(false, |s| s.pop.len() == POP && s.pop.iter().all(|p| p.len() == def.len() && p.iter().all(|x| x.is_finite()))) && first.len() == def.len(), "--from-default state has 24 animals of the right length".to_string());
            // --from-genome (section 28.1): c3c's default written to a file gives the same 2 generations as --from-default
            let gpath = format!("{}/c3c-default.txt", dir);
            let rg = write(&gpath, &breed::to_text(&def)).and_then(|_| evolve(&EvoArgs { from_default: false, from_genome: Some(gpath.clone()), ..mkd("ga", 2, false) }));
            match rg {
                Err(e) => line(&mut out, false, format!("--from-genome run: {}", e)),
                Ok(()) => {
                    let ga = hist("ga");
                    let same = fl.iter().all(|n| !file("ga", n).is_empty() && file("ga", n) == file("da", n));
                    line(&mut out, ga.len() == 3 && ga == da && same, format!("--from-genome with c3c's default in a file equals --from-default: history {}, files {}", ga == da, same));
                }
            }
        }
    }
    // set v2 (section 31): the window score by hand, and v2 same seed twice and resumed give the same history
    let wtiny = [[0.1, 0.2, 0.0], [0.3, 0.1, 0.5], [0.0, 0.0, 0.0], [0.7, 0.2, 0.4]];
    // from minute 1, span 4: minutes 1, 2, 3 lived (0.5 + 0 + 0.7 = 1.2), one dead minute 1: 1 - 2.2 / 4 = 0.45
    let wgot = window_score(&wtiny, 1, 4);
    line(&mut out, (wgot - 0.45).abs() < 1e-12, format!("window score of a tiny log: {} (0.45 by hand)", wgot));
    let mk2 = |sub: &str, gens: usize, resume: bool| EvoArgs { v2: true, ..mkd(sub, gens, resume) };
    let r2 = evolve(&mk2("va", 2, false)).and_then(|_| evolve(&mk2("vb", 2, false))).and_then(|_| evolve(&mk2("vc", 1, false))).and_then(|_| evolve(&mk2("vc", 2, true)));
    match r2 {
        Err(e) => line(&mut out, false, format!("--lives v2 runs: {}", e)),
        Ok(()) => {
            let (va, vb, vc) = (hist("va"), hist("vb"), hist("vc"));
            let fl = ["gen-001.txt", "gen-002.txt", "state.txt"];
            let same_ab = fl.iter().all(|n| !file("va", n).is_empty() && file("va", n) == file("vb", n));
            let same_ac = fl.iter().all(|n| file("va", n) == file("vc", n));
            line(&mut out, va.len() == 3 && va == vb && same_ab, format!("--lives v2, same seed twice: histories equal {}, files equal {}", va == vb, same_ab));
            line(&mut out, va == vc && same_ac, format!("--lives v2, resumed after generation 1: history equal {}, files equal {}", va == vc, same_ac));
        }
    }
    // set v3 (section 34.1): c3d, the pen life shortened to 1 day for speed in this check; same seed twice and resumed
    // after generation 1 give the same history and files
    let mk3 = |sub: &str, gens: usize, resume: bool| EvoArgs { mind: "c3d".into(), v2: true, v3: true, pen_days: 1, ..mkd(sub, gens, resume) };
    let r3 = evolve(&mk3("wa", 2, false)).and_then(|_| evolve(&mk3("wb", 2, false))).and_then(|_| evolve(&mk3("wc", 1, false))).and_then(|_| evolve(&mk3("wc", 2, true)));
    match r3 {
        Err(e) => line(&mut out, false, format!("--lives v3 runs: {}", e)),
        Ok(()) => {
            let (wa, wb, wc) = (hist("wa"), hist("wb"), hist("wc"));
            let fl = ["gen-001.txt", "gen-002.txt", "state.txt"];
            let same_ab = fl.iter().all(|n| !file("wa", n).is_empty() && file("wa", n) == file("wb", n));
            let same_ac = fl.iter().all(|n| file("wa", n) == file("wc", n));
            line(&mut out, wa.len() == 3 && wa == wb && same_ab, format!("--lives v3 (c3d, pen life of 1 day), same seed twice: histories equal {}, files equal {}", wa == wb, same_ab));
            line(&mut out, wa == wc && same_ac, format!("--lives v3, resumed after generation 1: history equal {}, files equal {}", wa == wc, same_ac));
            // 15 lives, the last a pen life of a seed in 11..60
            let mut gg = Gen::new(7);
            let ls = draw_lives(&mut gg, true, true);
            line(&mut out, ls.len() == 15 && ls[14].3 == 2 && (SEED_LO..=SEED_HI).contains(&ls[14].2) && draw_lives(&mut Gen::new(7), true, false) == ls[..14].to_vec(), "v3 draws: 15 lives, the pen seed last in 11..60, the first 14 draws equal v2's".to_string());
        }
    }
    out.push_str(&format!("(runs took {:.1} s)\n", t0.elapsed().as_secs_f64()));
    if all {
        let _ = std::fs::remove_dir_all(dir);
    }
    (out, all)
}
