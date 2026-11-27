//! Candidate C7, reckon each option by how much better off it leaves the body (docs/CANDIDATES.md section 17.3), and
//! its variant c7-two (also every ordered pair of the four best single options as one plan). Nothing about worth is
//! stored: the mind learns facts through the shared kit (what a kind gives, where places are and how they refill,
//! how fast each need rises, its pace, the ground it knows) and works each option's worth out afresh at every
//! decision from the needs as they stand. First rewrite (section 19.2): two hours on.
//!
//!   D(h)  = sum of h[n]^2 over all needs but damage + W_D h[2]
//!   h_end = do the option (T minutes at the walking rates, then what it gives), then lie still for the rest of H
//!   h_rest = lie still for the same span, max(T, H); needs held to 0..1 throughout
//!   worth = D(h_rest) - D(h_end) + bonus  (not divided by time)
//!
//! The highest worth is chosen if above REST_D; else it rests. No draw.
//!
//! Readings the builder had to take where 17.3 or 19.2 leave a rule unwritten are marked "UNWRITTEN (literal
//! reading)".

use crate::boundary::*;
use crate::kit::*;
use crate::mind::act;

/// [tune] the weight of damage in the discomfort, which is straight-line in damage.
const W_D: f64 = 2.0;
/// [tune] a block to look at gives E x newness x ybar[n] for energy and water.
const E_LOOK: f64 = 0.3;
/// [tune] the bonus of a block to look at: CUR x newness, in units of D (19.2).
const CUR: f64 = 0.002;
/// [tune] the option aimed at the same thing or place as at the last decision has its worth multiplied by this.
const SAME_AIM: f64 = 1.1;
/// [tune] the rest line: the highest worth is chosen only if above this, in units of D (19.2); else it rests.
const REST_D: f64 = 0.0005;
/// [tune] the span looked ahead, minutes (19.2): do the option, then lie still for the rest of H.
const H_SPAN: f64 = 120.0;
/// An untried kind gives this x ybar[n] for energy and water (17.3; not marked for tuning).
const UNTRIED_SHARE: f64 = 0.6;
/// c7-two: pairs are made of this many best single options.
const PAIR_OF: usize = 4;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Variant {
    /// `c7`: single options
    One,
    /// `c7-two`: also ordered pairs of the four best single options
    Two,
}

impl Variant {
    fn name(self) -> &'static str {
        match self {
            Variant::One => "c7",
            Variant::Two => "c7-two",
        }
    }
}

/// What an option gives, by its kind.
#[derive(Clone, Copy, Debug)]
enum Gives {
    /// a take-in or an approach of a thing: what its kind gives each need (fixed)
    Thing([f64; NN]),
    /// a remembered place for need n: sureness x min(stock, need then) (19.2)
    Place { n: usize, s: f64, stock: f64 },
    /// a block to look at: E x newness x ybar[n] for energy and water, and a bonus CUR x newness
    Look { newness: f64 },
}

/// One option as C7 reckons it.
#[derive(Clone, Copy, Debug)]
struct Cand {
    /// index into the option list (the kit's options, then the looks)
    oi: usize,
    gives: Gives,
    /// where the option's target is, in the own measure (the thing, the place, the block's centre)
    at: (f64, f64),
    /// a take-in of a thing in reach (no walk)
    takein: bool,
    /// cells from where the animal stands to the target (a thing: its sensed distance)
    cells: f64,
    /// a thing of a kind never taken in (its gives come from the born guess; for the cause's kind only)
    untried: bool,
    /// aimed at the same thing or place as at the last decision
    same: bool,
}

/// One option or plan worked out: its minutes T, the needs once it is done (after the walk and what it gives, before
/// lying still for the rest of H), and its bonus.
#[derive(Clone, Copy)]
struct Reckon {
    t: f64,
    h_done: [f64; NN],
    bonus: f64,
}

/// A need held to 0..1.
fn hold(x: f64) -> f64 {
    x.max(0.0).min(1.0)
}

