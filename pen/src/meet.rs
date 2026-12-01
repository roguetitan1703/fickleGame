//! The meeting rules: reach, strike, breaking, push, grip, release, take in.

use crate::mind::{act, Opt, Target};
use crate::rng::{p, Draw};
use crate::things::*;
use crate::world::*;

#[derive(Clone, Default, Debug)]
pub struct Outcome {
    pub text: String,
    pub depth: f64,
    pub back_depth: f64,
    pub damage: f64,
    pub broke: bool,
    pub changed: bool,
    pub energy_in: f64,
    pub water_in: f64,
    pub took_label: &'static str,
    pub harm: f64,
    pub harm_src: &'static str,
    /// A thing (not water) was taken in.
    pub ate: bool,
    /// A grip took hold of the thing, or a push moved the thing or animal (contract 2: its weight becomes known).
    pub took: bool,
    /// Review five A2 (told to a brain under contract 2 only): how far the act went as a share of what was needed to
    /// change its thing, from the amounts the rules below already work out: a strike on a thing, depth over the thickness
    /// it must pass (`break_thick`); a push on a thing, force over what moves it (0.6 of its weight in newtons), or over
    /// its hold while it is attached; a push on an animal, force over 0.6 of its body weight in newtons; a grip, grip force
    /// over its weight in newtons, or over its hold when that is larger while it is attached; 0 when the act could not
    /// reach the thing. None (unknown) for every other act and where no such pair is worked out: a fixed thing, a strike on
    /// or grip of an animal, a grip by a part that holds something, a take in, a release.
    pub share: Option<f64>,
}

/// `num / den`, or none when `den` is not above 0.
fn ratio(num: f64, den: f64) -> Option<f64> {
    if den > 0.0 {
        Some(num / den)
    } else {
        None
    }
}

fn set_ground(w: &mut World, id: u32, x: i32, y: i32) {
    let tick = w.tick;
    let t = &mut w.things[id as usize];
    t.place = Place::Ground;
    t.x = x;
    t.y = y;
    t.height = 0.0;
    t.moved = tick;
    t.by_creature = false;
    w.reindex(id);
}

/// A thing gives way. Fixed things with contents release one; anything else becomes two halves and its
/// contents and cover come free. SPEC GAP 7: nothing under 1 g splits.
pub fn break_thing(w: &mut World, id: u32, at: (i32, i32)) -> bool {
    let t = w.things[id as usize].clone();
    if t.fixed {
        let mut found = None;
        for th in w.things.iter() {
            if th.place == Place::Inside(id) {
                found = Some(th.id);
                break;
            }
        }
        if let Some(g) = found {
            let gw = w.things[g as usize].weight;
            set_ground(w, g, t.x, t.y);
            w.things[id as usize].payload -= gw;
            return true;
        }
        return false;
    }
    if t.weight < 0.001 {
        return false;
    }
    let tick = w.tick;
    w.things[id as usize].place = Place::Gone;
    w.reindex(id);
    for _ in 0..2 {
        let mut h = t.clone();
        h.weight = t.weight / 2.0;
        h.cover = t.cover / 2.0;
        // Lead, third pass: the pieces of a broken guarded thing guard nothing
        h.guard = 0.0;
        h.by_creature = false;
        h.len = t.len / 2.0;
        h.payload = 0.0;
        h.place = Place::Ground;
        h.x = at.0;
        h.y = at.1;
        h.height = 0.0;
        h.attached = false;
        h.hold = 0.0;
        h.fall_after = 0;
        h.plant = -1;
        h.regen = None;
        h.birth = None;
        h.moved = tick;
        w.add_thing(h);
    }
    let kids: Vec<u32> = w.things.iter().filter(|x| x.place == Place::Inside(id) || x.place == Place::Under(id)).map(|x| x.id).collect();
    // for reports only (labels are report text): tufts broken whole or as empty pieces, tubers set free
    if w.big {
        let s = w.season(w.tick);
        if t.label == "tuft" {
            w.tuft_log[if t.payload > 0.0 { 1 } else { 2 }][s] += 1;
        }
        for &k in kids.iter() {
            if w.things[k as usize].label == "tuber" {
                w.tuft_log[3][s] += 1;
            }
        }
    }
    for k in kids {
        set_ground(w, k, at.0, at.1);
    }
    true
}

