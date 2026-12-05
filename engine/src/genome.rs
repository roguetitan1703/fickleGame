// Law L12: the genome and its network. The arithmetic is that of docs/spec/worked/L12.py
// (`bits`, `strength`, `ilog`, `place`, `shares`, `remake`, `express`, `readings`, `network`,
// `start_genome`, `spare`, `give`), operation for operation. Whole numbers only; a shift of a
// number that may be below zero rounds down, as Rust's `>>` on a signed number does.
//
// Widths. Everything below fits 64 bits except the products named here, which are worked in 128:
// `P x 1024` in `shares` (P is at most the built B, below 2^48, so 2^58 would fit, but the sum
// of three built amounts can reach 2^48 and the product is taken in 128 all the same);
// `kept x B` in `remake` (both below 2^48: 2^96, needs 128 bits); `free x e` there (free below
// 2^48 and e = x x mk below 2^26: 2^74, needs 128 bits); `B x e` in `give` (the same, 128 bits);
// `E x 1024` in the cost cut and `T x sw` in the volume (2^60 and 2^60: held in 128 as well).
// `P x dk` and `P x share` are below 2^58 and are worked in 64 bits.
use crate::cases::{l10_build, new_world, NewWorld};
use crate::chem::{COST_SYN, HEAT, STORE};
use crate::heat::Warm;
use crate::pieces::CELL;
use crate::rnd::rnd;
use crate::world::{World, GENOME};

/// The network works at the start of every step whose number is a multiple of this.
pub const TICK: u64 = 32;
/// Usable energy for one unit of product made again: law L5's cost of building (2).
pub const COST_EXP: i64 = COST_SYN;
/// The drive to divide is on from this (of 1,024).
pub const DIV_ON: i64 = 8;
/// The strength of making of the starting genome's dividing gene.
pub const MK_DIV: i64 = 16384;
/// The decay of the starting genome's lasting products, of 1,024 a tick.
pub const DK0: i64 = 4;
/// The logarithm of 2^24: where the readings of amounts begin.
pub const LOG0: i64 = 24 * 64;
/// The fourth number of the draws that place the patterns: PATT.
pub const PLACE: u64 = 0x5041_5454;
/// ... and of the patterns of the genes that drive nothing: SPAR.
pub const SPARE: u64 = 0x5350_4152;
/// The most genes in a genome, and sites on a gene.
pub const GMAX: usize = 64;
pub const SMAX: usize = 4;
/// The basal level of the starting genome's dividing gene: what `th_for(DK0, DIV_ON)` returns.
pub const TH_DIV: i64 = -14411;

pub const NREAD: usize = 13;
pub const NACT: usize = 11;
pub const READS: [&str; NREAD] = [
    "built A", "built B", "built C", "volume", "pool ox A", "pool red A", "pool ox B", "pool red B", "pool ox C",
    "pool red C", "pool oxidant", "energy", "warmth",
];
pub const ACTS: [&str; NACT] =
    ["reduce A", "reduce B", "reduce C", "build A", "build B", "build C", "break A", "break B", "break C", "divide", "uneven"];
/// The place of "volume" among the readings and of "divide" among the acts.
pub const R_VOLUME: usize = 3;
pub const A_DIVIDE: usize = 9;

/// A gene: a basal level, up to 4 sites (a pattern and a weight each), a product (a pattern, a
/// strength of making and a rate of decay of 1,024 a tick). Flat, so that a card can hold it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gene {
    pub th: i16,
    pub ns: u8,
    pub site: [u16; SMAX],
    pub wt: [i16; SMAX],
    pub prod: u16,
    pub mk: u16,
    pub dk: u16,
}

impl Gene {
    /// `gene(th, sites, prod, mk, dk)` of `L12.py`.
    pub fn new(th: i64, sites: &[(u16, i64)], prod: u16, mk: i64, dk: i64) -> Gene {
        assert!(sites.len() <= SMAX);
        let mut g = Gene { th: th as i16, ns: sites.len() as u8, site: [0; SMAX], wt: [0; SMAX], prod, mk: mk as u16, dk: dk as u16 };
        for (i, (p, w)) in sites.iter().enumerate() {
            g.site[i] = *p;
            g.wt[i] = *w as i16;
        }
        g
    }
}

