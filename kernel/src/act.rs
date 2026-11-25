//! Section 4 (perceiving, choosing, learning, watching, signals) and section 5 (meetings).

use crate::chem::*;
use crate::field::CELL_M;
use crate::mind::*;
use crate::recipe::*;
use crate::rng::{h4, p};
use crate::world::*;
use std::io::Write;

fn size_class(ratio: f64) -> u8 {
    if ratio < 0.1 {
        1
    } else if ratio < 0.5 {
        2
    } else if ratio < 2.0 {
        3
    } else if ratio < 10.0 {
        4
    } else {
        5
    }
}

pub fn signature(l: &Look) -> u32 {
    let q = |x: f64| ((x * 8.0) as u32).min(7);
    let mut b = 0u32;
    let mut m = 1e-6;
    while m < l.mass && b < 15 {
        m *= 4.0;
        b += 1;
    }
    q(l.colour[0]) | q(l.colour[1]) << 3 | q(l.colour[2]) << 6 | (l.smell as u32) << 9 | b << 13
}

struct Opt {
    act: u8,
    part: usize,
    mark: u32,
    tgt: Tgt,
    tfb: u32,
}

impl World {
    pub fn feel_class(&self, hard: f64) -> u8 {
        let lh = self.ch.living_bulk.hardness;
        if hard < 0.5 * lh {
            1
        } else if hard < 2.0 * lh {
            2
        } else {
            3
        }
    }

    fn cell_fb(&self, c: usize) -> u32 {
        let dom = self.f.dominant(c);
        Fb { size: 5, motion: 1, colour: hue_class(&self.ch.comp[dom].bulk.colour), smell: 0, sound: 0, feel: if self.f.pond[c] { 1 } else { 2 }, treat: 0 }.pack()
    }

    fn max_reach(life: &Life) -> f64 {
        life.pr.parts.iter().filter(|p| p.present).map(|p| p.reach).fold(0.0, f64::max)
    }

    /// Features of thing j as seen by `me`.
    fn fb_of(&mut self, me: usize, life: &Life, j: usize, dist: f64) -> Option<(u32, bool, u32)> {
        let my = self.look(me).clone();
        let lj = self.look(j).clone();
        let r = life.pr.sense;
        let reach = World::max_reach(life) + my.radius;
        let seen = r[0] > 0.0 && dist <= r[0] + lj.radius;
        let smelled = lj.smell > 0 && dist <= r[2];
        let sig = self.things[j].signal;
        let recent = sig.0 > 0 && self.tick.saturating_sub(sig.2) < 24;
        let heard = recent && ((sig.1 == 0 && dist <= r[1]) || (sig.1 == 1 && seen) || (sig.1 == 2 && dist <= r[2]));
        let touched = dist <= reach + lj.radius + r[3];
        if !(seen || smelled || heard || touched) {
            return None;
        }
        let mut f = Fb::default();
        if seen || touched {
            f.size = size_class(lj.mass / my.mass.max(1e-12));
        }
        let t = &self.things[j];
        if seen {
            let sp = (t.vx * t.vx + t.vy * t.vy).sqrt();
            f.motion = if sp < 0.01 {
                1
            } else {
                let dx = self.things[me].x - t.x;
                let dy = self.things[me].y - t.y;
                let dd = (dx * dx + dy * dy).sqrt().max(1e-9);
                if (t.vx * dx + t.vy * dy) / (sp * dd) > 0.7 {
                    4
                } else if sp < 30.0 {
                    2
                } else {
                    3
                }
            };
            f.colour = hue_class(&lj.colour);
        }
        if smelled {
            f.smell = lj.smell;
        }
        if heard {
            f.sound = sig.0;
        }
        if touched {
            f.feel = self.feel_class(lj.hard);
        }
        let s = signature(&lj);
        let living = t.life.is_some();
        if living && (seen || smelled) {
            f.treat = life.others.treat(s);
        }
        let like = living && hue_class(&lj.colour) == hue_class(&my.colour) && lj.smell == my.smell && f.size == 3;
        Some((f.pack(), like, s))
    }

    pub fn perceive(&mut self, i: usize, life: &mut Life) {
        let (x, y) = (self.things[i].x, self.things[i].y);
        let my_r = self.look(i).radius;
        let r = life.pr.sense;
        let reach = World::max_reach(life) + my_r + r[3];
        let maxr = r[0].max(r[1]).max(r[2]).max(reach).max(1.0);
        let n = self.f.n as i64;
        let cr = (maxr / CELL_M).ceil() as i64;
        let cx = (x / CELL_M) as i64;
        let cy = (y / CELL_M) as i64;
        let mut cand: Vec<(usize, f64)> = Vec::new();
        for gy in (cy - cr).max(0)..=(cy + cr).min(n - 1) {
            for gx in (cx - cr).max(0)..=(cx + cr).min(n - 1) {
                for &j in &self.grid[(gy * n + gx) as usize] {
                    let j = j as usize;
                    if j == i || self.things[j].gone || self.things[j].held_by != 0 {
                        continue;
                    }
                    let dx = self.things[j].x - x;
                    let dy = self.things[j].y - y;
                    let d = (dx * dx + dy * dy).sqrt();
                    if d <= maxr + 1.0 {
                        cand.push((j, d));
                    }
                }
            }
        }
        let mut seen: Vec<Seen> = Vec::new();
        for (j, d) in cand {
            if let Some((fb, like, sig)) = self.fb_of(i, life, j, d) {
                let f = Fb::unpack(fb);
                let mut sal = 1.0 / (1.0 + d);
                if f.motion >= 2 {
                    sal += 0.5;
                }
                if f.motion == 4 {
                    sal += 1.0;
                }
                if self.things[j].life.is_some() && f.treat == 0 {
                    sal += 0.3;
                }
                seen.push(Seen { tgt: Tgt::Thing(self.things[j].id), fb, dist: d, sal, living_like: like, sig });
            }
        }
        seen.sort_by(|a, b| b.sal.partial_cmp(&a.sal).unwrap().then(a.dist.partial_cmp(&b.dist).unwrap()));
        seen.truncate(8);
        seen.shrink_to_fit(); // the candidate list can hold every record nearby; keep only the 8
        // SPEC GAP 43: there is no act for moving when nothing is sensed (no wandering); a creature
        // that sees nothing can only go to a remembered place.
        // cells: own cell, and the nearest pond cell in sight (SPEC GAP 25)
        let own = self.f.idx(x, y);
        seen.push(Seen { tgt: Tgt::Cell(own), fb: self.cell_fb(own), dist: 0.0, sal: 0.0, living_like: false, sig: 0 });
        if self.ch.liquid.is_some() && !self.f.pond[own] && r[0] > 0.0 {
            let mut best: Option<(usize, f64)> = None;
            let rr = (r[0] / CELL_M).ceil() as i64;
            for gy in (cy - rr).max(0)..=(cy + rr).min(n - 1) {
                for gx in (cx - rr).max(0)..=(cx + rr).min(n - 1) {
                    let c = (gy * n + gx) as usize;
                    if self.f.pond[c] {
                        let dx = (gx as f64 + 0.5) * CELL_M - x;
                        let dy = (gy as f64 + 0.5) * CELL_M - y;
                        let d = (dx * dx + dy * dy).sqrt();
                        if d <= r[0] + CELL_M && best.map(|b| d < b.1).unwrap_or(true) {
                            best = Some((c, d));
                        }
                    }
                }
            }
            if let Some((c, d)) = best {
                seen.push(Seen { tgt: Tgt::Cell(c), fb: self.cell_fb(c), dist: d, sal: 0.0, living_like: false, sig: 0 });
            }
        }
        life.seen = seen;
    }

    fn held_fb(&mut self, i: usize, life: &Life) -> u32 {
        if life.held == 0 {
            return 0;
        }
        match self.get(life.held) {
            Some(h) => {
                let my = self.look(i).clone();
                let lh = self.look(h).clone();
                Fb { size: size_class(lh.mass / my.mass.max(1e-12)), motion: 1, colour: hue_class(&lh.colour), smell: lh.smell, sound: 0, feel: self.feel_class(lh.hard), treat: 0 }.pack()
            }
            None => 0,
        }
    }

    /// Marks of this body's parts most like part k (for borrowing at half trust).
    fn alt_marks(&self, i: usize, life: &Life, k: usize) -> Vec<u32> {
        if k == NOPART || k >= life.pr.parts.len() {
            return vec![];
        }
        let mk = self.things[i].parts[k].mark;
        life.pr.parts[k].similar.iter().map(|&j| self.things[i].parts[j].mark).filter(|&m| m != mk).collect()
    }

