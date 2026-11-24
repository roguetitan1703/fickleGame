//! The field (spec 8): per cell, compounds in ground and in liquid; one shared box of air;
//! loose matter (elements not in any compound) per cell; light and warmth; marks.

use crate::chem::Chem;
use crate::rng::{p, Draw};
use crate::settings::Settings;

pub const CELL_M: f64 = 10.0;
pub const AIR_HEIGHT: f64 = 10.0;

#[derive(Clone)]
pub struct Field {
    pub n: usize,
    pub nc: usize,
    pub ne: usize,
    pub pond: Vec<bool>,
    pub ground: Vec<f64>,
    pub liquid: Vec<f64>,
    pub air: Vec<f64>,
    pub loose: Vec<f64>, // ne per cell
    pub loose_e: Vec<f64>,
    pub compaction: Vec<f32>,
    pub loosened: Vec<f32>,
    pub active: Vec<usize>, // reactions fast enough to run in the field
}

/// Daylight shape without sin: a parabola over 6..18 h.
pub fn daylight(hour: u64) -> f64 {
    let h = (hour % 24) as f64 + 0.5;
    let x = (h - 12.0) / 6.0;
    (1.0 - x * x).max(0.0)
}

/// Season as a triangle wave in [-1, 1] over a 64-day year.
pub fn season(tick: u64) -> f64 {
    let phase = (tick % (24 * 64)) as f64 / (24.0 * 64.0);
    1.0 - 4.0 * (phase - 0.5).abs()
}

impl Field {
    pub fn new(world: u64, ch: &Chem, s: &Settings, n: usize) -> Field {
        let cells = n * n;
        let nc = ch.nc;
        let ne = ch.ne;
        let mut d = Draw::new(world, 0, 0, p::MAP);
        let mut pond = vec![false; cells];
        let r = (s.pond_share * cells as f64 / 3.14159265).sqrt();
        let cx = d.range(0.3, 0.7) * n as f64;
        let cy = d.range(0.3, 0.7) * n as f64;
        for y in 0..n {
            for x in 0..n {
                let dx = x as f64 + 0.5 - cx;
                let dy = y as f64 + 0.5 - cy;
                if dx * dx + dy * dy <= r * r {
                    pond[y * n + x] = true;
                }
            }
        }
        let np = pond.iter().filter(|&&b| b).count().max(1) as f64;
        // the stocks are rolled for a 64x64 dish; a smaller field (seed-search sandbox) gets
        // the same amounts per cell.
        let scale = cells as f64 / 4096.0;
        let mut f = Field {
            n,
            nc,
            ne,
            pond: pond.clone(),
            ground: vec![0.0; cells * nc],
            liquid: vec![0.0; cells * nc],
            air: vec![0.0; nc],
            loose: vec![0.0; cells * ne],
            loose_e: vec![0.0; cells],
            compaction: vec![0.0; cells],
            loosened: vec![0.0; cells],
            active: vec![],
        };
        // SPEC GAP 4: starting places of the stocks.
        for c in 0..nc {
            let tot = ch.comp[c].start * scale;
            if ch.comp[c].bulk.volatile >= s.volatile_air {
                f.air[c] = tot;
                continue;
            }
            if Some(c) == ch.liquid {
                for i in 0..cells {
                    if pond[i] {
                        f.liquid[i * nc + c] = 0.7 * tot / np;
                    }
                    f.ground[i * nc + c] = 0.3 * tot / cells as f64;
                }
                continue;
            }
            let a = tot / cells as f64;
            let dv = ch.comp[c].bulk.dissolve;
            for i in 0..cells {
                if pond[i] {
                    f.liquid[i * nc + c] = a * dv;
                    f.ground[i * nc + c] = a * (1.0 - dv);
                } else {
                    f.ground[i * nc + c] = a;
                }
            }
        }
        for i in 0..cells {
            for e in 0..ne {
                f.loose[i * ne + e] = ch.leftover[e] * scale / cells as f64;
                f.loose_e[i] += ch.leftover[e] * scale / cells as f64 * ch.el[e].refe;
            }
        }
        // reactions that can matter at all in the field: speed factor at usual warmth above 1e-4.
        // SPEC GAP 5: slower reactions are treated as frozen.
        f.active = (0..ch.reac.len()).filter(|&r| Chem::speed(ch.warmth * 1.3, ch.reac[r].b) > 1e-4).collect();
        f
    }