/// One term of the discomfort: h^2 for every need but damage, W_D h for damage.
fn term(n: usize, x: f64) -> f64 {
    if n == DAMAGE {
        W_D * x
    } else {
        x * x
    }
}

/// D(h) = sum of h[n]^2 over all needs but damage + W_D h[2].
fn discomfort(h: &[f64; NN], meter: &mut Meter) -> f64 {
    meter.add(NN as u64);
    let mut d = 0.0;
    for n in 0..NN {
        d += term(n, h[n]);
    }
    d
}

/// Cells between two points in the own measure (the larger of the two offsets, as the boundary measures distance).
fn cells_between(a: (f64, f64), b: (f64, f64)) -> f64 {
    let dx = (a.0 - b.0) * CELLS_PER_UNIT;
    let dy = (a.1 - b.1) * CELLS_PER_UNIT;
    dx.abs().max(dy.abs())
}

pub struct C7 {
    v: Variant,
    kit: Kit,
    /// decisions made
    count: u64,
    /// TEMPORARY trace (C7_TRACE set): a fresh mind prints its decisions to stderr; a loaded one (the T14 copy) never
    /// does. Not saved; reads nothing the simulation uses.
    trace: bool,
}

impl C7 {
    pub fn new(v: Variant) -> C7 {
        C7 { v, kit: Kit::new(), count: 0, trace: std::env::var("C7_TRACE").is_ok() }
    }

    /// Work out one option from needs `h0`, starting where the animal stands (`from` none) or, for the second part of
    /// a pair, from the point `from` where the first part ends.
    ///
    /// T: 1 for a take-in; cells x pace for a move, plus 1 for each helping expected at the end. Done: h0 + rise_walk x
    /// T, then less what it gives, each need held to 0..1 (19.2: "T minutes at the walking rates, then what it gives").
    /// UNWRITTEN (literal reading): 19.2 says "for each option ... T minutes at the walking rates", so a take-in's one
    /// minute is now reckoned at rise_walk too (17.3 had rise_still for it).
    fn reckon(&self, c: &Cand, h0: &[f64; NN], from: Option<(f64, f64)>, ybar: &[f64; NN], meter: &mut Meter) -> Reckon {
        // cells to walk, and whether this is a take-in where it stands
        let (cells, takein) = match from {
            None => (c.cells, c.takein),
            // UNWRITTEN (literal reading): the second part of a pair is reckoned from where the first ends. An option
            // on a thing is a take-in (1 minute) if the thing is then within 1 cell, else a walk to it of cells x pace
            // plus 1 for its helping, whether the option was a take-in or an approach.
            Some(p) => {
                let d = cells_between(p, c.at);
                match c.gives {
                    Gives::Thing(_) => (d, d <= 1.0),
                    _ => (d, false),
                }
            }
        };
        meter.add(3);
        // UNWRITTEN (literal reading): helpings expected at the end: 1 for a thing (the thing itself) and 1 for a
        // remembered place; none for a block to look at (nothing is known to be there).
        let helpings = match c.gives {
            Gives::Thing(_) | Gives::Place { .. } => 1.0,
            Gives::Look { .. } => 0.0,
        };
        let t = if takein { 1.0 } else { cells * self.kit.pace + helpings };
        let rise = &self.kit.rise_walk;
        // the needs when it gets there (held to 0..1), before what it gives
        let mut h = [0.0; NN];
        for n in 0..NN {
            h[n] = hold(h0[n] + rise[n] * t);
        }
        meter.add(NN as u64);
        let mut bonus = 0.0;
        match c.gives {
            Gives::Thing(g) => {
                for n in 0..NN {
                    h[n] = hold(h[n] - g[n]);
                }
                meter.add(NN as u64);
            }
            Gives::Place { n, s, stock } => {
                // sureness x min(stock, need then)
                let g = s * stock.min(h[n]);
                h[n] = hold(h[n] - g);
                meter.add(2);
            }
            Gives::Look { newness } => {
                for &n in [ENERGY, WATER].iter() {
                    h[n] = hold(h[n] - E_LOOK * newness * ybar[n]);
                }
                bonus = CUR * newness;
                meter.add(3);
            }
        }
        Reckon { t, h_done: h, bonus }
    }

