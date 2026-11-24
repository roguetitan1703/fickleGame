//! Section 1: chemistry rolled per world.

use crate::rng::{p, Draw};
use crate::settings::Settings;
use std::collections::BTreeMap;

pub const NT: usize = 12; // tissues
pub const TISSUE_NAMES: [&str; NT] = [
    "frame", "mover", "nerve", "store", "lining", "cover", "catcher", "sense-light", "sense-sound",
    "sense-smell", "sense-touch", "sound-maker",
];
pub const T_FRAME: usize = 0;
pub const T_MOVER: usize = 1;
pub const T_NERVE: usize = 2;
pub const T_STORE: usize = 3;
pub const T_LINING: usize = 4;
pub const T_COVER: usize = 5;
pub const T_CATCHER: usize = 6;
pub const T_SLIGHT: usize = 7;
pub const T_SSOUND: usize = 8;
pub const T_SSMELL: usize = 9;
pub const T_STOUCH: usize = 10;
pub const T_SOUNDMAKER: usize = 11;

#[derive(Clone, Debug)]
pub struct Element {
    pub h: f64,
    pub share: f64,
    pub refe: f64,
    pub density: f64,
    pub hardness: f64,
    pub sticky: f64,
    pub melt: f64,
    pub dissolve: f64,
    pub volatile: f64,
    pub colour: [f64; 3],
    pub harsh: f64,
}

/// Bulk properties shared by compounds and the living formula (atom-weighted means).
#[derive(Clone, Debug, Default)]
pub struct Bulk {
    pub density: f64,
    pub hardness: f64,
    pub sticky: f64,
    pub melt: f64,
    pub dissolve: f64,
    pub volatile: f64,
    pub colour: [f64; 3],
    pub harsh: f64,
}

#[derive(Clone, Debug)]
pub struct Compound {
    pub count: Vec<u8>,
    pub atoms: u32,
    pub h: f64,
    pub refe: f64,
    pub bulk: Bulk,
    pub smell: u8, // 1..7 class, rolled; only matters when airy
    pub flammable: bool,
    pub start: f64, // mol in the whole dish at the start
    pub kg_per_mol: f64,
}

#[derive(Clone, Debug)]
pub struct Reaction {
    /// Reactants and products of the direction that gives off energy (q >= 0).
    pub left: Vec<usize>,
    pub right: Vec<usize>,
    pub q: f64,
    /// Barrier of the energy-giving direction. The reverse direction's barrier is b + q.
    pub b: f64,
}

#[derive(Clone, Debug)]
pub struct Chem {
    pub ne: usize,
    pub nc: usize,
    pub el: Vec<Element>,
    pub j: Vec<Vec<f64>>,
    pub comp: Vec<Compound>,
    pub reac: Vec<Reaction>,
    pub liquid: Option<usize>,
    pub warmth: f64,
    /// Makeup of living matter (all tissues share it). SPEC GAP 1.
    pub living: Vec<u8>,
    pub living_bulk: Bulk,
    pub living_ref: f64, // ref energy per mol of living formula
    pub living_kg_per_mol: f64,
    pub leftover: Vec<f64>, // atoms per element not in any compound at the start (loose matter)
    pub air_common: Vec<usize>,
    pub unaided: Vec<usize>,
    pub unaided_share: f64,
    pub stored_before: f64,
    pub ash_released: f64,
    pub vent: Option<usize>,
    pub living_smell: u8,
}

fn energy(c: &[u8], el: &[Element], j: &[Vec<f64>]) -> f64 {
    // SPEC GAP 2: "sum over pairs" read as over pairs of atoms: c_e*c_f for e<f, c_e(c_e-1)/2 for e=f.
    let n = c.len();
    let mut h = 0.0;
    for e in 0..n {
        h += c[e] as f64 * el[e].h;
        for f in e..n {
            let pairs = if e == f {
                (c[e] as f64) * (c[e] as f64 - 1.0) / 2.0
            } else {
                c[e] as f64 * c[f] as f64
            };
            h += pairs * j[e][f];
        }
    }
    h
}

pub fn bulk_of(c: &[u8], el: &[Element]) -> Bulk {
    let atoms: f64 = c.iter().map(|&x| x as f64).sum::<f64>().max(1.0);
    let mut b = Bulk::default();
    for (e, &k) in c.iter().enumerate() {
        let w = k as f64 / atoms;
        let x = &el[e];
        b.density += w * x.density;
        b.hardness += w * x.hardness;
        b.sticky += w * x.sticky;
        b.melt += w * x.melt;
        b.dissolve += w * x.dissolve;
        b.volatile += w * x.volatile;
        for i in 0..3 {
            b.colour[i] += w * x.colour[i];
        }
        b.harsh += w * x.harsh;
    }
    b
}