    #[inline]
    pub fn idx(&self, x: f64, y: f64) -> usize {
        let n = self.n as f64;
        let cx = (x / CELL_M).floor().max(0.0).min(n - 1.0) as usize;
        let cy = (y / CELL_M).floor().max(0.0).min(n - 1.0) as usize;
        cy * self.n + cx
    }

    pub fn warmth(ch: &Chem, s: &Settings, tick: u64) -> f64 {
        ch.warmth * (1.0 + s.season_amp * season(tick)) * (1.0 + s.day_warm_amp * (daylight(tick) - 0.5))
    }

    pub fn light(s: &Settings, tick: u64) -> f64 {
        s.light_peak * daylight(tick) * (1.0 + s.season_amp * season(tick))
    }

    pub fn ground_vol(s: &Settings) -> f64 {
        CELL_M * CELL_M * s.ground_depth
    }
    pub fn pond_vol(s: &Settings) -> f64 {
        CELL_M * CELL_M * s.pond_depth
    }
    pub fn air_vol(&self) -> f64 {
        (self.n * self.n) as f64 * CELL_M * CELL_M * AIR_HEIGHT
    }

    /// Daily field work: reactions, spreading, loose matter settling. Returns heat given off (kJ).
    pub fn day(&mut self, ch: &Chem, s: &Settings, tick: u64) -> f64 {
        let theta = Field::warmth(ch, s, tick);
        let cells = self.n * self.n;
        let nc = self.nc;
        let mut heat = 0.0;
        let airshare = 1.0 / cells as f64;
        // reactions: within each cell's ground and liquid, with the air box present at its share.
        if !self.active.is_empty() {
            let mut air_delta = vec![0.0; nc];
            for i in 0..cells {
                for comp in 0..2 {
                    if comp == 1 && !self.pond[i] {
                        continue;
                    }
                    for &ri in &self.active {
                        let r = &ch.reac[ri];
                        // both directions
                        for dir in 0..2 {
                            let (lhs, rhs, b, q) = if dir == 0 { (&r.left, &r.right, r.b, r.q) } else { (&r.right, &r.left, r.b + r.q, -r.q) };
                            let f = Chem::speed(theta, b);
                            if f < 1e-6 {
                                continue;
                            }
                            let mut rate = s.k_react * 24.0 * f;
                            let mut lim = f64::MAX;
                            for (k, &c) in lhs.iter().enumerate() {
                                let here = if comp == 0 { self.ground[i * nc + c] } else { self.liquid[i * nc + c] };
                                let a = here + (self.air[c] + air_delta[c]) * airshare;
                                let need = if k == 1 && lhs[0] == c { 2.0 } else { 1.0 };
                                lim = lim.min(a / need);
                                rate *= a;
                            }
                            let x = rate.min(lim * 0.5);
                            if x <= 0.0 {
                                continue;
                            }
                            for &c in lhs.iter() {
                                let slot = if comp == 0 { &mut self.ground[i * nc + c] } else { &mut self.liquid[i * nc + c] };
                                if *slot >= x {
                                    *slot -= x;
                                } else {
                                    let rest = x - *slot;
                                    *slot = 0.0;
                                    air_delta[c] -= rest;
                                }
                            }
                            for &c in rhs.iter() {
                                if ch.comp[c].bulk.volatile >= s.volatile_air {
                                    air_delta[c] += x;
                                } else if comp == 0 {
                                    self.ground[i * nc + c] += x;
                                } else {
                                    self.liquid[i * nc + c] += x;
                                }
                            }
                            heat += x * q;
                        }
                    }
                }
            }
            for c in 0..nc {
                self.air[c] = (self.air[c] + air_delta[c]).max(0.0);
            }
        }
        // spreading between neighbours (liquid at `spread`, ground at a tenth of it)
        let n = self.n;
        for (arr, rate, only_pond) in [(0usize, s.spread, true), (1usize, s.spread * 0.1, false)] {
            let mut delta = vec![0.0; cells * nc];
            {
                let a = if arr == 0 { &self.liquid } else { &self.ground };
                for y in 0..n {
                    for x in 0..n {
                        let i = y * n + x;
                        for (nx, ny) in [(x + 1, y), (x, y + 1)] {
                            if nx >= n || ny >= n {
                                continue;
                            }
                            let j = ny * n + nx;
                            if only_pond && !(self.pond[i] && self.pond[j]) {
                                continue;
                            }
                            for c in 0..nc {
                                let fl = rate * 0.25 * (a[i * nc + c] - a[j * nc + c]);
                                delta[i * nc + c] -= fl;
                                delta[j * nc + c] += fl;
                            }
                        }
                    }
                }
            }
            let a = if arr == 0 { &mut self.liquid } else { &mut self.ground };
            for k in 0..cells * nc {
                a[k] += delta[k];
            }
        }
        // loose matter settles into compounds, most stable (lowest H-ref per atom) first.
        // SPEC GAP 6.
        let mut order: Vec<usize> = (0..nc).collect();
        order.sort_by(|&a, &b| {
            let ka = ch.uptake_gain(a) / ch.comp[a].atoms as f64;
            let kb = ch.uptake_gain(b) / ch.comp[b].atoms as f64;
            ka.partial_cmp(&kb).unwrap().then(a.cmp(&b))
        });
        let ne = self.ne;
        for i in 0..cells {
            let tot: f64 = (0..ne).map(|e| self.loose[i * ne + e]).sum();
            if tot <= 1e-12 {
                continue;
            }
            let mut avail: Vec<f64> = (0..ne).map(|e| self.loose[i * ne + e] * s.loose_settle).collect();
            for &c in &order {
                let mut nmol = f64::MAX;
                for e in 0..ne {
                    let k = ch.comp[c].count[e] as f64;
                    if k > 0.0 {
                        nmol = nmol.min(avail[e] / k);
                    }
                }
                if nmol <= 1e-15 || nmol == f64::MAX {
                    continue;
                }
                for e in 0..ne {
                    let k = ch.comp[c].count[e] as f64;
                    avail[e] -= nmol * k;
                    self.loose[i * ne + e] -= nmol * k;
                }
                self.loose_e[i] -= nmol * ch.comp[c].refe;
                heat += nmol * (ch.comp[c].refe - ch.comp[c].h);
                if ch.comp[c].bulk.volatile >= s.volatile_air {
                    self.air[c] += nmol;
                } else if self.pond[i] {
                    self.liquid[i * nc + c] += nmol;
                } else {
                    self.ground[i * nc + c] += nmol;
                }
            }
        }
        heat
    }

