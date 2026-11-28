//! Scripted animals of docs/LOG.md E9 and E11 (`WORLD-AND-MEASURES.md` section 4): measuring tools, not candidates:
//! the idler, the grazer, the thrifty grazer (E11) and the sleeper (E23). The random one is `boundary::Random`. They read the world's `Truth` about what they sense (is it a
//! thing that can be eaten as it is, the energy it gives, the harm it does, whether it fits in the gut; where the
//! nearest water of the pen is) and do nothing beyond their description. None draws a number, strikes, pushes,
//! grips or releases.

use crate::boundary::*;
use crate::mind::act;

const ENERGY: usize = 0;
/// water is second among both orders of the readings; fullness is found by `boundary::r_full` (docs/LOG.md E15 step 2a)
const WATER: usize = R_WATER;

/// Cause kinds (docs/BOUNDARY.md).
const INBORN: u8 = 0;
const OTHER: u8 = 4;

/// Inner senses: light (1 day, 0 night, the world's own night rule); own x / 8 and own y / 8 from where it was born.
const I_LIGHT: usize = 0;
const I_X: usize = 7;
const I_Y: usize = 8;
const CELLS_PER_UNIT: f64 = 8.0;

/// Props of a sensed thing: offset east and south in cells.
const P_EAST: usize = 2;
const P_SOUTH: usize = 3;

/// The water rules (E9): start at a water need above 0.5, drink until it is below 0.1.
const THIRSTY: f64 = 0.5;
const QUENCHED: f64 = 0.1;
/// The idler's home range: cells (the larger of the two offsets) from the cell where it began.
const HOME: f64 = 5.0;

fn choice(which: Which, need: Option<usize>, kind: u8, s: &Senses) -> Choice {
    let strength = need.map_or(0.0, |k| s.needs[k]);
    Choice { which, cause: Cause { need: need.map(|k| k as u8), kind, strength } }
}

/// The first option with this act and no target (rest and move on are always offered).
fn find(s: &Senses, a: u8) -> usize {
    s.options.iter().position(|o| o.act == a && o.target.is_none()).expect("rest and move on are always offered")
}

fn option_on(s: &Senses, a: u8, ti: usize) -> Option<usize> {
    s.options.iter().position(|o| o.act == a && o.target == Some(ti))
}

/// A thing that gives energy, does no harm and fits in the gut now.
fn good(t: &Truth, ti: usize) -> bool {
    matches!(t.food[ti], Some(f) if f.kj > 0.0 && f.harm == 0.0 && f.fits)
}

/// The same, whether or not it fits.
fn good_any_room(t: &Truth, ti: usize) -> bool {
    matches!(t.food[ti], Some(f) if f.kj > 0.0 && f.harm == 0.0)
}

/// The nearest sensed thing passing `test` (by the sensed offsets, ties to the first sensed).
fn nearest(s: &Senses, meter: &mut Meter, mut test: impl FnMut(usize) -> bool) -> Option<usize> {
    let mut best: Option<(f64, usize)> = None;
    for (ti, th) in s.things.iter().enumerate() {
        meter.add(1);
        if !test(ti) {
            continue;
        }
        let d2 = th.props[P_EAST] * th.props[P_EAST] + th.props[P_SOUTH] * th.props[P_SOUTH];
        if best.map_or(true, |b| d2 < b.0) {
            best = Some((d2, ti));
        }
    }
    best.map(|b| b.1)
}