    /// Change in D if each need level moved by dl, from the levels now (11.3 item 14).
    pub fn delta_d(plan: &crate::recipe::Plan, lv: &[f64; NN], dl: &[f64; NN]) -> f64 {
        let mut d = 0.0;
        for k in 0..NN {
            let (c, w) = plan.needs[k];
            let g0 = (lv[k] - c).max(0.0);
            let g1 = (lv[k] + dl[k] - c).max(0.0);
            d += w * (g1 * g1 - g0 * g0);
        }
        d
    }

    /// Value of an option without curiosity: the D-fall the picture predicts, plus onward value.
    fn value_of(&self, life: &Life, ix: &[(u64, u16)], lv: &[f64; NN], ks: &[Key; 4], alt: &[u32]) -> (f64, Pred) {
        let p = life.pic.predict_ix(ix, ks, alt);
        (-World::delta_d(&life.plan, lv, &p.dl) + p.onward, p)
    }

    /// Best value among meeting options on the given targets, holding `held` (for chains).
    fn best_known(&self, i: usize, life: &Life, lv: &[f64; NN], held: u32, avail: &[u32]) -> f64 {
        let ix = life.pic.index();
        let mut best = 0.0f64; // SPEC GAP 26: doing nothing more is worth 0
        for (k, p) in self.things[i].parts.iter().enumerate() {
            if k >= life.pr.parts.len() || !life.pr.parts[k].present {
                continue;
            }
            for &t in avail {
                for a in [A_STRIKE, A_GRIP, A_TAKEIN] {
                    let ks = keys(a, p.mark, t, held);
                    if life.pic.find_in(&ix, &ks[0]).is_none() && life.pic.find_in(&ix, &ks[1]).is_none() && life.pic.find_in(&ix, &ks[2]).is_none() {
                        continue;
                    }
                    let (v, _) = self.value_of(life, &ix, lv, &ks, &[]);
                    best = best.max(v);
                }
            }
        }
        best
    }

    fn predict_state(held: u32, avail: &[u32], target: u32, change: u8, revealed: u32) -> Option<(u32, Vec<u32>)> {
        let mut a: Vec<u32> = avail.to_vec();
        let rm = |a: &mut Vec<u32>, t: u32| {
            if let Some(k) = a.iter().position(|&x| x == t) {
                a.remove(k);
            }
        };
        match change {
            W_TAKEN => {
                rm(&mut a, target);
                Some((held, a))
            }
            W_OPENED => {
                if revealed != 0 {
                    a.push(revealed);
                }
                Some((held, a))
            }
            W_HELD => {
                rm(&mut a, target);
                Some((target, a))
            }
            W_GONE => {
                if held != 0 {
                    a.push(held);
                }
                Some((0, a))
            }
            _ => None,
        }
    }

    pub fn levels(&self, life: &Life, parts: &[Part]) -> [f64; NN] {
        let mut lv = self.needs(life);
        let mut dmg: f64 = 0.0;
        for p in parts {
            if p.thick > 0.0 && p.tissue_kg() > 0.0 {
                dmg = dmg.max(p.damage / p.thick);
            }
        }
        lv[4] = dmg;
        lv
    }

    pub fn mind_hour(&mut self, i: usize, life: &mut Life) {
        // 11.4 item 21: a thing with no mover and no nerve makes no decisions. SPEC GAP 57: it
        // takes in from its own cell with each lined part every hour (the only meeting it can
        // make in place), with no choosing and no learning.
        if life.pr.mover_kg <= 0.0 && life.pr.nerve_kg <= 0.0 {
            let c = self.f.idx(self.things[i].x, self.things[i].y);
            for k in 0..life.pr.parts.len() {
                if life.pr.parts[k].present && life.pr.parts[k].lining_area > 0.0 {
                    self.meet(i, life, A_TAKEIN, k, Tgt::Cell(c), 0);
                }
            }
            return;
        }
        if life.hurt_now {
            life.hurt_now = false;
            if let Some(c) = life.cur.as_mut() {
                if !is_meeting(c.act) {
                    c.interrupted = true;
                }
            }
            if life.cur.as_ref().map(|c| c.interrupted).unwrap_or(false) {
                self.learn(i, life);
            }
        }
        if life.cur.is_none() {
            self.decide(i, life);
        }
        if life.cur.is_some() {
            self.do_act(i, life);
            let done = {
                let c = life.cur.as_mut().unwrap();
                c.hours_left -= 1.0;
                c.hours_left <= 0.0 || c.interrupted
            };
            if done {
                self.learn(i, life);
            }
        }
    }

    fn decide(&mut self, i: usize, life: &mut Life) {
        let t0 = std::time::Instant::now();
        self.perceive(i, life);
        if crate::rng::prof::on() {
            crate::rng::prof::add(1, t0);
        }
        let lv = self.levels(life, &self.things[i].parts);
        let (d, _, wv) = self.discomfort(life, &self.things[i].parts);
        let calm = (1.0 - wv / self.s.calm_scale).max(0.0);
        let held = self.held_fb(i, life);
        let hab = life.plan.habit.clone();
        let mut opts: Vec<Opt> = Vec::new();
        let moving = life.pr.v_ground > 0.0 || life.pr.v_liquid > 0.0 || life.pr.v_air > 0.0;
        let mut marks: Vec<(usize, u32)> = Vec::new();
        for (k, p) in self.things[i].parts.iter().enumerate() {
            if life.pr.parts[k].present && !marks.iter().any(|m| m.1 == p.mark) {
                marks.push((k, p.mark));
            }
        }
        for s in life.seen.iter() {
            if moving {
                for a in [A_TOWARD, A_AWAY, A_ALONG] {
                    opts.push(Opt { act: a, part: NOPART, mark: 0, tgt: s.tgt, tfb: s.fb });
                }
            }
            for &(k, mk) in &marks {
                let pp = &life.pr.parts[k];
                if pp.push > 0.0 {
                    opts.push(Opt { act: A_STRIKE, part: k, mark: mk, tgt: s.tgt, tfb: s.fb });
                }
                if pp.grip > 0.0 && life.held == 0 {
                    if let Tgt::Thing(_) = s.tgt {
                        opts.push(Opt { act: A_GRIP, part: k, mark: mk, tgt: s.tgt, tfb: s.fb });
                    }
                }
                if pp.lining_vol > 0.0 {
                    opts.push(Opt { act: A_TAKEIN, part: k, mark: mk, tgt: s.tgt, tfb: s.fb });
                }
            }
            if life.held != 0 {
                opts.push(Opt { act: A_RELEASE, part: NOPART, mark: 0, tgt: s.tgt, tfb: s.fb });
            }
        }
        opts.push(Opt { act: A_REST, part: NOPART, mark: 0, tgt: Tgt::None, tfb: 0 });
        if moving {
            opts.push(Opt { act: A_MOVEON, part: NOPART, mark: 0, tgt: Tgt::None, tfb: 0 });
            for r in life.places.rows.iter() {
                opts.push(Opt { act: A_PLACE, part: NOPART, mark: 0, tgt: Tgt::Place(r.0), tfb: r.3 });
            }
        }
        // signals (SPEC GAP 27: colour by exposing a part needs nothing; smell needs an airy inclusion)
        let airy = self.things[i].parts.iter().any(|p| p.comp.iter().any(|&(c, m)| m > 0.0 && self.ch.comp[c].bulk.volatile >= self.s.volatile_air));
        for chn in 0..3u8 {
            let ok = match chn {
                0 => life.pr.soundmaker > 0.0,
                1 => true,
                _ => airy,
            };
            if ok {
                for pat in 0..8u8 {
                    opts.push(Opt { act: A_EMIT + chn * 8 + pat, part: NOPART, mark: 0, tgt: Tgt::None, tfb: 0 });
                }
            }
        }
        let avail: Vec<u32> = life.seen.iter().map(|s| s.fb).collect();
        let ix = life.pic.index();
        let mut scored: Vec<(f64, f64, usize, Pred)> = Vec::with_capacity(opts.len()); // score, value, opt, pred
        let mut best_value = f64::MIN;
        for (oi, o) in opts.iter().enumerate() {
            let held_k = if is_meeting(o.act) || o.act == A_RELEASE { held } else { 0 };
            let ks = keys(o.act, o.mark, o.tfb, held_k);
            let alt = self.alt_marks(i, life, o.part);
            let (v, p) = self.value_of(life, &ix, &lv, &ks, &alt);
            best_value = best_value.max(v);
            let mut sc = v + hab.curiosity * calm / (1.0 + p.tries0);
            sc += (h4(self.code, self.things[i].id, self.tick, p::TIE * 100 + oi as u64) >> 40) as f64 * 1e-18;
            scored.push((sc, v, oi, p));
        }
        // 11.3 item 16: the act just finished takes on a discounted share of the best value known
        // in the situation that resulted.
        if let Some((ks, r)) = life.pending_onward.take() {
            let target = self.s.discount * best_value.max(0.0);
            for k in ks.iter() {
                if let Some(x) = life.pic.find(k) {
                    let e = &mut life.pic.entries[x];
                    e.onward += (r * (target - e.onward as f64)) as f32;
                }
            }
        }
        // 11.3 item 17: looking ahead is a budget of imagined steps, spent on the best options
        // whose entries predict a change in the world. SPEC GAP 58: an imagined step replaces the
        // option's onward value by the discounted best value at the predicted state, if higher;
        // each step costs step_cost x nerve weight.
        let mut spent = 0u8;
        if hab.budget > 0 {
            let mut order: Vec<usize> = (0..scored.len()).collect();
            order.sort_by(|&a, &b| scored[b].0.partial_cmp(&scored[a].0).unwrap().then(a.cmp(&b)));
            for &k in order.iter() {
                if spent >= hab.budget {
                    break;
                }
                let o = &opts[scored[k].2];
                if !is_meeting(o.act) {
                    continue;
                }
                let p = scored[k].3.clone();
                if let Some((h2, a2)) = World::predict_state(held, &avail, o.tfb, p.change, p.revealed) {
                    spent += 1;
                    let nb = self.s.discount * self.best_known(i, life, &lv, h2, &a2);
                    if nb > p.onward {
                        scored[k].0 += nb - p.onward;
                    }
                }
            }
        }
        let mut best = 0usize;
        let mut bs = f64::MIN;
        for (k, x) in scored.iter().enumerate() {
            if x.0 > bs {
                bs = x.0;
                best = k;
            }
        }
        let cost = (self.s.decide_cost * life.pr.nerve_kg * (1.0 + self.s.step_cost * spent as f64)).min(life.e.max(0.0));
        life.e -= cost;
        self.heat_out += cost * self.things[i].n as f64;
        let o = &opts[scored[best].2];
        let hours = match o.act {
            A_TOWARD | A_AWAY | A_ALONG | A_PLACE | A_MOVEON => self.s.move_hours_max,
            A_REST => self.s.rest_hours,
            _ => 1.0,
        };
        let held_k = if is_meeting(o.act) || o.act == A_RELEASE { held } else { 0 };
        life.cur = Some(Cur {
            act: o.act,
            part: o.part,
            tgt: o.tgt,
            key: Key { act: o.act, part: o.mark, target: o.tfb, held: held_k, grain: 0 },
            d_before: d,
            lv_before: lv,
            pred_dd: -scored[best].1 + scored[best].3.onward,
            hours_left: hours,
            interrupted: false,
            change: W_NOTHING,
            revealed: 0,
            tfb: o.tfb,
        });
        let a = (o.act as usize).min(10);
        self.ys.acts[a] += 1;
    }

