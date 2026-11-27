//! Copying the teacher (docs/CANDIDATES.md section 28.1, `imitate`): C3c lives the training situations, T5 and T11a,
//! and at every decision N2's rows for all its options are built (by `N2::options`, the code N2 uses in life) and the
//! option the teacher did is noted. N2's weights are then fitted so that the teacher's option outscores every other by
//! a margin of 1. The fitting is outside the life; the mind in the life stays + - x /.
//!
//! The recording: a mind that holds the teacher and a shadow N2. At each decision the shadow's kit learns and lists
//! the options exactly as in N2's own life, the teacher decides (its choice is what the body does), and the shadow's
//! kit is then told what was done (so its memory follows the life the teacher lives). A decision where the teacher did
//! something N2 cannot name is skipped and counted by kind.

use crate::boundary::*;
use crate::breed;
use crate::c3c::C3c;
use crate::kit::*;
use crate::mind::act;
use crate::n2::{best_of, Cand, N2, HID, KIND_NAMES, K_BLOCK, K_PLACE, N_W, ROW, SHARED_GIVEN};
use crate::rng::Draw;
use crate::situations::{run_with, setups, Sit};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

/// The lives the teacher lives (situation, variant, name): the six training lives, T5 and T11a. The main animal only
/// (T10a: the experienced animal; T7a: the pond that stays).
pub const LIVES: [(Sit, usize, &str); 8] =
    [(Sit::T1, 0, "T1a"), (Sit::T3, 0, "T3a"), (Sit::T4, 1, "T4b"), (Sit::T6, 0, "T6a"), (Sit::T7, 0, "T7a"), (Sit::T10, 0, "T10a"), (Sit::T5, 0, "T5"), (Sit::T11, 0, "T11a")];
/// World seeds of the recording that is fitted, and of the recording that is judged (both included).
pub const FIT_SEEDS: (u64, u64) = (11, 50);
pub const JUDGE_SEEDS: (u64, u64) = (51, 60);
/// At most this many decisions are fitted, taken evenly from all recorded.
pub const MAX_DECISIONS: u64 = 300_000;
/// Start weights are drawn evenly from -START..START.
pub const START: f64 = 0.1;
pub const MARGIN: f64 = 1.0;
pub const STEP: f64 = 0.01;
pub const PASSES: usize = 20;
/// The purpose number of the fitting generator (a hash only).
const FIT_PURPOSE: u64 = 0x1A17_A7E0;

/// Numbers of a row that are the same for every option at a decision: the needs (0..7) and the 14 shared (23..37).
const SH: usize = NN + 14;
/// Numbers of a row that belong to one option: places 7..23.
const OWN: usize = SHARED_GIVEN - NN;

/// One decision kept for fitting: the shared numbers once, each option's own numbers, and which option the teacher did.
/// RULE UNWRITTEN (our choice of layout; fitting may use any arithmetic): the rows are kept as f32 to hold memory down.
pub struct Packed {
    shared: [f32; SH],
    own: Vec<[f32; OWN]>,
    chosen: u16,
}

fn pack(cands: &[Cand], chosen: usize) -> Packed {
    let r0 = &cands[0].row;
    let mut shared = [0.0f32; SH];
    for i in 0..NN {
        shared[i] = r0[i] as f32;
    }
    for i in 0..14 {
        shared[NN + i] = r0[SHARED_GIVEN + i] as f32;
    }
    let own = cands
        .iter()
        .map(|c| {
            let mut o = [0.0f32; OWN];
            for i in 0..OWN {
                o[i] = c.row[NN + i] as f32;
            }
            o
        })
        .collect();
    Packed { shared, own, chosen: chosen as u16 }
}

fn unpack(p: &Packed, k: usize, row: &mut [f64; ROW]) {
    for i in 0..NN {
        row[i] = p.shared[i] as f64;
    }
    for i in 0..OWN {
        row[NN + i] = p.own[k][i] as f64;
    }
    for i in 0..14 {
        row[SHARED_GIVEN + i] = p.shared[NN + i] as f64;
    }
}

/// What the recording of one life does with each decision N2 can name.
pub enum Mode {
    /// only count them
    Count,
    /// keep those whose index (in the life's order of decisions N2 can name) is listed (ascending); the next to look for
    Keep(Vec<u64>, usize),
    /// judge N2 with these weights against the teacher
    Judge(Arc<Vec<f64>>),
}