/// One step toward water and drinking: a take-in on the sensed water when in reach; else approach it when sensed; else
/// go toward the nearest water of the pen; with no water anywhere, rest.
fn drink_step(s: &Senses, t: &Truth) -> Which {
    if let Some(wi) = t.water_seen {
        if let Some(i) = option_on(s, act::TAKEIN, wi) {
            return Which::Option(i);
        }
        if let Some(i) = option_on(s, act::APPROACH, wi) {
            return Which::Option(i);
        }
    }
    match t.water {
        Some((dx, dy)) => Which::GoTo(dx as f64 / CELLS_PER_UNIT, dy as f64 / CELLS_PER_UNIT),
        None => Which::Option(find(s, act::REST)),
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

// ---------- idler ----------

/// Its trip to water: none, going to water and drinking, or going back to the cell where it began.
#[derive(Clone, Copy, PartialEq)]
enum Trip {
    None = 0,
    Drink = 1,
    Back = 2,
}

/// Stays within 5 cells of the cell where it began, except to drink. In this order, at each decision:
/// 1. a thing in reach that can be eaten as it is, gives energy, does no harm and fits in the gut: take it in;
/// 2. on a trip to water: carry it on (drink until the water need is below 0.1, then go back to the cell where it
///    began; back means within 1 cell of it, where a go-to stops);
/// 3. such a thing sensed whose cell is within 5 cells of where it began, out of reach: approach the nearest;
/// 4. a water need above 0.5: begin a trip to water;
/// 5. rest.
pub struct Idler {
    trip: Trip,
}

impl Idler {
    pub fn new() -> Idler {
        Idler { trip: Trip::None }
    }
}

impl Mind for Idler {
    fn name(&self) -> &'static str {
        "idler"
    }
    fn reads_truth(&self) -> bool {
        true
    }
    fn decide(&mut self, s: &Senses, _last: Option<&Outcome>, _d: &Draws, _meter: &mut Meter) -> Choice {
        panic!("the idler is a measuring tool and decides only with the world's truth (time {})", s.tick)
    }
    fn decide_true(&mut self, s: &Senses, t: &Truth, _last: Option<&Outcome>, _d: &Draws, meter: &mut Meter) -> Choice {
        // where it stands, in cells from where it began (exact: the inner sense is cells / 8)
        let (hx, hy) = (s.inner[I_X] * CELLS_PER_UNIT, s.inner[I_Y] * CELLS_PER_UNIT);
        if self.trip == Trip::Drink && s.needs[WATER] < QUENCHED {
            self.trip = Trip::Back;
        }
        if self.trip == Trip::Back && hx.abs().max(hy.abs()) <= 1.0 {
            self.trip = Trip::None;
        }
        meter.add(1);
        // 1. eat what is in reach
        for (i, o) in s.options.iter().enumerate() {
            meter.add(1);
            if o.act == act::TAKEIN {
                if let Some(ti) = o.target {
                    if good(t, ti) {
                        return choice(Which::Option(i), Some(ENERGY), INBORN, s);
                    }
                }
            }
        }
        // 2. a trip to water under way
        match self.trip {
            Trip::Drink => return choice(drink_step(s, t), Some(WATER), INBORN, s),
            Trip::Back => return choice(Which::GoTo(-s.inner[I_X], -s.inner[I_Y]), None, INBORN, s),
            Trip::None => {}
        }
        // 3. approach the nearest such thing within the home range
        let home = |ti: usize| {
            let p = &s.things[ti].props;
            (hx + p[P_EAST]).abs().max((hy + p[P_SOUTH]).abs()) <= HOME
        };
        if let Some(ti) = nearest(s, meter, |ti| good(t, ti) && home(ti) && option_on(s, act::TAKEIN, ti).is_none()) {
            if let Some(i) = option_on(s, act::APPROACH, ti) {
                return choice(Which::Option(i), Some(ENERGY), INBORN, s);
            }
        }
        // 4. thirsty: go to water
        if s.needs[WATER] > THIRSTY {
            self.trip = Trip::Drink;
            return choice(drink_step(s, t), Some(WATER), INBORN, s);
        }
        // 5. rest
        choice(Which::Option(find(s, act::REST)), None, OTHER, s)
    }
    fn save(&self) -> Vec<u8> {
        let mut v = header_of("idler");
        v.push(self.trip as u8);
        v
    }
    fn load(bytes: &[u8]) -> Self {
        let b = body_of("idler", bytes);
        let trip = match b[0] {
            1 => Trip::Drink,
            2 => Trip::Back,
            _ => Trip::None,
        };
        Idler { trip }
    }
    fn size_bytes(&self) -> usize {
        1
    }
}

// ---------- grazer ----------

/// Walks to the nearest thing it can eat as it is, eats, drinks, rests at night. In this order, at each decision:
/// 1. a water need above 0.5, or drinking began and the need is not yet below 0.1: drink (approach water, take it in);
/// 2. night (the world's own rule, the light sense): rest;
/// 3. a thing sensed that can be eaten as it is, gives energy, does no harm and fits in the gut: the nearest, take it
///    in when in reach, else approach it;
/// 4. no such thing sensed (whether it fits or not) and the gut not full (the full need below 1): move on;
/// 5. rest (such things are sensed but none fits in the gut now).
pub struct Grazer {
    drinking: bool,
}

impl Grazer {
    pub fn new() -> Grazer {
        Grazer { drinking: false }
    }
}

impl Mind for Grazer {
    fn name(&self) -> &'static str {
        "grazer"
    }
    fn reads_truth(&self) -> bool {
        true
    }
    fn decide(&mut self, s: &Senses, _last: Option<&Outcome>, _d: &Draws, _meter: &mut Meter) -> Choice {
        panic!("the grazer is a measuring tool and decides only with the world's truth (time {})", s.tick)
    }
    fn decide_true(&mut self, s: &Senses, t: &Truth, _last: Option<&Outcome>, _d: &Draws, meter: &mut Meter) -> Choice {
        graze(&mut self.drinking, GRAZER_MOVE_BELOW, s, t, meter)
    }
    fn save(&self) -> Vec<u8> {
        let mut v = header_of("grazer");
        v.push(self.drinking as u8);
        v
    }
    fn load(bytes: &[u8]) -> Self {
        let b = body_of("grazer", bytes);
        Grazer { drinking: b[0] == 1 }
    }
    fn size_bytes(&self) -> usize {
        1
    }
}