/// The 24 patterns of a world: those of the 13 readings and of the 11 acts, and how many times
/// a draw was made again while placing them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Patterns {
    pub reads: [u16; NREAD],
    pub acts: [u16; NACT],
    pub again: u64,
}

pub fn bits(p: u16, q: u16) -> u32 {
    (p ^ q).count_ones()
}

/// 1,024 shifted down two places for each bit in which the patterns differ; nothing from six bits on.
pub fn strength(p: u16, q: u16) -> i64 {
    let d = bits(p, q);
    if d <= 5 {
        1024 >> (2 * d)
    } else {
        0
    }
}

/// 64 times the logarithm to base 2, piecewise linear: the place of the top bit and the next six.
pub fn ilog(v: i64) -> i64 {
    if v <= 0 {
        return 0;
    }
    let p = 63 - v.leading_zeros() as i64;
    64 * p + ((((v as i128) << 6) >> p) as i64 & 63)
}

pub fn clamp(v: i64, lo: i64, hi: i64) -> i64 {
    if v < lo {
        lo
    } else if v > hi {
        hi
    } else {
        v
    }
}

/// The patterns of the 13 readings and the 11 acts, drawn in order and drawn again while one is
/// within 3 bits of an earlier one.
pub fn place(seed: u64) -> Patterns {
    let mut pats: Vec<u16> = Vec::new();
    let mut again = 0u64;
    for i in 0..(NREAD + NACT) {
        let mut t = 0u64;
        loop {
            let p = (rnd(seed, PLACE, i as u64, t) & 0xFFFF) as u16;
            if pats.iter().all(|q| bits(p, *q) >= 4) {
                pats.push(p);
                break;
            }
            t += 1;
            again += 1;
        }
    }
    let mut reads = [0u16; NREAD];
    let mut acts = [0u16; NACT];
    reads.copy_from_slice(&pats[..NREAD]);
    acts.copy_from_slice(&pats[NREAD..]);
    Patterns { reads, acts, again }
}

/// The patterns of this world, worked from its seed (never saved).
pub fn patterns(w: &World) -> Patterns {
    place(w.params.seed)
}

/// The share of each part of the built B, in 1,024ths, rounded, at most 1,024.
pub fn shares(p: &[i64], b: i64) -> Vec<i64> {
    if b > 0 {
        p.iter().map(|v| (((*v as i128) * 1024 + (b / 2) as i128) / b as i128).min(1024) as i64).collect()
    } else {
        vec![0; p.len()]
    }
}

/// Take `lost` apart and divide what no product holds among the genes by x * mk. Returns the new
/// parts and the sum of what was made.
pub fn remake(p: &[i64], b: i64, xs: &[i64], gs: &[Gene], lost: &[i64]) -> (Vec<i64>, i64) {
    let mut kept: Vec<i64> = p.iter().zip(lost).map(|(a, l)| a - l).collect();
    let mut s: i64 = kept.iter().sum();
    if s > b {
        for k in kept.iter_mut() {
            *k = ((*k as i128 * b as i128) / s as i128) as i64;
        }
        s = kept.iter().sum();
    }
    let free = b - s;
    let es: Vec<i64> = xs.iter().zip(gs).map(|(x, g)| x * g.mk as i64).collect();
    let tot: i64 = es.iter().sum();
    let new: Vec<i64> = if tot != 0 { es.iter().map(|e| ((free as i128 * *e as i128) / tot as i128) as i64).collect() } else { vec![0; es.len()] };
    let made: i64 = new.iter().sum();
    (kept.iter().zip(&new).map(|(k, n)| k + n).collect(), made)
}