/// What the recording of one life gathers.
pub struct Sink {
    mode: Mode,
    /// decisions N2 can name, so far
    pub usable: u64,
    /// decisions skipped, by what the teacher did
    pub skipped: BTreeMap<String, u64>,
    pub kept: Vec<Packed>,
    /// per kind of what the teacher did: (decisions, at which N2's highest score is the teacher's option)
    pub judged: [(u64, u64); 5],
    /// per kind of what the teacher did, decisions N2 can name
    pub kinds: [u64; 5],
}

impl Sink {
    fn new(mode: Mode) -> Sink {
        Sink { mode, usable: 0, skipped: BTreeMap::new(), kept: vec![], judged: [(0, 0); 5], kinds: [0; 5] }
    }
    fn record(&mut self, label: Result<usize, String>, cands: &[Cand]) {
        let ci = match label {
            Err(k) => {
                *self.skipped.entry(k).or_default() += 1;
                return;
            }
            Ok(ci) => ci,
        };
        let idx = self.usable;
        self.usable += 1;
        let kind = cands[ci].kind;
        self.kinds[kind] += 1;
        match &mut self.mode {
            Mode::Count => {}
            Mode::Keep(list, next) => {
                if *next < list.len() && list[*next] == idx {
                    self.kept.push(pack(cands, ci));
                    *next += 1;
                }
            }
            Mode::Judge(w) => {
                let mut m = Meter::default();
                let best = best_of(w, cands, &mut m).map(|b| b.0);
                self.judged[kind].0 += 1;
                if best == Some(ci) {
                    self.judged[kind].1 += 1;
                }
            }
        }
    }
}

/// The name of what the teacher did, for a body option N2 cannot name.
fn skip_name(o: &KOpt) -> String {
    if o.act == act::TAKEIN && !o.in_reach {
        "take in, out of reach".into()
    } else if o.act == act::APPROACH && o.in_reach {
        "approach, in reach".into()
    } else if (o.act == act::TAKEIN || o.act == act::APPROACH) && o.sign.is_none() {
        format!("{}, no thing", act::name(o.act))
    } else {
        act::name(o.act).into()
    }
}

/// The recording mind: the teacher decides; a shadow N2 builds its rows and follows what the teacher did.
struct Recorder {
    teacher: C3c,
    shadow: N2,
    sink: Arc<Mutex<Sink>>,
}