/// The grazer moves on while the full need is below 1 (the gut not full).
const GRAZER_MOVE_BELOW: f64 = 1.0;
/// The thrifty grazer moves on only while the full need is below 0.5 (docs/LOG.md E11).
const THRIFTY_MOVE_BELOW: f64 = 0.5;

/// The grazer's step 1: from a water need above 0.5 until it is below 0.1, drink (approach water, take it in).
fn drink_branch(drinking: &mut bool, s: &Senses, t: &Truth) -> Option<Choice> {
    if *drinking && s.needs[WATER] < QUENCHED {
        *drinking = false;
    }
    if !*drinking && s.needs[WATER] > THIRSTY {
        *drinking = true;
    }
    if *drinking {
        return Some(choice(drink_step(s, t), Some(WATER), INBORN, s));
    }
    None
}

/// The grazer's rules, with step 4's bound on the full need given (`move_below`).
fn graze(drinking: &mut bool, move_below: f64, s: &Senses, t: &Truth, meter: &mut Meter) -> Choice {
    meter.add(1);
    // 1. drink
    if let Some(c) = drink_branch(drinking, s, t) {
        return c;
    }
    // 2. night: rest
    if s.inner[I_LIGHT] == 0.0 {
        return choice(Which::Option(find(s, act::REST)), None, OTHER, s);
    }
    // 3. the nearest harmless food that fits: take it in, or approach it
    if let Some(ti) = nearest(s, meter, |ti| good(t, ti)) {
        if let Some(i) = option_on(s, act::TAKEIN, ti) {
            return choice(Which::Option(i), Some(ENERGY), INBORN, s);
        }
        if let Some(i) = option_on(s, act::APPROACH, ti) {
            return choice(Which::Option(i), Some(ENERGY), INBORN, s);
        }
    }
    // 4. nothing such sensed and the full need below the bound: move on
    let any = (0..s.things.len()).any(|ti| good_any_room(t, ti));
    if !any && s.needs[r_full(s)] < move_below {
        return choice(Which::Option(find(s, act::MOVEON)), Some(ENERGY), INBORN, s);
    }
    // 5. rest
    choice(Which::Option(find(s, act::REST)), None, OTHER, s)
}

// ---------- thrifty grazer ----------

/// Exactly the grazer, except at step 4: with no harmless food it can eat as it is sensed, it moves on only while its
/// full need is below 0.5; otherwise it rests (docs/LOG.md E11).
pub struct Thrifty {
    drinking: bool,
}

impl Thrifty {
    pub fn new() -> Thrifty {
        Thrifty { drinking: false }
    }
}