pub fn resolve(w: &mut World, ci: usize, o: &Opt) -> Outcome {
    let mut out = Outcome::default();
    let pi = o.part as usize;
    // MEASURING only (opening print, FICKLE_OPEN=1): before a strike, push or grip on a thing, the food it holds
    // (`World::held_food`), its material and what the part holds; written after the act as an `OPN` row. Reads only.
    let open_before = match (crate::world::open_on(), o.act, o.target) {
        (true, act::STRIKE | act::PUSH | act::GRIP, Target::Thing(id)) => {
            let kp = w.kid_pairs(Some(&[id]));
            let held = w.creatures[ci].held[pi].map_or("-", |h| w.tables.mats[w.things[h as usize].mat].name);
            Some((id, w.tables.mats[w.things[id as usize].mat].name, held, w.held_food(id, &kp)))
        }
        _ => None,
    };
    if let Target::Thing(id) = o.target {
        // review five A5 item 2: under contract 2 a thing is touched only by an act that reaches it (an act the rules
        // below would refuse as above reach does not); under contract 1 by any act made on it
        let reached = if w.settings.c2(OFF_TOUCH) {
            let t = &w.things[id as usize];
            let part = &w.creatures[ci].parts[pi];
            match o.act {
                act::STRIKE => t.height <= part.reach(held_len(w, ci, pi)),
                act::PUSH | act::GRIP | act::TAKEIN => t.height <= part.reach(0.0),
                _ => true,
            }
        } else {
            true
        };
        if reached {
            w.creatures[ci].touched.insert(id);
        }
    }
    if let Target::Creature(j) = o.target {
        w.creatures[ci].touched_cr.insert(j as u32);
    }
    // A2: a guarded thing hurts a creature that strikes, pushes, grips or takes it in with a reach (its part
    // plus what the part holds) shorter than the thing's guard reach. The act still happens.
    // Lead, second pass: only when the act reaches it; an act that fails as "above reach" does no harm.
    // Lead, third pass: and only while it still holds its contents (payload above 0 at the moment of the act).
    let mut guard: Option<(f64, &'static str, bool)> = None;
    if let Target::Thing(id) = o.target {
        let t = &w.things[id as usize];
        if t.guard > 0.0 && t.payload > 0.0 && matches!(o.act, act::STRIKE | act::PUSH | act::GRIP | act::TAKEIN) {
            if let Some(g) = guard_calc(&w.creatures[ci].parts[pi], o.act, held_len(w, ci, pi), t) {
                guard = Some((g, w.tables.mats[t.mat].name, t.payload <= 0.0));
            }
        }
    }
    match o.act {
        act::STRIKE => {
            if let Target::Thing(id) = o.target {
                strike(w, ci, pi, id, &mut out);
            }
            if let Target::Creature(j) = o.target {
                strike_creature(w, ci, pi, j, &mut out);
            }
        }
        act::PUSH => {
            if let Target::Thing(id) = o.target {
                push(w, ci, pi, id, &mut out);
            }
            if let Target::Creature(j) = o.target {
                push_creature(w, ci, pi, j, &mut out);
            }
        }
        act::GRIP => {
            if let Target::Thing(id) = o.target {
                grip(w, ci, pi, id, &mut out);
            }
            if let Target::Creature(_) = o.target {
                out.text = "too heavy to grip".into();
            }
        }
        act::TAKEIN => {
            // Lead, 27 Nov, second pass: a mouth lets go of what it holds to take something in. A creature with a berry
            // gripped in its jaw could not drink, and died of thirst standing in the pond.
            if let Some(h) = w.creatures[ci].held[pi].take() {
                let (x, y) = (w.creatures[ci].x, w.creatures[ci].y);
                set_ground(w, h, x, y);
            }
            // MEASURING only (H2a): with FICKLE_TAKEIN=1, one stderr line per take-in on a thing: why it gives or not,
            // the thing's amounts as the world has them, and its row as this animal perceives it. Reads only.
            let pre = if takein_print_on() { takein_pre(w, ci, pi, o.target) } else { None };
            take_in(w, ci, pi, o.target, &mut out);
            if let Some(s) = pre {
                eprintln!("{}\t{:.4}\t{}", s, out.energy_in, out.text.split(':').next().unwrap_or(""));
            }
        }
        act::RELEASE => release(w, ci, pi, o.target, &mut out),
        _ => {}
    }
    if let Some((g, src, empty)) = guard {
        w.guard_hits[if empty { 0 } else { 1 }] += 1;
        w.hurt(ci, g, src);
        if g >= out.harm {
            out.harm_src = src;
        }
        out.harm += g;
        out.text.push_str(&format!(", guarded: damage {:.3}", g));
    }
    // MEASURING only (opening print): `OPN seed animal day minute act thing material held-material food-held kJ-held
    // freed kJ-freed freed-ids harm`; freed: of the food held before, what is now on the map and not attached (a content
    // let out, a fruit fallen); ids as id:material; harm as the act booked it (its own and a guard's)
    if let Some((id, mat, held, (n, kj, ids))) = open_before {
        let freed: Vec<u32> = ids
            .iter()
            .cloned()
            .filter(|&k| {
                let t = &w.things[k as usize];
                t.place == Place::Ground && !t.attached
            })
            .collect();
        let fkj: f64 = freed.iter().map(|&k| w.food_kj(k)).sum();
        let fs: Vec<String> = freed.iter().map(|&k| format!("{}:{}", k, w.tables.mats[w.things[k as usize].mat].name)).collect();
        // F6 (measuring only): then the part's index and name, the harm again to 9 places, and the guard's share of it
        let gd = guard.map_or(0.0, |g| g.0);
        eprintln!(
            "OPN\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.3}\t{}\t{:.3}\t{}\t{:.6}\t{}\t{}\t{:.9}\t{:.9}",
            w.seed,
            ci,
            w.tick / DAY + 1,
            w.tick % DAY,
            o.act,
            id,
            mat,
            held,
            n,
            kj,
            freed.len(),
            fkj,
            if fs.is_empty() { "-".to_string() } else { fs.join(",") },
            out.harm,
            pi,
            w.creatures[ci].parts.get(pi).map_or("-", |p| p.name),
            out.harm,
            gd
        );
    }
    out
}

fn takein_print_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("FICKLE_TAKEIN").map_or(false, |v| v == "1"))
}

