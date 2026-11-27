//! The two hand-written minds of the test set (docs/TESTS.md section 5): `forager`, the crude null, and `plan`,
//! an ordered plan after Bryson. Both work only through the boundary, keep by themselves what they last chose to
//! act on (the outcome does not say), and keep one small table of what each (colour, smell) gave when taken in.
//! `plan` alone also remembers its own place when it last ate and when it last drank. Their numbers are fixed by the file; neither is tuned.

use crate::boundary::*;
use crate::mind::act;

const ENERGY: usize = 0;
const WATER: usize = 1;
const DAMAGE: usize = 2;
const TIRED: usize = 3;
const FULL: usize = 6;

/// Props: colour and smell (docs/BOUNDARY.md, the fixed order).
const P_COLOUR: usize = 6;
const P_SMELL: usize = 7;

/// Cause kinds (docs/BOUNDARY.md).
const INBORN: u8 = 0;
const LEARNED: u8 = 1;
const TRYING: u8 = 2;
const CARRYING_ON: u8 = 3;
const OTHER: u8 = 4;

type Pair = (i64, i64);

fn pair_of(p: &Props) -> Pair {
    (p[P_COLOUR] as i64, p[P_SMELL] as i64)
}

/// What one (colour, smell) has given when taken in.
#[derive(Clone, Copy, Default, Debug)]
struct Row {
    n: u32,
    energy: f64,
    /// take-ins made while the water need was at least 0.1, and the water they gave
    water_n: u32,
    water: f64,
    damage: f64,
}

/// The table, kept sorted by pair.
#[derive(Clone, Default)]
struct Table {
    rows: Vec<(Pair, Row)>,
}

impl Table {
    fn get(&self, k: Pair, meter: &mut Meter) -> Row {
        meter.add(1);
        match self.rows.binary_search_by(|r| r.0.cmp(&k)) {
            Ok(i) => self.rows[i].1,
            Err(_) => Row::default(),
        }
    }
    fn note(&mut self, k: Pair, o: &Outcome, water_need: f64) {
        let i = match self.rows.binary_search_by(|r| r.0.cmp(&k)) {
            Ok(i) => i,
            Err(i) => {
                self.rows.insert(i, (k, Row::default()));
                i
            }
        };
        let r = &mut self.rows[i].1;
        r.n += 1;
        r.energy += o.energy_in;
        r.damage += o.damage;
        // a drink with no thirst gives nothing, so such a take-in is left out of the water count
        if water_need >= 0.1 {
            r.water_n += 1;
            r.water += o.water_in;
        }
    }
}

fn is_food(r: &Row) -> bool {
    r.n > 0 && r.energy / r.n as f64 > 0.0
}
fn is_drink(r: &Row) -> bool {
    r.water_n > 0 && r.water / r.water_n as f64 > 0.0
}
fn is_bad(r: &Row) -> bool {
    r.n > 0 && r.damage / r.n as f64 > 0.0 && !is_food(r) && !is_drink(r)
}

#[derive(Clone, Copy, PartialEq)]
enum Want {
    Food,
    Drink,
}

/// What both minds keep besides the table.
#[derive(Clone, Default)]
struct Memory {
    table: Table,
    /// the act last chosen (255 none), the token and pair of its target (if any), and the water need when chosen
    last_act: u8,
    last_target: Option<(u64, Pair)>,
    last_water_need: f64,
    /// decisions made (the stream number of plan's draw)
    count: u64,
}

impl Memory {
    fn new() -> Memory {
        Memory { last_act: 255, ..Default::default() }
    }

    /// Learn from the outcome of the act last chosen, if it was a take-in of a thing.
    fn learn(&mut self, last: Option<&Outcome>) {
        if let (Some(o), Some((_, k))) = (last, self.last_target) {
            if self.last_act == act::TAKEIN {
                self.table.note(k, o, self.last_water_need);
            }
        }
    }