/// The parts as they are, each cut to `p * b / sum` where they add up to more than the built `b`
/// (`hold` of `L12.py`).
pub fn hold(p: &[i64], b: i64) -> Vec<i64> {
    let s: i64 = p.iter().sum();
    if s > b {
        p.iter().map(|v| ((*v as i128 * b as i128) / s as i128) as i64).collect()
    } else {
        p.to_vec()
    }
}

/// The tick's arithmetic on the parts alone (`tick_parts` of `L12.py`): the new parts, the cost taken
/// and how far it was cut short (0 not, 1 cut to the energy, 2 nothing made: the unit held less than
/// the cost even then, the parts stay as they are and the cost is 0).
pub fn tick_parts(p: &[i64], b: i64, e: i64, xs: &[i64], gs: &[Gene]) -> (Vec<i64>, i64, u8) {
    let mut lost: Vec<i64> = p.iter().zip(gs).map(|(v, g)| (v * g.dk as i64) >> 10).collect();
    let (mut np, mut made) = remake(p, b, xs, gs, &lost);
    let mut cost = COST_EXP * lost.iter().sum::<i64>().min(made);
    let mut cut = 0u8;
    if cost > e {
        let f = ((e as i128 * 1024) / cost as i128) as i64;
        for q in lost.iter_mut() {
            *q = (*q * f) >> 10;
        }
        let r = remake(p, b, xs, gs, &lost);
        np = r.0;
        made = r.1;
        cost = COST_EXP * lost.iter().sum::<i64>().min(made);
        cut = 1;
        if cost > e {
            np = hold(p, b);
            cost = 0;
            cut = 2;
        }
    }
    (np, cost, cut)
}

/// The drive of the act whose pattern is `q`, from the shares `c` of the products.
pub fn drive_of(gs: &[Gene], c: &[i64], q: u16) -> i64 {
    let s: i64 = gs.iter().enumerate().map(|(i, g)| strength(g.prod, q) * c[i]).sum();
    (s >> 10).min(1024)
}

/// The drives of the 11 acts from the shares `c`.
pub fn drives(gs: &[Gene], c: &[i64], ap: &Patterns) -> [i64; NACT] {
    let mut d = [0i64; NACT];
    for (k, q) in ap.acts.iter().enumerate() {
        d[k] = drive_of(gs, c, *q);
    }
    d
}

/// The expression x of every gene, from the readings `lv` and the shares `c` of the products.
pub fn express(gs: &[Gene], pat: &Patterns, lv: &[i64; NREAD], c: &[i64]) -> Vec<i64> {
    let mut xs = Vec::with_capacity(gs.len());
    for g in gs {
        let mut tot = 0i64;
        for s in 0..g.ns as usize {
            let p = g.site[s];
            let mut sum = 0i64;
            for r in 0..NREAD {
                sum += strength(p, pat.reads[r]) * lv[r];
            }
            for (j, h) in gs.iter().enumerate() {
                sum += strength(p, h.prod) * c[j];
            }
            tot += g.wt[s] as i64 * (sum >> 10);
        }
        xs.push(clamp(g.th as i64 + (tot >> 6), 0, 1024));
    }
    xs
}

/// The cell of the centre of piece `i`.
fn cell_of(w: &World, i: usize) -> usize {
    let (wd, ht) = (w.params.width as i64, w.params.height as i64);
    let a = &w.pieces[i];
    (a.y.div_euclid(CELL).clamp(0, ht - 1) * wd + a.x.div_euclid(CELL).rem_euclid(wd)) as usize
}

/// What piece `i` reads, as `readings` of `L12.py`: `warm` is law L8's factor for each cell (None:
/// the heat law is off, a factor of 1,024).
pub fn readings(w: &World, i: usize, warm: Option<&Warm>) -> [i64; NREAD] {
    let k = w.params.species as usize;
    let a = &w.chem[i];
    let b = a.built;
    let t: i64 = b.iter().sum();
    let mut lv = [0i64; NREAD];
    for e in 0..3 {
        lv[e] = clamp(ilog(b[e]) - LOG0, 0, 1024);
    }
    let vol = ((t as i128 * w.mk[i].sw as i128) >> 10) as i64;
    lv[3] = clamp(ilog(vol) - LOG0, 0, 1024);
    let lt = ilog(t);
    for s in 0..7 {
        let m = w.pools[i * k + s];
        lv[4 + s] = if m > 0 { clamp(1024 + ilog(m) - lt, 0, 1024) } else { 0 };
    }
    lv[11] = if t != 0 { ((a.e as i128 * 1024) / (STORE as i128 * t as i128)).min(1024) as i64 } else { 0 };
    let wm = match warm {
        None => 1024,
        Some(m) => m.cell(cell_of(w, i)),
    };
    lv[12] = (wm >> 1).min(1024);
    lv
}