    pub fn add_loose(&mut self, i: usize, el: &[f64], energy: f64) {
        for e in 0..self.ne {
            self.loose[i * self.ne + e] += el[e];
        }
        self.loose_e[i] += energy;
    }

    /// Element totals and energy of everything in the field.
    pub fn books(&self, ch: &Chem) -> (Vec<f64>, f64) {
        let mut el = vec![0.0; self.ne];
        let mut en = 0.0;
        let cells = self.n * self.n;
        let nc = self.nc;
        for c in 0..nc {
            let mut amt = self.air[c];
            for i in 0..cells {
                amt += self.ground[i * nc + c] + self.liquid[i * nc + c];
            }
            for e in 0..self.ne {
                el[e] += amt * ch.comp[c].count[e] as f64;
            }
            en += amt * ch.comp[c].h;
        }
        for i in 0..cells {
            for e in 0..self.ne {
                el[e] += self.loose[i * self.ne + e];
            }
            en += self.loose_e[i];
        }
        (el, en)
    }

    /// Dominant compound of a cell compartment (for a cell's features).
    pub fn dominant(&self, i: usize) -> usize {
        let nc = self.nc;
        let src = if self.pond[i] { &self.liquid } else { &self.ground };
        let mut best = 0;
        let mut bv = -1.0;
        for c in 0..nc {
            if src[i * nc + c] > bv {
                bv = src[i * nc + c];
                best = c;
            }
        }
        best
    }
}