impl Mind for Recorder {
    fn name(&self) -> &'static str {
        "c3c"
    }

    fn decide(&mut self, s: &Senses, last: Option<&Outcome>, d: &Draws, meter: &mut Meter) -> Choice {
        // the shadow's half of a decision, exactly as in N2's life (its own meter: the cost is the teacher's)
        let mut m2 = Meter::default();
        let (opts, cands) = self.shadow.options(s, last, &mut m2);
        let ch = self.teacher.decide(s, last, d, meter);
        let (hx, hy) = (s.inner[I_X], s.inner[I_Y]);
        // what the teacher did, among N2's options (Ok: the candidate) or not (Err: what it was); and the kit option
        // the shadow's kit is told was done
        let (label, done, look): (Result<usize, String>, KOpt, Option<(i32, i32)>) = match ch.which {
            Which::Option(i) => {
                // the kit lists the body's options first, in the body's order
                let o = opts[i].clone();
                debug_assert!(o.which == Which::Option(i));
                let label = cands.iter().position(|c| c.oi == i).ok_or_else(|| skip_name(&o));
                (label, o, None)
            }
            Which::GoTo(dx, dy) if ch.cause.kind == K_NEWNESS => {
                // C3c names a go-and-look by the kind of its cause (newness); matched to N2's looks by the same aim
                match cands.iter().position(|c| c.kind == K_BLOCK && opts[c.oi].which == ch.which) {
                    Some(ci) => (Ok(ci), opts[cands[ci].oi].clone(), cands[ci].look),
                    None => {
                        let b = block_at(hx + dx, hy + dy);
                        let l = Look { block: b, which: ch.which, cells: 0.0, newness: self.shadow.kit.look_newness(b) };
                        (Err("look at a block N2 does not offer".into()), l.opt(), Some(b))
                    }
                }
            }
            Which::GoTo(dx, dy) => {
                // RULE UNWRITTEN (literal reading): a teacher's go-to is N2's go-to option with the same aim (the same
                // offset to the same stored place); the first such if two needs share the place. Where N2's kit
                // offers no go-to with that aim (its kit holds places at the default sureness 0.3, the teacher's at
                // 0.9, so their strongest places can differ), the decision is skipped.
                match cands.iter().position(|c| c.kind == K_PLACE && opts[c.oi].which == ch.which) {
                    Some(ci) => (Ok(ci), opts[cands[ci].oi].clone(), None),
                    None => {
                        // RULE UNWRITTEN: the shadow's kit is told of a go-to to the place it holds at that offset (the
                        // first need in order), else of a bare go-to with no need
                        let mut o = KOpt { which: ch.which, act: act::GOTO, target: None, token: None, sign: None, wet: false, in_reach: false, keys: vec![], goto_need: None, goto_strength: 0.0, goto_at: (hx + dx, hy + dy), look: None };
                        'find: for n in 0..NN {
                            for p in self.shadow.kit.places[n].iter() {
                                if p.x - hx == dx && p.y - hy == dy {
                                    o.keys = vec![Key::GoTo(n as u8)];
                                    o.goto_need = Some(n);
                                    o.goto_strength = p.s;
                                    o.goto_at = (p.x, p.y);
                                    break 'find;
                                }
                            }
                        }
                        let why = if o.goto_need.is_some() { "go to a place N2's kit holds but does not offer" } else { "go to a place N2's kit does not hold" };
                        (Err(why.into()), o, None)
                    }
                }
            }
        };
        self.shadow.finish(s, &done, look);
        self.sink.lock().unwrap().record(label, &cands);
        ch
    }

    fn save(&self) -> Vec<u8> {
        self.teacher.save()
    }

    fn load(_bytes: &[u8]) -> Self {
        unreachable!("the recording mind is never loaded")
    }

    fn size_bytes(&self) -> usize {
        self.teacher.size_bytes()
    }
}

/// The lives of a recording: every life of `LIVES` on every seed of the range, situation by situation.
fn lives_of(seeds: (u64, u64)) -> Vec<(Sit, usize, &'static str, u64)> {
    let mut out = vec![];
    for &(sit, v, name) in LIVES.iter() {
        for seed in seeds.0..=seeds.1 {
            out.push((sit, v, name, seed));
        }
    }
    out
}

/// Record one life.
fn record_life(sit: Sit, v: usize, seed: u64, mode: Mode) -> Sink {
    let s = &setups(sit, v, seed)[0];
    let sink = Arc::new(Mutex::new(Sink::new(mode)));
    let sk = sink.clone();
    let mk = move || -> Option<Box<dyn Mind>> { Some(Box::new(Recorder { teacher: C3c::new(), shadow: N2::new(), sink: sk.clone() })) };
    run_with(s, seed, &mk);
    drop(mk);
    match Arc::try_unwrap(sink) {
        Ok(m) => m.into_inner().unwrap(),
        Err(_) => panic!("the recording mind outlived its life"),
    }
}

/// Run jobs over threads; the results in the jobs' order.
fn spread<J: Sync, T: Send>(jobs: Vec<J>, threads: usize, f: &(dyn Fn(J) -> T + Sync)) -> Vec<T>
where
    J: Send,
{
    let n = jobs.len();
    let slots: Vec<Mutex<Option<J>>> = jobs.into_iter().map(|j| Mutex::new(Some(j))).collect();
    let results: Vec<Mutex<Option<T>>> = (0..n).map(|_| Mutex::new(None)).collect();
    let next = AtomicUsize::new(0);
    std::thread::scope(|sc| {
        for _ in 0..threads.min(n).max(1) {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::SeqCst);
                if i >= n {
                    break;
                }
                let j = slots[i].lock().unwrap().take().unwrap();
                let r = f(j);
                *results[i].lock().unwrap() = Some(r);
            });
        }
    });
    results.into_iter().map(|m| m.into_inner().unwrap().unwrap()).collect()
}