/// The tick: for every piece that has a genome, in the order of the pieces' numbers, `network()` of
/// `L12.py`. Sets the nine drives, whether division is on and the share at division, and pays for
/// remaking from the usable energy to the heat of the piece's cell.
pub fn network(w: &mut World) {
    let pat = patterns(w);
    let warm = if w.processes & crate::world::HEAT != 0 { Some(Warm::new(w)) } else { None };
    let cn = (w.params.width * w.params.height) as usize;
    for i in 0..w.pieces.len() {
        let gid = w.gid[i] as usize;
        if gid == 0 {
            continue;
        }
        let ng = w.genomes[gid - 1].len();
        let b = w.chem[i].built[1];
        let lv = readings(w, i, warm.as_ref());
        let gs = &w.genomes[gid - 1];
        let old: Vec<i64> = w.gp[i * GMAX..i * GMAX + ng].to_vec();
        let c = shares(&old, b);
        let xs = express(gs, &pat, &lv, &c);
        let e = w.chem[i].e;
        let (np, cost, cut) = tick_parts(&old, b, e, &xs, gs);
        if cut > 0 {
            w.gcut += 1;
        }
        let d = drives(gs, &shares(&np, b), &pat);
        w.gp[i * GMAX..i * GMAX + ng].copy_from_slice(&np);
        w.chem[i].e -= cost;
        let cell = cell_of(w, i);
        w.cells[HEAT * cn + cell] += cost;
        w.gspent += cost;
        let a = &mut w.chem[i];
        a.red = [d[0], d[1], d[2]];
        a.syn = [d[3], d[4], d[5]];
        a.brk = [d[6], d[7], d[8]];
        w.mk[i].divide_at = if d[A_DIVIDE] >= DIV_ON { 1 } else { 0 };
        w.mk[i].share = 512 + (d[10] >> 1);
    }
}

/// The parts of piece `i` that its genome holds, and the drives they give (for the tests and
/// `fe genome`): the shares in 1,024ths of its built B.
pub fn piece_shares(w: &World, i: usize) -> Vec<i64> {
    let gid = w.gid[i] as usize;
    if gid == 0 {
        return Vec::new();
    }
    let ng = w.genomes[gid - 1].len();
    shares(&w.gp[i * GMAX..i * GMAX + ng], w.chem[i].built[1])
}

/// The drives of the 11 acts of piece `i` from its parts as they stand.
pub fn piece_drives(w: &World, i: usize) -> [i64; NACT] {
    let gid = w.gid[i] as usize;
    drives(&w.genomes[gid - 1], &piece_shares(w, i), &patterns(w))
}

/// True when no part of any piece is below 0 and no piece's parts add up to more than its built B.
pub fn bounds_hold(w: &World) -> bool {
    for i in 0..w.pieces.len() {
        let gid = w.gid.get(i).copied().unwrap_or(0) as usize;
        if gid == 0 {
            continue;
        }
        let ng = w.genomes[gid - 1].len();
        let p = &w.gp[i * GMAX..i * GMAX + ng];
        if p.iter().any(|v| *v < 0) || p.iter().sum::<i64>() > w.chem[i].built[1] {
            return false;
        }
    }
    true
}