/// MEASURING only (H2a): the take-in line's head, read before the take-in. Columns: TAKEIN, seed, tick, animal, thing,
/// material, label, cause the world's rules give (part / above reach / wider than the part / contents / gives nothing /
/// no room / takes), height, the part's bare reach, width, the part's width, payload, attached, place, plant, minute
/// the thing last moved, gut dry matter, gut room, the thing's dry matter, then the 24 places of its row as this animal
/// perceives it (boundary::thing_row; -1 or the unknown mark where not known).
fn takein_pre(w: &World, ci: usize, pi: usize, target: Target) -> Option<String> {
    let id = match target {
        Target::Thing(id) => id,
        _ => return None,
    };
    let c = &w.creatures[ci];
    let part = &c.parts[pi];
    let t = &w.things[id as usize];
    let m = &w.tables.mats[t.mat];
    let dm = t.weight * (1.0 - m.water);
    let cause = if !part.lined || c.held[pi].is_some() {
        "part"
    } else if t.height > part.reach(0.0) {
        "above reach"
    } else if t.wid > part.wid {
        "wider than the part"
    } else if t.payload > 0.0 {
        "contents"
    } else if m.kj_dry == 0.0 && m.harm == 0.0 {
        "gives nothing"
    } else if c.body.g + dm > c.body.room() {
        "no room"
    } else {
        "takes"
    };
    let row = crate::boundary::thing_row(w, ci, id, t.x - c.x, t.y - c.y, false);
    let rs: Vec<String> = row.iter().map(|v| format!("{:.4}", v)).collect();
    Some(format!(
        "TAKEIN\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{}\t{:?}\t{}\t{}\t{:.6}\t{:.6}\t{:.6}\t{}",
        w.seed,
        w.tick,
        ci,
        id,
        m.name,
        t.label,
        cause,
        t.height,
        part.reach(0.0),
        t.wid,
        part.wid,
        t.payload,
        t.attached as u8,
        t.place,
        t.plant,
        t.moved,
        c.body.g,
        c.body.room(),
        dm,
        rs.join("\t")
    ))
}

fn held_len(w: &World, ci: usize, pi: usize) -> f64 {
    w.creatures[ci].held[pi].map_or(0.0, |h| w.things[h as usize].len)
}

// ---------- the rules' numbers, worked out without acting ----------
// The acts below call these; the knower (knower.rs) calls the same ones as a what-if. None of them changes the world.

/// A2: the damage a guarded thing does to a part that strikes, pushes, grips or takes it in, when the part (plus what it
/// holds, `hl` metres long) reaches less far than the thing's guard reach and the act reaches it; none otherwise. Only
/// while the thing still holds its contents.
pub fn guard_calc(part: &crate::body::Part, a: u8, hl: f64, t: &Thing) -> Option<f64> {
    if !(t.guard > 0.0 && t.payload > 0.0 && matches!(a, act::STRIKE | act::PUSH | act::GRIP | act::TAKEIN)) {
        return None;
    }
    // a mouth lets go of what it holds to take something in, so its reach is then the bare part's
    let hl = if a == act::TAKEIN { 0.0 } else { hl };
    let reach = part.reach(hl);
    // the reach the act itself checks (a strike counts what is held; push, grip and take in do not)
    let act_reach = part.reach(if a == act::STRIKE { hl } else { 0.0 });
    if reach < t.guard_reach && t.height <= act_reach {
        Some(t.guard)
    } else {
        None
    }
}

/// A strike's numbers: the held length, whether the target is above reach, the energy, the depth driven into the
/// target and back into the striker (into the held thing when one is held, else into the bare part).
#[derive(Clone, Copy, Debug)]
pub struct StrikeCalc {
    pub hl: f64,
    pub above: bool,
    pub e: f64,
    pub depth: f64,
    pub back_depth: f64,
}