    /// Remember what was chosen.
    fn chose(&mut self, s: &Senses, c: &Choice) {
        self.count += 1;
        self.last_water_need = s.needs[WATER];
        match c.which {
            Which::Option(i) => {
                let o = &s.options[i];
                self.last_act = o.act;
                self.last_target = o.target.map(|t| (s.things[t].token, pair_of(&s.things[t].props)));
            }
            Which::GoTo(..) => {
                self.last_act = act::GOTO;
                self.last_target = None;
            }
        }
    }

    fn is_x(&self, x: Want, k: Pair, meter: &mut Meter) -> bool {
        let r = self.table.get(k, meter);
        match x {
            Want::Food => is_food(&r),
            Want::Drink => is_drink(&r),
        }
    }
    fn untried_ok(&self, x: Want, k: Pair, meter: &mut Meter) -> bool {
        let r = self.table.get(k, meter);
        let untried = match x {
            Want::Food => r.n == 0,
            Want::Drink => r.water_n == 0,
        };
        untried && !is_bad(&r)
    }

    /// The routine "get X": (what is chosen, cause kind, whether to forget the place). `place` is the remembered
    /// own place where X was last had (plan only; forager passes none).
    fn get(&self, x: Want, s: &Senses, place: Option<Place>, meter: &mut Meter) -> (Which, u8, bool) {
        let mut forget = false;
        // 1. a take-in on a thing that is X
        for (i, o) in s.options.iter().enumerate() {
            meter.add(1);
            if o.act == act::TAKEIN {
                if let Some(t) = o.target {
                    if self.is_x(x, pair_of(&s.things[t].props), meter) {
                        return (Which::Option(i), LEARNED, false);
                    }
                }
            }
        }
        // 2. approach the nearest thing that is X
        if let Some(i) = approach_nearest(s, meter, |k, m| self.is_x(x, k, m)) {
            return (Which::Option(i), LEARNED, false);
        }
        // between 2 and 3 (plan): the offset from here to the place X was last had, unrounded; more than 2 cells
        // away (the larger axis): go to it; within 2 cells and no X sensed: forget the place
        if let Some(p) = place {
            meter.add(1);
            let (dx, dy) = offset_to(p, s);
            if CELLS_PER_UNIT * dx.abs().max(dy.abs()) > PLACE_NEAR {
                return (Which::GoTo(dx, dy), LEARNED, false);
            }
            let mut sensed = false;
            for t in s.things.iter() {
                meter.add(1);
                if self.is_x(x, pair_of(&t.props), meter) {
                    sensed = true;
                    break;
                }
            }
            forget = !sensed;
        }
        // 3. a take-in on a thing untried for X and not bad
        for (i, o) in s.options.iter().enumerate() {
            meter.add(1);
            if o.act == act::TAKEIN {
                if let Some(t) = o.target {
                    if self.untried_ok(x, pair_of(&s.things[t].props), meter) {
                        return (Which::Option(i), TRYING, forget);
                    }
                }
            }
        }
        // 4. approach the nearest thing untried for X and not bad
        if let Some(i) = approach_nearest(s, meter, |k, m| self.untried_ok(x, k, m)) {
            return (Which::Option(i), TRYING, forget);
        }
        // 5. move on
        (Which::Option(find(s, act::MOVEON)), INBORN, forget)
    }

    fn save_into(&self, v: &mut Vec<u8>) {
        v.extend_from_slice(&self.count.to_le_bytes());
        v.push(self.last_act);
        match self.last_target {
            Some((tok, (c, sm))) => {
                v.push(1);
                v.extend_from_slice(&tok.to_le_bytes());
                v.extend_from_slice(&c.to_le_bytes());
                v.extend_from_slice(&sm.to_le_bytes());
            }
            None => v.push(0),
        }
        v.extend_from_slice(&self.last_water_need.to_le_bytes());
        v.extend_from_slice(&(self.table.rows.len() as u32).to_le_bytes());
        for ((c, sm), r) in self.table.rows.iter() {
            v.extend_from_slice(&c.to_le_bytes());
            v.extend_from_slice(&sm.to_le_bytes());
            v.extend_from_slice(&r.n.to_le_bytes());
            v.extend_from_slice(&r.energy.to_le_bytes());
            v.extend_from_slice(&r.water_n.to_le_bytes());
            v.extend_from_slice(&r.water.to_le_bytes());
            v.extend_from_slice(&r.damage.to_le_bytes());
        }
    }