    fn tgt_pos(&self, t: Tgt) -> Option<(f64, f64, f64)> {
        match t {
            Tgt::Thing(id) => self.get(id).map(|j| (self.things[j].x, self.things[j].y, self.things[j].look.radius)),
            Tgt::Cell(c) => {
                let n = self.f.n;
                Some((((c % n) as f64 + 0.5) * CELL_M, ((c / n) as f64 + 0.5) * CELL_M, 0.0))
            }
            Tgt::Place(p) => Some(((((p % 8) * 8) as f64 + 4.0) * CELL_M, (((p / 8) * 8) as f64 + 4.0) * CELL_M, 0.0)),
            Tgt::None => None,
        }
    }

    fn do_act(&mut self, i: usize, life: &mut Life) {
        let cur = life.cur.clone().unwrap();
        self.things[i].vx = 0.0;
        self.things[i].vy = 0.0;
        match cur.act {
            A_TOWARD | A_AWAY | A_ALONG | A_PLACE => {
                let (tx, ty, tr) = match self.tgt_pos(cur.tgt) {
                    Some(p) => p,
                    None => {
                        life.cur.as_mut().unwrap().hours_left = 0.0;
                        return;
                    }
                };
                let (x, y) = (self.things[i].x, self.things[i].y);
                let cell = self.f.idx(x, y);
                let pr = &life.pr;
                let mut v = if self.f.pond[cell] {
                    // SPEC GAP 28: a body that sinks and has no paddles walks the bottom
                    if pr.v_liquid > 0.0 { pr.v_liquid } else if pr.sinks { pr.v_ground } else { 0.0 }
                } else {
                    pr.v_ground
                };
                let flying = pr.v_air > v;
                if flying {
                    v = pr.v_air;
                }
                if v <= 0.0 {
                    life.cur.as_mut().unwrap().hours_left = 0.0;
                    return;
                }
                let myr = self.things[i].look.radius;
                let (mut dx, mut dy) = (tx - x, ty - y);
                let dist = (dx * dx + dy * dy).sqrt();
                let mut want = match cur.act {
                    A_AWAY => {
                        dx = -dx;
                        dy = -dy;
                        f64::MAX
                    }
                    A_ALONG => {
                        if let Tgt::Thing(id) = cur.tgt {
                            if let Some(j) = self.get(id) {
                                if self.things[j].vx != 0.0 || self.things[j].vy != 0.0 {
                                    dx = self.things[j].vx;
                                    dy = self.things[j].vy;
                                }
                            }
                        }
                        f64::MAX
                    }
                    _ => (dist - myr - tr).max(0.0),
                };
                let dn = (dx * dx + dy * dy).sqrt();
                if dn <= 1e-9 {
                    life.cur.as_mut().unwrap().hours_left = 0.0;
                    return;
                }
                let can = v * 3600.0;
                if want > can {
                    want = can;
                }
                let size = self.size_m() - 0.01;
                let nx = (x + dx / dn * want).max(0.0).min(size);
                let ny = (y + dy / dn * want).max(0.0).min(size);
                let moved = ((nx - x) * (nx - x) + (ny - y) * (ny - y)).sqrt();
                let secs = moved / v;
                let pneed = if flying || self.f.pond[cell] { pr.power } else { (pr.drag * pr.mass * self.s.pull * v).min(pr.power) };
                let cost = (pneed * secs / 1000.0).min(life.e.max(0.0));
                life.e -= cost;
                self.heat_out += cost * self.things[i].n as f64;
                life.tired += self.s.tired_rate * pneed / pr.mass.max(1e-9) * secs / 3600.0;
                self.f.compaction[cell] += (pr.mass * moved) as f32;
                self.things[i].x = nx;
                self.things[i].y = ny;
                self.things[i].vx = nx - x;
                self.things[i].vy = ny - y;
                if cur.act == A_TOWARD || cur.act == A_PLACE {
                    if moved >= (dist - myr - tr).max(0.0) - 1e-6 {
                        life.cur.as_mut().unwrap().hours_left = 0.0;
                    }
                }
            }
            A_MOVEON => {
                // 11.3 item 13: keep going, with drift. SPEC GAP 60: the drift is a sideways
                // nudge of up to a quarter of the heading per hour; with no heading, a direction
                // is drawn from the hash.
                let (x, y) = (self.things[i].x, self.things[i].y);
                let mut d = crate::rng::Draw::new(self.code, self.things[i].id, self.tick, p::MEET * 3);
                let (mut hx, mut hy) = life.heading;
                if hx * hx + hy * hy < 1e-12 {
                    loop {
                        let a = d.range(-1.0, 1.0);
                        let b = d.range(-1.0, 1.0);
                        if a * a + b * b > 1e-6 && a * a + b * b <= 1.0 {
                            hx = a;
                            hy = b;
                            break;
                        }
                    }
                }
                let side = d.range(-0.25, 0.25);
                let (nx0, ny0) = (hx - side * hy, hy + side * hx);
                let n = (nx0 * nx0 + ny0 * ny0).sqrt().max(1e-12);
                hx = nx0 / n;
                hy = ny0 / n;
                let cell = self.f.idx(x, y);
                let pr = &life.pr;
                let mut v = if self.f.pond[cell] { if pr.v_liquid > 0.0 { pr.v_liquid } else if pr.sinks { pr.v_ground } else { 0.0 } } else { pr.v_ground };
                let flying = pr.v_air > v;
                if flying {
                    v = pr.v_air;
                }
                if v > 0.0 {
                    let size = self.size_m() - 0.01;
                    let want = v * 3600.0;
                    let nx = (x + hx * want).max(0.0).min(size);
                    let ny = (y + hy * want).max(0.0).min(size);
                    // at the edge of the dish the heading turns back
                    if nx <= 0.0 || nx >= size {
                        hx = -hx;
                    }
                    if ny <= 0.0 || ny >= size {
                        hy = -hy;
                    }
                    let moved = ((nx - x) * (nx - x) + (ny - y) * (ny - y)).sqrt();
                    let secs = moved / v;
                    let pneed = if flying || self.f.pond[cell] { pr.power } else { (pr.drag * pr.mass * self.s.pull * v).min(pr.power) };
                    let cost = (pneed * secs / 1000.0).min(life.e.max(0.0));
                    life.e -= cost;
                    self.heat_out += cost * self.things[i].n as f64;
                    life.tired += self.s.tired_rate * pneed / pr.mass.max(1e-9) * secs / 3600.0;
                    self.f.compaction[cell] += (pr.mass * moved) as f32;
                    self.things[i].x = nx;
                    self.things[i].y = ny;
                    self.things[i].vx = nx - x;
                    self.things[i].vy = ny - y;
                }
                life.heading = (hx, hy);
            }
            A_REST => {
                life.tired = (life.tired - self.s.tired_rest).max(0.0);
            }
            A_STRIKE | A_GRIP | A_RELEASE | A_TAKEIN => {
                let (chg, rev) = self.meet(i, life, cur.act, cur.part, cur.tgt, cur.tfb);
                let c = life.cur.as_mut().unwrap();
                c.change = chg;
                c.revealed = rev;
            }
            a if a >= A_EMIT => {
                let chn = (a - A_EMIT) / 8;
                let pat = (a - A_EMIT) % 8;
                self.things[i].signal = (pat + 1, chn, self.tick);
                // SPEC GAP 29: a signal costs emit_cost hours of resting cost; a smell signal also releases 1e-4 mol of an airy inclusion
                let cost = (self.s.emit_cost * life.pr.rest_w * 3.6).min(life.e.max(0.0));
                life.e -= cost;
                self.heat_out += cost * self.things[i].n as f64;
                if chn == 2 {
                    let vol = self.s.volatile_air;
                    let ch = &self.ch;
                    let mut rel = None;
                    for p in self.things[i].parts.iter_mut() {
                        if let Some(x) = p.comp.iter_mut().find(|x| x.1 > 1e-4 && ch.comp[x.0].bulk.volatile >= vol) {
                            x.1 -= 1e-4;
                            rel = Some(x.0);
                            break;
                        }
                    }
                    if let Some(c) = rel {
                        self.f.air[c] += 1e-4 * self.things[i].n as f64;
                        life.dirty = true;
                    }
                }
            }
            _ => {}
        }
    }