fn roll_makeup(d: &mut Draw, ne: usize, cover: &[u32], prefer_uncovered: bool) -> Vec<u8> {
    let atoms = 2 + d.below(5);
    let mut c = vec![0u8; ne];
    let mut placed = 0;
    let mut guard = 0;
    while placed < atoms && guard < 200 {
        guard += 1;
        let e = if prefer_uncovered && d.chance(0.6) {
            let un: Vec<usize> = (0..ne).filter(|&e| cover[e] < 3).collect();
            if un.is_empty() {
                d.below(ne)
            } else {
                un[d.below(un.len())]
            }
        } else {
            d.below(ne)
        };
        if c[e] < 3 {
            c[e] += 1;
            placed += 1;
        }
    }
    c
}

impl Chem {
    pub fn roll(world: u64, s: &Settings) -> Chem {
        let ne = s.elements as usize;
        let nc = s.compounds as usize;
        let mut d = Draw::new(world, 0, 0, p::ROLL);
        let mut el = Vec::with_capacity(ne);
        for _ in 0..ne {
            let h = d.range(s.h_lo, s.h_hi);
            el.push(Element {
                h,
                share: d.range(0.2, 1.0),
                refe: h, // set below from the compounds (11.1 item 3)
                density: d.range(300.0, 5000.0),
                hardness: d.range(1e4, 2e7), // tune: uniform; atom-weighted means of decades were all set by the hardest element
                sticky: d.f() * d.f(),
                melt: d.range(0.0, 3.0) * s.warmth_hi,
                dissolve: d.f(),
                volatile: d.f(),
                colour: [d.f(), d.f(), d.f()],
                harsh: 0.0, // 12.2: harshness is worked out from reactions with living matter
            });
        }
        let tot: f64 = el.iter().map(|e| e.share).sum();
        for e in el.iter_mut() {
            e.share /= tot;
        }
        let mut j = vec![vec![0.0; ne]; ne];
        for e in 0..ne {
            for f in e..ne {
                let v = d.range(s.j_lo, s.j_hi);
                j[e][f] = v;
                j[f][e] = v;
            }
        }
        let warmth = d.range(s.warmth_lo, s.warmth_hi);
        // compounds
        let mut cover = vec![0u32; ne];
        let mut makeups: Vec<Vec<u8>> = Vec::new();
        let mut tries = 0;
        while makeups.len() < nc && tries < nc * 200 {
            tries += 1;
            let c = roll_makeup(&mut d, ne, &cover, true);
            if makeups.contains(&c) {
                continue;
            }
            for e in 0..ne {
                if c[e] > 0 {
                    cover[e] += 1;
                }
            }
            makeups.push(c);
        }
        // SPEC GAP 3: when the counts make "every element in at least three compounds" impossible
        // (few compounds, many elements) the roll keeps the best it reached and goes on.
        let living = roll_makeup(&mut d, ne, &cover, false);
        // 12.1: an element's pool energy is its share (per atom) of the stored energy of the
        // world's living formula. SPEC GAP 70: an element not in living matter keeps its own
        // energy h as its pool energy (it only passes through the pool).
        {
            let hl = energy(&living, &el, &j);
            let al: f64 = living.iter().map(|&x| x as f64).sum::<f64>().max(1.0);
            for e in 0..ne {
                if living[e] > 0 {
                    el[e].refe = hl / al;
                }
            }
        }
        let mut comp = Vec::new();
        for c in makeups {
            let atoms: u32 = c.iter().map(|&x| x as u32).sum();
            let refe: f64 = c.iter().enumerate().map(|(e, &k)| k as f64 * el[e].refe).sum();
            comp.push(Compound {
                h: energy(&c, &el, &j),
                refe,
                bulk: bulk_of(&c, &el),
                smell: 1 + d.below(7) as u8,
                flammable: false,
                start: 0.0,
                kg_per_mol: atoms as f64 * s.atom_kg,
                atoms,
                count: c,
            });
        }
        let nc = comp.len();
        // starting stocks: SPEC GAP 4.
        let w: Vec<f64> = (0..nc).map(|_| d.range(0.2, 1.0)).collect();
        let cells = 64.0 * 64.0;
        let total_atoms = s.atoms_per_cell * cells;
        let mut leftover = vec![0.0; ne];
        let mut alloc = vec![vec![0.0; ne]; nc];
        for e in 0..ne {
            let ne_atoms = el[e].share * total_atoms;
            let denom: f64 = (0..nc).map(|c| w[c] * comp[c].count[e] as f64).sum();
            if denom <= 0.0 {
                leftover[e] += ne_atoms;
                continue;
            }
            for c in 0..nc {
                alloc[c][e] = ne_atoms * w[c] * comp[c].count[e] as f64 / denom;
            }
        }
        for c in 0..nc {
            let mut amt = f64::MAX;
            for e in 0..ne {
                if comp[c].count[e] > 0 {
                    amt = amt.min(alloc[c][e] / comp[c].count[e] as f64);
                }
            }
            comp[c].start = amt;
            for e in 0..ne {
                leftover[e] += alloc[c][e] - amt * comp[c].count[e] as f64;
            }
        }
        // reactions, found by listing
        let mut sides: BTreeMap<Vec<u16>, Vec<Vec<usize>>> = BTreeMap::new();
        for a in 0..nc {
            let k: Vec<u16> = comp[a].count.iter().map(|&x| x as u16).collect();
            sides.entry(k).or_default().push(vec![a]);
            for b in a..nc {
                let k: Vec<u16> = (0..ne).map(|e| (comp[a].count[e] + comp[b].count[e]) as u16).collect();
                sides.entry(k).or_default().push(vec![a, b]);
            }
        }
        let hs = |v: &Vec<usize>| -> f64 { v.iter().map(|&c| comp[c].h).sum() };
        let mut reac = Vec::new();
        for (_, list) in sides.iter() {
            for i in 0..list.len() {
                for k in (i + 1)..list.len() {
                    let (x, y) = (&list[i], &list[k]);
                    if x.iter().any(|c| y.contains(c)) {
                        continue;
                    }
                    let q = hs(x) - hs(y);
                    let b = d.range(0.0, s.barrier_hi);
                    if q >= 0.0 {
                        reac.push(Reaction { left: x.clone(), right: y.clone(), q, b });
                    } else {
                        reac.push(Reaction { left: y.clone(), right: x.clone(), q: -q, b });
                    }
                }
            }
        }
        // 11.1 item 2: the ground is ash. Every energy-giving reaction fast enough to run unaided
        // at usual warmth (speed factor >= ash_speed) is run to exhaustion on the dish's stocks.
        let unaided: Vec<usize> = (0..reac.len()).filter(|&r| reac[r].q > 0.0 && Chem::speed(warmth, reac[r].b) >= s.ash_speed).collect();
        let unaided_share = if reac.is_empty() { 0.0 } else { unaided.len() as f64 / reac.len() as f64 };
        let stored_before: f64 = comp.iter().map(|c| c.start * c.h).sum();
        let mut released = 0.0;
        let mut order = unaided.clone();
        order.sort_by(|&a, &b| reac[b].q.partial_cmp(&reac[a].q).unwrap().then(a.cmp(&b)));
        for _pass in 0..1000 {
            let mut changed = false;
            for &r in &order {
                let mut x = f64::MAX;
                for (k, &c) in reac[r].left.iter().enumerate() {
                    let need = if k == 1 && reac[r].left[0] == c { 2.0 } else { 1.0 };
                    x = x.min(comp[c].start / need);
                }
                if x > 1e-9 {
                    for &c in reac[r].left.iter() {
                        comp[c].start -= x;
                    }
                    for &c in reac[r].right.iter() {
                        comp[c].start += x;
                    }
                    released += x * reac[r].q;
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        for c in comp.iter_mut() {
            if c.start < 1e-9 {
                c.start = 0.0;
            }
        }
        // the world's liquid
        let mut liquid = None;
        let mut best = 0.0;
        for (i, c) in comp.iter().enumerate() {
            if c.bulk.melt < warmth && c.bulk.volatile < s.liquid_volatile_max && c.start > best {
                best = c.start;
                liquid = Some(i);
            }
        }
        // 12.2: a compound is harsh when an energy-giving reaction with living matter exists,
        // as harsh as that reaction is fast at body warmth (the usual warmth). SPEC GAP 71: the
        // barrier of each such reaction is rolled like any other; the fastest one counts.
        {
            let hl = energy(&living, &el, &j);
            for x in 0..nc {
                let key: Vec<u16> = (0..ne).map(|e| (comp[x].count[e] + living[e]) as u16).collect();
                let mut h: f64 = 0.0;
                if let Some(list) = sides.get(&key) {
                    for (si, side) in list.iter().enumerate() {
                        if side.contains(&x) {
                            continue;
                        }
                        let q = comp[x].h + hl - side.iter().map(|&c| comp[c].h).sum::<f64>();
                        if q > 0.0 {
                            let mut dd = Draw::new(world, (x * 1000 + si) as u64, 1, p::ROLL);
                            let b = dd.range(0.0, s.barrier_hi);
                            h = h.max(Chem::speed(warmth, b));
                        }
                    }
                }
                comp[x].bulk.harsh = h;
            }
        }
        // 11.1 item 4: vents release the reactants of the most energetic helped-only reaction
        let vent = (0..reac.len()).filter(|&r| reac[r].q > 0.0 && !unaided.contains(&r)).max_by(|&a, &b| reac[a].q.partial_cmp(&reac[b].q).unwrap().then(b.cmp(&a)));
        let living_smell = 1 + d.below(7) as u8;
        let living_bulk = bulk_of(&living, &el);
        let living_ref: f64 = living.iter().enumerate().map(|(e, &k)| k as f64 * el[e].refe).sum();
        let la: u32 = living.iter().map(|&x| x as u32).sum();
        let mut ch = Chem {
            ne,
            nc,
            el,
            j,
            comp,
            reac,
            liquid,
            warmth,
            living,
            living_bulk,
            living_ref,
            living_kg_per_mol: la as f64 * s.atom_kg,
            leftover,
            air_common: vec![],
            unaided,
            unaided_share,
            stored_before,
            ash_released: released,
            vent,
            living_smell,
        };
        // common air compounds and flammability
        let mut air: Vec<usize> = (0..nc).filter(|&c| ch.comp[c].bulk.volatile >= s.volatile_air && ch.comp[c].start > 0.0).collect();
        air.sort_by(|&a, &b| ch.comp[b].start.partial_cmp(&ch.comp[a].start).unwrap().then(a.cmp(&b)));
        air.truncate(2);
        ch.air_common = air.clone();
        for r in ch.reac.iter() {
            if r.left.len() == 2 && r.q > 0.0 && r.b < s.flam_barrier * warmth {
                for &a in air.iter() {
                    if r.left[0] == a && r.left[1] != a {
                        ch.comp[r.left[1]].flammable = true;
                    }
                    if r.left[1] == a && r.left[0] != a {
                        ch.comp[r.left[0]].flammable = true;
                    }
                }
            }
        }
        ch
    }

    /// Speed factor θ²/(θ²+B_eff²).
    #[inline]
    pub fn speed(theta: f64, b_eff: f64) -> f64 {
        let t2 = theta * theta;
        t2 / (t2 + b_eff * b_eff)
    }

    /// Energy of a substance per mol relative to the pool's own energy (H - ref): take-up gain.
    pub fn uptake_gain(&self, c: usize) -> f64 {
        self.comp[c].h - self.comp[c].refe
    }

    /// Energy incomes usable by the starting stocks (after the ash step, with the vents):
    /// helped-only energy-giving reactions whose reactants all exist or are vented. Taking up
    /// never gives energy (11.1 item 3), so the first list is empty by construction.
    pub fn incomes(&self) -> (Vec<usize>, Vec<usize>) {
        let take: Vec<usize> = vec![]; // taking up never gives energy (11.1 item 3, 12.1)
        let vented: Vec<usize> = self.vent.map(|v| self.reac[v].left.clone()).unwrap_or_default();
        let run: Vec<usize> = (0..self.reac.len())
            .filter(|&r| self.reac[r].q > 0.0 && !self.unaided.contains(&r) && self.reac[r].left.iter().all(|&c| self.comp[c].start > 0.0 || vented.contains(&c)))
            .collect();
        (take, run)
    }

    pub fn formula(&self, c: &[u8]) -> String {
        let mut s = String::new();
        for (e, &k) in c.iter().enumerate() {
            if k > 0 {
                s.push((b'A' + e as u8) as char);
                if k > 1 {
                    s.push_str(&k.to_string());
                }
            }
        }
        s
    }

    pub fn comp_name(&self, c: usize) -> String {
        format!("c{}:{}", c, self.formula(&self.comp[c].count))
    }

    /// Reaction graph: share of compounds in no reaction, largest connected group share.
    pub fn graph_stats(&self) -> (f64, f64) {
        let n = self.nc;
        let mut parent: Vec<usize> = (0..n).collect();
        fn find(p: &mut Vec<usize>, x: usize) -> usize {
            let mut r = x;
            while p[r] != r {
                r = p[r];
            }
            let mut y = x;
            while p[y] != r {
                let nx = p[y];
                p[y] = r;
                y = nx;
            }
            r
        }
        let mut inr = vec![false; n];
        for r in &self.reac {
            let all: Vec<usize> = r.left.iter().chain(r.right.iter()).cloned().collect();
            for &c in &all {
                inr[c] = true;
            }
            for w in all.windows(2) {
                let (a, b) = (find(&mut parent, w[0]), find(&mut parent, w[1]));
                if a != b {
                    parent[a] = b;
                }
            }
        }
        let mut size = vec![0usize; n];
        for c in 0..n {
            let r = find(&mut parent, c);
            size[r] += 1;
        }
        let none = inr.iter().filter(|&&x| !x).count() as f64 / n.max(1) as f64;
        let big = *size.iter().max().unwrap_or(&0) as f64 / n.max(1) as f64;
        (none, big)
    }
}