pub fn strike_calc(w: &World, part: &crate::body::Part, held: Option<&Thing>, t: &Thing) -> StrikeCalc {
    let hl = held.map_or(0.0, |h| h.len);
    let above = t.height > part.reach(hl);
    let e = part.strike_energy(hl);
    let (hs, edge, area) = match held {
        Some(ht) => (w.hard(ht), ht.edge, ht.end_area),
        None => (w.tables.mats[part.mat].hardness, part.edge, part.contact_area()),
    };
    let area = area.max(1e-9);
    let htg = w.hard(t);
    let sum = (hs + htg).max(1e-9);
    let delivered = e * hs / sum;
    let depth = delivered * (1.0 + edge) / (htg.max(1e-9) * 1_000_000.0 * area);
    let back = e * htg / sum;
    let back_depth = back * (1.0 + edge) / (hs.max(1e-9) * 1_000_000.0 * area);
    StrikeCalc { hl, above, e, depth, back_depth }
}

/// Whether a strike of energy `e` on thing `t` makes its plant's hanging fruit fall.
pub fn strike_shakes(w: &World, t: &Thing, e: f64) -> bool {
    if t.plant < 0 {
        return false;
    }
    let sh = w.plants[t.plant as usize].shake;
    sh > 0.0 && e >= sh
}

/// Where a push by a part standing at `from` would move thing `t`, as `push` decides it: above reach, fixed, held on
/// (attached and the push no stronger than its hold), whether it comes loose first, too heavy, and the cell it moves to
/// (none when every way is blocked). A push from the thing's own cell takes its way from the world's seeded draw for
/// this minute.
#[derive(Clone, Copy, Debug, Default)]
pub struct PushCalc {
    pub above: bool,
    pub fixed: bool,
    pub held_on: bool,
    pub detaches: bool,
    pub heavy: bool,
    pub force: f64,
    pub dest: Option<(i32, i32)>,
}

pub fn push_calc(w: &World, part: &crate::body::Part, t: &Thing, from: (i32, i32)) -> PushCalc {
    let mut pc = PushCalc::default();
    if t.height > part.reach(0.0) {
        pc.above = true;
        return pc;
    }
    let force = part.push();
    pc.force = force;
    if t.fixed {
        pc.fixed = true;
        return pc;
    }
    if t.attached {
        if force > t.hold {
            pc.detaches = true;
        } else {
            pc.held_on = true;
            return pc;
        }
    }
    if force >= t.total_weight() * 9.8 * 0.6 {
        let (cx, cy) = from;
        let mut dx = (t.x - cx).signum();
        let mut dy = (t.y - cy).signum();
        if dx == 0 && dy == 0 {
            let mut d = Draw::new(w.seed, t.id as u64, w.tick as u64, p::PUSHDIR);
            let (a, b) = DIRS[d.below(8)];
            dx = a;
            dy = b;
        }
        for (ax, ay) in [(dx, dy), (dx, 0), (0, dy)] {
            if (ax, ay) != (0, 0) && w.walkable(t.x + ax, t.y + ay) {
                pc.dest = Some((t.x + ax, t.y + ay));
                break;
            }
        }
    } else {
        pc.heavy = true;
    }
    pc
}

/// Why a grip would fail (the text `grip` gives), or none when it would hold the thing.
pub fn grip_calc(part: &crate::body::Part, part_busy: bool, t: &Thing) -> Option<String> {
    if t.height > part.reach(0.0) {
        return Some("above reach".into());
    }
    if part_busy {
        return Some("part not empty".into());
    }
    if t.fixed {
        return Some("fixed".into());
    }
    let g = part.grip();
    if g < t.total_weight() * 9.8 {
        return Some(format!("grip too weak ({:.0} N < {:.0} N)", g, t.total_weight() * 9.8));
    }
    if t.attached && g <= t.hold {
        return Some("held on".into());
    }
    None
}

/// What taking a thing in with a (lined, empty) part would put in the gut, as `take_in` works it out: fresh grams, dry
/// kg, kJ, water (L), harm done now and later harm per kg of dry matter; or why it would not (the gut's room is the
/// body's to check).
#[derive(Clone, Copy, Debug)]
pub struct TakeInCalc {
    pub grams: f64,
    pub dm: f64,
    pub kj: f64,
    pub water: f64,
    pub harm: f64,
    pub late_harm: f64,
}

pub fn take_in_calc(w: &World, part: &crate::body::Part, t: &Thing) -> Result<TakeInCalc, &'static str> {
    take_in_calc_mats(&w.tables.mats, part, t)
}