    fn learn(&mut self, i: usize, life: &mut Life) {
        let cur = match life.cur.take() {
            Some(c) => c,
            None => return,
        };
        let lv = self.levels(life, &self.things[i].parts);
        let (d_after, _, wv) = self.discomfort(life, &self.things[i].parts);
        let dd = d_after - cur.d_before;
        let mut dl = [0.0f64; NN];
        for k in 0..NN {
            dl[k] = lv[k] - cur.lv_before[k];
        }
        let tick = self.tick;
        let lr = life.plan.habit.lr;
        let ks = keys(cur.key.act, cur.key.part, cur.key.target, cur.key.held);
        let mut was_new = false;
        let mut rate0 = 0.0;
        // 11.3 item 15: each experience updates the entry at all four grains
        for (g, k) in ks.iter().enumerate() {
            if let Some(x) = life.pic.slot(*k, tick) {
                let e = &mut life.pic.entries[x];
                if g == 0 && e.tries == 0.0 && !e.watched && !e.sketch {
                    was_new = true;
                }
                let surprise = if e.var > 0.0 { ((dd - cur.pred_dd).abs() / e.var as f64).min(10.0) } else { 0.0 };
                let r = (lr.max(1.0 / (e.tries as f64 + 1.0)) * (1.0 + surprise)).min(1.0); // SPEC GAP 30
                for n in 0..NN {
                    e.dl[n] += (r * (dl[n] - e.dl[n] as f64)) as f32;
                }
                e.var += (r * ((dd - cur.pred_dd).abs() - e.var as f64)) as f32;
                e.tries += 1.0;
                e.change[cur.change as usize] += 1.0;
                if cur.change == W_OPENED && cur.revealed != 0 {
                    e.revealed = cur.revealed;
                }
                e.last = tick;
                e.conf = (e.conf + 0.1).min(1.0);
                if g == 0 {
                    rate0 = r;
                }
            }
        }
        // onward value is filled in at the next decision, from what is known then (item 16)
        life.pending_onward = Some((ks, rate0));
        if was_new {
            life.unfam = (life.unfam - self.s.unfam_drop).max(0.0);
        }
        let place = self.place_of(self.things[i].x, self.things[i].y);
        life.places.note(place, dd, cur.tfb, tick);
        let mut company = false;
        for s in life.seen.iter() {
            if let Tgt::Thing(_) = s.tgt {
                if s.sig != 0 {
                    life.others.note(s.sig, dd, tick);
                }
                if s.living_like {
                    company = true;
                }
            }
        }
        // being alone: SPEC GAP 32, judged from the last look around, per act
        if company {
            life.alone = (life.alone - self.s.alone_drop).max(0.0);
        } else {
            life.alone = (life.alone + self.s.alone_rise).min(1.0);
        }
        if is_meeting(cur.act) {
            life.meets += 1;
            let mover = is_mover(&life.pr);
            if mover && life.meet_fell.len() < 4000 {
                // 11.4 item 23: with the needs' level at the time (weighted worst need, bucketed)
                life.meet_fell.push((life.age as f32, dd < 0.0, crate::proofs::level_bucket(cur.d_before)));
            }
            let rec = MeetRec {
                tick,
                actor: self.things[i].id,
                gen: life.gen,
                lineage: life.lineage,
                cluster: self.cluster_of_plan(life),
                mover,
                cell: self.f.idx(self.things[i].x, self.things[i].y) as u16,
                part: cur.key.part,
                mode: cur.act,
                tfb: cur.tfb,
                held: cur.key.held,
                change: cur.change,
                dd,
                worst_w: wv,
                watched_by: 0,
            };
            if let Some(w) = self.hooks.log.as_mut() {
                let f = Fb::unpack(rec.tfb);
                let _ = writeln!(
                    w,
                    "{}\t{}\t{}\t{}\t{}\t{:08x}\t{}\ts{}m{}c{}o{}n{}f{}t{}\t{:06x}\t{}\t{:.5}",
                    rec.tick, rec.cell % 64, rec.cell / 64, rec.actor, rec.cluster, rec.part, act_name(rec.mode), f.size, f.motion, f.colour, f.smell, f.sound, f.feel, f.treat, rec.held, CHANGE_NAMES[rec.change as usize], rec.dd
                );
            }
            if self.hooks.keep_meetings {
                self.hooks.meetings.push(rec);
            }
        }
    }

    // ---------------- meetings (section 5) ----------------

    fn part_or(&self, i: usize, k: usize) -> usize {
        if k < self.things[i].parts.len() { k } else { 0 }
    }