/// The basal level of the dividing gene for which its product reaches a drive of `on` at a volume
/// reading of `at`, in a unit whose lasting products decay at `dk` and which adds `flow` 1,024ths to
/// its machinery in a tick (`th_for` of `L12.py`).
pub fn th_for(dk: i64, on: i64, flow: i64, at: i64, mk: i64) -> i64 {
    let a = (2 * on - 1) << 20;
    let b = 2 * (dk + flow) * mk;
    let need = (a + b - 1) / b;
    need - 16 * at
}

/// The pattern of a product that drives nothing and meets nothing.
pub fn spare(pat: &Patterns, seed: u64, i: u64) -> u16 {
    let mut t = 0u64;
    loop {
        let p = (rnd(seed, SPARE, i, t) & 0xFFFF) as u16;
        if pat.reads.iter().chain(pat.acts.iter()).all(|q| bits(p, *q) >= 6) {
            return p;
        }
        t += 1;
    }
}

/// The starting genome, version 2: six working genes (reduce and build for each element), one
/// gene that answers to the volume and drives division, three that drive nothing.
pub fn start_genome(pat: &Patterns, seed: u64) -> Vec<Gene> {
    let mut gs: Vec<Gene> = (0..6).map(|k| Gene::new(1024, &[], pat.acts[k], 128, DK0)).collect();
    gs.push(Gene::new(TH_DIV, &[(pat.reads[R_VOLUME], 1024)], pat.acts[A_DIVIDE], MK_DIV, 1024));
    for (i, mk) in [86i64, 85, 85].iter().enumerate() {
        gs.push(Gene::new(1024, &[], spare(pat, seed, i as u64), *mk, DK0));
    }
    gs
}

/// Make sure a world's per-piece vectors for the genome are as long as its pieces.
pub fn fit(w: &mut World) {
    w.gid.resize(w.pieces.len(), 0);
    w.gp.resize(w.pieces.len() * GMAX, 0);
}

/// Put a genome in the world's table and return its number (counted from 1).
pub fn add_genome(w: &mut World, gs: Vec<Gene>) -> u32 {
    w.genomes.push(gs);
    w.genomes.len() as u32
}

/// A placed unit begins with its machinery divided as its genome divides it when all are
/// expressed; its nine drives are 0 and division is off until the first tick (`give` of `L12.py`).
pub fn give(w: &mut World, i: usize, gid: u32) {
    fit(w);
    let gs = &w.genomes[gid as usize - 1];
    let b = w.chem[i].built[1];
    let es: Vec<i64> = gs.iter().map(|g| (if g.th > 0 { 1024 } else { 0 }) * g.mk as i64).collect();
    let tot: i64 = es.iter().sum();
    for (j, e) in es.iter().enumerate() {
        w.gp[i * GMAX + j] = ((b as i128 * *e as i128) / tot as i128) as i64;
    }
    w.gid[i] = gid;
    w.chem[i].red = [0; 3];
    w.chem[i].syn = [0; 3];
    w.chem[i].brk = [0; 3];
    w.mk[i].divide_at = 0;
    w.mk[i].share = 512;
}

/// Give every unit of a world that has law L10 the starting genome and turn `GENOME` on.
pub fn start_all(w: &mut World) {
    w.processes |= GENOME;
    fit(w);
    let pat = patterns(w);
    let gid = add_genome(w, start_genome(&pat, w.params.seed));
    for i in 0..w.pieces.len() {
        if w.mk[i].on {
            give(w, i, gid);
        }
    }
}

/// `fe new-world ... --genome start`: the world `cases::new_world` makes from `p` (whose
/// `divide_at` is not used), with every unit given the starting genome.
pub fn new_world_genome(p: &NewWorld) -> Result<World, String> {
    let mut q = p.clone();
    q.divide_at = 1;
    let mut w = new_world(&q)?;
    start_all(&mut w);
    Ok(w)
}