/// `take_in_calc` with the materials given (docs/LOG.md E28: the finder left with the materials as they were before the
/// world's change); a material the list does not hold is unknown and passes out unchanged.
pub fn take_in_calc_mats(mats: &[crate::materials::Material], part: &crate::body::Part, t: &Thing) -> Result<TakeInCalc, &'static str> {
    if t.height > part.reach(0.0) {
        return Err("above reach");
    }
    if t.wid > part.wid {
        return Err("wider than the part");
    }
    let m = match mats.get(t.mat) {
        Some(m) => m,
        None => return Err("passed out unchanged"),
    };
    // SPEC GAP 8: things with contents, and things whose material gives neither energy nor harm, pass out unchanged
    if t.payload > 0.0 || (m.kj_dry == 0.0 && m.harm == 0.0) {
        return Err("passed out unchanged");
    }
    let grams = t.weight * 1000.0;
    let dm = t.weight * (1.0 - m.water);
    let got = dm * 1000.0 * m.kj_dry;
    Ok(TakeInCalc { grams, dm, kj: got, water: t.weight * m.water, harm: m.harm * grams, late_harm: m.late_harm })
}

pub fn strike(w: &mut World, ci: usize, pi: usize, tid: u32, out: &mut Outcome) {
    let part = w.creatures[ci].parts[pi].clone();
    let held = w.creatures[ci].held[pi];
    let t = w.things[tid as usize].clone();
    let sc = strike_calc(w, &part, held.map(|h| &w.things[h as usize]), &t);
    let hl = sc.hl;
    if sc.above {
        out.text = format!("above reach ({:.2} m > {:.2} m)", t.height, part.reach(hl));
        out.share = Some(0.0);
        return;
    }
    let e = sc.e;
    let depth = sc.depth;
    out.depth = depth;
    let bt = t.break_thick();
    out.share = ratio(depth, bt);
    let mut notes = format!("E {:.1} J, depth {:.2} mm vs {:.2} mm", e, depth * 1000.0, bt * 1000.0);
    if t.attached && !t.fixed && e >= 1.0 {
        w.detach(tid);
        out.changed = true;
        notes.push_str(", detached");
    }
    if t.plant >= 0 {
        if strike_shakes(w, &t, e) {
            let fr = w.plants[t.plant as usize].fruit.clone();
            let mut n = 0;
            for f in fr {
                let th = &w.things[f as usize];
                if th.attached && th.place == Place::Ground {
                    w.detach(f);
                    n += 1;
                }
            }
            if n > 0 {
                out.changed = true;
            }
            notes.push_str(&format!(", {} fruit fell", n));
        }
    }
    if depth > bt {
        if break_thing(w, tid, (t.x, t.y)) {
            out.broke = true;
            notes.push_str(", gave way");
            // for reports: a guarded thing with contents (a hive) broken bare or by a part holding something
            if t.guard > 0.0 && t.payload > 0.0 {
                w.hive_broken[if held.is_some() { 1 } else { 0 }] += 1;
            }
        }
    }
    // the rest goes back into the striker
    let back_depth = sc.back_depth;
    out.back_depth = back_depth;
    match held {
        Some(h) => {
            let hb = w.things[h as usize].break_thick();
            if back_depth > hb {
                let (cx, cy) = (w.creatures[ci].x, w.creatures[ci].y);
                let (hg, hp) = (w.things[h as usize].guard, w.things[h as usize].payload);
                if break_thing(w, h, (cx, cy)) {
                    w.creatures[ci].held[pi] = None;
                    notes.push_str(", the held thing gave way");
                    if hg > 0.0 && hp > 0.0 {
                        w.hive_broken[2] += 1;
                    }
                }
            }
        }
        None => {
            let dmg = back_depth / part.thick * w.settings.hurt_share;
            out.damage = dmg;
            out.harm = dmg;
            out.harm_src = "strike";
            w.hurt(ci, dmg, "strike");
            notes.push_str(&format!(", limb damage {:.4}", dmg));
        }
    }
    out.text = notes;
}