    fn load_from(b: &mut Reader) -> Memory {
        let count = b.u64();
        let last_act = b.u8();
        let last_target = if b.u8() == 1 {
            let tok = b.u64();
            let c = b.i64();
            let sm = b.i64();
            Some((tok, (c, sm)))
        } else {
            None
        };
        let last_water_need = b.f64();
        let n = b.u32() as usize;
        let mut rows = Vec::with_capacity(n);
        for _ in 0..n {
            let c = b.i64();
            let sm = b.i64();
            let r = Row { n: b.u32(), energy: b.f64(), water_n: b.u32(), water: b.f64(), damage: b.f64() };
            rows.push(((c, sm), r));
        }
        Memory { table: Table { rows }, last_act, last_target, last_water_need, count }
    }
}

/// The approach option on the nearest sensed thing that passes `test` (nearest by the sensed offsets, ties to the
/// first sensed); none if there is no such thing or it cannot be approached.
fn approach_nearest(s: &Senses, meter: &mut Meter, mut test: impl FnMut(Pair, &mut Meter) -> bool) -> Option<usize> {
    let mut best: Option<(f64, usize)> = None;
    for (ti, t) in s.things.iter().enumerate() {
        meter.add(1);
        if !test(pair_of(&t.props), meter) {
            continue;
        }
        let d2 = t.props[2] * t.props[2] + t.props[3] * t.props[3];
        if best.map_or(true, |b| d2 < b.0) {
            best = Some((d2, ti));
        }
    }
    let ti = best?.1;
    s.options.iter().position(|o| o.act == act::APPROACH && o.target == Some(ti))
}

/// The first option with this act and no target (rest and move on are always offered).
fn find(s: &Senses, a: u8) -> usize {
    s.options.iter().position(|o| o.act == a && o.target.is_none()).expect("rest and move on are always offered")
}

fn choice(i: usize, need: Option<usize>, kind: u8, s: &Senses) -> Choice {
    choice_of(Which::Option(i), need, kind, s)
}

fn choice_of(which: Which, need: Option<usize>, kind: u8, s: &Senses) -> Choice {
    let strength = need.map_or(0.0, |k| s.needs[k]);
    Choice { which, cause: Cause { need: need.map(|k| k as u8), kind, strength } }
}

/// The animal's own sense of place, as given: its inner own x and y, in blocks from where it was born.
type Place = (f64, f64);

fn place_of(s: &Senses) -> Place {
    (s.inner[7], s.inner[8])
}

/// The offset from where it is now to a remembered place, unrounded, in the measure of its sense of place.
fn offset_to(p: Place, s: &Senses) -> (f64, f64) {
    let here = place_of(s);
    (p.0 - here.0, p.1 - here.1)
}

/// Cells to one unit of the inner own-place sense (docs/BOUNDARY.md: own x / 8).
const CELLS_PER_UNIT: f64 = 8.0;
/// A remembered place within this many cells (the larger axis) counts as reached (docs/TESTS.md section 5).
const PLACE_NEAR: f64 = 2.0;

struct Reader<'a> {
    b: &'a [u8],
    at: usize,
}
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> &'a [u8] {
        let s = &self.b[self.at..self.at + n];
        self.at += n;
        s
    }
    fn u8(&mut self) -> u8 {
        self.take(1)[0]
    }
    fn u32(&mut self) -> u32 {
        u32::from_le_bytes(self.take(4).try_into().unwrap())
    }
    fn u64(&mut self) -> u64 {
        u64::from_le_bytes(self.take(8).try_into().unwrap())
    }
    fn i64(&mut self) -> i64 {
        i64::from_le_bytes(self.take(8).try_into().unwrap())
    }
    fn f64(&mut self) -> f64 {
        f64::from_le_bytes(self.take(8).try_into().unwrap())
    }
}

fn header_of(name: &str) -> Vec<u8> {
    let mut v = vec![name.len() as u8];
    v.extend_from_slice(name.as_bytes());
    v
}