/// Law L10's case `growing` with the unit made by its genome (`growing(genome=True)` of
/// `L12.py`), in a world whose light is `light` times `BIG`; `change` may alter the genome
/// before the unit is given it.
pub fn growing_by_genome(light: i64, change: Option<&dyn Fn(&Patterns, u64, &mut Vec<Gene>)>) -> World {
    let mut w = l10_build("growing").unwrap();
    w.l0 = [light * crate::cases::BIG, light * crate::cases::BIG];
    w.processes |= GENOME;
    fit(&mut w);
    let pat = patterns(&w);
    let seed = w.params.seed;
    let mut gs = start_genome(&pat, seed);
    if let Some(f) = change {
        f(&pat, seed, &mut gs);
    }
    let gid = add_genome(&mut w, gs);
    give(&mut w, 0, gid);
    w
}

/// `fe change --gene-th K,V`: in each living piece chosen as `cases::change` chooses (every
/// `every`-th from `phase`) that has a genome, the basal level of gene `k` becomes `v`. The pieces
/// changed carry a genome of their own kind: one new entry of the table for each genome they carried
/// before (so one, if they all carried the same). Their parts are left as they are. Nothing is changed
/// on an error.
pub fn change_gene_th(w: &mut World, every: i64, phase: i64, k: usize, v: i64) -> Result<(), String> {
    if w.processes & GENOME == 0 {
        return Err("the world has no genome (law L12 is off)".into());
    }
    if !(-32768..=32767).contains(&v) {
        return Err("--gene-th: the value must be -32768 to 32767".into());
    }
    let mut chosen: Vec<usize> = Vec::new();
    let mut count = 0i64;
    for i in 0..w.pieces.len() {
        if w.chem[i].built.iter().sum::<i64>() <= crate::record::LIVING {
            continue;
        }
        let c = count;
        count += 1;
        if c % every != phase {
            continue;
        }
        let gid = w.gid[i] as usize;
        if gid == 0 {
            continue;
        }
        if k >= w.genomes[gid - 1].len() {
            return Err(format!("--gene-th: the genome of unit {} has no gene {}", w.pieces[i].n, k));
        }
        chosen.push(i);
    }
    let mut made: Vec<(u32, u32)> = Vec::new();
    for i in chosen {
        let old = w.gid[i];
        let new = match made.iter().find(|(o, _)| *o == old) {
            Some((_, n)) => *n,
            None => {
                let mut gs = w.genomes[old as usize - 1].clone();
                gs[k].th = v as i16;
                let n = add_genome(w, gs);
                made.push((old, n));
                n
            }
        };
        w.gid[i] = new;
    }
    Ok(())
}

/// `fe genome FILE`: the text it prints.
pub fn report(w: &World) -> String {
    if w.processes & GENOME == 0 {
        return "the world has no genome (process GENOME is off)\n".into();
    }
    let pat = patterns(w);
    let mut s = String::from("kind\tname\tpattern\tbits\n");
    for (k, n) in READS.iter().enumerate() {
        s.push_str(&format!("reading\t{}\t{}\t{:016b}\n", n, pat.reads[k], pat.reads[k]));
    }
    for (k, n) in ACTS.iter().enumerate() {
        s.push_str(&format!("act\t{}\t{}\t{:016b}\n", n, pat.acts[k], pat.acts[k]));
    }
    s.push_str("\ngenome\tcarried_by\tgene\tth\tsites\tproduct\tmk\tdk\n");
    for (gi, gs) in w.genomes.iter().enumerate() {
        let n = w.gid.iter().filter(|g| **g as usize == gi + 1).count();
        for (j, g) in gs.iter().enumerate() {
            let sites: Vec<String> = (0..g.ns as usize).map(|t| format!("{}:{}", g.site[t], g.wt[t])).collect();
            s.push_str(&format!("{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n", gi + 1, n, j, g.th, if sites.is_empty() { "-".to_string() } else { sites.join(";") }, g.prod, g.mk, g.dk));
        }
    }
    s.push_str("\npiece\tgenome\tshares\n");
    for i in 0..w.pieces.len() {
        if w.gid[i] == 0 {
            continue;
        }
        let sh: Vec<String> = piece_shares(w, i).iter().map(|v| v.to_string()).collect();
        s.push_str(&format!("{}\t{}\t{}\n", w.pieces[i].n, w.gid[i], sh.join(",")));
    }
    s
}