/// Step 2: striking another creature. The struck trunk (thickness 0.10 m, flesh) takes the depth of the blow
/// over its thickness times hurt_share, as a bare part takes the depth driven back into it.
fn strike_creature(w: &mut World, ci: usize, pi: usize, tj: usize, out: &mut Outcome) {
    let part = w.creatures[ci].parts[pi].clone();
    let held = w.creatures[ci].held[pi];
    let hl = held_len(w, ci, pi);
    let e = part.strike_energy(hl);
    let (hs, edge, area) = match held {
        Some(h) => {
            let ht = &w.things[h as usize];
            (w.hard(ht), ht.edge, ht.end_area)
        }
        None => (w.tables.mats[part.mat].hardness, part.edge, part.contact_area()),
    };
    let area = area.max(1e-9);
    let htg = w.tables.mats[w.flesh_mat].hardness;
    let sum = (hs + htg).max(1e-9);
    let delivered = e * hs / sum;
    let depth = delivered * (1.0 + edge) / (htg.max(1e-9) * 1_000_000.0 * area);
    out.depth = depth;
    let hurt = depth / 0.10 * w.settings.hurt_share;
    w.hurt(tj, hurt, "struck by creature");
    let mut notes = format!("E {:.1} J, depth {:.2} mm, struck creature damage {:.4}", e, depth * 1000.0, hurt);
    let back = e * htg / sum;
    let back_depth = back * (1.0 + edge) / (hs.max(1e-9) * 1_000_000.0 * area);
    out.back_depth = back_depth;
    match held {
        Some(h) => {
            let hb = w.things[h as usize].break_thick();
            if back_depth > hb {
                let (cx, cy) = (w.creatures[ci].x, w.creatures[ci].y);
                if break_thing(w, h, (cx, cy)) {
                    w.creatures[ci].held[pi] = None;
                    notes.push_str(", the held thing gave way");
                }
            }
        }
        None => {
            let dmg = back_depth / part.thick * w.settings.hurt_share;
            out.damage = dmg;
            out.harm = dmg;
            out.harm_src = "strike";
            w.hurt(ci, dmg, "strike");
            notes.push_str(&format!(", limb damage {:.4}", dmg));
        }
    }
    out.text = notes;
}

/// Step 2: pushing another creature. It moves one cell away if the push beats 0.6 of its weight in newtons
/// (SPEC GAP 4: its weight is its body weight).
fn push_creature(w: &mut World, ci: usize, pi: usize, tj: usize, out: &mut Outcome) {
    let part = w.creatures[ci].parts[pi].clone();
    let force = part.push();
    let wt = w.creatures[tj].body_weight;
    out.share = ratio(force, wt * 9.8 * 0.6);
    if force < wt * 9.8 * 0.6 {
        out.text = format!("too heavy ({:.0} N < {:.0} N)", force, wt * 9.8 * 0.6);
        return;
    }
    let (cx, cy) = (w.creatures[ci].x, w.creatures[ci].y);
    let (tx, ty) = (w.creatures[tj].x, w.creatures[tj].y);
    let mut dx = (tx - cx).signum();
    let mut dy = (ty - cy).signum();
    if dx == 0 && dy == 0 {
        let mut d = Draw::new(w.seed, tj as u64, w.tick as u64, p::PUSHDIR);
        let (a, b) = DIRS[d.below(8)];
        dx = a;
        dy = b;
    }
    for (ax, ay) in [(dx, dy), (dx, 0), (0, dy)] {
        if (ax, ay) != (0, 0) && w.walkable(tx + ax, ty + ay) {
            let tick = w.tick;
            let c = &mut w.creatures[tj];
            c.x = tx + ax;
            c.y = ty + ay;
            c.moved = tick;
            w.reindex_creature(tj);
            out.changed = true;
            out.took = true;
            out.text = format!("moved to {},{}", tx + ax, ty + ay);
            return;
        }
    }
    out.text = "blocked".into();
}

fn push(w: &mut World, ci: usize, pi: usize, tid: u32, out: &mut Outcome) {
    let part = w.creatures[ci].parts[pi].clone();
    let t = w.things[tid as usize].clone();
    let pc = push_calc(w, &part, &t, (w.creatures[ci].x, w.creatures[ci].y));
    if pc.above {
        out.text = "above reach".into();
        out.share = Some(0.0);
        return;
    }
    let force = pc.force;
    if pc.fixed {
        out.text = "fixed".into();
        return;
    }
    out.share = if t.attached { ratio(force, t.hold) } else { ratio(force, t.total_weight() * 9.8 * 0.6) };
    if t.attached {
        if pc.detaches {
            w.detach(tid);
            out.changed = true;
        } else {
            out.text = "held on".into();
            return;
        }
    }
    if !pc.heavy {
        if let Some((nx, ny)) = pc.dest {
            set_ground_keep(w, tid, nx, ny);
            let kids: Vec<u32> = w.things.iter().filter(|x| x.place == Place::Under(tid)).map(|x| x.id).collect();
            for k in kids {
                set_ground(w, k, t.x, t.y);
            }
            out.changed = true;
            out.took = true;
            out.text = format!("moved to {},{}", nx, ny);
            return;
        }
        out.text = "blocked".into();
    } else {
        out.text = format!("too heavy ({:.0} N < {:.0} N)", force, t.total_weight() * 9.8 * 0.6);
    }
}

fn set_ground_keep(w: &mut World, id: u32, x: i32, y: i32) {
    let tick = w.tick;
    let t = &mut w.things[id as usize];
    t.x = x;
    t.y = y;
    t.moved = tick;
    t.by_creature = true;
    w.reindex(id);
}