fn body_of<'a>(name: &str, bytes: &'a [u8]) -> &'a [u8] {
    let h = header_of(name);
    assert!(bytes.starts_with(&h), "saved bytes do not begin with the name {}", name);
    &bytes[h.len()..]
}

// ---------- forager ----------

/// The crude null: the largest of the energy, water and tired needs, nothing that makes it carry on.
pub struct Forager {
    m: Memory,
}

impl Forager {
    pub fn new() -> Forager {
        Forager { m: Memory::new() }
    }
}

impl Mind for Forager {
    fn name(&self) -> &'static str {
        "forager"
    }
    fn decide(&mut self, s: &Senses, last: Option<&Outcome>, _d: &Draws, meter: &mut Meter) -> Choice {
        self.m.learn(last);
        let n = &s.needs;
        // if the full need is above 0.9, the energy need is treated as 0
        let e = if n[FULL] > 0.9 { 0.0 } else { n[ENERGY] };
        // the largest; ties go to the first of energy, water, tired
        let mut big = (e, ENERGY);
        for (v, k) in [(n[WATER], WATER), (n[TIRED], TIRED)] {
            meter.add(1);
            if v > big.0 {
                big = (v, k);
            }
        }
        let c = if big.0 < 0.15 {
            choice(find(s, act::REST), None, INBORN, s)
        } else if big.1 == TIRED {
            choice(find(s, act::REST), Some(TIRED), INBORN, s)
        } else {
            let x = if big.1 == ENERGY { Want::Food } else { Want::Drink };
            let (which, kind, _) = self.m.get(x, s, None, meter);
            choice_of(which, Some(big.1), kind, s)
        };
        self.m.chose(s, &c);
        c
    }
    fn save(&self) -> Vec<u8> {
        let mut v = header_of("forager");
        self.m.save_into(&mut v);
        v
    }
    fn load(bytes: &[u8]) -> Self {
        let mut r = Reader { b: body_of("forager", bytes), at: 0 };
        Forager { m: Memory::load_from(&mut r) }
    }
    fn size_bytes(&self) -> usize {
        self.save().len()
    }
}

// ---------- plan ----------

/// A routine held: what it gets, the need that started it, and the tick it started.
#[derive(Clone, Copy)]
struct Hold {
    x: Want,
    need: usize,
    t0: i64,
}

/// An ordered plan after Bryson (2000): the first rule whose test is true fires; a routine once started is held.
pub struct Plan {
    m: Memory,
    hold: Option<Hold>,
    /// its own place when it last ate and when it last drank (docs/TESTS.md section 5)
    ate: Option<Place>,
    drank: Option<Place>,
}

impl Plan {
    pub fn new() -> Plan {
        Plan { m: Memory::new(), hold: None, ate: None, drank: None }
    }

    /// The routine "get X", with the place where X was last had; a place reached with no X in sight is forgotten.
    fn get(&mut self, x: Want, s: &Senses, meter: &mut Meter) -> (Which, u8) {
        let place = if x == Want::Food { self.ate } else { self.drank };
        let (which, kind, forget) = self.m.get(x, s, place, meter);
        if forget {
            if x == Want::Food {
                self.ate = None;
            } else {
                self.drank = None;
            }
        }
        (which, kind)
    }

    /// A rule that starts the routine "get X" for need k.
    fn start(&mut self, x: Want, k: usize, s: &Senses, meter: &mut Meter) -> Choice {
        self.hold = Some(Hold { x, need: k, t0: s.tick });
        let (which, kind) = self.get(x, s, meter);
        choice_of(which, Some(k), kind, s)
    }
}

fn save_place(v: &mut Vec<u8>, p: Option<Place>) {
    match p {
        Some((x, y)) => {
            v.push(1);
            v.extend_from_slice(&x.to_le_bytes());
            v.extend_from_slice(&y.to_le_bytes());
        }
        None => v.push(0),
    }
}

fn load_place(r: &mut Reader) -> Option<Place> {
    if r.u8() == 1 {
        let x = r.f64();
        let y = r.f64();
        Some((x, y))
    } else {
        None
    }
}