impl Mind for Thrifty {
    fn name(&self) -> &'static str {
        "thrifty"
    }
    fn reads_truth(&self) -> bool {
        true
    }
    fn decide(&mut self, s: &Senses, _last: Option<&Outcome>, _d: &Draws, _meter: &mut Meter) -> Choice {
        panic!("the thrifty grazer is a measuring tool and decides only with the world's truth (time {})", s.tick)
    }
    fn decide_true(&mut self, s: &Senses, t: &Truth, _last: Option<&Outcome>, _d: &Draws, meter: &mut Meter) -> Choice {
        graze(&mut self.drinking, THRIFTY_MOVE_BELOW, s, t, meter)
    }
    fn save(&self) -> Vec<u8> {
        let mut v = header_of("thrifty");
        v.push(self.drinking as u8);
        v
    }
    fn load(bytes: &[u8]) -> Self {
        let b = body_of("thrifty", bytes);
        Thrifty { drinking: b[0] == 1 }
    }
    fn size_bytes(&self) -> usize {
        1
    }
}

// ---------- sleeper (review five B3, docs/LOG.md E23) ----------

/// Inner sense 1: the inner day length D / 1440.
const I_DAYLEN: usize = 1;

/// The inner day length sense on a year day of world A's calendar (the formula the world's sense uses).
fn daylen_sense(year_day: i64) -> f64 {
    crate::world::CAL_A.day_length(true, 0, year_day).0 / crate::world::DAY as f64
}

/// Exactly the thrifty grazer, except: from the first day on which its inner day length sense reads below the value that
/// sense has on the first day of the hard season, having been above it earlier (docs/LOG.md E26; E23 used autumn's), it
/// lies down: short of water (the grazer's rule: from a water need above 0.5 until it is below 0.1) it drinks exactly as
/// the grazer does (walks to water, takes it in); else it eats what lies within reach as the idler does (a take-in on a
/// thing that gives energy, does no harm and fits in the gut); else it rests. It never walks for food while lying down.
/// It takes up grazing again on the first day that sense rises above its value on the first day of spring (having been
/// at or below it since it lay down). The two values are world A's calendar's.
pub struct Sleeper {
    drinking: bool,
    asleep: bool,
    /// awake: the sense has been above the hard-season value; asleep: it has been at or below the spring value
    primed: bool,
}

impl Sleeper {
    pub fn new() -> Sleeper {
        Sleeper { drinking: false, asleep: false, primed: false }
    }
}

impl Mind for Sleeper {
    fn name(&self) -> &'static str {
        "sleeper"
    }
    fn reads_truth(&self) -> bool {
        true
    }
    fn decide(&mut self, s: &Senses, _last: Option<&Outcome>, _d: &Draws, _meter: &mut Meter) -> Choice {
        panic!("the sleeper is a measuring tool and decides only with the world's truth (time {})", s.tick)
    }
    fn decide_true(&mut self, s: &Senses, t: &Truth, _last: Option<&Outcome>, _d: &Draws, meter: &mut Meter) -> Choice {
        let d = s.inner[I_DAYLEN];
        let (hard, spring) = (daylen_sense(crate::world::CAL_A.starts[3]), daylen_sense(crate::world::CAL_A.starts[0]));
        if !self.asleep {
            if d > hard {
                self.primed = true;
            } else if self.primed && d < hard {
                self.asleep = true;
                self.primed = false;
            }
        } else if d <= spring {
            self.primed = true;
        } else if self.primed {
            self.asleep = false;
            self.primed = false;
        }
        if !self.asleep {
            return graze(&mut self.drinking, THRIFTY_MOVE_BELOW, s, t, meter);
        }
        meter.add(1);
        // 1. short of water: the grazer's drinking (walks to water, drinks until quenched)
        if let Some(c) = drink_branch(&mut self.drinking, s, t) {
            return c;
        }
        // 2. eat what lies within reach (the idler's step 1)
        for (i, o) in s.options.iter().enumerate() {
            meter.add(1);
            if o.act == act::TAKEIN {
                if let Some(ti) = o.target {
                    if good(t, ti) {
                        return choice(Which::Option(i), Some(ENERGY), INBORN, s);
                    }
                }
            }
        }
        // 3. rest
        choice(Which::Option(find(s, act::REST)), None, OTHER, s)
    }
    fn save(&self) -> Vec<u8> {
        let mut v = header_of("sleeper");
        v.push(self.drinking as u8);
        v.push(self.asleep as u8);
        v.push(self.primed as u8);
        v
    }
    fn load(bytes: &[u8]) -> Self {
        let b = body_of("sleeper", bytes);
        Sleeper { drinking: b[0] == 1, asleep: b[1] == 1, primed: b[2] == 1 }
    }
    fn size_bytes(&self) -> usize {
        3
    }
}