fn grip(w: &mut World, ci: usize, pi: usize, tid: u32, out: &mut Outcome) {
    let part = w.creatures[ci].parts[pi].clone();
    let t = w.things[tid as usize].clone();
    // review five A2: the grip's force over what lifts the thing (and over its hold while it is attached); 0 above reach;
    // unknown for a fixed thing or a part that holds something (the rules work out no such pair for them)
    out.share = if t.height > part.reach(0.0) {
        Some(0.0)
    } else if w.creatures[ci].held[pi].is_some() || t.fixed {
        None
    } else {
        let need = t.total_weight() * 9.8;
        ratio(part.grip(), if t.attached { need.max(t.hold) } else { need })
    };
    if let Some(why) = grip_calc(&part, w.creatures[ci].held[pi].is_some(), &t) {
        out.text = why;
        return;
    }
    {
        let th = &mut w.things[tid as usize];
        th.attached = false;
        th.hold = 0.0;
        th.height = 0.0;
        th.place = Place::Held(ci as u8, pi as u8);
    }
    w.reindex(tid);
    w.creatures[ci].held[pi] = Some(tid);
    out.changed = true;
    out.took = true;
    out.text = "held".into();
}

fn release(w: &mut World, ci: usize, pi: usize, target: Target, out: &mut Outcome) {
    let h = match w.creatures[ci].held[pi] {
        Some(h) => h,
        None => {
            out.text = "nothing held".into();
            return;
        }
    };
    let (x, y) = match target {
        Target::Thing(id) => (w.things[id as usize].x, w.things[id as usize].y),
        Target::Water(x, y) => (x, y),
        Target::Creature(j) => (w.creatures[j].x, w.creatures[j].y),
        Target::None | Target::Block(..) => (w.creatures[ci].x, w.creatures[ci].y),
    };
    set_ground(w, h, x, y);
    w.things[h as usize].by_creature = true;
    w.creatures[ci].held[pi] = None;
    out.changed = true;
    out.text = format!("dropped at {},{}", x, y);
}

fn take_in(w: &mut World, ci: usize, pi: usize, target: Target, out: &mut Outcome) {
    let part = w.creatures[ci].parts[pi].clone();
    if !part.lined || w.creatures[ci].held[pi].is_some() {
        out.text = "part cannot take in".into();
        return;
    }
    let day = (w.tick / DAY) as usize;
    match target {
        Target::Water(..) => {
            // docs/BODY.md section 8: a drink is at most 0.2 L and never more than the deficit; it takes no gut room
            let d = w.creatures[ci].body.drink();
            out.water_in = d;
            out.took_label = "water";
            out.text = format!("drank {:.3} L", d);
            w.budget_mut(ci, day).win += d;
        }
        Target::Thing(id) => {
            let t = w.things[id as usize].clone();
            let tc = match take_in_calc(w, &part, &t) {
                Ok(tc) => tc,
                Err(why) => {
                    out.text = why.into();
                    return;
                }
            };
            let m = w.tables.mats[t.mat].clone();
            // docs/BODY.md section 6: the item's dry matter, energy and water go into the gut, if its dry matter fits
            let (grams, dm, got) = (tc.grams, tc.dm, tc.kj);
            if !w.creatures[ci].body.eat(dm, got, tc.water, m.hours * 60.0) {
                out.text = "no room".into();
                return;
            }
            w.hurt(ci, m.harm * grams, m.name);
            // docs/TESTS.md section 4: harm that comes later is booked, not done now (it is not the act's damage)
            if m.late_harm > 0.0 {
                let tick = w.tick;
                w.creatures[ci].late.push(Late { start: tick + m.late_delay, per_min: m.late_harm * dm / 60.0, left: 60 });
            }
            out.harm = m.harm * grams;
            out.harm_src = m.name;
            out.energy_in = got;
            out.ate = true;
            out.took_label = t.label;
            out.text = format!("took in {} g: energy +{:.1} kJ, harm {:.3}", grams, got, m.harm * grams);
            if let Some(l) = w.ledger.as_mut() {
                l.eaten.add(got, dm * 1000.0);
            }
            w.things[id as usize].place = Place::Gone;
            w.reindex(id);
            w.budget_mut(ci, day).ein[t.mat] += got;
            w.budget_mut(ci, day).nin[t.mat] += 1;
            // docs/LOG.md E39 (readings only): the grams, and the look the thing's row gave (its material's colour and
            // smell numbers, boundary::thing_props)
            w.budget_mut(ci, day).gin[t.mat] += grams;
            w.note_look(day, t.mat, m.colour, m.smell);
            if w.big && t.label == "tuber" {
                w.tuft_log[4][w.season(w.tick)] += 1;
            }
            if t.wander > 0.0 {
                while w.hop_caught.len() <= day {
                    w.hop_caught.push(0);
                }
                w.hop_caught[day] += 1;
            }
            out.broke = false;
            out.changed = true;
        }
        Target::Creature(_) => {
            out.text = "too wide to take in".into();
        }
        Target::None | Target::Block(..) => {}
    }
}