    /// The worth of a plan worked out as `r` from needs h (19.2, two hours on): the span is max(T, H); h_end is the
    /// needs once done, then lying still (rise_still) for the rest of the span; h_rest is h after lying still for the
    /// whole span; needs held to 0..1. worth = D(h_rest) - D(h_end) + bonus. Also each need's share of
    /// D(h_rest) - D(h_end) (for the cause).
    fn worth(&self, h: &[f64; NN], r: &Reckon, meter: &mut Meter) -> (f64, [f64; NN]) {
        let span = r.t.max(H_SPAN);
        let after = span - r.t;
        let mut h_rest = [0.0; NN];
        let mut h_end = [0.0; NN];
        let mut share = [0.0; NN];
        for n in 0..NN {
            h_rest[n] = hold(h[n] + self.kit.rise_still[n] * span);
            h_end[n] = hold(r.h_done[n] + self.kit.rise_still[n] * after);
            share[n] = term(n, h_rest[n]) - term(n, h_end[n]);
        }
        meter.add(4 * NN as u64 + 2);
        let gain = discomfort(&h_rest, meter) - discomfort(&h_end, meter);
        meter.add(2);
        (gain + r.bonus, share)
    }
}

impl Mind for C7 {
    fn name(&self) -> &'static str {
        self.v.name()
    }

    fn decide(&mut self, s: &Senses, last: Option<&Outcome>, _d: &Draws, meter: &mut Meter) -> Choice {
        let mut opts = self.kit.begin(s, last, meter);
        // the kit's round-two upkeep is charged to this mind (17.2)
        meter.add(self.kit.upkeep);
        let looks = self.kit.looks(s, meter);
        let mut h = [0.0; NN];
        for n in 0..NN {
            h[n] = s.needs.get(n).copied().unwrap_or(0.0);
        }
        let (hx, hy) = (s.inner[I_X], s.inner[I_Y]);
        let mut ybar = [0.0; NN];
        ybar[ENERGY] = self.kit.ybar(ENERGY, meter);
        ybar[WATER] = self.kit.ybar(WATER, meter);
        let last_choice = self.kit.last.clone();
        // the options (17.3): take in a thing in reach; approach a sensed thing; go to a remembered place more than 4
        // cells away (the kit's go-tos); go and look at a block; rest. UNWRITTEN (literal reading): no other act of the
        // body (move on, retreat, strike, push, grip, release) is an option of C7, so none is ever chosen.
        let mut cands: Vec<Cand> = Vec::with_capacity(opts.len() + looks.len());
        for (oi, o) in opts.iter().enumerate() {
            meter.add(1);
            let thing = (o.act == act::TAKEIN && o.in_reach) || (o.act == act::APPROACH && !o.in_reach);
            if thing {
                let (sg, ti) = match (o.sign, o.target) {
                    (Some(sg), Some(ti)) => (sg, ti),
                    _ => continue,
                };
                let props = &s.things[ti].props;
                let untried = self.kit.untried(sg);
                // P[n] of its kind (the kit's table, with the wet rule for water); an untried kind 0.6 x ybar[n] for
                // energy and water. Harm by the kit's blame is in P[2] (below 0), so taking it off adds to damage.
                // UNWRITTEN (literal reading): an untried wet thing gives 0.6 x ybar[water] for water, not the wet
                // rule's 0.2 (as section 18 item 3 has it for C3); for the other needs it gives P[n] (0 for a kind
                // never taken in, but for blame).
                let mut g = self.kit.offer(sg, o.wet, meter);
                if untried {
                    g[ENERGY] = UNTRIED_SHARE * ybar[ENERGY];
                    g[WATER] = UNTRIED_SHARE * ybar[WATER];
                    meter.add(2);
                }
                // UNWRITTEN (literal reading): "aimed at the same thing" is the same thing (token) as the act chosen
                // last, whatever the act (so a take-in after an approach of it counts).
                let same = last_choice.as_ref().map_or(false, |l| l.token.is_some() && l.token == o.token);
                // UNWRITTEN (literal reading): an approach ends at the thing's own spot (for the second part of a pair)
                let at = (hx + props[P_EAST] / CELLS_PER_UNIT, hy + props[P_SOUTH] / CELLS_PER_UNIT);
                cands.push(Cand { oi, gives: Gives::Thing(g), at, takein: o.act == act::TAKEIN, cells: props[P_DIST], untried, same });
            } else if o.act == act::GOTO && o.goto_need.is_some() {
                let n = o.goto_need.unwrap();
                // UNWRITTEN (literal reading): stock is read at the decision ("now" is the decision's time), not at the
                // time the animal would arrive
                let stock = self.kit.place_of(o).map_or(0.0, |p| p.stock(s.tick));
                meter.add(3);
                let same = last_choice.as_ref().map_or(false, |l| l.act == act::GOTO && l.goto_need == Some(n) && l.goto_at == Some(o.goto_at));
                let cells = cells_between((hx, hy), o.goto_at);
                cands.push(Cand { oi, gives: Gives::Place { n, s: o.goto_strength, stock }, at: o.goto_at, takein: false, cells, untried: false, same });
            }
        }
        for l in looks.iter() {
            let oi = opts.len();
            opts.push(l.opt());
            let same = last_choice.as_ref().map_or(false, |x| x.look == Some(l.block));
            cands.push(Cand { oi, gives: Gives::Look { newness: l.newness }, at: block_centre(l.block), takein: false, cells: l.cells, untried: false, same });
        }
        // each single option worked out
        let mut singles: Vec<(f64, [f64; NN], Reckon)> = Vec::with_capacity(cands.len());
        for c in cands.iter() {
            let r = self.reckon(c, &h, None, &ybar, meter);
            let (mut w, share) = self.worth(&h, &r, meter);
            if c.same {
                w *= SAME_AIM;
                meter.add(1);
            }
            singles.push((w, share, r));
        }
        // the best single option; UNWRITTEN (literal reading): equal worths go to the first in the list (the body's
        // options in its order, then the kit's go-tos, then the blocks to look at), as "no draw" says nothing of ties
        let mut best: Option<usize> = None;
        for i in 0..singles.len() {
            meter.add(1);
            if best.map_or(true, |b| singles[i].0 > singles[b].0) {
                best = Some(i);
            }
        }
        // (the candidate the animal does now, the plan's worth, its shares by need, its bonus)
        let mut pick: Option<(usize, f64, [f64; NN], f64)> = best.map(|b| (b, singles[b].0, singles[b].1, singles[b].2.bonus));
        if self.v == Variant::Two && singles.len() >= 2 {
            // c7-two: every ordered pair of the four best single options as one plan: first, then second from where
            // the first ends; T and what is given both summed. UNWRITTEN (literal readings): the four best are by
            // worth after the same-aim factor; rest is not one of them; an option is not paired with itself; the
            // second part is reckoned from the needs the first leaves (so a place's "need then" is the need at the
            // second arrival); both bonuses count; the pair's worth is multiplied by 1.1 when its first part is the
            // option aimed at the same thing or place as last time; a pair wins only if its worth is above the best
            // single option's (ties to the single).
            let mut order: Vec<usize> = (0..singles.len()).collect();
            order.sort_by(|&a, &b| singles[b].0.partial_cmp(&singles[a].0).unwrap().then(a.cmp(&b)));
            meter.add(singles.len() as u64 * 2);
            order.truncate(PAIR_OF);
            for &i in order.iter() {
                for &j in order.iter() {
                    if i == j {
                        continue;
                    }
                    // 19.2: the pair on the same span: both parts done, then lying still for the rest of H (the span is
                    // the pair's T if that is over H)
                    let r1 = singles[i].2;
                    let r2 = self.reckon(&cands[j], &r1.h_done, Some(cands[i].at), &ybar, meter);
                    let r = Reckon { t: r1.t + r2.t, h_done: r2.h_done, bonus: r1.bonus + r2.bonus };
                    let (mut w, share) = self.worth(&h, &r, meter);
                    if cands[i].same {
                        w *= SAME_AIM;
                        meter.add(1);
                    }
                    meter.add(1);
                    if pick.map_or(true, |p| w > p.1) {
                        pick = Some((i, w, share, r.bonus));
                    }
                }
            }
        }
        // choice: the highest worth, if above REST_D; else rest. UNWRITTEN (literal reading, kept from 17.3): the 1.1
        // for the same aim multiplies the worth whatever its sign (a worth below 0 is made lower).
        let rest = opts.iter().position(|o| o.act == act::REST);
        let (chosen, cause) = match pick {
            Some((ci, w, share, bonus)) if w > REST_D || rest.is_none() => {
                let c = &cands[ci];
                // the cause (T14): the need with the largest share of D(h_rest) - D(h_end); for a block chosen on its
                // bonus, no need. UNWRITTEN (literal reading): a block is "chosen on its bonus" when the bonus is
                // larger than every need's share. The kind (reporting only, 3.6): newness for a block, the born guess
                // (inborn) for an untried thing, learned for a tried thing or a place; carrying on never, the 1.1
                // being a tenth of the worth at most.
                let mut top = 0.0;
                for n in 0..NN {
                    top = if share[n] > top { share[n] } else { top };
                }
                meter.add(NN as u64);
                let on_bonus = matches!(c.gives, Gives::Look { .. }) && bonus > top;
                let per = if on_bonus { [0.0; NN] } else { share };
                let kind = match c.gives {
                    Gives::Look { .. } => K_NEWNESS,
                    Gives::Thing(_) if c.untried => K_INBORN,
                    _ => K_LEARNED,
                };
                let mut cs = cause(&per, Parts::default(), w);
                cs.kind = kind;
                (c.oi, cs)
            }
            // UNWRITTEN (literal reading): resting because nothing is worth more than REST_D names no need (its own
            // D(h_rest) - D(h_end) is 0 for every need); kind other
            _ => (rest.unwrap_or(0), Cause { need: None, kind: K_OTHER, strength: 0.0 }),
        };
        if self.trace {
            // TEMPORARY trace (C7_TRACE, to be taken out): D line (the decision), O lines (each option: gain is
            // D(h_rest) - D(h_end) over the span, worth after the 1.1), S line (learned values; each place's cap,
            // emptied, rate and stock)
            let mut dm = Meter::default();
            let kind_of = |c: &Cand| -> String {
                match c.gives {
                    Gives::Thing(_) => {
                        let o = &opts[c.oi];
                        let sg = o.sign.unwrap_or((0, 0));
                        format!("{} sign {}/{}{}", if c.takein { "takein" } else { "approach" }, sg.0, sg.1, if o.wet { " wet" } else { "" })
                    }
                    Gives::Place { n, .. } => format!("place need {}", n),
                    Gives::Look { .. } => "look".to_string(),
                }
            };
            let ck = cands.iter().find(|c| c.oi == chosen).map_or("rest".to_string(), |c| kind_of(c));
            let (lei, lwi, lmin) = last.map_or((0.0, 0.0, 0), |o| (o.energy_in, o.water_in, o.minutes));
            let lact = last_choice.as_ref().map_or(255, |l| l.act);
            eprintln!(
                "C7T D tick {} chose {} | needs {:.4} {:.4} {:.4} {:.4} {:.4} {:.4} {:.4} | at {:.4} {:.4} | last act {} ein {:.2} win {:.4} min {}",
                s.tick, ck, h[0], h[1], h[2], h[3], h[4], h[5], h[6], hx, hy, lact, lei, lwi, lmin
            );
            for (i, c) in cands.iter().enumerate() {
                let r = &singles[i].2;
                let (w0, _) = self.worth(&h, r, &mut dm);
                eprintln!(
                    "C7T O tick {} {} | cells {:.2} | T {:.3} | gain {:.6} | bonus {:.6} | worth {:.7}{}{}",
                    s.tick,
                    kind_of(c),
                    c.cells,
                    r.t,
                    w0 - r.bonus,
                    r.bonus,
                    singles[i].0,
                    if c.same { " same" } else { "" },
                    if c.oi == chosen { " CHOSEN" } else { "" }
                );
            }
            let k = &self.kit;
            let mut st = format!(
                "C7T S tick {} | still {:.7} {:.7} {:.7} {:.7} | walk {:.7} {:.7} {:.7} {:.7} | pace {:.4} | ybar {:.5} {:.5} | places",
                s.tick, k.rise_still[0], k.rise_still[1], k.rise_still[3], k.rise_still[6], k.rise_walk[0], k.rise_walk[1], k.rise_walk[3], k.rise_walk[6], k.pace, ybar[ENERGY], ybar[WATER]
            );
            for n in 0..NN {
                for p in k.places[n].iter() {
                    let em = p.emptied.map_or("-".to_string(), |e| format!("{}", e));
                    let rt = match p.rate {
                        Some(r) => format!("{:.6}", r),
                        None => format!("born {:.6}", p.rate_now()),
                    };
                    st.push_str(&format!(
                        " [{} s {:.3} cap {:.4} emptied {} rate {} stock {:.4} c {:.1}]",
                        n,
                        p.s,
                        p.cap,
                        em,
                        rt,
                        p.stock(s.tick),
                        cells_between((hx, hy), (p.x, p.y))
                    ));
                }
            }
            let ed = |e: Option<f64>| e.map_or("-".to_string(), |v| format!("{:.4}", v));
            st.push_str(&format!(" | edge L {} R {} U {} D {}", ed(k.edge[EDGE_LEFT]), ed(k.edge[EDGE_RIGHT]), ed(k.edge[EDGE_UP]), ed(k.edge[EDGE_DOWN])));
            st.push_str(" | cues");
            for (sg, cu) in k.cues.iter() {
                st.push_str(&format!(" [{}/{} n {} E {:.4} W {:.4} D {:.4}]", sg.0, sg.1, cu.n, cu.p[ENERGY], cu.p[WATER], cu.p[DAMAGE]));
            }
            eprintln!("{}", st);
        }
        let o = opts[chosen].clone();
        if let Some(b) = o.look {
            self.kit.mark_look(b);
        }
        self.kit.chose(s, &o);
        self.count += 1;
        Choice { which: o.which, cause }
    }

    fn save(&self) -> Vec<u8> {
        let mut v = header(self.v.name());
        put_u64(&mut v, self.count);
        self.kit.save_into(&mut v);
        v
    }

    fn load(bytes: &[u8]) -> Self {
        // the variant is the name the saved bytes begin with
        let n = bytes[0] as usize;
        let v = match &bytes[1..1 + n] {
            b"c7" => Variant::One,
            b"c7-two" => Variant::Two,
            _ => panic!("saved bytes are not of a C7 mind"),
        };
        let mut r = Reader::new(body_of(v.name(), bytes));
        let count = r.u64();
        let kit = Kit::load_from(&mut r);
        C7 { v, kit, count, trace: false }
    }

    fn size_bytes(&self) -> usize {
        self.save().len()
    }
}

/// A mind from what `save` gave (the variant is read from the name it begins with), for `boundary::load_named`.
pub fn load(bytes: &[u8]) -> Box<dyn Mind> {
    Box::new(<C7 as Mind>::load(bytes))
}