    pub fn meet(&mut self, i: usize, life: &mut Life, act: u8, k: usize, tgt: Tgt, tfb: u32) -> (u8, u32) {
        let (x, y) = (self.things[i].x, self.things[i].y);
        let myr = self.look(i).radius;
        // 1. reach
        let (j, dist) = match tgt {
            Tgt::Thing(id) => match self.get(id) {
                Some(j) => {
                    let dx = self.things[j].x - x;
                    let dy = self.things[j].y - y;
                    (Some(j), (dx * dx + dy * dy).sqrt())
                }
                None => return (W_NOTHING, 0),
            },
            Tgt::Cell(c) => {
                if c != self.f.idx(x, y) {
                    // a cell meets only the cell the actor is on
                    return (W_NOTHING, 0);
                }
                (None, 0.0)
            }
            _ => return (W_NOTHING, 0),
        };
        let held_i = if life.held != 0 { self.get(life.held) } else { None };
        let held_len = held_i.map(|h| self.things[h].parts.iter().map(|p| p.len).fold(0.0, f64::max)).unwrap_or(0.0);
        if let Some(j) = j {
            let tr = self.look(j).radius;
            let pr_reach = if k != NOPART && k < life.pr.parts.len() { life.pr.parts[k].reach } else { World::max_reach(life) };
            let extra = if act == A_STRIKE || act == A_RELEASE { held_len } else { 0.0 };
            if dist - myr - tr > pr_reach + extra + 1e-9 {
                return (W_NOTHING, 0);
            }
            if self.things[j].held_by != 0 && self.things[j].held_by != self.things[i].id {
                return (W_NOTHING, 0);
            }
        }
        // 14.4: a record of n_a acting on a record of n_b: p = min(n_a, n_b) pairs meet
        self.pairs = match j {
            Some(j) => self.things[i].n.min(self.things[j].n).max(1),
            None => self.things[i].n,
        };
        static DBG: std::sync::OnceLock<Option<u64>> = std::sync::OnceLock::new();
        if *DBG.get_or_init(|| std::env::var("KBOOKS_TICK").ok().and_then(|x| x.parse::<u64>().ok())) == Some(self.tick) {
            println!("    meet thing {} n {} act {} target {:?} n_t {:?} living_t {:?} inside {:?} held {:?} pairs {}", i, self.things[i].n, act, tgt, j.map(|j| self.things[j].n), j.map(|j| self.things[j].life.is_some()), j.map(|j| self.things[j].inside.len()), held_i.map(|h| (self.things[h].n, self.things[h].life.is_some())), self.pairs);
        }
        let out = match act {
            A_STRIKE => self.strike(i, life, k, j, held_i),
            A_GRIP => self.grip(i, life, k, j.unwrap()),
            A_RELEASE => self.release(i, life, j, held_i),
            A_TAKEIN => self.take_in(i, life, k, j),
            _ => (W_NOTHING, 0),
        };
        // joined things used in a meeting (proof 8)
        if let Some(h) = held_i {
            if self.things[h].joined {
                self.hooks.joined_used += 1;
            }
        }
        if let Some(j) = j {
            if !self.things[j].gone && self.things[j].joined {
                self.hooks.joined_used += 1;
            }
            // mating: SPEC GAP 33 (any meeting with a ready mate)
            if !self.things[j].gone {
                self.try_mate(i, life, j);
            }
        }
        // SPEC GAP 48: step 6 (heat and reaction between what is now in contact) is not run for
        // meetings; reactions run only in the field and by Run helpers inside a lined part.
        // SPEC GAP 54: marks (compaction, loosening) are recorded but nothing reads them yet.
        // marks: digging loosens the ground
        if j.is_none() && act == A_STRIKE {
            let c = self.f.idx(x, y);
            self.f.loosened[c] += 1.0;
        }
        self.watch(i, life, act, k, tfb, out.0, out.1);
        out
    }

    fn try_mate(&mut self, i: usize, life: &mut Life, j: usize) {
        let b = match &life.plan.brood {
            Some(b) if b.mate => b.clone(),
            _ => return,
        };
        if life.e < b.level * life.pr.ecap {
            return;
        }
        let ok = match &self.things[j].life {
            Some(l) => match &l.plan.brood {
                Some(b2) => b2.mate && l.e >= b2.level * l.pr.ecap,
                None => false,
            },
            None => false,
        };
        if !ok {
            return;
        }
        let pref = life.plan.habit.mate;
        let lj = self.look(j).clone();
        if pref != 0 && hue_class(&lj.colour) != pref {
            return;
        }
        let mrid = self.things[j].life.as_ref().unwrap().rid;
        let rid = life.rid;
        // 14.3/14.4: with a mate, min(n_a, n_b) pairs breed
        let pairs = self.things[i].n.min(self.things[j].n);
        self.bear(i, life, rid, Some(mrid), &b, pairs);
    }

    fn strike(&mut self, i: usize, life: &mut Life, k: usize, j: Option<usize>, held: Option<usize>) -> (u8, u32) {
        let k = self.part_or(i, k);
        let ch = &self.ch;
        let pp = life.pr.parts[k].clone();
        let part = self.things[i].parts[k].clone();
        let (hmass, hlen, hedge, harea, hhard) = match held {
            Some(h) => {
                let t = &self.things[h];
                let big = t.parts.iter().enumerate().max_by(|a, b| a.1.mass(ch).partial_cmp(&b.1.mass(ch)).unwrap()).map(|x| x.0).unwrap_or(0);
                let bp = &t.parts[big];
                (t.parts.iter().map(|p| p.mass(ch)).sum::<f64>(), t.parts.iter().map(|p| p.len).fold(0.0, f64::max), bp.edge, bp.wid * bp.thick, bp.hardness(ch))
            }
            None => (0.0, 0.0, 0.0, 0.0, 0.0),
        };
        let moving = pp.mass + hmass;
        let stroke = part.len + hlen;
        if moving <= 0.0 || pp.push <= 0.0 {
            return (W_NOTHING, 0);
        }
        let tip = (2.0 * pp.push * stroke / moving).sqrt();
        let energy = 0.5 * moving * tip * tip; // J
        let (edge, area, shard) = if held.is_some() { (hedge, harea.max(1e-8), hhard) } else { (part.edge, pp.area.max(1e-8), pp.hard) };
        // 14.4: SPEC GAP 83: the acting record pays per body in proportion p/n_a, as it gains
        let na = self.things[i].n as f64;
        let share = match j {
            Some(j) => self.pairs as f64 / na.max(1.0) * (self.things[j].n >= 1) as u8 as f64,
            None => 1.0,
        };
        let cost = (energy / self.s.strike_eff * self.s.meeting_cost / 1000.0 * share).min(life.e.max(0.0));
        life.e -= cost;
        self.heat_out += cost * na;
        life.tired += self.s.tired_rate * energy / life.pr.mass.max(1e-9);
        let mut j = match j {
            Some(j) => j,
            None => return (W_NOTHING, 0), // striking the ground: a mark only
        };
        let p_pairs = self.pairs;
        let nb = self.things[j].n;
        let np = self.things[j].parts.len();
        if np == 0 {
            return (W_NOTHING, 0);
        }
        // which part is struck: by surface (SPEC GAP 34)
        let surf: Vec<f64> = self.things[j].parts.iter().map(|p| if p.tissue_kg() > 0.0 || !p.comp.is_empty() { p.len * p.wid + 1e-12 } else { 0.0 }).collect();
        let tot: f64 = surf.iter().sum();
        let mut pick = (h4(self.code, self.things[i].id, self.tick, p::MEET) >> 11) as f64 / (1u64 << 53) as f64 * tot;
        let mut tk = 0;
        for (q, s) in surf.iter().enumerate() {
            if pick < *s {
                tk = q;
                break;
            }
            pick -= s;
        }
        let tp = self.things[j].parts[tk].clone();
        let thard = tp.hardness(ch).max(1.0);
        let depth = energy * (1.0 + edge) / (thard * area);
        let mut change = W_NOTHING;
        let mut revealed = 0;
        // the striker is hurt too if softer than what it hit
        let mut hurt = false;
        if shard < thard {
            let sd = energy * (1.0 + tp.edge) / (shard.max(1.0) * area);
            match held {
                Some(h) => {
                    let big = 0;
                    self.things[h].parts[big].damage += sd;
                }
                None => {
                    self.things[i].parts[k].damage += sd;
                    hurt = true;
                    life.dirty = true;
                }
            }
        }
        // the target: SPEC GAP 35: a part breaks when one strike's depth passes its thickness;
        // damage also adds up (for living bodies: the damage need, and death past the root's thickness)
        let living = self.things[j].life.is_some();
        // 14.4: damage done is spread evenly over the n_b bodies
        self.things[j].parts[tk].damage += depth * p_pairs as f64 / nb as f64;
        if let Some(l) = self.things[j].life.as_mut() {
            l.hurt_now = true;
            l.dirty = true;
            l.last_harsh = false;
        }
        if depth > tp.thick && tp.thick > 0.0 {
            change = W_OPENED;
            // 14.4: p of the target's bodies are opened, killed or split; the record is split so
            // that one record holds exactly those p (bitten-off matter is spread instead, below)
            if p_pairs < nb && !(living && tk != 0) {
                let rest = nb - p_pairs;
                let _ = self.split_off(j, rest);
            }
            if !self.things[j].inside.is_empty() {
                // a case opens: what was inside comes out
                let inside = std::mem::take(&mut self.things[j].inside);
                let (cx, cy) = (self.things[j].x, self.things[j].y);
                let mut first = true;
                for mut t in inside {
                    t.x = cx;
                    t.y = cy;
                    let id = self.add_thing(t);
                    let jj = self.index[&id];
                    let c = self.f.idx(cx, cy);
                    self.grid[c].push(jj as u32);
                    if first {
                        let dx = self.things[jj].x - self.things[i].x;
                        let dy = self.things[jj].y - self.things[i].y;
                        if let Some((fb, _, _)) = self.fb_of(i, life, jj, (dx * dx + dy * dy).sqrt()) {
                            revealed = fb;
                        }
                        first = false;
                    }
                }
                if held.is_some() {
                    let carried = self.hooks.held_since.get(&self.things[held.unwrap()].id).map(|&(hx, hy)| ((hx - cx) * (hx - cx) + (hy - cy) * (hy - cy)).sqrt()).unwrap_or(0.0);
                    self.hooks.strike_open_with_held.push((self.tick, life.gen, carried));
                    self.hooks.opener_ids.push(self.things[i].id);
                }
                self.things[j].parts[tk].damage = 0.0;
                self.things[j].look_dirty = true;
            } else if living && tk == 0 {
                // the root broke: the body dies
                self.kill(j, 4);
            } else if living {
                // a part breaks off as dead matter, and regrows from nothing. 14.4: p parts'
                // matter is bitten off, spread evenly over the n_b bodies.
                let p = self.things[j].parts[tk].clone();
                let (tx, ty) = (self.things[j].x, self.things[j].y);
                let cut = Part { parent: 0, damage: 0.0, ..p };
                let f = p_pairs as f64 / nb as f64;
                {
                    let tp = &mut self.things[j].parts[tk];
                    if f >= 1.0 {
                        tp.tissue = [0.0; NT];
                        tp.comp.clear();
                        tp.damage = 0.0;
                        tp.len = 0.0;
                        tp.wid = 0.0;
                        tp.thick = 0.0;
                    } else {
                        for x in tp.tissue.iter_mut() {
                            *x *= 1.0 - f;
                        }
                        for c in tp.comp.iter_mut() {
                            c.1 *= 1.0 - f;
                        }
                        let sc = crate::rng::cbrt(1.0 - f);
                        tp.len *= sc;
                        tp.wid *= sc;
                        tp.thick *= sc;
                    }
                }
                if let Some(l) = self.things[j].life.as_mut() {
                    l.dirty = true;
                }
                self.things[j].look_dirty = true;
                let mut t = World::new_dead(tx, ty, vec![cut]);
                t.n = p_pairs;
                let id = self.add_thing(t);
                let jj = self.index[&id];
                let c = self.f.idx(tx, ty);
                self.grid[c].push(jj as u32);
            } else if self.things[j].parts.len() > 1 {
                // a dead joined thing comes apart
                let p = self.things[j].parts.remove(tk);
                for q in self.things[j].parts.iter_mut() {
                    q.parent = 0;
                }
                let mut t = World::new_dead(self.things[j].x, self.things[j].y, vec![Part { parent: 0, damage: 0.0, ..p }]);
                t.n = self.things[j].n;
                self.things[j].look_dirty = true;
                let id = self.add_thing(t);
                let jj = self.index[&id];
                let c = self.f.idx(self.things[jj].x, self.things[jj].y);
                self.grid[c].push(jj as u32);
            } else {
                // a one-part dead thing splits in two along its length (SPEC GAP 36)
                let mut a = self.things[j].parts[0].clone();
                a.damage = 0.0;
                a.len *= 0.5;
                for t in a.tissue.iter_mut() {
                    *t *= 0.5;
                }
                for c in a.comp.iter_mut() {
                    c.1 *= 0.5;
                }
                a.extra_e *= 0.5;
                self.things[j].parts[0] = a.clone();
                self.things[j].look_dirty = true;
                let mut t = World::new_dead(self.things[j].x + 0.05, self.things[j].y, vec![a]);
                t.n = self.things[j].n;
                let id = self.add_thing(t);
                let jj = self.index[&id];
                let c = self.f.idx(self.things[jj].x, self.things[jj].y);
                self.grid[c].push(jj as u32);
            }
        } else {
            // a push that does not break moves the target if push beats its weight and hold
            let wt = self.look(j).mass * self.s.pull;
            let hold = if self.things[j].held_by != 0 { f64::MAX } else { 0.0 };
            if pp.push > wt + hold {
                // 14.4: p bodies are moved
                if p_pairs < self.things[j].n {
                    let rest = self.things[j].n - p_pairs;
                    let _ = self.split_off(j, rest);
                }
                let dx = self.things[j].x - self.things[i].x;
                let dy = self.things[j].y - self.things[i].y;
                let dn = (dx * dx + dy * dy).sqrt().max(1e-9);
                let size = self.size_m() - 0.01;
                self.things[j].x = (self.things[j].x + dx / dn * stroke).max(0.0).min(size);
                self.things[j].y = (self.things[j].y + dy / dn * stroke).max(0.0).min(size);
                change = W_MOVED;
            }
        }
        if change == W_NOTHING && hurt {
            change = W_HURT;
        }
        (change, revealed)
    }