// ---------- the fixed hand-worked test of expectation 6 ----------

pub struct TestRow {
    pub name: &'static str,
    pub text: String,
    pub pass: bool,
}

fn test_world(table_b: bool) -> World {
    let mut w = World::bare(crate::materials::table(table_b), 1, Settings::default());
    w.terrain[(10 * w.gw + 10) as usize] = 1;
    w.add_creature(5, 5);
    w
}

pub fn fixed_tests() -> Vec<TestRow> {
    let mut rows = vec![];
    let (jaw, fore, hind) = (1usize, 2usize, 4usize);
    // a. jaw on a dry nut
    {
        let mut w = test_world(false);
        let n = w.spawn(P_NUT, 5, 5);
        let mut o = Outcome::default();
        strike(&mut w, 0, jaw, n, &mut o);
        rows.push(TestRow { name: "jaw on a dry nut", text: format!("depth {:.2} mm of 3 mm, broke {}", o.depth * 1000.0, o.broke), pass: !o.broke });
    }
    // b. hindlimb on a dry nut
    {
        let mut w = test_world(false);
        let n = w.spawn(P_NUT, 5, 5);
        let mut o = Outcome::default();
        strike(&mut w, 0, hind, n, &mut o);
        rows.push(TestRow { name: "hindlimb on a dry nut", text: format!("depth {:.2} mm of 3 mm, broke {}, limb damage {:.4}", o.depth * 1000.0, o.broke, o.damage), pass: !o.broke && (o.damage - 0.05).abs() < 0.01 });
    }
    // c. forelimb holding a medium stone, on a nut
    {
        let mut w = test_world(false);
        let s = w.spawn(P_MEDIUM, 5, 5);
        let n = w.spawn(P_NUT, 5, 5);
        let mut o = Outcome::default();
        grip(&mut w, 0, fore, s, &mut o);
        let held = w.creatures[0].held[fore].is_some();
        let mut o2 = Outcome::default();
        strike(&mut w, 0, fore, n, &mut o2);
        rows.push(TestRow { name: "forelimb holding a medium stone on a dry nut", text: format!("held {}, depth {:.2} mm of 3 mm, broke {}", held, o2.depth * 1000.0, o2.broke), pass: o2.broke });
    }
    // d. jaw on a nut soaked 8 hours (480 ticks in a shallow water cell)
    {
        let mut w = test_world(false);
        let n = w.spawn(P_NUT, 10, 10);
        for _ in 0..480 {
            w.things_tick();
            w.tick += 1;
        }
        let wet = w.things[n as usize].wet;
        w.creatures[0].x = 9;
        w.creatures[0].y = 9;
        let mut o = Outcome::default();
        strike(&mut w, 0, jaw, n, &mut o);
        rows.push(TestRow { name: "jaw on a nut soaked 8 hours", text: format!("wet {:.3}, depth {:.2} mm of 3 mm, broke {}", wet, o.depth * 1000.0, o.broke), pass: o.broke });
    }
    // e. hindlimb and forelimb on a stem with fruit
    for (name, pi, want) in [("hindlimb on a tree stem", hind, true), ("forelimb on a tree stem", fore, false)] {
        let mut w = test_world(false);
        let pl = w.add_plant("tree", 5, 5, P_FRUIT, 1.2, 240, 6, 2880, 40.0, 0, 3.0);
        for _ in 0..3 {
            w.spawn_fruit(pl);
        }
        let stem = w.things.iter().find(|t| t.plant == pl as i32 && t.fixed).unwrap().id;
        let mut o = Outcome::default();
        strike(&mut w, 0, pi, stem, &mut o);
        let fell = w.plants[pl].fruit.iter().filter(|&&f| !w.things[f as usize].attached).count();
        rows.push(TestRow { name, text: format!("{}", o.text), pass: (fell == 3) == want });
    }
    // f. a nut held in a forelimb, struck on a medium stone
    {
        let mut w = test_world(false);
        let n = w.spawn(P_NUT, 5, 5);
        let s = w.spawn(P_MEDIUM, 5, 5);
        let mut o = Outcome::default();
        grip(&mut w, 0, fore, n, &mut o);
        let mut o2 = Outcome::default();
        strike(&mut w, 0, fore, s, &mut o2);
        let nut_gone = w.things[n as usize].place == Place::Gone;
        rows.push(TestRow {
            name: "nut held in a forelimb, struck on a medium stone",
            text: format!("stone depth {:.3} mm of 100 mm; back into the nut {:.2} mm of 3 mm; nut broke {}", o2.depth * 1000.0, o2.back_depth * 1000.0, nut_gone),
            pass: !nut_gone && (o2.back_depth * 1000.0 - 2.5).abs() < 0.05,
        });
    }
    rows
}