/// A routine is held until its need is under 0.15 or 60 minutes have passed.
const HOLD_UNTIL: f64 = 0.15;
const HOLD_MINUTES: i64 = 60;

impl Mind for Plan {
    fn name(&self) -> &'static str {
        "plan"
    }
    fn decide(&mut self, s: &Senses, last: Option<&Outcome>, d: &Draws, meter: &mut Meter) -> Choice {
        self.m.learn(last);
        // where it last ate and last drank: its own place after a take-in that gave energy or water
        if self.m.last_act == act::TAKEIN {
            if let Some(o) = last {
                if o.energy_in > 0.0 {
                    self.ate = Some(place_of(s));
                }
                if o.water_in > 0.0 {
                    self.drank = Some(place_of(s));
                }
            }
        }
        let n = &s.needs;
        // 1. the last act was a take-in, strike, push or grip that did damage, and its target is still sensed
        let hurt = last.map_or(false, |o| o.damage > 0.0) && matches!(self.m.last_act, act::TAKEIN | act::STRIKE | act::PUSH | act::GRIP);
        let mut retreat = None;
        if hurt {
            if let Some((tok, _)) = self.m.last_target {
                if let Some(ti) = s.things.iter().position(|t| t.token == tok) {
                    retreat = s.options.iter().position(|o| o.act == act::RETREAT && o.target == Some(ti));
                }
            }
        }
        meter.add(1);
        let c = if let Some(i) = retreat {
            choice(i, Some(DAMAGE), INBORN, s)
        } else {
            // a routine held; only rule 1 can break in
            if let Some(h) = self.hold {
                if n[h.need] < HOLD_UNTIL || s.tick - h.t0 >= HOLD_MINUTES {
                    self.hold = None;
                }
            }
            if let Some(h) = self.hold {
                let (which, _) = self.get(h.x, s, meter);
                choice_of(which, Some(h.need), CARRYING_ON, s)
            } else if n[WATER] > 0.6 {
                self.start(Want::Drink, WATER, s, meter)
            } else if n[ENERGY] > 0.6 && n[FULL] < 0.9 {
                self.start(Want::Food, ENERGY, s, meter)
            } else if n[TIRED] > 0.6 {
                choice(find(s, act::REST), Some(TIRED), INBORN, s)
            } else if n[WATER] > 0.25 {
                self.start(Want::Drink, WATER, s, meter)
            } else if n[ENERGY] > 0.25 && n[FULL] < 0.9 {
                self.start(Want::Food, ENERGY, s, meter)
            } else if n[TIRED] > 0.25 {
                choice(find(s, act::REST), Some(TIRED), INBORN, s)
            } else if d.f(self.m.count) < 0.25 {
                // 8. move on at one decision in four, else rest
                choice(find(s, act::MOVEON), None, OTHER, s)
            } else {
                choice(find(s, act::REST), None, OTHER, s)
            }
        };
        self.m.chose(s, &c);
        c
    }
    fn save(&self) -> Vec<u8> {
        let mut v = header_of("plan");
        self.m.save_into(&mut v);
        match self.hold {
            Some(h) => {
                v.push(1);
                v.push(if h.x == Want::Food { 0 } else { 1 });
                v.push(h.need as u8);
                v.extend_from_slice(&h.t0.to_le_bytes());
            }
            None => v.push(0),
        }
        save_place(&mut v, self.ate);
        save_place(&mut v, self.drank);
        v
    }
    fn load(bytes: &[u8]) -> Self {
        let mut r = Reader { b: body_of("plan", bytes), at: 0 };
        let m = Memory::load_from(&mut r);
        let hold = if r.u8() == 1 {
            let x = if r.u8() == 0 { Want::Food } else { Want::Drink };
            let need = r.u8() as usize;
            let t0 = r.i64();
            Some(Hold { x, need, t0 })
        } else {
            None
        };
        let ate = load_place(&mut r);
        let drank = load_place(&mut r);
        Plan { m, hold, ate, drank }
    }
    fn size_bytes(&self) -> usize {
        self.save().len()
    }
}