    fn grip(&mut self, i: usize, life: &mut Life, k: usize, j: usize) -> (u8, u32) {
        let k = self.part_or(i, k);
        if life.held != 0 || self.things[j].held_by != 0 {
            return (W_NOTHING, 0);
        }
        let g = life.pr.parts[k].grip;
        let w = self.look(j).mass * self.s.pull;
        if g >= w {
            // 14.4: p bodies are held; the rest stay as their own record
            if self.pairs < self.things[j].n {
                let rest = self.things[j].n - self.pairs;
                let _ = self.split_off(j, rest);
            }
            life.held = self.things[j].id;
            self.things[j].held_by = self.things[i].id;
            self.hooks.held_since.insert(self.things[j].id, (self.things[j].x, self.things[j].y));
            return (W_HELD, 0);
        }
        (W_NOTHING, 0)
    }

    fn release(&mut self, i: usize, life: &mut Life, j: Option<usize>, held: Option<usize>) -> (u8, u32) {
        let h = match held {
            Some(h) => h,
            None => {
                life.held = 0;
                return (W_NOTHING, 0);
            }
        };
        life.held = 0;
        self.things[h].held_by = 0;
        self.things[h].x = self.things[i].x;
        self.things[h].y = self.things[i].y;
        if let Some(j) = j {
            if self.things[j].life.is_none() && j != h && !self.things[j].gone {
                // join if the contact is sticky enough for the load, or a keen hard part goes into a softer one.
                // SPEC GAP 37: stickiness x contact area x 1e5 N/m2 against weight; only dead targets join.
                let load = self.look(h).mass * self.s.pull;
                let ch = &self.ch;
                let hp = &self.things[h].parts[0];
                let tp = &self.things[j].parts[0];
                let area = (hp.wid * hp.thick).min(tp.len * tp.wid);
                let stick = hp.sticky(ch).max(tp.sticky(ch)) * area * 1e5;
                let keen = hp.edge > 0.5 && hp.hardness(ch) > tp.hardness(ch);
                let room = self.things[j].parts.len() + self.things[h].parts.len() <= self.s.max_parts as usize;
                // SPEC GAP 37 (completed): only dead things join, the held one as well as the target
                // (a held living thing was joined before and its life's matter was lost)
                if room && (stick >= load || keen) && self.things[h].n == self.things[j].n && self.things[h].life.is_none() && self.things[h].inside.is_empty() {
                    // SPEC GAP 82: joining needs equal counts on both records (one held thing per target)
                    let parts = std::mem::take(&mut self.things[h].parts);
                    for mut p in parts {
                        p.parent = 0;
                        self.things[j].parts.push(p);
                    }
                    self.things[h].gone = true;
                    self.things[j].joined = true;
                    self.things[j].look_dirty = true;
                    return (W_GONE, 0);
                }
            }
        }
        (W_GONE, 0)
    }