/// The local indices (within [o, o + c)) of the M indices floor(k N / M), k = 0..M-1, taken evenly from N.
fn even_pick(o: u64, c: u64, n: u64, m: u64) -> Vec<u64> {
    if m == 0 || n == 0 || c == 0 {
        return vec![];
    }
    let (o, c, n, m) = (o as u128, c as u128, n as u128, m as u128);
    // floor(k n / m) >= o  <=>  k >= ceil(o m / n)
    let k_lo = (o * m + n - 1) / n;
    let k_hi = ((o + c) * m + n - 1) / n;
    (k_lo..k_hi.min(m)).map(|k| (k * n / m - o) as u64).collect()
}

fn add_skips(to: &mut BTreeMap<String, u64>, from: &BTreeMap<String, u64>) {
    for (k, v) in from.iter() {
        *to.entry(k.clone()).or_default() += v;
    }
}

fn skips_text(sk: &BTreeMap<String, u64>) -> String {
    let total: u64 = sk.values().sum();
    let mut t = format!("skipped {} decisions:", total);
    for (k, v) in sk.iter() {
        t.push_str(&format!(" {} {};", k, v));
    }
    t
}

/// The forward pass: z and a of every hidden unit, and the score.
fn forward(w: &[f64], row: &[f64; ROW], z: &mut [f64; HID], a: &mut [f64; HID]) -> f64 {
    let mut out = w[N_W - 1];
    for j in 0..HID {
        let wj = &w[j * ROW..(j + 1) * ROW];
        let mut s = 0.0;
        for i in 0..ROW {
            s += wj[i] * row[i];
        }
        z[j] = s;
        a[j] = s / (1.0 + s.abs());
        out += w[ROW * HID + j] * a[j];
    }
    out
}

/// Fit the weights (section 28.1): start weights drawn evenly in -0.1..0.1 (weight order); 20 passes, each through
/// the decisions in an order drawn afresh (Fisher-Yates from the same generator); at each decision, for each other
/// option in list order, when score(other) + 1 > score(chosen), every weight steps 0.01 down the slope of
/// score(other) - score(chosen). The slope of z / (1 + |z|) is 1 / (1 + |z|)^2.
/// RULE UNWRITTEN (literal readings): the step is taken pair by pair, each pair judged with the weights as they stand
/// after the steps before it (plain stochastic steps, no summing over a decision); one generator, seeded by --seed,
/// gives the start weights and then every pass's order.
pub fn fit(data: &[Packed], seed: u64, log: &mut dyn FnMut(String)) -> Vec<f64> {
    let mut g = Draw::new(seed, 0, 0, FIT_PURPOSE);
    let mut w: Vec<f64> = (0..N_W).map(|_| -START + 2.0 * START * g.f()).collect();
    let mut order: Vec<usize> = (0..data.len()).collect();
    let (mut rc, mut ro) = ([0.0; ROW], [0.0; ROW]);
    let (mut zc, mut ac, mut zo, mut ao) = ([0.0; HID], [0.0; HID], [0.0; HID], [0.0; HID]);
    for pass in 1..=PASSES {
        let t0 = Instant::now();
        for i in (1..order.len()).rev() {
            let j = g.below(i + 1);
            order.swap(i, j);
        }
        let (mut pairs, mut violated, mut hinge, mut dec_ok) = (0u64, 0u64, 0.0f64, 0u64);
        for &di in order.iter() {
            let p = &data[di];
            let c = p.chosen as usize;
            unpack(p, c, &mut rc);
            let mut sc = forward(&w, &rc, &mut zc, &mut ac);
            let mut clean = true;
            for k in 0..p.own.len() {
                if k == c {
                    continue;
                }
                pairs += 1;
                unpack(p, k, &mut ro);
                let so = forward(&w, &ro, &mut zo, &mut ao);
                if so + MARGIN > sc {
                    violated += 1;
                    hinge += so + MARGIN - sc;
                    if so >= sc {
                        clean = false;
                    }
                    for j in 0..HID {
                        let w2 = w[ROW * HID + j];
                        let dzo = 1.0 / ((1.0 + zo[j].abs()) * (1.0 + zo[j].abs()));
                        let dzc = 1.0 / ((1.0 + zc[j].abs()) * (1.0 + zc[j].abs()));
                        let (go, gc) = (w2 * dzo, w2 * dzc);
                        let wj = &mut w[j * ROW..(j + 1) * ROW];
                        for i in 0..ROW {
                            wj[i] -= STEP * (go * ro[i] - gc * rc[i]);
                        }
                        w[ROW * HID + j] -= STEP * (ao[j] - ac[j]);
                    }
                    // b's slope cancels in the difference
                    sc = forward(&w, &rc, &mut zc, &mut ac);
                }
            }
            if clean {
                dec_ok += 1;
            }
        }
        log(format!(
            "pass {:2}: pairs {} violated {} ({:.4}), mean hinge per pair {:.5}, decisions with the teacher's option on top during the pass {:.4}; {:.1} s",
            pass,
            pairs,
            violated,
            violated as f64 / pairs.max(1) as f64,
            hinge / pairs.max(1) as f64,
            dec_ok as f64 / data.len().max(1) as f64,
            t0.elapsed().as_secs_f64()
        ));
    }
    w
}

