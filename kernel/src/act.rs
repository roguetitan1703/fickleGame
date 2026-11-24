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

    /// Expected change in D for a key: own entry, or the most similar part's at half trust.
    fn expect(&self, i: usize, life: &Life, key: &Key, part: usize) -> (f64, f64, u8, u32, Option<f64>) {
        if let Some(k) = life.pic.find(key) {
            let e = &life.pic.entries[k];
            return (e.value, e.tries, e.usual_change(), e.revealed, None);
        }
        if key.part != 0 && part != NOPART && part < life.pr.parts.len() {
            for &sim in &life.pr.parts[part].similar {
                let mk = self.things[i].parts[sim].mark;
                if mk == key.part {
                    continue;
                }
                let k2 = Key { part: mk, ..*key };
                if let Some(k) = life.pic.find(&k2) {
                    let e = &life.pic.entries[k];
                    return (0.5 * e.value, 0.0, e.usual_change(), e.revealed, Some(0.5 * e.value));
                }
            }
        }
        (0.0, 0.0, W_NOTHING, 0, None)
    }

    /// Best score reachable from a predicted state, by running the picture forward.
    fn ahead(pic: &Picture, held: u32, avail: &[u32], worst: u8, depth: u8, disc: f64) -> f64 {
        if depth == 0 {
            return 0.0;
        }
        let mut best = 0.0f64; // SPEC GAP 26: doing nothing more scores 0
        for e in &pic.entries {
            if e.key.held != held || e.key.worst != worst || !is_meeting(e.key.act) {
                continue;
            }
            if !avail.contains(&e.key.target) {
                continue;
            }
            let mut s = -e.value;
            let ch = e.usual_change();
            if depth > 1 {
                if let Some((h2, a2)) = World::predict(held, avail, e.key.target, ch, e.revealed) {
                    s += disc * World::ahead(pic, h2, &a2, worst, depth - 1, disc);
                }
            }
            best = best.max(s);
        }
        best
    }

    fn predict(held: u32, avail: &[u32], target: u32, change: u8, revealed: u32) -> Option<(u32, Vec<u32>)> {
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
                rm(&mut a, target);
                if revealed != 0 {
                    a.push(revealed);
                }
                a.push(target);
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

    /// SPEC GAP 50: a meeting or a signal lasts one hour, a rest `rest_hours`, a move up to
    /// `move_hours_max` or until arrival; only being hurt counts as a salient change that cuts an
    /// act short.
    pub fn mind_hour(&mut self, i: usize, life: &mut Life) {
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
        self.perceive(i, life);
        let (d, worst, wv) = self.discomfort(life, &self.things[i].parts);
        let calm = (1.0 - wv / self.s.calm_scale).max(0.0);
        let held = self.held_fb(i, life);
        let hab = life.plan.habit.clone();
        let mut opts: Vec<Opt> = Vec::new();
        let moving = life.pr.v_ground > 0.0 || life.pr.v_liquid > 0.0 || life.pr.v_air > 0.0;
        // distinct marks of present parts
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
            for r in life.places.rows.iter() {
                opts.push(Opt { act: A_PLACE, part: NOPART, mark: 0, tgt: Tgt::Place(r.0), tfb: r.3 });
            }
        }
        // signals (SPEC GAP 27: colour by exposing a part needs nothing; smell needs an airy inclusion)
        let airy = self.things[i].parts.iter().any(|p| p.comp.iter().any(|&(c, m)| m > 0.0 && self.ch.comp[c].bulk.volatile >= self.s.volatile_air));
        for ch in 0..3u8 {
            let ok = match ch {
                0 => life.pr.soundmaker > 0.0,
                1 => true,
                _ => airy,
            };
            if ok {
                for pat in 0..8u8 {
                    opts.push(Opt { act: A_EMIT + ch * 8 + pat, part: NOPART, mark: 0, tgt: Tgt::None, tfb: 0 });
                }
            }
        }
        let avail: Vec<u32> = life.seen.iter().map(|s| s.fb).collect();
        let mut cache: Vec<((u8, u32, u32), f64)> = Vec::new();
        let mut best = 0usize;
        let mut bs = f64::MIN;
        let mut bb: Option<f64> = None;
        for (oi, o) in opts.iter().enumerate() {
            let key = Key { act: o.act, part: o.mark, target: o.tfb, held, worst };
            let (v, tries, chg, rev, borrowed) = self.expect(i, life, &key, o.part);
            let mut sc = -v + hab.curiosity * calm / (1.0 + tries);
            if hab.depth > 0 && is_meeting(o.act) {
                if let Some((h2, a2)) = World::predict(held, &avail, o.tfb, chg, rev) {
                    let ck = (chg, o.tfb, rev);
                    let la = match cache.iter().find(|c| c.0 == ck) {
                        Some(c) => c.1,
                        None => {
                            let x = World::ahead(&life.pic, h2, &a2, worst, hab.depth, self.s.discount);
                            cache.push((ck, x));
                            x
                        }
                    };
                    sc += self.s.discount * la;
                }
            }
            sc += (h4(self.code, self.things[i].id, self.tick, p::TIE * 100 + oi as u64) >> 40) as f64 * 1e-18;
            if sc > bs {
                bs = sc;
                best = oi;
                bb = borrowed;
            }
        }
        // a decision costs food in proportion to nerve, multiplied per level of looking ahead
        let mut mult = 1.0;
        for _ in 0..hab.depth {
            mult *= self.s.depth_mult;
        }
        let cost = (self.s.decide_cost * life.pr.nerve_kg * mult).min(life.e.max(0.0));
        life.e -= cost;
        self.heat_out += cost;
        let o = &opts[best];
        let hours = match o.act {
            A_TOWARD | A_AWAY | A_ALONG | A_PLACE => self.s.move_hours_max,
            A_REST => self.s.rest_hours,
            _ => 1.0,
        };
        life.cur = Some(Cur {
            act: o.act,
            part: o.part,
            tgt: o.tgt,
            key: Key { act: o.act, part: o.mark, target: o.tfb, held, worst },
            d_before: d,
            hours_left: hours,
            borrowed: bb,
            interrupted: false,
            change: W_NOTHING,
            revealed: 0,
            tfb: o.tfb,
        });
        let a = (o.act as usize).min(9);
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
                self.heat_out += cost;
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
                self.heat_out += cost;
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
                        self.f.air[c] += 1e-4;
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
        let (d_after, _, wv) = self.discomfort(life, &self.things[i].parts);
        let dd = d_after - cur.d_before;
        let tick = self.tick;
        let lr = life.plan.habit.lr;
        let mut rate_used = 0.0;
        let mut was_new = false;
        if let Some(k) = life.pic.slot(cur.key, tick) {
            let e = &mut life.pic.entries[k];
            if e.tries == 0.0 && !e.watched && !e.sketch {
                was_new = true;
                if let Some(b) = cur.borrowed {
                    e.value = b;
                    e.conf = 0.5;
                }
            }
            let surprise = if e.var > 0.0 { ((dd - e.value).abs() / e.var).min(10.0) } else { 0.0 };
            let r = (lr.max(1.0 / (e.tries + 1.0)) * (1.0 + surprise)).min(1.0); // SPEC GAP 30
            let old = e.value;
            e.value += r * (dd - e.value);
            e.var += r * ((dd - old).abs() - e.var);
            e.tries += 1.0;
            e.change[cur.change as usize] += 1.0;
            if cur.change == W_OPENED && cur.revealed != 0 {
                e.revealed = cur.revealed;
            }
            e.last = tick;
            e.conf = (e.conf + 0.1).min(1.0);
            rate_used = r;
        }
        // credit, fading, to the two acts before (SPEC GAP 31: an added share of this change)
        let fade = self.s.credit_fade;
        let mut f = fade;
        for k in 0..2 {
            if let Some((key, r)) = life.recent[k] {
                if let Some(x) = life.pic.find(&key) {
                    life.pic.entries[x].value += r * f * dd;
                }
            }
            f *= fade;
        }
        life.recent[1] = life.recent[0];
        life.recent[0] = Some((cur.key, rate_used));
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
                life.meet_fell.push((life.age as f32, dd < 0.0));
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
        self.watch(i, life, act, k, tfb, out.0);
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
        self.bear(i, life, rid, Some(mrid), &b);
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
        let cost = (energy / self.s.strike_eff * self.s.meeting_cost / 1000.0).min(life.e.max(0.0));
        life.e -= cost;
        self.heat_out += cost;
        life.tired += self.s.tired_rate * energy / life.pr.mass.max(1e-9);
        let j = match j {
            Some(j) => j,
            None => return (W_NOTHING, 0), // striking the ground: a mark only
        };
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
        self.things[j].parts[tk].damage += depth;
        if let Some(l) = self.things[j].life.as_mut() {
            l.hurt_now = true;
            l.dirty = true;
            l.last_harsh = false;
        }
        if depth > tp.thick && tp.thick > 0.0 {
            change = W_OPENED;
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
                // a part breaks off as dead matter, and regrows from nothing
                let p = self.things[j].parts[tk].clone();
                let (tx, ty) = (self.things[j].x, self.things[j].y);
                let cut = Part { parent: 0, damage: 0.0, ..p };
                {
                    let tp = &mut self.things[j].parts[tk];
                    tp.tissue = [0.0; NT];
                    tp.comp.clear();
                    tp.damage = 0.0;
                    tp.len = 0.0;
                    tp.wid = 0.0;
                    tp.thick = 0.0;
                }
                if let Some(l) = self.things[j].life.as_mut() {
                    l.dirty = true;
                }
                self.things[j].look_dirty = true;
                let t = World::new_dead(tx, ty, vec![cut]);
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
                let t = World::new_dead(self.things[j].x, self.things[j].y, vec![Part { parent: 0, damage: 0.0, ..p }]);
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
                let t = World::new_dead(self.things[j].x + 0.05, self.things[j].y, vec![a]);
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
                if room && (stick >= load || keen) {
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
                if self.things[j].life.is_some() {
                    self.kill(j, 6);
                }
                let parts = std::mem::take(&mut self.things[j].parts);
                for p in parts {
                    for t in 0..NT {
                        tissue[t] += p.tissue[t];
                    }
                    for (c, m) in p.comp {
                        comp.push((c, m));
                    }
                    extra_e += p.extra_e;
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
                for c in 0..nc {
                    let slot = if pond { &mut self.f.liquid[cell * nc + c] } else { &mut self.f.ground[cell * nc + c] };
                    let mut m = *slot * fr;
                    *slot -= m;
                    let a = self.f.air[c] * fa;
                    self.f.air[c] -= a;
                    m += a;
                    if m > 0.0 {
                        comp.push((c, m));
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
        let parts_snapshot = self.things[i].parts.clone();
        for t in 0..NT {
            if tissue[t] <= 0.0 {
                continue;
            }
            let s = self.helper(&plan, &parts_snapshot, k, H_TAKE, nc + t);
            if s <= 0.0 {
                continue;
            }
            let kg = tissue[t] * s;
            tissue[t] -= kg;
            let mol = kg / kpm;
            for e in 0..ch_ne {
                life.pool[e] += mol * self.ch.living[e] as f64;
            }
            let g = kg * build_cost(&self.s, t);
            life.e += g;
            gained += g;
            if t == T_STORE && extra_e > 0.0 {
                let ee = extra_e * s;
                extra_e -= ee;
                life.e += ee;
                gained += ee;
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
            let s = self.helper(&plan, &parts_snapshot, k, H_TAKE, c);
            if s <= 0.0 {
                continue;
            }
            let mut mol = amt[c] * s;
            let g = self.ch.uptake_gain(c);
            if g < 0.0 {
                // building blocks must be paid for
                mol = mol.min(life.e.max(0.0) / -g);
            }
            amt[c] -= mol;
            for e in 0..ch_ne {
                life.pool[e] += mol * self.ch.comp[c].count[e] as f64;
            }
            life.e += mol * g;
            if g > 0.0 {
                gained += mol * g;
            }
        }
        // run reactions (the energy-giving direction)
        for (kind, r, a) in plan.parts.get(k).map(|p| p.helpers.clone()).unwrap_or_default() {
            if kind != H_RUN || parts_snapshot[k].tissue[T_LINING] <= 0.0 {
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
            life.e += keep;
            gained += keep;
            self.heat_out += x * re.q - keep;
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
            let dis = self.helper(&plan, &parts_snapshot, k, H_DISARM, c);
            dmg += amt[c] * hz * (1.0 - dis) * self.s.harsh_damage;
        }
        if dmg > 0.0 {
            self.things[i].parts[k].damage += dmg;
            life.last_harsh = true;
            life.dirty = true;
            harmed = dmg > 1e-4 * self.things[i].parts[k].thick.max(1e-9);
        }
        // retention (SPEC GAP 8: an inclusion is kept from what was taken in and not taken up,
        // never built from the pool; SPEC GAP 9: the body holds the world's liquid as a store,
        // filled from intake up to a share of its weight, lost through the surface out of the liquid)
        if let Some(l) = self.ch.liquid {
            let room = (life.pr.wcap - life.water).max(0.0);
            let kept = amt[l].min(room);
            amt[l] -= kept;
            life.water += kept;
        }
        let dens = self.ch.living_bulk.density;
        for (q, pp) in plan.parts.iter().enumerate() {
            if let Some(c) = pp.incl {
                if amt[c] <= 0.0 || q >= self.things[i].parts.len() {
                    continue;
                }
                let p = &self.things[i].parts[q];
                let vol = p.len * p.wid * p.thick;
                let want = vol * pp.incl_share * self.ch.comp[c].bulk.density / self.ch.comp[c].kg_per_mol;
                let have: f64 = p.comp.iter().filter(|x| x.0 == c).map(|x| x.1).sum();
                let kept = (want - have).max(0.0).min(amt[c]);
                if kept > 0.0 {
                    amt[c] -= kept;
                    self.things[i].parts[q].add_comp(c, kept);
                    life.dirty = true;
                }
                let _ = dens;
            }
        }
        // the rest passes out as it was
        for c in 0..nc {
            if amt[c] > 0.0 {
                self.comp_to_cell(cell, c, amt[c]);
            }
        }
        let left: f64 = tissue.iter().sum();
        if left > 1e-9 || extra_e > 0.0 {
            let t = self.lump(self.things[i].x, self.things[i].y, tissue, vec![], extra_e);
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
        self.f.add_loose(cell, &el, en);
        life.gained += gained;
        life.gained_food += gained;
        self.ys.food_in += gained;
        (gained, harmed)
    }

    /// Watching (4.6): others in sight update their own entries.
    fn watch(&mut self, i: usize, life: &Life, act: u8, k: usize, tfb: u32, change: u8) {
        if k == NOPART || k >= self.things[i].parts.len() {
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
        let tf = Fb::unpack(tfb);
        let hf = Fb::unpack(held);
        let value = if change == W_TAKEN { -self.s.watch_in } else if change == W_HURT { self.s.watch_hurt } else { 0.0 };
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
            // my most similar part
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
                    // SPEC GAP 40: the observer keys the entry with the features as the actor saw them
                    let t2 = tf;
                    let h2 = hf;
                    let worst = self.discomfort(&l, &self.things[j].parts).1;
                    let key = Key { act, part: self.things[j].parts[q].mark, target: t2.pack(), held: h2.pack(), worst };
                    if let Some(e) = l.pic.slot(key, tick) {
                        let en = &mut l.pic.entries[e];
                        if en.tries == 0.0 && !en.watched {
                            en.conf = 0.5 * w;
                        }
                        en.watched = true;
                        en.change[change as usize] += 1.0;
                        let r = w * l.plan.habit.lr.max(0.1);
                        en.value += r * (value - en.value);
                        en.last = tick;
                    }
                }
            }
            self.things[j].life = Some(l);
        }
    }
}