    /// Take in: what fits goes into a lined part; helpers act; harm; the rest passes out.
    fn take_in(&mut self, i: usize, life: &mut Life, k: usize, j: Option<usize>) -> (u8, u32) {
        let k = self.part_or(i, k);
        let pp = life.pr.parts[k].clone();
        if pp.lining_vol <= 0.0 {
            return (W_NOTHING, 0);
        }
        let nc = self.ch.nc;
        let (x, y) = (self.things[i].x, self.things[i].y);
        let cell = self.f.idx(x, y);
        let mut tissue = [0.0; NT];
        let mut comp: Vec<(usize, f64)> = Vec::new();
        let mut extra_e = 0.0;
        let mut smell = 0u8;
        match j {
            Some(j) => {
                if !self.things[j].inside.is_empty() {
                    return (W_NOTHING, 0); // sealed
                }
                let width = self.things[i].parts[k].wid;
                let dim = self.look(j).maxdim;
                if dim >= width || self.things[j].held_by != 0 {
                    return (W_NOTHING, 0);
                }
                smell = self.look(j).smell;
                // 14.4: p bodies are swallowed whole; the acting record gains p/n_a of one pair's
                // matter per body
                if self.pairs < self.things[j].n {
                    let rest = self.things[j].n - self.pairs;
                    let _ = self.split_off(j, rest);
                }
                if self.things[j].life.is_some() {
                    self.kill(j, 6);
                }
                let per = self.things[j].n as f64 / self.things[i].n.max(1) as f64;
                let parts = std::mem::take(&mut self.things[j].parts);
                for p in parts {
                    for t in 0..NT {
                        tissue[t] += p.tissue[t] * per;
                    }
                    for (c, m) in p.comp {
                        if self.hooks.trace_on {
                            *self.hooks.trace_in.entry((3, c)).or_insert(0.0) += m * per * self.things[i].n as f64;
                        }
                        comp.push((c, m * per));
                    }
                    extra_e += p.extra_e * per;
                }
                self.things[j].gone = true;
            }
            None => {
                // a mouthful of the cell and of the air (SPEC GAP 38): volume = lining surface x intake
                // per hour (first built per lining volume: a 4 cm blob drew 30 m3 of ground an hour)
                let v = pp.lining_area * self.s.intake;
                let (src_vol, pond) = if self.f.pond[cell] { (crate::field::Field::pond_vol(&self.s), true) } else { (crate::field::Field::ground_vol(&self.s), false) };
                let fr = (v / src_vol).min(0.5);
                let fa = (v / self.f.air_vol()).min(0.5);
                // 12.3: toward the field a lining is selective: only compounds it holds a Take-up,
                // Run or Keep helper for, and take-up compounds only as fast as the pool has room.
                // SPEC GAP 72: Keep helpers count for every lined part of the body; Run helpers
                // draw their reactants; a compound drawn for take-up alone is limited to what the
                // pool's room accepts.
                let mut want = vec![0u8; nc]; // 1 take-up only, 2 run or keep
                if let Some(t) = life.pr.take.get(k) {
                    for c in 0..nc.min(t.len()) {
                        if t[c] > 0.0 {
                            want[c] = 1;
                        }
                    }
                }
                if let Some(pp) = life.plan.parts.get(k) {
                    for &(kind, r, _) in &pp.helpers {
                        if kind == H_RUN {
                            for &c in &self.ch.reac[r].left {
                                want[c] = 2;
                            }
                        }
                    }
                }
                for &(c, _, _) in &life.plan.keeps {
                    want[c] = 2;
                }
                let kpm = self.ch.living_kg_per_mol;
                let body_mol = life.pr.mass / kpm + life.plan.brood.as_ref().map(|b| b.number as f64 * b.young_kg / kpm / self.s.pool_buffer.max(1e-9)).unwrap_or(0.0);
                let na = self.things[i].n as f64;
                for c in 0..nc {
                    if want[c] == 0 {
                        continue;
                    }
                    // 14.1: per body; the cell and the air give n times as much (at most all)
                    let slot_amt = if pond { self.f.liquid[cell * nc + c] } else { self.f.ground[cell * nc + c] };
                    let mut m = (slot_amt * fr).min(slot_amt / na);
                    let mut a = (self.f.air[c] * fa).min(self.f.air[c] / na);
                    if want[c] == 1 {
                        let mut room = 0.0f64;
                        for e in 0..self.ch.ne {
                            let lc = self.ch.living[e] as f64;
                            let cc = self.ch.comp[c].count[e] as f64;
                            if lc > 0.0 && cc > 0.0 {
                                room = room.max((self.s.pool_buffer * body_mol * lc - life.pool[e]).max(0.0) / cc);
                            }
                        }
                        let tot = m + a;
                        if tot > room && tot > 0.0 {
                            m *= room / tot;
                            a *= room / tot;
                        }
                    }
                    if pond {
                        self.f.liquid[cell * nc + c] -= m * na;
                    } else {
                        self.f.ground[cell * nc + c] -= m * na;
                    }
                    self.f.air[c] -= a * na;
                    if self.hooks.trace_on {
                        *self.hooks.trace_in.entry((if pond { 1 } else { 0 }, c)).or_insert(0.0) += m * na;
                        *self.hooks.trace_in.entry((2, c)).or_insert(0.0) += a * na;
                    }
                    if m + a > 0.0 {
                        comp.push((c, m + a));
                    }
                }
            }
        }
        let got = self.digest(i, life, k, tissue, comp, extra_e, cell);
        if j.is_some() {
            life.takes_by_smell.push((self.tick, smell));
            if got.1 {
                life.harsh_meals.push((self.tick, smell));
            }
        }
        if let Some(jj) = j {
            let _ = jj;
            return (W_TAKEN, 0);
        }
        (if got.0 > 0.0 { W_TAKEN } else { W_NOTHING }, 0)
    }