pub struct ImArgs {
    pub mind: String,
    pub teacher: String,
    pub seed: u64,
    pub out: String,
    pub threads: usize,
}

pub fn parse_args(rest: &[String]) -> ImArgs {
    let mut a = ImArgs { mind: String::new(), teacher: String::new(), seed: 0, out: String::new(), threads: 6 };
    let mut seed_set = false;
    let mut i = 0;
    while i + 1 < rest.len() {
        let v = rest[i + 1].clone();
        match rest[i].as_str() {
            "--mind" => a.mind = v,
            "--teacher" => a.teacher = v,
            "--seed" => {
                a.seed = v.parse().expect("--seed S");
                seed_set = true;
            }
            "--out" => a.out = v,
            "--threads" => a.threads = v.parse::<usize>().expect("--threads N").max(1),
            f => {
                eprintln!("unknown flag {}", f);
                std::process::exit(2);
            }
        }
        i += 2;
    }
    if a.mind != "n2" || a.teacher != "c3c" || !seed_set || a.out.is_empty() {
        eprintln!("imitate --mind n2 --teacher c3c --seed S --out FILE [--threads N] (only n2 copying c3c is built)");
        std::process::exit(2);
    }
    a
}

/// `imitate`: record on seeds 11..50, fit, write the weights to --out (one number per line), record on 51..60 and
/// print the agreement. The printed text is also written to FILE.report.txt.
pub fn imitate(a: &ImArgs) -> Result<(), String> {
    let mut report = String::new();
    let mut say = |t: String| {
        println!("{}", t);
        report.push_str(&t);
        report.push('\n');
    };
    let t0 = Instant::now();
    say(format!("imitate: n2 copies c3c (docs/CANDIDATES.md 28.1); lives {}; fitting seed {}", LIVES.iter().map(|l| l.2).collect::<Vec<_>>().join(" "), a.seed));
    // pass 1: count the decisions N2 can name in every life of seeds 11..50
    let jobs = lives_of(FIT_SEEDS);
    let counts: Vec<Sink> = spread(jobs.clone(), a.threads, &|(sit, v, _, seed)| record_life(sit, v, seed, Mode::Count));
    let n: u64 = counts.iter().map(|c| c.usable).sum();
    let m = n.min(MAX_DECISIONS);
    let mut sk = BTreeMap::new();
    let mut kinds = [0u64; 5];
    for c in counts.iter() {
        add_skips(&mut sk, &c.skipped);
        for k in 0..5 {
            kinds[k] += c.kinds[k];
        }
    }
    say(format!("recorded on seeds {}..{}: {} decisions N2 can name; {}", FIT_SEEDS.0, FIT_SEEDS.1, n, skips_text(&sk)));
    say(format!("  what the teacher did, of those: {}", (0..5).map(|k| format!("{} {}", KIND_NAMES[k], kinds[k])).collect::<Vec<_>>().join(", ")));
    for &(_, _, name) in LIVES.iter() {
        let (u, s): (u64, u64) = jobs.iter().zip(counts.iter()).filter(|(j, _)| j.2 == name).fold((0, 0), |acc, (_, c)| (acc.0 + c.usable, acc.1 + c.skipped.values().sum::<u64>()));
        say(format!("  {}: {} named, {} skipped", name, u, s));
    }
    // pass 2: keep M of them, taken evenly
    let mut off = 0u64;
    let mut picks = vec![];
    for c in counts.iter() {
        picks.push(even_pick(off, c.usable, n, m));
        off += c.usable;
    }
    let jobs2: Vec<((Sit, usize, &str, u64), Vec<u64>, u64)> = jobs.iter().cloned().zip(picks.into_iter()).zip(counts.iter().map(|c| c.usable)).map(|((j, p), u)| (j, p, u)).collect();
    let kept: Vec<Sink> = spread(jobs2, a.threads, &|((sit, v, _, seed), p, u)| {
        let s = record_life(sit, v, seed, Mode::Keep(p, 0));
        assert_eq!(s.usable, u, "the recording is not repeatable");
        s
    });
    let mut data: Vec<Packed> = Vec::with_capacity(m as usize);
    for s in kept.into_iter() {
        data.extend(s.kept);
    }
    if data.len() as u64 != m {
        return Err(format!("kept {} decisions, {} wanted", data.len(), m));
    }
    let opts_mean = data.iter().map(|p| p.own.len()).sum::<usize>() as f64 / data.len().max(1) as f64;
    say(format!("fitting on {} decisions (taken evenly from {}), {:.2} options a decision on the mean; recording took {:.1} s", m, n, opts_mean, t0.elapsed().as_secs_f64()));
    let t1 = Instant::now();
    let w = fit(&data, a.seed, &mut |l| say(l));
    say(format!("fitting took {:.1} s", t1.elapsed().as_secs_f64()));
    drop(data);
    if let Some(dir) = std::path::Path::new(&a.out).parent() {
        if !dir.as_os_str().is_empty() {
            std::fs::create_dir_all(dir).map_err(|e| format!("{}: {}", dir.display(), e))?;
        }
    }
    std::fs::write(&a.out, breed::to_text(&w)).map_err(|e| format!("write {}: {}", a.out, e))?;
    say(format!("weights written to {} ({} numbers)", a.out, w.len()));
    // judging: seeds 51..60, every decision
    let wa = Arc::new(w);
    let jobs3 = lives_of(JUDGE_SEEDS);
    let judged: Vec<Sink> = spread(jobs3.clone(), a.threads, &|(sit, v, _, seed)| record_life(sit, v, seed, Mode::Judge(wa.clone())));
    let mut by = [(0u64, 0u64); 5];
    let mut sk3 = BTreeMap::new();
    for s in judged.iter() {
        add_skips(&mut sk3, &s.skipped);
        for k in 0..5 {
            by[k].0 += s.judged[k].0;
            by[k].1 += s.judged[k].1;
        }
    }
    let (tn, ta) = by.iter().fold((0, 0), |acc, x| (acc.0 + x.0, acc.1 + x.1));
    let pct = |a: u64, n: u64| if n == 0 { "-".to_string() } else { format!("{:.2}%", 100.0 * a as f64 / n as f64) };
    say(format!("agreement on seeds {}..{} (never fitted): {} of {} = {}", JUDGE_SEEDS.0, JUDGE_SEEDS.1, ta, tn, pct(ta, tn)));
    for k in 0..5 {
        say(format!("  teacher did {}: {} of {} = {}", KIND_NAMES[k], by[k].1, by[k].0, pct(by[k].1, by[k].0)));
    }
    for &(_, _, name) in LIVES.iter() {
        let (n_, a_) = jobs3.iter().zip(judged.iter()).filter(|(j, _)| j.2 == name).fold((0, 0), |acc, (_, s)| {
            let (x, y) = s.judged.iter().fold((0, 0), |q, r| (q.0 + r.0, q.1 + r.1));
            (acc.0 + x, acc.1 + y)
        });
        say(format!("  {}: {} of {} = {}", name, a_, n_, pct(a_, n_)));
    }
    say(format!("seeds {}..{}: {}", JUDGE_SEEDS.0, JUDGE_SEEDS.1, skips_text(&sk3)));
    say(format!("all took {:.1} s", t0.elapsed().as_secs_f64()));
    drop(say);
    std::fs::write(format!("{}.report.txt", a.out), report).map_err(|e| format!("write report: {}", e))?;
    Ok(())
}