    /// Helpers act on what was taken in. Returns (energy gained, harmed by harshness).
    fn digest(&mut self, i: usize, life: &mut Life, k: usize, mut tissue: [f64; NT], comp: Vec<(usize, f64)>, mut extra_e: f64, cell: usize) -> (f64, bool) {
        let plan = life.plan.clone();
        let ch_ne = self.ch.ne;
        let nc = self.ch.nc;
        let kpm = self.ch.living_kg_per_mol;
        let mut gained = 0.0;
        let mut harmed = false;
        // tissues: take up
        let lined = k < self.things[i].parts.len() && self.things[i].parts[k].tissue[T_LINING] > 0.0;
        for t in 0..NT {
            if tissue[t] <= 0.0 {
                continue;
            }
            let s = if lined { life.pr.take.get(k).and_then(|v| v.get(nc + t)).copied().unwrap_or(0.0) } else { 0.0 };
            if s <= 0.0 {
                continue;
            }
            let kg = tissue[t] * s;
            tissue[t] -= kg;
            let mol = kg / kpm;
            for e in 0..ch_ne {
                life.pool[e] += mol * self.ch.living[e] as f64;
            }
            // 11.1 item 3: breaking down tissue gives back a share of its build cost; the rest is heat
            let full = kg * build_cost(&self.s, t);
            let g = full * self.s.tissue_return;
            self.heat_out += (full - g) * self.things[i].n as f64;
            life.e += g;
            gained += g;
            life.gained_tissue += g;
            if t == T_STORE && extra_e > 0.0 {
                let ee = extra_e * s;
                extra_e -= ee;
                life.e += ee;
                gained += ee;
                life.gained_tissue += ee;
            }
        }
        // compounds
        let mut amt = vec![0.0; nc];
        for (c, m) in comp {
            amt[c] += m;
        }
        for c in 0..nc {
            if amt[c] <= 0.0 {
                continue;
            }
            let s = if lined { life.pr.take.get(k).and_then(|v| v.get(c)).copied().unwrap_or(0.0) } else { 0.0 };
            if s <= 0.0 {
                continue;
            }
            let mut mol = amt[c] * s;
            // SPEC GAP 39 (revised): the pool holds up to pool_buffer x the body's own formula
            // (plus one brood); a helper takes up only while some living element it brings has
            // room. A first version took up regardless and passed the surplus out, paying for
            // elements it threw away.
            let room_mol = {
                let body_mol = life.pr.mass / kpm + plan.brood.as_ref().map(|b| b.number as f64 * b.young_kg / kpm / self.s.pool_buffer.max(1e-9)).unwrap_or(0.0);
                let mut best = 0.0f64;
                for e in 0..ch_ne {
                    let lc = self.ch.living[e] as f64;
                    let cc = self.ch.comp[c].count[e] as f64;
                    if lc > 0.0 && cc > 0.0 {
                        let keep = self.s.pool_buffer * body_mol * lc;
                        best = best.max((keep - life.pool[e]).max(0.0) / cc);
                    }
                }
                best
            };
            mol = mol.min(room_mol);
            let g = self.ch.uptake_gain(c);
            if g < 0.0 {
                // building blocks must be paid for; SPEC GAP 22d: like growth, only from energy
                // above 30% of capacity (paying down to nothing starved every newborn by dawn)
                mol = mol.min((life.e - 0.3 * life.pr.ecap).max(0.0) / -g);
            }
            amt[c] -= mol;
            for e in 0..ch_ne {
                life.pool[e] += mol * self.ch.comp[c].count[e] as f64;
            }
            // 12.1: free when the compound is as rich as living matter or richer; the surplus is heat
            if g > 0.0 {
                self.heat_out += mol * g * self.things[i].n as f64;
            } else {
                life.e += mol * g;
            }
        }
        // run reactions (the energy-giving direction)
        for (kind, r, a) in plan.parts.get(k).map(|p| p.helpers.clone()).unwrap_or_default() {
            if kind != H_RUN || !lined {
                continue;
            }
            let s = a / (a + self.s.helper_half);
            let re = self.ch.reac[r].clone();
            let mut lim = f64::MAX;
            for (q, &c) in re.left.iter().enumerate() {
                let need = if q == 1 && re.left[0] == c { 2.0 } else { 1.0 };
                lim = lim.min(amt[c] / need);
            }
            let x = lim * (s * self.s.k_react_in_body).min(1.0);
            if x <= 0.0 {
                continue;
            }
            for &c in &re.left {
                amt[c] -= x;
            }
            for &c in &re.right {
                amt[c] += x;
            }
            let keep = x * re.q * self.s.run_keep;
            if self.hooks.trace_on {
                let e = self.hooks.trace_run.entry(r).or_insert((0.0, 0.0));
                e.0 += x * self.things[i].n as f64;
                e.1 += keep * self.things[i].n as f64;
            }
            life.e += keep;
            gained += keep;
            self.heat_out += (x * re.q - keep) * self.things[i].n as f64;
        }
        // harshness, unless disarmed
        let mut dmg = 0.0;
        for c in 0..nc {
            if amt[c] <= 0.0 {
                continue;
            }
            let hz = self.ch.comp[c].bulk.harsh;
            if hz <= 0.0 {
                continue;
            }
            let dis = if lined { life.pr.dis.get(k).and_then(|v| v.get(c)).copied().unwrap_or(0.0) } else { 0.0 };
            dmg += amt[c] * hz * (1.0 - dis) * self.s.harsh_damage;
        }
        if dmg > 0.0 {
            self.things[i].parts[k].damage += dmg;
            life.last_harsh = true;
            harmed = dmg > 1e-4 * self.things[i].parts[k].thick.max(1e-9);
        }
        // retention: the body's liquid store fills from intake (SPEC GAP 9 as settled by 11.2 item 11)
        if let Some(l) = self.ch.liquid {
            let room = (life.pr.wcap - life.water).max(0.0);
            let kept = amt[l].min(room);
            amt[l] -= kept;
            life.water += kept;
        }
        // 11.2 item 9: Keep helpers lay down matching intake in their part, up to its room
        for &(c, q, a) in plan.keeps.iter() {
            if amt[c] <= 0.0 || q >= self.things[i].parts.len() || q >= plan.parts.len() {
                continue;
            }
            let room = plan.parts[q].incl_share;
            let p = &self.things[i].parts[q];
            let vol = p.len * p.wid * p.thick;
            let filled: f64 = p.comp.iter().map(|x| x.1 * self.ch.comp[x.0].kg_per_mol / self.ch.comp[x.0].bulk.density.max(1.0)).sum();
            let free_mol = ((vol * room - filled).max(0.0)) * self.ch.comp[c].bulk.density / self.ch.comp[c].kg_per_mol;
            let kept = (amt[c] * a / (a + self.s.helper_half)).min(free_mol);
            if kept > 0.0 {
                amt[c] -= kept;
                self.things[i].parts[q].add_comp(c, kept);
                life.dirty = true;
            }
        }
        // the rest passes out as it was (14.1: from all n bodies)
        let nn = self.things[i].n as f64;
        for c in 0..nc {
            if amt[c] > 0.0 {
                self.comp_to_cell(cell, c, amt[c] * nn);
            }
        }
        let left: f64 = tissue.iter().sum();
        if left > 1e-9 || extra_e > 0.0 {
            let mut t = self.lump(self.things[i].x, self.things[i].y, tissue, vec![], extra_e);
            t.n = self.things[i].n;
            let id = self.add_thing(t);
            let jj = self.index[&id];
            self.grid[cell].push(jj as u32);
        }
        // elements beyond the buffer pass out as loose matter (SPEC GAP 39)
        let body_mol = life.pr.mass / kpm + plan.brood.as_ref().map(|b| b.number as f64 * b.young_kg / kpm / self.s.pool_buffer.max(1e-9)).unwrap_or(0.0);
        let mut el = vec![0.0; ch_ne];
        let mut en = 0.0;
        for e in 0..ch_ne {
            let keep = self.s.pool_buffer * body_mol * (self.ch.living[e] as f64).max(0.0) + 1e-9;
            if life.pool[e] > keep {
                el[e] = life.pool[e] - keep;
                life.pool[e] = keep;
                en += el[e] * self.ch.el[e].refe;
            }
        }
        for x in el.iter_mut() {
            *x *= nn;
        }
        self.f.add_loose(cell, &el, en * nn);
        life.gained += gained;
        life.gained_food += gained;
        self.ys.food_in += gained;
        (gained, harmed)
    }

    /// Watching (4.6 with 11.3 item 18): others in sight write the watched world change at all
    /// four grains, the value only weakly, and the onward value from what they already know.
    fn watch(&mut self, i: usize, life: &Life, act: u8, k: usize, tfb: u32, change: u8, revealed: u32) {
        if k == NOPART || k >= self.things[i].parts.len() || self.watchers == 0 {
            return;
        }
        let (x, y) = (self.things[i].x, self.things[i].y);
        let actor_look = self.look(i).clone();
        let actor_part = self.things[i].parts[k].clone();
        let held = life.cur.as_ref().map(|c| c.key.held).unwrap_or(0);
        let n = self.f.n as i64;
        let cr = 3i64;
        let cx = (x / CELL_M) as i64;
        let cy = (y / CELL_M) as i64;
        let mut obs: Vec<usize> = Vec::new();
        for gy in (cy - cr).max(0)..=(cy + cr).min(n - 1) {
            for gx in (cx - cr).max(0)..=(cx + cr).min(n - 1) {
                for &j in &self.grid[(gy * n + gx) as usize] {
                    let j = j as usize;
                    if j != i && !self.things[j].gone && self.things[j].life.is_some() {
                        obs.push(j);
                    }
                }
            }
        }
        // weak value: it took something in (mildly good for energy); it was hurt (bad)
        let mut wdl = [0.0f64; NN];
        if change == W_TAKEN {
            wdl[0] = -self.s.watch_in;
        }
        if change == W_HURT {
            wdl[4] = self.s.watch_hurt;
        }
        let tick = self.tick;
        let force0 = self.hooks.force_trust_zero;
        for j in obs {
            let (dx, dy) = (self.things[j].x - x, self.things[j].y - y);
            let d = (dx * dx + dy * dy).sqrt();
            let ol = self.look(j).clone();
            let mut l = self.things[j].life.take().unwrap();
            let trust = if force0 { 0.0 } else { l.plan.habit.trust };
            if trust <= 0.0 || l.pic.cap == 0 || l.pr.sense[0] <= 0.0 || d > l.pr.sense[0] + actor_look.radius {
                self.things[j].life = Some(l);
                continue;
            }
            let mut best = None;
            let mut bs = 0.5;
            for (q, p) in self.things[j].parts.iter().enumerate() {
                if q < l.pr.parts.len() && l.pr.parts[q].present {
                    let s = part_similarity(&actor_part, p);
                    if s >= bs {
                        bs = s;
                        best = Some(q);
                    }
                }
            }
            if let Some(q) = best {
                let like = ((hue_class(&ol.colour) == hue_class(&actor_look.colour)) as u8 as f64 + (ol.smell == actor_look.smell) as u8 as f64 + (size_class(actor_look.mass / ol.mass.max(1e-12)) == 3) as u8 as f64) / 3.0;
                let w = trust * like;
                if w > 0.0 {
                    // SPEC GAP 40: keyed with the features as the actor saw them
                    let ks = keys(act, self.things[j].parts[q].mark, tfb, held);
                    // onward: the best act this watcher knows in the situation that followed
                    let lv = self.levels(&l, &self.things[j].parts);
                    let after = World::predict_state(held, &[], tfb, change, revealed).map(|(h2, a2)| self.discount_best(j, &l, &lv, h2, &a2)).unwrap_or(0.0);
                    let r = w * l.plan.habit.lr.max(0.1);
                    for key in ks.iter() {
                        if let Some(e) = l.pic.slot(*key, tick) {
                            let en = &mut l.pic.entries[e];
                            if en.tries == 0.0 && !en.watched {
                                en.conf = (0.5 * w) as f32;
                            }
                            en.watched = true;
                            en.change[change as usize] += 1.0;
                            if change == W_OPENED && revealed != 0 {
                                en.revealed = revealed;
                            }
                            for n in 0..NN {
                                en.dl[n] += (r * (wdl[n] - en.dl[n] as f64)) as f32;
                            }
                            en.onward += (r * (after - en.onward as f64)) as f32;
                            en.last = tick;
                        }
                    }
                }
            }
            self.things[j].life = Some(l);
        }
    }

    fn discount_best(&self, j: usize, l: &Life, lv: &[f64; NN], held: u32, avail: &[u32]) -> f64 {
        self.s.discount * self.best_known(j, l, lv, held, avail)
    }
}
