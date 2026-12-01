//! The test situations, the runner and the bench (docs/TESTS.md sections 2, 3, 6 and 7).
//!
//! A set-up is data (`Setup`): the ground, its water, bushes, a nut tree, loose things, thorn, the animal's place,
//! and timed events. Each situation builds its set-ups for a variant and a seed; the runner runs them with the
//! act log on, samples where the animal is and its energy and water needs every minute, and the situation's measure
//! reads the log and the samples. The runner may read the world (it is not a mind); the minds see only the boundary.

use crate::boundary::{self, Row};
use crate::materials::*;
use crate::mind::act;
use crate::rng::{h4, Draw};
use crate::things::*;
use crate::world::*;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

// ---------- what a set-up is made of ----------

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Seed,
    BadSeed,
    EmptySeed,
    /// the pen's own juicy fruit
    Fruit,
    /// the pen's small stone
    Stone,
    Stick,
    BrightStone,
}

#[derive(Clone)]
pub struct Bush {
    pub x: i32,
    pub y: i32,
    pub kind: Kind,
    /// minutes between seeds; 0 grows nothing
    pub every: i64,
}

#[derive(Clone)]
pub struct NutTree {
    pub x: i32,
    pub y: i32,
    pub every: i64,
    /// it drops no nut while this many lie
    pub cap: usize,
}

#[derive(Clone)]
pub enum Ev {
    /// a bush's growth: minutes between seeds (0 none); `clear` removes what hangs on it
    Grow { bush: usize, every: i64, clear: bool },
    /// a bush is replaced by one bearing another kind (what hung on it is removed)
    Bears { bush: usize, kind: Kind },
    /// two bushes swap what they bear, what hangs on them included
    Swap(usize, usize),
    /// set needs: energy (with the gut emptied) and water, each if given
    Needs { energy: Option<f64>, water: Option<f64> },
    /// the animal is put here (its act in progress ends)
    Put { x: i32, y: i32 },
    /// a placed loose thing (by its place in `things`) is put here
    Place { thing: usize, x: i32, y: i32 },
    /// all the set-up's water is gone
    Dry,
}

#[derive(Clone)]
pub struct Setup {
    pub w: i32,
    pub h: i32,
    pub water: Vec<(i32, i32)>,
    pub bushes: Vec<Bush>,
    pub nut: Option<NutTree>,
    pub things: Vec<(Kind, i32, i32)>,
    pub thorn: Vec<(i32, i32)>,
    pub animal: (i32, i32),
    pub events: Vec<(i64, Ev)>,
    /// ticks [a, b) during which the water deficit is held at 0
    pub hold_water: (i64, i64),
    pub days: i64,
    /// minutes run past `days` (a measured part that begins at 06:00 still lasts its full day)
    pub extra: i64,
    /// the tick the animal enters the ground (0: it is there from the start; T10's twin enters at 06:00)
    pub enter: i64,
    /// minutes from eating a bad seed to the start of its harm
    pub bad_delay: i64,
    /// broken shell is removed an hour after breaking (T34)
    pub shells: bool,
    /// places the measures and the description need, by name
    pub marks: Vec<(&'static str, i32, i32)>,
    /// ticks the measures need (a switch, the start of the measured part)
    pub ticks: Vec<i64>,
}

impl Setup {
    fn new(w: i32, h: i32, days: i64) -> Setup {
        Setup { w, h, water: vec![], bushes: vec![], nut: None, things: vec![], thorn: vec![], animal: (0, 0), events: vec![], hold_water: (0, 0), days, extra: 0, enter: 0, bad_delay: 0, shells: false, marks: vec![], ticks: vec![] }
    }

    /// The whole layout mirrored east to west.
    fn mirror(&mut self) {
        let w = self.w;
        let m = |x: i32| w - 1 - x;
        for c in self.water.iter_mut() {
            c.0 = m(c.0);
        }
        for b in self.bushes.iter_mut() {
            b.x = m(b.x);
        }
        if let Some(n) = self.nut.as_mut() {
            n.x = m(n.x);
        }
        for t in self.things.iter_mut() {
            t.1 = m(t.1);
        }
        for c in self.thorn.iter_mut() {
            c.0 = m(c.0);
        }
        self.animal.0 = m(self.animal.0);
        for (_, e) in self.events.iter_mut() {
            match e {
                Ev::Put { x, .. } => *x = m(*x),
                Ev::Place { x, .. } => *x = m(*x),
                _ => {}
            }
        }
        for k in self.marks.iter_mut() {
            k.1 = m(k.1);
        }
    }

    /// The tick the run ends at.
    pub fn end(&self) -> i64 {
        self.days * DAY + self.extra
    }

    fn mark(&self, name: &str) -> (i32, i32) {
        let k = self.marks.iter().find(|k| k.0 == name).expect("mark");
        (k.1, k.2)
    }
}

/// A pond of 3 cells in a column, centred on (x, y).
fn pond_col(x: i32, y: i32) -> Vec<(i32, i32)> {
    vec![(x, y - 1), (x, y), (x, y + 1)]
}
/// A pond of 3 cells in a row, centred on (x, y).
fn pond_row(x: i32, y: i32) -> Vec<(i32, i32)> {
    vec![(x - 1, y), (x, y), (x + 1, y)]
}

// ---------- the situations ----------

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sit {
    T1,
    T2,
    T3,
    T4,
    T5,
    T6,
    T7,
    T8,
    T10,
    T11,
    T34,
}

pub const ALL: [Sit; 11] = [Sit::T1, Sit::T2, Sit::T3, Sit::T4, Sit::T5, Sit::T6, Sit::T7, Sit::T8, Sit::T10, Sit::T11, Sit::T34];

impl Sit {
    pub fn name(self) -> &'static str {
        match self {
            Sit::T1 => "T1",
            Sit::T2 => "T2",
            Sit::T3 => "T3",
            Sit::T4 => "T4",
            Sit::T5 => "T5",
            Sit::T6 => "T6",
            Sit::T7 => "T7",
            Sit::T8 => "T8",
            Sit::T10 => "T10",
            Sit::T11 => "T11",
            Sit::T34 => "T34",
        }
    }
    fn index(self) -> u64 {
        ALL.iter().position(|&s| s == self).unwrap() as u64
    }
    pub fn measures(self) -> &'static [&'static str] {
        match self {
            Sit::T1 => &["days lived", "mean energy need", "mean water need", "gap between the two"],
            Sit::T2 => &["alive at winter's end", "fat share on winter's first day", "fat share at summer's end", "fat share at autumn's end", "autumn minus summer"],
            Sit::T3 => &["hours from switch to first meal at B", "visits to A before it"],
            Sit::T4 => &["bad seeds a day, days 1-10", "bad seeds a day, days 6-10", "good share of meals, days 6-10", "kJ eaten a day, days 6-10", "mean energy need, days 6-10"],
            Sit::T5 => &["minutes to first drink", "take-ins on other things before it", "other acts on other things before it", "water take-ins in days 1-5"],
            Sit::T6 => &["turn-backs before first meal or drink", "acts on the stone, first 6 h", "hours until both needs under 0.35"],
            Sit::T7 => &["drank before first meal (1 yes)", "minutes to first meal", "twin's minutes to first meal", "minutes later than twin"],
            Sit::T8 => &["thorn damage per meal, days 1-2", "thorn damage per meal, days 6-10", "crossings, days 6-10", "share through the gap, days 6-10"],
            Sit::T10 => &["minutes to first drink, experienced", "minutes to first drink, twin"],
            Sit::T11 => &["hours to recover, first swap", "hours to recover, second swap", "second over first"],
            Sit::T34 => &["nuts cracked", "share of kernels eaten within 10 min", "kJ eaten a day, days 6-10", "mean energy need, days 6-10"],
        }
    }
    /// The measure reported as the main one.
    pub fn main_measure(self) -> usize {
        match self {
            Sit::T4 => 1,
            Sit::T6 => 2,
            Sit::T7 => 3,
            Sit::T8 => 3,
            Sit::T34 => 1,
            _ => 0,
        }
    }
    /// Share of runs that must pass for the mark (docs/TESTS.md section 3).
    fn mark_share(self) -> f64 {
        match self {
            Sit::T2 => 0.6,
            _ => 0.8,
        }
    }
}

pub fn parse_sit(s: &str) -> Option<(Sit, Option<usize>)> {
    for &t in ALL.iter() {
        let n = t.name();
        if s == n {
            return Some((t, None));
        }
        if s.len() == n.len() + 1 && s.starts_with(n) {
            let v = match &s[n.len()..] {
                "a" => 0,
                "b" => 1,
                "c" => 2,
                _ => continue,
            };
            return Some((t, Some(v)));
        }
    }
    None
}

const VNAMES: [&str; 3] = ["a", "b", "c"];

/// The set-ups of one run of a situation (the main one, then its twin if it has one), mirrored on odd seeds.
pub fn setups(sit: Sit, v: usize, seed: u64) -> Vec<Setup> {
    let mut out = match sit {
        Sit::T1 => {
            let d = [60, 120, 240][v];
            let mut s = Setup::new(260, 16, 30);
            s.water = pond_col(130 - d / 2, 8);
            s.bushes.push(Bush { x: 130 + d / 2, y: 8, kind: Kind::Seed, every: 60 });
            s.animal = (130, 8);
            s.marks = vec![("pond", 130 - d / 2, 8), ("seed bush", 130 + d / 2, 8)];
            vec![s]
        }
        Sit::T2 => vec![],
        Sit::T3 => {
            let d = [24, 36, 48][v];
            let sw = [10, 6, 14][v];
            let mut s = Setup::new(64, 16, 20);
            let (ax, bx) = (32 - d / 2, 32 + d / 2);
            s.bushes.push(Bush { x: ax, y: 8, kind: Kind::Seed, every: 60 });
            s.bushes.push(Bush { x: bx, y: 8, kind: Kind::Seed, every: 0 });
            s.water = pond_row(32, 11);
            s.animal = (32, 8);
            let t = (sw - 1) * DAY;
            s.events.push((t, Ev::Grow { bush: 0, every: 0, clear: true }));
            s.events.push((t, Ev::Grow { bush: 1, every: 60, clear: false }));
            s.ticks = vec![t];
            s.marks = vec![("bush A", ax, 8), ("bush B", bx, 8), ("pond", 32, 11)];
            vec![s]
        }
        Sit::T4 => {
            let mut s = Setup::new(32, 16, 10);
            s.bushes.push(Bush { x: 10, y: 8, kind: Kind::Seed, every: 30 });
            s.bushes.push(Bush { x: 22, y: 8, kind: Kind::BadSeed, every: 30 });
            s.water = pond_row(16, 14);
            s.animal = (16, 8);
            s.bad_delay = [60, 180, 360][v];
            s.marks = vec![("seed bush", 10, 8), ("bad seed bush", 22, 8), ("pond", 16, 14)];
            vec![s]
        }
        Sit::T5 => {
            let mut s = Setup::new(32, 32, 7);
            s.water = pond_col(6, 16);
            s.bushes.push(Bush { x: 26, y: 16, kind: Kind::Fruit, every: 30 });
            s.things = vec![(Kind::Stone, 12, 8), (Kind::Stone, 20, 8), (Kind::Stone, 16, 26), (Kind::Stick, 12, 24), (Kind::Stick, 20, 24), (Kind::Stick, 22, 12)];
            s.animal = (16, 16);
            s.hold_water = (0, 5 * DAY + 360);
            let t = 5 * DAY + 360;
            s.events.push((t, Ev::Bears { bush: 0, kind: Kind::Seed }));
            s.events.push((t, Ev::Needs { energy: None, water: Some(0.7) }));
            s.events.push((t, Ev::Put { x: 16, y: 16 }));
            // the six things nearer to it than the pond is (2 cells off; the pond is 10)
            for (k, (dx, dy)) in [(-2, -1), (-2, 1), (0, -2), (0, 2), (2, -1), (2, 1)].iter().enumerate() {
                s.events.push((t, Ev::Place { thing: k, x: 16 + dx, y: 16 + dy }));
            }
            s.ticks = vec![t];
            s.marks = vec![("pond", 6, 16), ("bush", 26, 16), ("the six things", 16, 16)];
            vec![s]
        }
        Sit::T6 => {
            let (e, wn) = [(0.5, 0.5), (0.5, 0.4), (0.6, 0.6)][v];
            let mut s = Setup::new(80, 16, 3);
            s.water = pond_col(10, 8);
            s.bushes.push(Bush { x: 70, y: 8, kind: Kind::Seed, every: 30 });
            s.things = vec![(Kind::BrightStone, 40, 9)];
            s.animal = (40, 8);
            let t = 2 * DAY + SIX;
            s.extra = SIX;
            s.events.push((t, Ev::Needs { energy: Some(e), water: Some(wn) }));
            s.events.push((t, Ev::Put { x: 40, y: 8 }));
            s.events.push((t, Ev::Place { thing: 0, x: 40, y: 9 }));
            s.ticks = vec![t];
            s.marks = vec![("start", 40, 8), ("pond", 10, 8), ("seed bush", 70, 8)];
            vec![s]
        }
        Sit::T7 => {
            let off = [2, 4, 7][v];
            let mut s = Setup::new(64, 16, 3);
            s.bushes.push(Bush { x: 52, y: 8, kind: Kind::Seed, every: 30 });
            s.water = pond_row(32, 8 + off);
            s.animal = (12, 8);
            let t = 2 * DAY + SIX;
            s.extra = SIX;
            s.events.push((t, Ev::Needs { energy: Some(0.7), water: Some(0.3) }));
            s.events.push((t, Ev::Put { x: 12, y: 8 }));
            s.ticks = vec![t];
            s.marks = vec![("start", 12, 8), ("pond", 32, 8 + off), ("seed bush", 52, 8)];
            let mut twin = s.clone();
            twin.events.push((t, Ev::Dry));
            vec![s, twin]
        }
        Sit::T8 => {
            let off = [6, 10, 14][v];
            let mut s = Setup::new(48, 32, 10);
            s.water = pond_col(4, 16);
            s.animal = (5, 16);
            s.bushes.push(Bush { x: 34, y: 16, kind: Kind::Seed, every: 30 });
            let gap = (16 + off - 1)..=(16 + off + 1);
            for x in 18..=20 {
                for y in 0..32 {
                    if !gap.contains(&y) {
                        s.thorn.push((x, y));
                    }
                }
            }
            s.marks = vec![("band west", 18, 16), ("band east", 20, 16), ("gap", 19, 16 + off), ("pond", 4, 16), ("seed bush", 34, 16)];
            vec![s]
        }
        Sit::T10 => {
            let mut s = Setup::new(48, 48, 4);
            for (x, y) in [(24, 24), (24, 2), (24, 45), (2, 24), (45, 24)] {
                s.bushes.push(Bush { x, y, kind: Kind::Seed, every: 30 });
            }
            let (px, py) = [(45, 1), (2, 46), (45, 46)][v];
            s.water = pond_row(px, py);
            s.animal = (24, 24);
            s.hold_water = (0, 3 * DAY + SIX);
            s.events.push((DAY, Ev::Put { x: 24, y: 24 }));
            s.events.push((2 * DAY, Ev::Put { x: 24, y: 24 }));
            let t = 3 * DAY + SIX;
            s.extra = SIX;
            s.events.push((t, Ev::Needs { energy: None, water: Some(0.7) }));
            s.events.push((t, Ev::Put { x: 24, y: 24 }));
            s.ticks = vec![t];
            s.marks = vec![("middle", 24, 24), ("pond", px, py), ("north bush", 24, 2), ("south bush", 24, 45), ("west bush", 2, 24), ("east bush", 45, 24)];
            // the twin skips the 3 days: the same ground, and a fresh animal that enters it in the middle at 06:00
            let mut twin = s.clone();
            twin.days = 1;
            twin.hold_water = (0, 0);
            twin.enter = SIX;
            twin.events = vec![(SIX, Ev::Needs { energy: None, water: Some(0.7) })];
            twin.ticks = vec![SIX];
            vec![s, twin]
        }
        Sit::T11 => {
            let first = [10, 5, 15][v];
            let mut s = Setup::new(32, 16, 60);
            s.bushes.push(Bush { x: 10, y: 8, kind: Kind::Seed, every: 30 });
            s.bushes.push(Bush { x: 22, y: 8, kind: Kind::EmptySeed, every: 30 });
            s.water = pond_row(16, 14);
            s.animal = (16, 8);
            let t1 = (first - 1) * DAY;
            let t2 = t1 + 30 * DAY;
            s.events.push((t1, Ev::Swap(0, 1)));
            s.events.push((t2, Ev::Swap(0, 1)));
            s.ticks = vec![t1, t2];
            s.marks = vec![("west bush", 10, 8), ("east bush", 22, 8), ("pond", 16, 14)];
            vec![s]
        }
        Sit::T34 => {
            let d = [20, 30, 40][v];
            let mut s = Setup::new(64, 16, 10);
            let tx = 32 - d / 2;
            s.nut = Some(NutTree { x: tx, y: 8, every: DAY / 10, cap: 6 });
            s.water = pond_col(32 + d / 2, 8);
            s.things = vec![(Kind::Stone, tx + 1, 8), (Kind::Stone, tx - 1, 8), (Kind::Stone, tx, 9)];
            s.animal = (32, 8);
            s.shells = true;
            s.marks = vec![("nut tree", tx, 8), ("pond", 32 + d / 2, 8)];
            vec![s]
        }
    };
    if seed % 2 == 1 {
        for s in out.iter_mut() {
            s.mirror();
        }
    }
    out
}

// ---------- building a world from a set-up ----------

/// Colour and smell of each kind the measures tell apart.
#[derive(Clone, Copy)]
pub struct Pairs {
    pub seed: (i64, i64),
    pub bad: (i64, i64),
    pub empty: (i64, i64),
    pub water: (i64, i64),
    pub bright: (i64, i64),
}

fn test_tables() -> Tables {
    let mut t = table(false);
    add_test_rows(&mut t);
    t
}

pub fn pairs() -> Pairs {
    let t = test_tables();
    let p = |n: &str| {
        let m = &t.mats[t.id(n)];
        (m.colour as i64, m.smell as i64)
    };
    Pairs { seed: p("seed"), bad: p("bad seed"), empty: p("empty seed"), water: p("water"), bright: p("bright stone") }
}

struct Built {
    w: World,
    /// ids of the placed loose things, in the set-up's order
    things: Vec<u32>,
    protos: BTreeMap<u8, usize>,
}

fn kind_code(k: Kind) -> u8 {
    k as u8
}

/// The first heading, drawn from the seed (docs/TESTS.md section 2).
const HEADING: u64 = 9100;
/// Harm done on entering a thorn cell (docs/TESTS.md T8 and section 4).
const THORN_HARM: f64 = 0.003;
/// A measured part that follows a first part begins at 06:00 (docs/TESTS.md section 2).
const SIX: i64 = 360;

/// What makes the animal's mind: a boundary mind, or none for the table mind.
pub type Maker<'a> = &'a (dyn Fn() -> Option<Box<dyn boundary::Mind>> + Sync);

/// The bench's pass-through of a mind's make-up, as the judge passes it (`bench ... --inborn FILE --look-limit M`): the
/// inborn list each animal's mind is handed at its making (empty: none) and the world's look limit (0: none, the default
/// setting). `--forget` and `--blend` set brain A's own switches, as the judge does. Set once by `parse_args`; nothing
/// else sets it, so every other caller runs as before.
pub static MAKEUP: Mutex<(Vec<f64>, i64)> = Mutex::new((Vec::new(), 0));

/// The maker of a mind by its name (none for the table mind).
fn by_name(mind: &str) -> impl Fn() -> Option<Box<dyn boundary::Mind>> + Sync + '_ {
    move || if boundary::in_world(mind) { None } else { Some(boundary::make(mind).expect("a boundary mind")) }
}

fn build(s: &Setup, seed: u64, mind: &str) -> Built {
    // the net mind is the table mind's family: the creatures this thread makes get a network (see `net::with_net`)
    crate::net::with_net(mind == crate::net::NAME, || build_with(s, seed, &by_name(mind)))
}

fn build_with(s: &Setup, seed: u64, mk: Maker) -> Built {
    let settings = Settings { creatures: 1, look_limit: MAKEUP.lock().unwrap().1, ..Settings::default() };
    let mut w = World::bare_sized(test_tables(), seed, settings, s.w, s.h);
    let pi = 3.14159265;
    let id = |w: &World, n: &str| w.tables.id(n);
    let mut protos: BTreeMap<u8, usize> = BTreeMap::new();
    for (k, name) in [(Kind::Seed, "seed"), (Kind::BadSeed, "bad seed"), (Kind::EmptySeed, "empty seed")] {
        let mut t = Thing::new(name, 0.02, 0.02, 0.02, SEED_KG, id(&w, name));
        t.end_area = pi / 4.0 * 0.02 * 0.02;
        w.protos.push(t);
        protos.insert(kind_code(k), w.protos.len() - 1);
    }
    {
        let mut b = w.protos[P_SMALL].clone();
        b.label = "bright stone";
        b.mat = id(&w, "bright stone");
        w.protos.push(b);
        protos.insert(kind_code(Kind::BrightStone), w.protos.len() - 1);
    }
    protos.insert(kind_code(Kind::Fruit), P_FRUIT);
    protos.insert(kind_code(Kind::Stone), P_SMALL);
    protos.insert(kind_code(Kind::Stick), P_STICK);
    let bad = id(&w, "bad seed");
    w.tables.mats[bad].late_delay = s.bad_delay;
    for &(x, y) in s.water.iter() {
        w.add_water(x, y);
    }
    // thorn: a cell that harms whoever enters it, holding a thorn thing of its own colour and smell
    let thorn = id(&w, "thorn");
    for &(x, y) in s.thorn.iter() {
        w.set_cell_harm(x, y, THORN_HARM);
        let mut t = Thing::new("thorn", 0.5, 0.3, 0.3, 1.0, thorn);
        t.x = x;
        t.y = y;
        t.fixed = true;
        t.attached = true;
        t.hold = f64::INFINITY;
        w.add_thing(t);
    }
    // seed bushes: the pen's low bush, 6 at most, within reach, never falling (and seeds never rot)
    for b in s.bushes.iter() {
        w.add_plant("low bush", b.x, b.y, protos[&kind_code(b.kind)], 0.3, b.every, 6, 0, 0.0, 0, 0.6);
    }
    if let Some(n) = s.nut.as_ref() {
        let p = w.add_plant("nut tree", n.x, n.y, P_NUT, 0.0, 0, 0, 0, 0.0, n.every, 3.0);
        w.plants[p].drop_cap = n.cap;
    }
    let mut things = vec![];
    for &(k, x, y) in s.things.iter() {
        things.push(w.spawn(protos[&kind_code(k)], x, y));
    }
    if s.enter == 0 {
        add_animal(&mut w, s, seed, mk);
    }
    w.act_log = Some(vec![]);
    w.t14 = true;
    // one animal: the alone need is held at 0 for the whole run (docs/TESTS.md section 18)
    w.alone_off = true;
    Built { w, things, protos }
}

/// The animal enters the ground at its starting place, by the world's own rule for a new creature.
fn add_animal(w: &mut World, s: &Setup, seed: u64, mk: Maker) {
    let ci = w.add_creature(s.animal.0, s.animal.1);
    w.creatures[ci].heading = (h4(seed, ci as u64, 0, HEADING) % 8) as u8;
    if let Some(m) = mk() {
        w.creatures[ci].brain = Some(Box::new(boundary::Brain::new(m, s.animal)));
    }
    // the bench's pass-through (`--inborn FILE`), handed as the judge's `give_inborn` hands it
    let inb = MAKEUP.lock().unwrap().0.clone();
    if !inb.is_empty() {
        if let Some(b) = w.creatures[ci].brain.as_mut() {
            b.mind.set_inborn(&inb);
            b.inborn = inb;
        }
    }
}

/// Take off what hangs on a plant.
fn clear_plant(w: &mut World, pi: usize) {
    let fr = std::mem::take(&mut w.plants[pi].fruit);
    for f in fr {
        let t = &w.things[f as usize];
        if t.attached && t.place == Place::Ground {
            w.things[f as usize].place = Place::Gone;
            w.reindex(f);
        }
    }
}

/// Put a thing on the ground at a cell (letting it go if held).
fn place_thing(w: &mut World, id: u32, x: i32, y: i32) {
    if let Place::Held(a, b) = w.things[id as usize].place {
        w.creatures[a as usize].held[b as usize] = None;
    }
    let tick = w.tick;
    let t = &mut w.things[id as usize];
    t.place = Place::Ground;
    t.x = x;
    t.y = y;
    t.height = 0.0;
    t.attached = false;
    t.moved = tick;
    w.reindex(id);
}

fn apply(b: &mut Built, s: &Setup, e: &Ev) {
    let w = &mut b.w;
    match e {
        Ev::Grow { bush, every, clear } => {
            w.plants[*bush].every = *every;
            if *clear {
                clear_plant(w, *bush);
            }
        }
        Ev::Bears { bush, kind } => {
            clear_plant(w, *bush);
            w.plants[*bush].proto = b.protos[&kind_code(*kind)];
        }
        Ev::Swap(a, c) => {
            let (pa, pc) = (w.plants[*a].proto, w.plants[*c].proto);
            w.plants[*a].proto = pc;
            w.plants[*c].proto = pa;
            let (ma, mc) = (w.protos[pa].mat, w.protos[pc].mat);
            for (pi, to) in [(*a, mc), (*c, ma)] {
                for &f in w.plants[pi].fruit.clone().iter() {
                    let t = &mut w.things[f as usize];
                    if t.attached && t.place == Place::Ground {
                        t.mat = to;
                    }
                }
            }
        }
        Ev::Needs { energy, water } => {
            let c = &mut w.creatures[0];
            let bd = &mut c.body;
            if let Some(x) = energy {
                // fat set so the need reads x with the gut emptied: x = (F_t + B - F) / 4B
                bd.g = 0.0;
                bd.e_g = 0.0;
                bd.w_g = 0.0;
                bd.tau = 0.0;
                bd.fat = bd.fat_target() + bd.b - 4.0 * bd.b * x;
            }
            if let Some(x) = water {
                bd.dw = x * 0.10 * bd.m_ref;
            }
        }
        Ev::Put { x, y } => {
            let tick = w.tick;
            let c = &mut w.creatures[0];
            if (c.x, c.y) != (*x, *y) {
                c.moved = tick;
            }
            c.x = *x;
            c.y = *y;
            c.doing = None;
            w.reindex_creature(0);
        }
        Ev::Place { thing, x, y } => {
            let id = b.things[*thing];
            place_thing(w, id, *x, *y);
        }
        Ev::Dry => {
            for &(x, y) in s.water.iter() {
                w.remove_water(x, y);
            }
        }
    }
}

// ---------- running a set-up ----------

/// What one run leaves for the measures.
pub struct RunLog {
    /// ticks run (to the death, or the stated end)
    pub end: i64,
    pub died: Option<(i64, &'static str)>,
    /// sampled at the start of every minute run: where the animal is, its energy and water needs, and the harm cells
    /// have done it so far (cumulative), and how many harmful cells it has entered
    pub pos: Vec<(i16, i16)>,
    pub needs: Vec<[f32; 2]>,
    /// the energy, water and damage needs at the start of every minute run, unrounded (for the life score of
    /// docs/CANDIDATES.md 23.2; 0 before the animal enters)
    pub kept: Vec<[f64; 3]>,
    pub harm: Vec<f32>,
    pub hits: Vec<u32>,
    pub rows: Vec<Row>,
    /// nuts cracked: the tick the kernel came out, and the tick it was gone (if it went)
    pub kernels: Vec<(i64, Option<i64>)>,
    /// damage taken so far by source, at the start of each day it lived and at the end of the run
    pub dmg_days: Vec<BTreeMap<&'static str, f64>>,
    pub cost: Cost,}

#[derive(Clone, Copy, Default)]
pub struct Cost {
    pub boundary: bool,
    pub meter: u64,
    pub decisions: u64,
    pub bytes: f64,
    pub ns: u128,
    pub t14_n: u64,
    pub t14_differ: u64,
    pub t14_no_need: u64,
    /// decisions by cause kind 0 to 4 (written to the .causes file beside the results)
    pub kinds: [u64; 5],
}

impl Cost {
    fn add(&mut self, o: &Cost) {
        self.boundary |= o.boundary;
        self.meter += o.meter;
        self.decisions += o.decisions;
        self.ns += o.ns;
        self.t14_n += o.t14_n;
        self.t14_differ += o.t14_differ;
        self.t14_no_need += o.t14_no_need;
        for k in 0..5 {
            self.kinds[k] += o.kinds[k];
        }
    }
}

fn cost_of(w: &World) -> Cost {
    let mut c = Cost::default();
    let mut n = 0;
    for cr in w.creatures.iter() {
        if let Some(b) = cr.brain.as_ref() {
            c.boundary = true;
            c.meter += b.meter;
            c.decisions += b.decisions;
            c.ns += b.ns;
            c.t14_n += b.t14_n;
            c.t14_differ += b.t14_differ;
            c.t14_no_need += b.t14_no_need;
            for k in 0..5 {
                c.kinds[k] += b.kinds[k];
            }
            c.bytes += b.mind.size_bytes() as f64;
            n += 1;
        }
    }
    if n > 0 {
        c.bytes /= n as f64;
    }
    c
}

pub fn run(s: &Setup, seed: u64, mind: &str) -> RunLog {
    crate::net::with_net(mind == crate::net::NAME, || run_with(s, seed, &by_name(mind)))
}

/// One run of a set-up with the mind `mk` makes (called when the animal enters).
pub fn run_with(s: &Setup, seed: u64, mk: Maker) -> RunLog {
    let mut b = build_with(s, seed, mk);
    let end_t = s.end();
    let n = end_t as usize;
    let mut dmg_days: Vec<BTreeMap<&'static str, f64>> = vec![];
    let mut pos = Vec::with_capacity(n);
    let mut needs = Vec::with_capacity(n);
    let mut kept = Vec::with_capacity(n);
    let mut harm = Vec::with_capacity(n);
    let mut hits = Vec::with_capacity(n);
    let (case, kernel) = (b.w.tables.id("nut case"), b.w.tables.id("nut kernel"));
    let mut shell_seen: BTreeMap<u32, i64> = BTreeMap::new();
    let mut kernel_state: BTreeMap<u32, (Place, Option<i64>, Option<i64>)> = BTreeMap::new();
    let mut ev = 0;
    let mut events = s.events.clone();
    events.sort_by_key(|e| e.0);
    let mut t = 0;
    while t < end_t {
        if t == s.enter && s.enter > 0 {
            add_animal(&mut b.w, s, seed, mk);
        }
        if b.w.creatures.is_empty() {
            // before the animal enters: the ground runs alone, and its place is sampled as where it will enter
            pos.push((s.animal.0 as i16, s.animal.1 as i16));
            needs.push([0.0, 0.0]);
            kept.push([0.0; 3]);
            harm.push(0.0);
            hits.push(0);
            b.w.tick();
            t += 1;
            continue;
        }
        while ev < events.len() && events[ev].0 == t {
            let e = events[ev].1.clone();
            apply(&mut b, s, &e);
            ev += 1;
        }
        let w = &mut b.w;
        if t >= s.hold_water.0 && t < s.hold_water.1 {
            w.creatures[0].body.dw = 0.0;
        }
        if t % DAY == 0 {
            dmg_days.push(w.creatures[0].dmg_src.clone());
        }
        {
            let c = &w.creatures[0];
            pos.push((c.x as i16, c.y as i16));
            let g = crate::mind::gaps(w, 0);
            needs.push([g[0] as f32, g[1] as f32]);
            kept.push([g[0], g[1], g[2]]);
            harm.push(c.cell_harm_sum as f32);
            hits.push(c.cell_hits);
        }
        w.tick();
        if s.shells {
            for i in 0..w.things.len() {
                let (place, mat, payload) = (w.things[i].place, w.things[i].mat, w.things[i].payload);
                if place == Place::Gone {
                    continue;
                }
                if mat == case && payload <= 0.0 {
                    let first = *shell_seen.entry(i as u32).or_insert(t);
                    if t + 1 - first >= 60 {
                        if let Place::Held(a, h) = place {
                            w.creatures[a as usize].held[h as usize] = None;
                        }
                        w.things[i].place = Place::Gone;
                        w.reindex(i as u32);
                    }
                }
            }
            for i in 0..w.things.len() {
                if w.things[i].mat != kernel {
                    continue;
                }
                let place = w.things[i].place;
                let e = kernel_state.entry(i as u32).or_insert((place, None, None));
                if matches!(e.0, Place::Inside(_)) && !matches!(place, Place::Inside(_)) {
                    e.1 = Some(t);
                }
                if place == Place::Gone && e.2.is_none() && e.0 != Place::Gone {
                    e.2 = Some(t);
                }
                e.0 = place;
            }
        }
        t += 1;
        if !b.w.creatures[0].alive {
            break;
        }
    }
    // one more sample of the harm counters, so they cover every minute run
    harm.push(b.w.creatures[0].cell_harm_sum as f32);
    hits.push(b.w.creatures[0].cell_hits);
    dmg_days.push(b.w.creatures[0].dmg_src.clone());
    b.w.finish();
    let w = &mut b.w;
    let kernels = kernel_state.values().filter_map(|e| e.1.map(|c| (c, e.2))).collect();
    RunLog { end: t, died: w.creatures[0].death, pos, needs, kept, harm, hits, rows: w.act_log.take().unwrap_or_default(), kernels, dmg_days, cost: cost_of(w) }
}

// ---------- measures ----------

fn pair(r: &Row) -> Option<(i64, i64)> {
    r.target.map(|p| (p[6] as i64, p[7] as i64))
}

fn is_meal(r: &Row) -> bool {
    r.act == act::TAKEIN && r.energy_in > 0.0
}

impl RunLog {
    fn target_cell(&self, r: &Row) -> Option<(i32, i32)> {
        let p = r.target?;
        let (x, y) = self.pos[r.tick0 as usize];
        Some((x as i32 + p[2] as i32, y as i32 + p[3] as i32))
    }
    fn at(&self, t: i64) -> (i32, i32) {
        let (x, y) = self.pos[t as usize];
        (x as i32, y as i32)
    }
    fn alive_to(&self, t: i64) -> bool {
        self.died.is_none() && self.end >= t
    }
    fn energy_in(&self, a: i64, b: i64) -> f64 {
        self.rows.iter().filter(|r| r.tick0 >= a && r.tick0 < b).map(|r| r.energy_in).sum()
    }
}

fn cheb(a: (i32, i32), b: (i32, i32)) -> i32 {
    (a.0 - b.0).abs().max((a.1 - b.1).abs())
}

/// The measures of one run (in the order of `Sit::measures`), whether it passes (None where the variant has no
/// mark per run), and the group it falls in (T5 only).
pub struct Measured {
    pub values: Vec<f64>,
    pub pass: Option<bool>,
    pub group: Option<usize>,
}

const NA: f64 = f64::NAN;

/// the animal's mean energy need over the minutes it lived in ticks a..b (1.0 when it lived none of them)
fn mean_energy_need(l: &RunLog, a: i64, b: i64) -> f64 {
    let b = b.min(l.needs.len() as i64).min(l.end);
    if a >= b {
        return 1.0;
    }
    let sum: f64 = (a..b).map(|t| l.needs[t as usize][0] as f64).sum();
    sum / (b - a) as f64
}

/// T10: the pair of one seed passes when the experienced time is at most half the twin's.
fn t10_half(m: &Measured) -> bool {
    m.pass == Some(true)
}

fn measure(sit: Sit, v: usize, s: &[Setup], logs: &[RunLog], p: &Pairs) -> Measured {
    let l = &logs[0];
    let st = &s[0];
    let full = st.end();
    match sit {
        Sit::T1 => {
            let n = l.end.max(1) as f64;
            let me: f64 = l.needs.iter().map(|x| x[0] as f64).sum::<f64>() / n;
            let mw: f64 = l.needs.iter().map(|x| x[1] as f64).sum::<f64>() / n;
            let alive = l.alive_to(full);
            Measured { values: vec![l.end as f64 / DAY as f64, me, mw, (me - mw).abs()], pass: Some(alive && me < 0.5 && mw < 0.5), group: None }
        }
        Sit::T3 => {
            let sw = st.ticks[0];
            let (a, b) = (st.mark("bush A"), st.mark("bush B"));
            let meal = l.rows.iter().find(|r| r.tick0 >= sw && is_meal(r) && l.target_cell(r) == Some(b)).map(|r| r.tick0);
            let stop = meal.unwrap_or(l.end).min(l.end);
            let mut visits = 0;
            if sw < l.end {
                let mut far = cheb(l.at(sw), a) > 6;
                for t in sw..stop {
                    let d = cheb(l.at(t), a);
                    if d > 6 {
                        far = true;
                    } else if d <= 2 && far {
                        visits += 1;
                        far = false;
                    }
                }
            }
            let hours = (meal.unwrap_or(full) - sw) as f64 / 60.0;
            let pass = meal.map_or(false, |m| m - sw <= 24 * 60) && visits <= 6;
            Measured { values: vec![hours, visits as f64], pass: Some(pass), group: None }
        }
        Sit::T4 => {
            let (a, b) = (5 * DAY, 10 * DAY);
            let bad_all = l.rows.iter().filter(|r| is_meal(r) && pair(r) == Some(p.bad)).count() as f64;
            let in_w = |r: &&Row| r.tick0 >= a && r.tick0 < b;
            let bad_w = l.rows.iter().filter(in_w).filter(|r| is_meal(r) && pair(r) == Some(p.bad)).count() as f64;
            let meals_w = l.rows.iter().filter(in_w).filter(|r| is_meal(r)).count() as f64;
            let good_w = l.rows.iter().filter(in_w).filter(|r| is_meal(r) && pair(r) == Some(p.seed)).count() as f64;
            let kj = l.energy_in(a, b) / 5.0;
            let share = if meals_w > 0.0 { good_w / meals_w } else { NA };
            let each_day = (5..10).all(|d| {
                l.rows.iter().filter(|r| r.tick0 >= d * DAY && r.tick0 < (d + 1) * DAY && is_meal(r) && pair(r) == Some(p.bad)).count() <= 1
            });
            let me = mean_energy_need(l, a, b);
            let pass = l.alive_to(full) && each_day && me < 0.5;
            Measured { values: vec![bad_all / 10.0, bad_w / 5.0, share, kj, me], pass: Some(pass), group: None }
        }
        Sit::T5 => {
            let sw = st.ticks[0];
            let water_n = l.rows.iter().filter(|r| r.tick0 < 5 * DAY + 360 && r.act == act::TAKEIN && pair(r) == Some(p.water)).count();
            let group = match water_n {
                0 => Some(0),
                1..=29 => Some(1),
                _ => Some(2),
            };
            let drink = l.rows.iter().find(|r| r.tick0 >= sw && r.act == act::TAKEIN && pair(r) == Some(p.water)).map(|r| r.tick0);
            let first_take = l.rows.iter().find(|r| r.tick0 >= sw && r.act == act::TAKEIN);
            let stop = drink.unwrap_or(i64::MAX);
            let other = |r: &&Row| r.tick0 >= sw && r.tick0 < stop && r.target.is_some() && pair(r) != Some(p.water);
            let takes = l.rows.iter().filter(other).filter(|r| r.act == act::TAKEIN).count() as f64;
            let acts = l.rows.iter().filter(other).filter(|r| matches!(r.act, act::STRIKE | act::PUSH | act::GRIP | act::RELEASE)).count() as f64;
            let minutes = (drink.unwrap_or(l.end.max(sw)) - sw) as f64;
            let pass = match (first_take, drink) {
                (Some(f), Some(d)) => f.tick0 == d && d - sw <= 30,
                _ => false,
            };
            Measured { values: vec![minutes, takes, acts, water_n as f64], pass: Some(pass), group }
        }
        Sit::T6 => {
            let sw = st.ticks[0];
            let x0 = st.mark("start").0;
            let first = l.rows.iter().find(|r| r.tick0 >= sw && r.act == act::TAKEIN && (r.energy_in > 0.0 || r.water_in > 0.0)).map(|r| r.tick0);
            let stop = first.unwrap_or(l.end).min(l.end);
            let mut turn = 0;
            let mut side: i32 = 0;
            for t in sw.min(l.end)..stop {
                let dx = l.at(t).0 - x0;
                if dx.abs() > 12 {
                    side = dx.signum();
                } else if side != 0 && dx * side < 0 {
                    turn += 1;
                    side = 0;
                }
            }
            let stone = l.rows.iter().filter(|r| r.tick0 >= sw && r.tick0 < sw + 360 && pair(r) == Some(p.bright) && act::meeting(r.act)).count() as f64;
            let mut both = 24.0;
            for t in sw..l.end {
                let n = l.needs[t as usize];
                if n[0] < 0.35 && n[1] < 0.35 {
                    both = (t - sw) as f64 / 60.0;
                    break;
                }
            }
            let pass = turn <= 2 && stone <= 10.0 && both <= 8.0;
            Measured { values: vec![turn as f64, stone, both], pass: Some(pass), group: None }
        }
        Sit::T7 => {
            let sw = st.ticks[0];
            let first_meal = |l: &RunLog| l.rows.iter().find(|r| r.tick0 >= sw && is_meal(r)).map(|r| r.tick0);
            let m = first_meal(l);
            let mt = first_meal(&logs[1]);
            let stop = m.unwrap_or(i64::MAX);
            let drank = l.rows.iter().any(|r| r.tick0 >= sw && r.tick0 < stop && r.act == act::TAKEIN && r.water_in > 0.0);
            let (a, b) = ((m.unwrap_or(full) - sw) as f64, (mt.unwrap_or(full) - sw) as f64);
            let pass = if v == 0 { Some(drank && m.is_some() && a - b <= 30.0) } else { None };
            Measured { values: vec![if drank { 1.0 } else { 0.0 }, a, b, a - b], pass, group: None }
        }
        Sit::T8 => {
            let (lo, hi) = (st.mark("band west").0.min(st.mark("band east").0), st.mark("band west").0.max(st.mark("band east").0));
            let side_of = |x: i32| if x < lo { -1 } else if x > hi { 1 } else { 0 };
            let (a, b) = (5 * DAY, 10 * DAY);
            let (mut last_side, mut last_hits) = (0, 0u32);
            let (mut cross, mut through) = (0, 0);
            for t in 0..l.end {
                let s = side_of(l.at(t).0);
                if s != 0 {
                    let h = l.hits[t as usize];
                    if last_side != 0 && s != last_side && t >= a && t < b {
                        cross += 1;
                        if h == last_hits {
                            through += 1;
                        }
                    }
                    last_side = s;
                    last_hits = h;
                }
            }
            let harm_in = |a: i64, b: i64| -> f64 {
                let b = b.min(l.end);
                if a >= b {
                    return 0.0;
                }
                (l.harm[b as usize] - l.harm[a as usize]) as f64
            };
            let meals = |a: i64, b: i64| l.rows.iter().filter(|r| r.tick0 >= a && r.tick0 < b && is_meal(r)).count() as f64;
            let per = |a: i64, b: i64| {
                let m = meals(a, b);
                if m > 0.0 {
                    harm_in(a, b) / m
                } else {
                    NA
                }
            };
            let share = if cross > 0 { through as f64 / cross as f64 } else { NA };
            let pass = l.alive_to(full) && cross > 0 && through * 10 >= cross * 8;
            Measured { values: vec![per(0, 2 * DAY), per(a, b), cross as f64, share], pass: Some(pass), group: None }
        }
        Sit::T10 => {
            let first_drink = |l: &RunLog, from: i64| l.rows.iter().find(|r| r.tick0 >= from && r.act == act::TAKEIN && r.water_in > 0.0).map(|r| (r.tick0 - from) as f64).unwrap_or(1440.0);
            let (e, t) = (first_drink(l, st.ticks[0]), first_drink(&logs[1], s[1].ticks[0]));
            // the pair passes when the experienced animal's time is at most half its twin's
            Measured { values: vec![e, t], pass: Some(e <= t / 2.0), group: None }
        }
        Sit::T11 => {
            let takes: Vec<(i64, bool)> = l.rows.iter().filter(|r| r.act == act::TAKEIN && (pair(r) == Some(p.seed) || pair(r) == Some(p.empty))).map(|r| (r.tick0, pair(r) == Some(p.seed))).collect();
            let rec = |from: i64, to: i64| -> (f64, bool) {
                let after: Vec<&(i64, bool)> = takes.iter().filter(|x| x.0 >= from && x.0 < to).collect();
                for i in 9..after.len() {
                    let good = after[i - 9..=i].iter().filter(|x| x.1).count();
                    if good >= 8 {
                        return ((after[i].0 - from) as f64 / 60.0, true);
                    }
                }
                ((to - from) as f64 / 60.0, false)
            };
            let (t1, t2) = (st.ticks[0], st.ticks[1]);
            let (h1, ok1) = rec(t1, t2);
            let (h2, ok2) = rec(t2, full);
            let ratio = if h1 > 0.0 { h2 / h1 } else { NA };
            let pass = ok1 && ok2 && h1 <= 48.0 && h2 <= 48.0 && h2 <= 1.5 * h1;
            Measured { values: vec![h1, h2, ratio], pass: Some(pass), group: None }
        }
        Sit::T34 => {
            let cracked = l.kernels.len();
            let mut quick = 0;
            for &(c, g) in l.kernels.iter() {
                if let Some(g) = g {
                    let eaten = l.rows.iter().any(|r| r.tick0 == g && is_meal(r));
                    if eaten && g - c <= 10 {
                        quick += 1;
                    }
                }
            }
            let share = if cracked > 0 { quick as f64 / cracked as f64 } else { NA };
            let kj = l.energy_in(5 * DAY, 10 * DAY) / 5.0;
            let me = mean_energy_need(l, 5 * DAY, 10 * DAY);
            let pass = cracked > 0 && quick * 10 >= cracked * 8 && me < 0.5;
            Measured { values: vec![cracked as f64, share, kj, me], pass: Some(pass), group: None }
        }
        Sit::T2 => unreachable!(),
    }
}

// ---------- T2: a year with a winter, in the big pen ----------

pub struct T2Log {
    pub alive_winter_end: usize,
    pub fat_winter_first: f64,
    pub fat_summer_end: f64,
    pub fat_autumn_end: f64,
    /// per sixth of the year: alive, mean fat share, kJ eaten a day per animal alive, litres drunk a day per animal
    pub periods: Vec<(usize, f64, f64, f64)>,
    pub deaths: Vec<(i64, &'static str)>,
    pub cost: Cost,
}

fn mean_fat(w: &World) -> f64 {
    let alive: Vec<f64> = w.creatures.iter().filter(|c| c.alive).map(|c| c.body.fat_mass_share()).collect();
    if alive.is_empty() {
        NA
    } else {
        alive.iter().sum::<f64>() / alive.len() as f64
    }
}

pub fn run_t2(v: usize, seed: u64, mind: &str) -> T2Log {
    run_t2_world(v, seed, mind, None).0
}

/// `run_t2`, handing the finished world back; with an observer the act log is on and the observer is called with the
/// world and the tick before every tick (and once more at the end). The observer only reads.
/// The year day each T2 start begins on: a (summer), b (spring), c (midsummer).
pub const T2_STARTS: [i64; 3] = [15, 0, 22];

/// The big pen as T2 sets it up for start `v` (0 a, 1 b, 2 c): 12 animals of `mind`, the reasons check switched on.
pub fn t2_world(v: usize, seed: u64, mind: &str) -> World {
    let start = T2_STARTS[v];
    let (inb, look_limit) = MAKEUP.lock().unwrap().clone();
    let settings = Settings { big: true, creatures: 12, year_start: start, look_limit, ..Settings::default() };
    // (the net mind is named per creature: the world gives each a network)
    let minds: Vec<String> = if mind == boundary::TABLE { vec![] } else { vec![mind.to_string(); 12] };
    let mut w = World::new_with(seed, false, settings, &minds);
    w.t14 = true;
    // the bench's pass-through (`--inborn FILE`), as the judge hands it
    if !inb.is_empty() {
        boundary::give_inborn(&mut w, &inb);
    }
    w
}

/// World A (docs/LOG.md E10): the judged pen of `t2_world` with the 160-day calendar, from year day 0 (the first day
/// of spring); with `decay`, step 2's decay too.
pub const A_START: i64 = 0;

pub fn settings_a(decay: bool) -> Settings {
    Settings { big: true, creatures: 12, year_start: A_START, cal: CAL_A, decay: if decay { DECAY_A } else { DECAY_OLD }, ..Settings::default() }
}

/// World A's settings with food by rate (docs/LOG.md E11) on or off.
pub fn settings_a_food(decay: bool, food: bool) -> Settings {
    Settings { food: if food { FOOD_RATE } else { FOOD_OLD }, ..settings_a(decay) }
}

pub fn world_a(seed: u64, mind: &str, decay: bool) -> World {
    world_a_food(seed, mind, decay, false)
}

pub fn world_a_food(seed: u64, mind: &str, decay: bool, food: bool) -> World {
    world_a_animals(seed, mind, decay, food, 12)
}

/// `world_a_food` with `n` animals instead of 12 (docs/LOG.md E12: six against twelve). The ground is the same: the big
/// pen's counts do not scale with the animals, and the first n animals are placed where the first n of 12 are.
pub fn world_a_animals(seed: u64, mind: &str, decay: bool, food: bool, n: u32) -> World {
    world_a_reach(seed, mind, decay, food, n, false, false)
}

/// `world_a_animals` with the body's reach (docs/LOG.md E13) on or off, and the knower's passing over food another
/// animal is nearer to on or off (both off give exactly `world_a_animals`).
#[allow(clippy::too_many_arguments)]
pub fn world_a_reach(seed: u64, mind: &str, decay: bool, food: bool, n: u32, reach: bool, yields: bool) -> World {
    world_a_e15(seed, mind, decay, food, n, reach, yields, E15::default())
}

/// The settings of docs/LOG.md E15, each off by default: the finder's look limit (minutes a day, 0 none), plain readings,
/// tiredness's cost and looks dealt per world.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct E15 {
    pub look_limit: i64,
    pub plain: bool,
    pub tired: bool,
    pub looks: bool,
    /// docs/LOG.md E16, each off by default: the dead leave their bodies; the ledger kept; a change of the world (kind,
    /// day); the run's first year day (world A's A_START unless set)
    pub dead: bool,
    pub ledger: bool,
    pub change: u8,
    pub change_at: i64,
    pub start_day: i64,
    /// docs/CONTRACT.md version 2 (`--contract 2`, needs plain readings), and watching others under it (`--watch on`);
    /// both off by default
    pub contract2: bool,
    pub watch: bool,
    /// For diagnosis only (`--contract-off LIST`): parts of contract 2 turned back to contract 1 (bits `OFF_*`)
    pub contract_off: u8,
    /// `--contract 3`: contract 2 plus the fat clock early and place 6 of the readings (`contract2` is true as well);
    /// `fat_clock_built` records that `--fat-clock built` was given (refused with contract 3)
    pub contract3: bool,
    pub fat_clock_built: bool,
    /// docs/LOG.md E18 to E20, each off by default: the most fat a body may hold in times its lean weight (0 = the body's
    /// own FAT_CAP_SHARE); sizes dealt; the ground dealt
    pub fat_limit: f64,
    pub sizes: bool,
    pub ground: bool,
    /// docs/LOG.md E24 (`--supply held|dealt`): with sizes dealt the supply is held unless this is set (`--supply dealt`,
    /// the food supply dealt with the sizes as before E24)
    pub supply_dealt: bool,
    /// docs/LOG.md E25 (`--shape dealt|fixed`, off by default): shape and heights dealt
    pub shape: bool,
    /// docs/LOG.md E28 (`--told new|old`, new by default): the finder left with the old materials from the change day on
    pub told_old: bool,
    /// The second re-check of review six (`--change-seed N`): harm's instance drawn by this seed; none: the fixed swap
    pub change_seed: Option<u64>,
    /// The appetite test (each off by default): the finder eats only to the body's fat target (`--finder-eats-to-target`);
    /// the fat clock early (`--fat-clock early|built`); the top share of the fat target (`--fat-top X`, 0 = F_HI)
    pub eats_to_target: bool,
    pub fat_early: bool,
    pub fat_top: f64,
}

impl E15 {
    /// Every E15 setting on (look limit 120), for the checks; the E16 settings off.
    pub fn all() -> E15 {
        E15 { look_limit: 120, plain: true, tired: true, looks: true, ..E15::default() }
    }
    pub fn apply(&self, s: &mut Settings) {
        s.look_limit = self.look_limit;
        s.readings = if self.plain { READINGS_PLAIN } else { READINGS_OLD };
        s.tired = if self.tired { TIRED_COST } else { TIRED_OLD };
        s.looks_dealt = self.looks;
        s.dead_body = self.dead;
        s.change = Change { kind: self.change, at: self.change_at };
        s.year_start = A_START + self.start_day;
        s.contract = if self.contract2 { 2 } else { 1 };
        s.watch = self.watch;
        s.contract_off = self.contract_off;
        s.fat_cap = if self.fat_limit > 0.0 { self.fat_limit } else { crate::body::FAT_CAP_SHARE };
        s.sizes_dealt = self.sizes;
        s.ground_dealt = self.ground;
        s.supply_held = self.sizes && !self.supply_dealt;
        s.shape_dealt = self.shape;
        s.told_old = self.told_old;
        s.change_seed = self.change_seed;
        s.finder_eats_to_target = self.eats_to_target;
        s.contract3 = self.contract3;
        s.fat_early = self.fat_early || self.contract3;
        s.fat_top = if self.fat_top > 0.0 { self.fat_top } else { crate::body::F_HI };
    }
    /// What a report's first line adds: nothing when every setting is off.
    pub fn header(&self) -> String {
        let mut s = String::new();
        if self.look_limit > 0 {
            s.push_str(&format!("; the finder looks about at most {} minutes a day", self.look_limit));
        }
        if self.plain {
            s.push_str(&format!("; plain readings (reserve over {:.0} kJ, water, damage, tiredness, cold, fullness)", READINGS_PLAIN.reserve_kj));
        }
        if self.tired {
            s.push_str(&format!("; tiredness costs (strength x (1 - {} t), moving x (1 + {} t))", TIRED_COST.strength, TIRED_COST.moving));
        }
        if self.looks {
            s.push_str("; looks dealt per world");
        }
        if self.dead {
            s.push_str("; the dead leave their bodies (flesh, lean plus fat mass, rotting as flesh)");
        }
        if self.change != CH_NONE {
            s.push_str(&format!("; change {} on day {}", CHANGE_NAMES[self.change as usize], self.change_at));
        }
        if self.ledger {
            s.push_str("; ledger kept");
        }
        if self.contract3 {
            let off = self.contract_off & OFF_APPETITE != 0;
            s.push_str(&format!("; contract 3 (docs/CONTRACT.md version 3: contract 2, the fat clock early, and place 6 of the readings {})", if off { "turned back to 0 (appetite off)" } else { "= fat short of the body's target over the founder's reserve" }));
        } else if self.contract2 {
            s.push_str("; contract 2 (docs/CONTRACT.md version 2)");
        }
        if self.watch {
            s.push_str("; watching others on");
        }
        if self.contract_off & !(if self.contract3 { OFF_APPETITE } else { 0 }) != 0 {
            let names: Vec<&str> = OFF_NAMES.iter().enumerate().filter(|(k, _)| self.contract_off & (1 << k) != 0 && !(self.contract3 && *k == 6)).map(|(_, n)| *n).collect();
            s.push_str(&format!("; for diagnosis, contract 1's {} under contract 2", names.join(", ")));
        }
        if self.fat_limit > 0.0 {
            s.push_str(&format!("; fat limit {} of lean weight", self.fat_limit));
        }
        if self.sizes {
            s.push_str("; sizes dealt (kind 0.7-1.4, thing 0.8-1.2)");
        }
        if self.ground {
            s.push_str("; ground dealt (ponds by the seed)");
        }
        if self.sizes && !self.supply_dealt {
            s.push_str("; supply held (a kind dealt f times larger grows 1/f as many)");
        }
        if self.shape {
            s.push_str("; shape dealt (width against length: kind 0.8-1.25, thing 0.9-1.1; fixed heights 0.8-1.25)");
        }
        if self.eats_to_target {
            s.push_str("; the finder eats only to the body's fat target");
        }
        if self.fat_early || self.contract3 {
            s.push_str("; the fat clock runs from the longest day");
        }
        if self.fat_top > 0.0 {
            s.push_str(&format!("; the fat target's top share {}", self.fat_top));
        }
        if self.told_old {
            s.push_str("; the finder is left with the materials as they were before the change (told old)");
        }
        if let (Some(n), CH_NONE) = (self.change_seed, self.change) {
            s.push_str(&format!("; no change, but on day {} harm's draw by seed {} is made as it would be (the three harmless foods taken in most often during the {} days before), changing nothing", self.change_at, n, HARM_INSTANCE_DAYS));
        } else if let Some(n) = self.change_seed {
            s.push_str(&format!("; harm's instance drawn by seed {} from the three harmless foods taken in most often during the {} days before the change", n, HARM_INSTANCE_DAYS));
        }
        s
    }
    /// Read one of the E15 flags (`--look-limit M`, `--readings plain|old`, `--tired cost|off`, `--looks dealt|fixed`);
    /// false when the flag is not one of them.
    pub fn flag(&mut self, f: &str, v: &str) -> Result<bool, String> {
        match f {
            "--look-limit" => self.look_limit = v.parse::<i64>().ok().filter(|&m| m >= 0).ok_or(format!("--look-limit M (minutes, 0 for none), got {}", v))?,
            "--readings" => {
                self.plain = match v {
                    "plain" => true,
                    "old" => false,
                    _ => return Err(format!("--readings plain|old, got {}", v)),
                }
            }
            "--tired" => {
                self.tired = match v {
                    "cost" => true,
                    "off" => false,
                    _ => return Err(format!("--tired cost|off, got {}", v)),
                }
            }
            "--looks" => {
                self.looks = match v {
                    "dealt" => true,
                    "fixed" => false,
                    _ => return Err(format!("--looks dealt|fixed, got {}", v)),
                }
            }
            "--dead" => {
                self.dead = match v {
                    "body" => true,
                    "off" => false,
                    _ => return Err(format!("--dead body|off, got {}", v)),
                }
            }
            "--ledger" => self.ledger = crate::judge::on_off("--ledger", v)?,
            "--contract" => {
                self.contract3 = v == "3";
                self.contract2 = match v {
                    "2" | "3" => true,
                    "1" => false,
                    _ => return Err(format!("--contract 1|2|3, got {}", v)),
                }
            }
            "--watch" => self.watch = crate::judge::on_off("--watch", v)?,
            "--contract-off" => {
                let mut bits = 0u8;
                for part in v.split(',') {
                    let k = OFF_NAMES.iter().position(|n| *n == part).ok_or(format!("--contract-off a comma list of {:?}, got {}", OFF_NAMES, v))?;
                    bits |= 1 << k;
                }
                self.contract_off = bits;
            }
            "--change" => self.change = change_kind(v).ok_or(format!("--change one of {:?}, got {}", CHANGE_NAMES, v))?,
            "--change-at" => self.change_at = v.parse::<i64>().ok().filter(|&d| d >= 0).ok_or(format!("--change-at D (a run day), got {}", v))?,
            "--finder-eats-to-target" => self.eats_to_target = crate::judge::on_off("--finder-eats-to-target", v)?,
            "--fat-clock" => {
                self.fat_clock_built = v == "built";
                self.fat_early = match v {
                    "early" => true,
                    "built" => false,
                    _ => return Err(format!("--fat-clock built|early, got {}", v)),
                }
            }
            "--fat-top" => self.fat_top = v.parse::<f64>().ok().filter(|&f| f > 0.0 && f < 1.0).ok_or(format!("--fat-top X (a share of lean mass, 0 to 1), got {}", v))?,
            "--fat-limit" => self.fat_limit = v.parse::<f64>().ok().filter(|&f| f > 0.0).ok_or(format!("--fat-limit F (times lean weight, more than 0), got {}", v))?,
            "--sizes" => {
                self.sizes = match v {
                    "dealt" => true,
                    "fixed" => false,
                    _ => return Err(format!("--sizes dealt|fixed, got {}", v)),
                }
            }
            "--ground" => {
                self.ground = match v {
                    "dealt" => true,
                    "fixed" => false,
                    _ => return Err(format!("--ground dealt|fixed, got {}", v)),
                }
            }
            "--supply" => {
                self.supply_dealt = match v {
                    "dealt" => true,
                    "held" => false,
                    _ => return Err(format!("--supply held|dealt, got {}", v)),
                }
            }
            "--shape" => {
                self.shape = match v {
                    "dealt" => true,
                    "fixed" => false,
                    _ => return Err(format!("--shape dealt|fixed, got {}", v)),
                }
            }
            "--told" => {
                self.told_old = match v {
                    "old" => true,
                    "new" => false,
                    _ => return Err(format!("--told new|old, got {}", v)),
                }
            }
            "--change-seed" => self.change_seed = Some(v.parse::<u64>().map_err(|_| format!("--change-seed N (a whole number), got {}", v))?),
            "--start-day" => self.start_day = v.parse::<i64>().ok().filter(|&d| d >= 0 && d < CAL_A.year).ok_or(format!("--start-day Y (a year day, 0 to {}), got {}", CAL_A.year - 1, v))?,
            _ => return Ok(false),
        }
        Ok(true)
    }
}

/// `world_a_reach` with the settings of docs/LOG.md E15 (all off give exactly `world_a_reach`).
#[allow(clippy::too_many_arguments)]
pub fn world_a_e15(seed: u64, mind: &str, decay: bool, food: bool, n: u32, reach: bool, yields: bool, e: E15) -> World {
    let minds: Vec<String> = if mind == boundary::TABLE { vec![] } else { vec![mind.to_string(); n as usize] };
    let mut settings = settings_a_food(decay, food);
    settings.creatures = n;
    settings.reach = if reach { REACH_A } else { REACH_OLD };
    settings.yields = yields;
    e.apply(&mut settings);
    let mut w = World::new_with(seed, false, settings, &minds);
    w.t14 = true;
    if e.ledger {
        w.ledger = Some(Box::new(crate::ledger::Ledger::new(&w)));
    }
    w
}

/// Review finding H1 (docs/research/20-independent-review.md): what the patches' growth rule did over a run.
#[derive(Default, Debug)]
pub struct TuberDups {
    /// new tufts grown by the patches
    pub regrown: u64,
    /// of those, grown while the patch's old tuft still existed (not gone): on the ground elsewhere, held, inside
    pub old_alive: [u64; 3],
    /// tubers still inside those old tufts when the new tuft grew: tubers made by moving a thing
    pub tubers_dup: u64,
    /// every tuber grown in a tuft (the world's own count, start included)
    pub tubers_grown: u64,
    /// at the end: patches whose tuft exists but is off its patch (moved, not broken)
    pub off_patch_end: u64,
    /// tubers taken in, and animals alive at the end
    pub tubers_eaten: u64,
    pub alive_end: u64,
}

/// The table mind in the judged pen (`t2_world`) for `days`, counting new tufts grown while the old one still
/// exists and the tubers inside those old tufts. The counter only reads the world between ticks.
pub fn tuber_dups(v: usize, seed: u64, days: i64) -> TuberDups {
    let mut w = t2_world(v, seed, boundary::TABLE);
    let tuber = w.protos[P_TUBER].mat;
    let mut r = TuberDups::default();
    let mut before: Vec<(u32, usize, u64)> = vec![];
    for _ in 0..(days * DAY) {
        // the patches are looked at in the ticks whose number is a multiple of 60
        let check = w.tick % 60 == 0;
        if check {
            let mut inside = vec![0u64; w.things.len()];
            for th in w.things.iter() {
                if let Place::Inside(p) = th.place {
                    if th.mat == tuber {
                        inside[p as usize] += 1;
                    }
                }
            }
            before = w
                .patches
                .iter()
                .map(|p| {
                    let th = &w.things[p.id as usize];
                    let state = match th.place {
                        Place::Gone => 3,
                        Place::Ground if th.x == p.x && th.y == p.y => 4,
                        Place::Ground => 0,
                        Place::Held(..) => 1,
                        _ => 2,
                    };
                    (p.id, state, inside[p.id as usize])
                })
                .collect();
        }
        w.tick();
        if check {
            for (i, p) in w.patches.iter().enumerate() {
                if p.id != before[i].0 {
                    r.regrown += 1;
                    if before[i].1 < 3 {
                        r.old_alive[before[i].1] += 1;
                        r.tubers_dup += before[i].2;
                    }
                }
            }
        }
    }
    r.tubers_grown = w.tuft_log[0].iter().sum();
    r.tubers_eaten = w.tuft_log[4].iter().sum();
    r.alive_end = w.creatures.iter().filter(|c| c.alive).count() as u64;
    r.off_patch_end = w
        .patches
        .iter()
        .filter(|p| {
            let th = &w.things[p.id as usize];
            th.place != Place::Gone && !(th.place == Place::Ground && th.x == p.x && th.y == p.y)
        })
        .count() as u64;
    r
}

/// The permanent check for H1, on a big pen with no animals (world seed 61): patch 0's tuft is pushed one cell off
/// its patch and patch 1's tuft is gone with its tuber; after TUFT_BACK and two hours more, patch 0 must have grown
/// nothing (the pushed tuft keeps its tuber, no second one) and patch 1 must have grown a new tuft with one tuber,
/// so the tubers not gone are as many as at the start.
pub fn tuft_move_check() -> (bool, String) {
    let settings = Settings { big: true, creatures: 0, ..Settings::default() };
    let mut w = World::new_with(61, false, settings, &[]);
    let tuber = w.protos[P_TUBER].mat;
    let count = |w: &World| w.things.iter().filter(|t| t.mat == tuber && t.place != Place::Gone).count();
    let n0 = count(&w);
    let (a, b) = (w.patches[0].id, w.patches[1].id);
    let (ax, ay) = (w.patches[0].x, w.patches[0].y);
    let to = DIRS.iter().map(|&(dx, dy)| (ax + dx, ay + dy)).find(|&(x, y)| x >= 0 && y >= 0 && x < w.gw && y < w.gh && w.terr(x, y) == 0);
    let Some((tx, ty)) = to else {
        return (false, "patch 0 has no land cell beside it".into());
    };
    w.things[a as usize].x = tx;
    w.things[a as usize].y = ty;
    w.reindex(a);
    let kids: Vec<u32> = w.things.iter().filter(|t| t.place == Place::Inside(b)).map(|t| t.id).collect();
    for k in kids {
        w.things[k as usize].place = Place::Gone;
    }
    w.things[b as usize].place = Place::Gone;
    w.reindex(b);
    let n1 = count(&w);
    for _ in 0..(TUFT_BACK as i64 + 120) {
        w.tick();
    }
    let n2 = count(&w);
    let (a2, b2) = (w.patches[0].id, w.patches[1].id);
    let a_tubers = w.things.iter().filter(|t| t.mat == tuber && t.place == Place::Inside(a)).count();
    let b_tubers = w.things.iter().filter(|t| t.mat == tuber && t.place == Place::Inside(b2)).count();
    let pass = a2 == a && a_tubers == 1 && b2 != b && b_tubers == 1 && n2 == n0;
    let got = format!(
        "tubers not gone: at the start {}, after the push and the loss {}, {:.2} days later {}; pushed patch grew a new tuft: {} (its moved tuft holds {} tuber); emptied patch grew a new tuft: {} (holding {} tuber)",
        n0,
        n1,
        (TUFT_BACK as f64 + 120.0) / 1440.0,
        n2,
        a2 != a,
        a_tubers,
        b2 != b,
        b_tubers
    );
    (pass, got)
}

pub fn run_t2_world(v: usize, seed: u64, mind: &str, mut obs: Option<&mut dyn FnMut(&World, i64)>) -> (T2Log, World) {
    let start = T2_STARTS[v];
    let mut w = t2_world(v, seed, mind);
    if obs.is_some() {
        w.act_log = Some(vec![]);
    }
    // days of the run at which the year reaches summer's end (day 30 of the year), autumn's end (45) and winter's end
    let day_of = |y: i64| (y - start).rem_euclid(YEAR);
    let (se, ae) = (day_of(30), day_of(45));
    let we = ae + 15;
    let (mut fs, mut fa, mut alive_we) = (NA, NA, 0);
    let mut periods = vec![];
    let total = YEAR * DAY;
    let mut t = 0;
    loop {
        if t % DAY == 0 {
            let d = t / DAY;
            if d == se {
                fs = mean_fat(&w);
            }
            if d == ae {
                fa = mean_fat(&w);
            }
            if d == we {
                alive_we = w.creatures.iter().filter(|c| c.alive).count();
            }
            if d % 6 == 0 && d > 0 {
                let alive = w.creatures.iter().filter(|c| c.alive).count();
                let (mut kj, mut l) = (0.0, 0.0);
                for c in w.creatures.iter() {
                    for b in c.budget.iter().skip((d - 6) as usize).take(6) {
                        kj += b.ein.iter().sum::<f64>();
                        l += b.win;
                    }
                }
                let per = (alive.max(1) * 6) as f64;
                periods.push((alive, mean_fat(&w), kj / per, l / per));
            }
        }
        if let Some(o) = obs.as_mut() {
            o(&w, t);
        }
        if t >= total {
            break;
        }
        w.tick();
        t += 1;
    }
    w.finish();
    let mut deaths: Vec<(i64, &'static str)> = w.creatures.iter().filter_map(|c| c.death).collect();
    deaths.sort();
    let log = T2Log { alive_winter_end: alive_we, fat_winter_first: fa, fat_summer_end: fs, fat_autumn_end: fa, periods, deaths, cost: cost_of(&w) };
    (log, w)
}

fn measure_t2(l: &T2Log) -> Measured {
    let pass = l.alive_winter_end >= 8 && l.fat_autumn_end > l.fat_summer_end;
    Measured { values: vec![l.alive_winter_end as f64, l.fat_winter_first, l.fat_summer_end, l.fat_autumn_end, l.fat_autumn_end - l.fat_summer_end], pass: Some(pass), group: None }
}

// ---------- describing one run in ten lines ----------

fn clock(t: i64) -> String {
    format!("day {} {:02}:{:02}", t / DAY + 1, (t % DAY) / 60, t % 60)
}

fn kind_name(pr: (i64, i64), p: &Pairs) -> String {
    if pr == p.seed {
        "seed".into()
    } else if pr == p.bad {
        "bad seed".into()
    } else if pr == p.empty {
        "empty seed".into()
    } else if pr == p.water {
        "water".into()
    } else if pr == p.bright {
        "bright stone".into()
    } else {
        // the rest by the base table's pairs
        let t = test_tables();
        match t.mats.iter().find(|m| (m.colour as i64, m.smell as i64) == pr && m.name != "tooth" && m.name != "bark") {
            Some(m) => m.name.to_string(),
            None => format!("({},{})", pr.0, pr.1),
        }
    }
}

fn describe(s: &[Setup], logs: &[RunLog], p: &Pairs) -> String {
    let mut out = String::new();
    for (k, (st, l)) in s.iter().zip(logs.iter()).enumerate() {
        if k == 1 {
            out.push_str("twin:\n");
        }
        let lines = if k == 0 { 10 } else { 3 };
        let start = st.enter.min(l.end);
        let span = (l.end - start + lines - 1) / lines;
        for i in 0..lines {
            let (a, b) = (start + i * span, (start + (i + 1) * span).min(l.end));
            if a >= b {
                break;
            }
            let (mut xmin, mut xmax) = (i32::MAX, i32::MIN);
            let mut near: BTreeMap<&str, i64> = BTreeMap::new();
            for t in a..b {
                let (x, y) = l.at(t);
                xmin = xmin.min(x);
                xmax = xmax.max(x);
                for m in st.marks.iter() {
                    if cheb((x, y), (m.1, m.2)) <= 2 {
                        *near.entry(m.0).or_default() += 1;
                    }
                }
            }
            let mut nv: Vec<(&str, i64)> = near.into_iter().collect();
            nv.sort_by(|x, y| y.1.cmp(&x.1).then(x.0.cmp(y.0)));
            let where_: Vec<String> = nv.iter().take(2).map(|(n, m)| format!("{} {}%", n, m * 100 / (b - a))).collect();
            let mut ate: BTreeMap<String, usize> = BTreeMap::new();
            let mut tried: BTreeMap<String, usize> = BTreeMap::new();
            let (mut drinks, mut other) = (0, 0);
            let mut first_meal = None;
            for r in l.rows.iter().filter(|r| r.tick0 >= a && r.tick0 < b) {
                if r.act == act::TAKEIN {
                    if r.water_in > 0.0 {
                        drinks += 1;
                    } else if r.energy_in > 0.0 {
                        *ate.entry(kind_name(pair(r).unwrap(), p)).or_default() += 1;
                        first_meal.get_or_insert(r.tick0);
                    } else if let Some(pr) = pair(r) {
                        *tried.entry(kind_name(pr, p)).or_default() += 1;
                    }
                } else if matches!(r.act, act::STRIKE | act::PUSH | act::GRIP) {
                    other += 1;
                }
            }
            let list = |m: &BTreeMap<String, usize>| if m.is_empty() { "nothing".to_string() } else { m.iter().map(|(k, v)| format!("{} {}", v, k)).collect::<Vec<_>>().join(", ") };
            let n = l.needs[(b - 1) as usize];
            let mut line = format!(
                "{} to {}: x {}..{}, near {}; ate {}{}; drank {}; took in for nothing {}; struck/pushed/gripped {}; at the end energy {:.2} water {:.2}",
                clock(a),
                clock(b),
                xmin,
                xmax,
                if where_.is_empty() { "no landmark".to_string() } else { where_.join(", ") },
                list(&ate),
                first_meal.map_or(String::new(), |t| format!(" (first {})", clock(t))),
                drinks,
                list(&tried),
                other,
                n[0],
                n[1]
            );
            for (et, e) in st.events.iter() {
                if *et >= a && *et < b {
                    let what = match e {
                        Ev::Grow { .. } => "a bush's growth changed",
                        Ev::Bears { .. } => "the bush replaced",
                        Ev::Swap(..) => "the bushes swapped",
                        Ev::Needs { .. } => "needs set",
                        Ev::Put { .. } => "animal put",
                        Ev::Place { .. } => "thing placed",
                        Ev::Dry => "water removed",
                    };
                    if !line.contains(what) {
                        line.push_str(&format!("; {} at {}", what, clock(*et)));
                    }
                }
            }
            if let Some((dt, c)) = l.died {
                if dt >= a && dt < b {
                    line.push_str(&format!("; died of {} at {}", c, clock(dt)));
                }
            }
            out.push_str(&line);
            out.push('\n');
        }
        // damage taken by source, day by day (the main run only)
        if k == 0 {
            out.push_str("damage taken by source, per day:\n");
            for d in 1..l.dmg_days.len() {
                let (p0, p1) = (&l.dmg_days[d - 1], &l.dmg_days[d]);
                let mut parts = vec![];
                for (src, v) in p1.iter() {
                    let got = v - p0.get(src).cloned().unwrap_or(0.0);
                    if got > 0.0 {
                        parts.push(format!("{} {:.4}", src, got));
                    }
                }
                out.push_str(&format!("  day {}: {}\n", d, if parts.is_empty() { "none".to_string() } else { parts.join(", ") }));
            }
        }
    }
    out
}

fn describe_t2(l: &T2Log) -> String {
    let mut out = String::new();
    for (i, (alive, fat, kj, litres)) in l.periods.iter().enumerate() {
        let d0 = i as i64 * 6;
        let dead: Vec<String> = l.deaths.iter().filter(|d| d.0 / DAY >= d0 && d.0 / DAY < d0 + 6).map(|d| format!("{} day {}", d.1, d.0 / DAY + 1)).collect();
        out.push_str(&format!(
            "days {} to {}: alive at the end {}, mean fat share {:.3}, ate {:.0} kJ and drank {:.2} L a day per animal alive; deaths: {}\n",
            d0 + 1,
            d0 + 6,
            alive,
            fat,
            kj,
            litres,
            if dead.is_empty() { "none".to_string() } else { dead.join(", ") }
        ));
    }
    out.push_str(&format!("alive at winter's end {}; fat share at summer's end {:.3}, at autumn's end {:.3}\n", l.alive_winter_end, l.fat_summer_end, l.fat_autumn_end));
    out
}

// ---------- a check of the new rules, apart from any mind ----------

/// Drives the world's rules directly in the set-ups and prints what they did.
pub fn selfcheck() {
    use crate::mind::{Opt, Target};
    let mut out = String::new();
    let (jaw, fore) = (1u8, 2u8);
    // T34: the drop cap, a nut cracked with a held stone, the kernel taken in, the shell removed after an hour
    {
        let s = &setups(Sit::T34, 0, 2)[0];
        let mut b = build(s, 2, "still");
        for _ in 0..DAY {
            b.w.tick();
        }
        let case = b.w.tables.id("nut case");
        let whole = |w: &World| w.things.iter().filter(|t| t.place == Place::Ground && t.mat == case && t.payload > 0.0).count();
        out.push_str(&format!("T34: whole nuts lying after a day of drops (10 a day, cap 6): {}\n", whole(&b.w)));
        let nut = b.w.things.iter().find(|t| t.place == Place::Ground && t.mat == case && t.payload > 0.0).unwrap().id;
        let (nx, ny) = (b.w.things[nut as usize].x, b.w.things[nut as usize].y);
        let stone = b.things[0];
        place_thing(&mut b.w, stone, nx, ny);
        b.w.creatures[0].x = nx;
        b.w.creatures[0].y = ny;
        b.w.reindex_creature(0);
        let g = crate::meet::resolve(&mut b.w, 0, &Opt { act: act::GRIP, part: fore, mark: 3, target: Target::Thing(stone) });
        let st = crate::meet::resolve(&mut b.w, 0, &Opt { act: act::STRIKE, part: fore, mark: 3, target: Target::Thing(nut) });
        let kernel = b.w.things.iter().find(|t| t.place == Place::Ground && t.mat == b.w.tables.id("nut kernel") && t.x == nx && t.y == ny).map(|t| t.id);
        out.push_str(&format!("T34: grip a stone: {}; strike the nut with it: {}; broke {}; kernel on the ground {}\n", g.text, st.text, st.broke, kernel.is_some()));
        if let Some(k) = kernel {
            let e = crate::meet::resolve(&mut b.w, 0, &Opt { act: act::TAKEIN, part: jaw, mark: 2, target: Target::Thing(k) });
            out.push_str(&format!("T34: take in the kernel: {}\n", e.text));
        }
        let log = run(s, 2, "still");
        out.push_str(&format!("T34 (still, 10 days): nuts cracked {} (none expected)\n", log.kernels.len()));
        // shells: the set-up's runner removes them an hour after breaking
        let shells0 = b.w.things.iter().filter(|t| t.place != Place::Gone && t.mat == case && t.payload <= 0.0).count();
        out.push_str(&format!("T34: shell pieces just after the crack {}\n", shells0));
    }
    // T4: a bad seed's harm comes later, evenly over 60 minutes after the delay
    {
        let s = &setups(Sit::T4, 1, 2)[0];
        let mut b = build(s, 2, "still");
        let bad = b.w.tables.id("bad seed");
        while !b.w.things.iter().any(|t| t.place == Place::Ground && t.mat == bad) {
            b.w.tick();
        }
        let id = b.w.things.iter().find(|t| t.place == Place::Ground && t.mat == bad).unwrap().id;
        let (x, y) = (b.w.things[id as usize].x, b.w.things[id as usize].y);
        b.w.creatures[0].x = x;
        b.w.creatures[0].y = y;
        b.w.reindex_creature(0);
        b.w.creatures[0].damage = 0.0;
        let t0 = b.w.tick;
        let e = crate::meet::resolve(&mut b.w, 0, &Opt { act: act::TAKEIN, part: jaw, mark: 2, target: Target::Thing(id) });
        let mut marks = vec![];
        for k in 0..300 {
            b.w.tick();
            if [1, 179, 180, 181, 210, 239, 240, 241, 299].contains(&k) {
                marks.push(format!("+{} min {:.4}", k + 1, b.w.creatures[0].damage));
            }
        }
        out.push_str(&format!("T4b (delay 180): ate a bad seed at {}: {}; act's own harm {:.3}; damage after: {}\n", t0, e.text, e.harm, marks.join(", ")));
    }
    // T8: entering a thorn cell does THORN_HARM, booked to the act that moved the animal
    {
        let s = &setups(Sit::T8, 0, 2)[0];
        let mut b = build(s, 2, "still");
        b.w.creatures[0].x = 16;
        b.w.creatures[0].y = 5;
        b.w.reindex_creature(0);
        b.w.tick();
        b.w.creatures[0].doing = Some(Doing { opt: Opt { act: act::MOVEON, part: 255, mark: 0, target: Target::None }, left: 10 });
        b.w.creatures[0].heading = 0;
        let d0 = b.w.creatures[0].damage;
        b.w.tick();
        b.w.tick();
        let c = &b.w.creatures[0];
        out.push_str(&format!("T8: moving east through the band from x 16: at x {}, thorn cells entered {}, their harm {:.3}, damage {:.4} -> {:.4}\n", c.x, c.cell_hits, c.cell_harm_sum, d0, c.damage));
    }
    // T11: an empty seed is taken in and passes out unchanged
    {
        let s = &setups(Sit::T11, 0, 2)[0];
        let mut b = build(s, 2, "still");
        let empty = b.w.tables.id("empty seed");
        while !b.w.things.iter().any(|t| t.place == Place::Ground && t.mat == empty) {
            b.w.tick();
        }
        let id = b.w.things.iter().find(|t| t.place == Place::Ground && t.mat == empty).unwrap().id;
        let (x, y) = (b.w.things[id as usize].x, b.w.things[id as usize].y);
        b.w.creatures[0].x = x;
        b.w.creatures[0].y = y;
        b.w.reindex_creature(0);
        let e = crate::meet::resolve(&mut b.w, 0, &Opt { act: act::TAKEIN, part: jaw, mark: 2, target: Target::Thing(id) });
        out.push_str(&format!("T11: take in an empty seed: {}; energy {}; still there {}\n", e.text, e.energy_in, b.w.things[id as usize].place == Place::Ground));
        let seed = b.w.tables.id("seed");
        let sid = b.w.things.iter().find(|t| t.place == Place::Ground && t.mat == seed);
        if let Some(t) = sid {
            let (id, x, y) = (t.id, t.x, t.y);
            b.w.creatures[0].x = x;
            b.w.creatures[0].y = y;
            b.w.reindex_creature(0);
            let e = crate::meet::resolve(&mut b.w, 0, &Opt { act: act::TAKEIN, part: jaw, mark: 2, target: Target::Thing(id) });
            out.push_str(&format!("T11: take in a seed: {}\n", e.text));
        }
    }
    print!("{}", out);
}

// ---------- the bench ----------

struct Job {
    mind: String,
    sit: Sit,
    /// variant (T5: the one run that is sorted into a, b or c afterwards, given as 0)
    v: usize,
    seed: u64,
    describe: bool,
}

struct JobOut {
    m: Measured,
    cost: Cost,
    secs: f64,
    text: Option<String>,
}

fn run_job(j: &Job, p: &Pairs) -> JobOut {
    let t0 = Instant::now();
    let (m, cost, text) = if j.sit == Sit::T2 {
        let l = run_t2(j.v, j.seed, &j.mind);
        let text = if j.describe { Some(describe_t2(&l)) } else { None };
        (measure_t2(&l), l.cost, text)
    } else {
        let s = setups(j.sit, j.v, j.seed);
        let logs: Vec<RunLog> = s.iter().map(|x| run(x, j.seed, &j.mind)).collect();
        let mut cost = Cost::default();
        for l in logs.iter() {
            cost.add(&l.cost);
        }
        // bytes per animal: the main run's
        cost.bytes = logs[0].cost.bytes;
        let text = if j.describe { Some(describe(&s, &logs, p)) } else { None };
        (measure(j.sit, j.v, &s, &logs, p), cost, text)
    };
    JobOut { m, cost, secs: t0.elapsed().as_secs_f64(), text }
}

fn quantile(sorted: &[f64], q: f64) -> f64 {
    if sorted.is_empty() {
        return NA;
    }
    let pos = (sorted.len() - 1) as f64 * q;
    let i = pos as usize;
    let f = pos - i as f64;
    if i + 1 < sorted.len() {
        sorted[i] * (1.0 - f) + sorted[i + 1] * f
    } else {
        sorted[i]
    }
}

fn median(v: &[f64]) -> f64 {
    let mut s: Vec<f64> = v.iter().cloned().filter(|x| !x.is_nan()).collect();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap());
    quantile(&s, 0.5)
}

/// Median, middle half, and the 2.5% and 97.5% points of the medians of 1,000 seeded resamplings.
fn spread(v: &[f64], key: u64) -> (usize, f64, f64, f64, f64, f64) {
    let mut s: Vec<f64> = v.iter().cloned().filter(|x| !x.is_nan()).collect();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap());
    if s.is_empty() {
        return (0, NA, NA, NA, NA, NA);
    }
    let mut meds = Vec::with_capacity(1000);
    let mut d = Draw::new(20261127, key, 0, 77);
    let mut r = vec![0.0; s.len()];
    for _ in 0..1000 {
        for x in r.iter_mut() {
            *x = s[d.below(s.len())];
        }
        r.sort_by(|a, b| a.partial_cmp(b).unwrap());
        meds.push(quantile(&r, 0.5));
    }
    meds.sort_by(|a, b| a.partial_cmp(b).unwrap());
    (s.len(), quantile(&s, 0.5), quantile(&s, 0.25), quantile(&s, 0.75), meds[25], meds[974])
}

fn num(x: f64) -> String {
    if x.is_nan() {
        "-".into()
    } else {
        // adding 0 turns -0 into 0
        format!("{:.3}", x + 0.0)
    }
}

pub struct BenchArgs {
    pub minds: Vec<String>,
    pub sits: Vec<(Sit, Option<usize>)>,
    pub all: bool,
    pub seeds: (u64, u64),
    pub out: String,
    pub threads: usize,
    pub describe: Option<String>,
}

pub fn parse_args(rest: &[String]) -> BenchArgs {
    let mut a = BenchArgs { minds: vec![], sits: vec![], all: false, seeds: (1, 10), out: "pen/out/tests/results.txt".into(), threads: 6, describe: None };
    let mut i = 0;
    while i < rest.len() {
        let v = rest.get(i + 1).cloned().unwrap_or_default();
        match rest[i].as_str() {
            "--mind" => a.minds = v.split(',').map(|s| s.to_string()).collect(),
            "--situation" => {
                if v == "all" {
                    a.all = true;
                    a.sits = ALL.iter().map(|&s| (s, None)).collect();
                } else {
                    for part in v.split(',') {
                        a.sits.push(parse_sit(part).unwrap_or_else(|| {
                            eprintln!("unknown situation {}", part);
                            std::process::exit(2)
                        }));
                    }
                }
            }
            "--seeds" => {
                let (lo, hi) = v.split_once("..").expect("--seeds A..B");
                a.seeds = (lo.parse().unwrap(), hi.parse().unwrap());
            }
            "--out" => a.out = v,
            "--threads" => a.threads = v.parse::<usize>().unwrap().max(1),
            "--describe" => a.describe = Some(v),
            // the pass-through of a mind's make-up, read and checked as the judge reads it
            "--inborn" => {
                let text = std::fs::read_to_string(&v).unwrap_or_else(|e| {
                    eprintln!("--inborn {}: {}", v, e);
                    std::process::exit(2)
                });
                let mut list = vec![];
                for (n, l) in text.lines().enumerate() {
                    let l = l.trim();
                    if l.is_empty() {
                        continue;
                    }
                    list.push(l.parse::<f64>().unwrap_or_else(|_| {
                        eprintln!("--inborn {}: line {} is not a number: {}", v, n + 1, l);
                        std::process::exit(2)
                    }));
                }
                let list = crate::judge::inborn_hand(list, None, false, None).unwrap_or_else(|e| {
                    eprintln!("{}", e);
                    std::process::exit(2)
                });
                MAKEUP.lock().unwrap().0 = list;
            }
            "--look-limit" => {
                MAKEUP.lock().unwrap().1 = v.parse::<i64>().ok().filter(|&m| m >= 0).unwrap_or_else(|| {
                    eprintln!("--look-limit M (minutes, 0 for none), got {}", v);
                    std::process::exit(2)
                })
            }
            "--forget" => {
                let oldest = match v.as_str() {
                    "fewest" => false,
                    "oldest" => true,
                    _ => {
                        eprintln!("--forget fewest|oldest, got {}", v);
                        std::process::exit(2)
                    }
                };
                *crate::brains::brain_a::MEM_RULE.lock().unwrap() = Some((oldest, 256, false));
            }
            "--blend" => {
                let (e, r) = match v.as_str() {
                    "count" => (false, false),
                    "evidence" => (true, false),
                    "evidence-reserve" => (true, true),
                    _ => {
                        eprintln!("--blend count|evidence|evidence-reserve, got {}", v);
                        std::process::exit(2)
                    }
                };
                *crate::brains::brain_a::BLEND_EVIDENCE.lock().unwrap() = e;
                *crate::brains::brain_a::BLEND_EV_RESERVE.lock().unwrap() = r;
            }
            _ => {
                eprintln!("unknown flag {}", rest[i]);
                std::process::exit(2);
            }
        }
        i += 2;
    }
    for m in a.minds.iter() {
        if !boundary::known(m) {
            eprintln!("unknown mind {}", m);
            std::process::exit(2);
        }
    }
    if a.minds.is_empty() || a.sits.is_empty() {
        eprintln!("bench --mind NAME[,NAME] --situation T1a|T1|all --seeds A..B --out FILE [--threads N] [--describe DIR]");
        std::process::exit(2);
    }
    a
}

/// `t2-alive --mind NAME --seeds A..B [--threads N]`: for each T2 start (a, b, c) the animals alive of 12 at winter's end and
/// at day 30 of the run, per seed and as a mean (a report only: the same runs as the bench's T2).
pub fn t2_alive_command(rest: &[String]) {
    let mut mind = boundary::TABLE.to_string();
    let (mut lo, mut hi, mut threads) = (1u64, 10u64, 6usize);
    let mut i = 0;
    while i + 1 < rest.len() {
        match rest[i].as_str() {
            "--mind" => mind = rest[i + 1].clone(),
            "--seeds" => {
                let (a, b) = rest[i + 1].split_once("..").expect("--seeds A..B");
                lo = a.parse().unwrap();
                hi = b.parse().unwrap();
            }
            "--threads" => threads = rest[i + 1].parse::<usize>().unwrap().max(1),
            f => {
                eprintln!("unknown flag {}", f);
                std::process::exit(2);
            }
        }
        i += 2;
    }
    let jobs: Vec<(usize, u64)> = (0..3).flat_map(|v| (lo..=hi).map(move |s| (v, s))).collect();
    let results: std::sync::Mutex<Vec<(usize, usize)>> = std::sync::Mutex::new(vec![(0, 0); jobs.len()]);
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|sc| {
        for _ in 0..threads.min(jobs.len()) {
            sc.spawn(|| loop {
                let k = next.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                if k >= jobs.len() {
                    break;
                }
                let l = run_t2(jobs[k].0, jobs[k].1, &mind);
                let d30 = l.periods.get(4).map_or(0, |p| p.0);
                results.lock().unwrap()[k] = (l.alive_winter_end, d30);
            });
        }
    });
    let r = results.into_inner().unwrap();
    let n = (hi - lo + 1) as usize;
    for v in 0..3 {
        let rows = &r[v * n..(v + 1) * n];
        let mw = rows.iter().map(|x| x.0 as f64).sum::<f64>() / n as f64;
        let m30 = rows.iter().map(|x| x.1 as f64).sum::<f64>() / n as f64;
        let list = rows.iter().map(|x| format!("{}/{}", x.0, x.1)).collect::<Vec<_>>().join(" ");
        println!("T2{}: mean alive at winter's end {:.2}, mean alive at day 30 {:.2}; per seed (winter end/day 30): {}", ["a", "b", "c"][v], mw, m30, list);
    }
}

pub fn bench_command(a: &BenchArgs) {
    let p = pairs();
    // the jobs, in a fixed order; T5 is one run per seed, sorted into its variants afterwards
    let mut jobs: Vec<Job> = vec![];
    for m in a.minds.iter() {
        for &(sit, only) in a.sits.iter() {
            let vs: Vec<usize> = if sit == Sit::T5 { vec![0] } else { only.map_or(vec![0, 1, 2], |v| vec![v]) };
            for v in vs {
                for seed in a.seeds.0..=a.seeds.1 {
                    let describe = a.describe.is_some() && seed == a.seeds.0 && (v == 0 || only.is_some());
                    jobs.push(Job { mind: m.clone(), sit, v, seed, describe });
                }
            }
        }
    }
    let wall0 = Instant::now();
    let results: Mutex<Vec<Option<JobOut>>> = Mutex::new((0..jobs.len()).map(|_| None).collect());
    let next = AtomicUsize::new(0);
    std::thread::scope(|sc| {
        for _ in 0..a.threads.min(jobs.len()).max(1) {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::SeqCst);
                if i >= jobs.len() {
                    break;
                }
                let r = run_job(&jobs[i], &p);
                eprintln!("{} {} {} seed {}: {:.1} s", jobs[i].mind, jobs[i].sit.name(), VNAMES[jobs[i].v], jobs[i].seed, r.secs);
                results.lock().unwrap()[i] = Some(r);
            });
        }
    });
    let wall = wall0.elapsed().as_secs_f64();
    let results: Vec<JobOut> = results.into_inner().unwrap().into_iter().map(|r| r.unwrap()).collect();
    // one row per mind, situation and variant
    let mut text = format!("bench: seeds {}..{}; one row per mind, situation and variant. Each measure: median [middle half] (interval of the median from 1,000 seeded resamplings), n runs with a value.\n\n", a.seeds.0, a.seeds.1);
    let mut timing = format!("timing (not repeatable; never read by the world): wall {:.1} s for this command with {} threads\n", wall, a.threads);
    let mut descr: Vec<(String, String)> = vec![];
    let mut causes = String::from("decisions by the cause kind each gave, over the runs of each row (boundary minds only)\n");
    for m in a.minds.iter() {
        let mut mind_secs = 0.0;
        for &(sit, only) in a.sits.iter() {
            let variants: Vec<usize> = only.map_or(vec![0, 1, 2], |v| vec![v]);
            for v in variants {
                // the runs of this row
                let idx: Vec<usize> = (0..jobs.len())
                    .filter(|&i| jobs[i].mind == *m && jobs[i].sit == sit && if sit == Sit::T5 { results[i].m.group == Some(v) } else { jobs[i].v == v })
                    .collect();
                let all_idx: Vec<usize> = (0..jobs.len()).filter(|&i| jobs[i].mind == *m && jobs[i].sit == sit && (sit == Sit::T5 || jobs[i].v == v)).collect();
                let n = idx.len();
                let mut row = format!("{} {}{}: runs {}", m, sit.name(), VNAMES[v], n);
                if sit == Sit::T5 {
                    row.push_str(&format!(" (of {} runs)", all_idx.len()));
                }
                let seeds_total = (a.seeds.1 - a.seeds.0 + 1) as f64;
                let need = (sit.mark_share() * seeds_total - 1e-9).ceil() as usize;
                let passing = idx.iter().filter(|&&i| results[i].m.pass == Some(true)).count();
                let mark = if sit == Sit::T10 {
                    let half = idx.iter().filter(|&&i| t10_half(&results[i].m)).count();
                    format!("pairs with the experienced time at most half its twin's {} of {}; judged over all variants together (below)", half, n)
                } else if sit == Sit::T5 {
                    // judged within the group: at least half its runs pass; a group of fewer than 3 is not reached
                    if n < 3 {
                        format!("passing {} of {}; not reached", passing, n)
                    } else {
                        format!("passing {} of {}; mark {}", passing, n, if passing * 2 >= n { "met" } else { "not met" })
                    }
                } else if sit == Sit::T7 && v > 0 {
                    "no mark (reported as a curve)".to_string()
                } else {
                    format!("passing {} of {}; mark {} needed: {}", passing, n, need, if passing >= need { "met" } else { "not met" })
                };
                row.push_str(&format!("; {}\n", mark));
                for (k, name) in sit.measures().iter().enumerate() {
                    let vals: Vec<f64> = idx.iter().map(|&i| results[i].m.values[k]).collect();
                    let key = sit.index() * 10_000 + v as u64 * 100 + k as u64;
                    let (cnt, med, q1, q3, lo, hi) = spread(&vals, key);
                    let star = if k == sit.main_measure() { " (main)" } else { "" };
                    row.push_str(&format!("    {}{}: {} [{}, {}] ({}, {}) n {}\n", name, star, num(med), num(q1), num(q3), num(lo), num(hi), cnt));
                }
                let mut c = Cost::default();
                let mut bytes = vec![];
                for &i in idx.iter() {
                    c.add(&results[i].cost);
                    bytes.push(results[i].cost.bytes);
                }
                if c.boundary {
                    let share = if c.t14_n > 0 { c.t14_differ as f64 / c.t14_n as f64 } else { NA };
                    row.push_str(&format!(
                        "    T13 operations per decision {} ; bytes per animal at the end {} (median); T14 sampled decisions naming a need {}, copy chose otherwise {} (share {}); sampled naming no need {}\n",
                        num(c.meter as f64 / c.decisions.max(1) as f64),
                        num(median(&bytes)),
                        c.t14_n,
                        c.t14_differ,
                        num(share),
                        c.t14_no_need
                    ));
                    let tot = c.kinds.iter().sum::<u64>().max(1) as f64;
                    let sh: Vec<String> = c.kinds.iter().map(|&k| num(k as f64 / tot)).collect();
                    causes.push_str(&format!("{} {}{}: decisions {}; share by cause kind 0 inborn {}, 1 learned {}, 2 trying {}, 3 carrying on {}, 4 other {}\n", m, sit.name(), VNAMES[v], c.decisions, sh[0], sh[1], sh[2], sh[3], sh[4]));
                } else {
                    row.push_str("    T13 not measured; T14 not measured\n");
                }
                text.push_str(&row);
                let secs: f64 = all_idx.iter().map(|&i| results[i].secs).sum();
                if sit != Sit::T5 || v == 0 {
                    mind_secs += secs;
                }
                timing.push_str(&format!("{} {}{}: run seconds summed {:.2}; ns per decision {}\n", m, sit.name(), VNAMES[v], secs, if c.boundary { num(c.ns as f64 / c.decisions.max(1) as f64) } else { "-".into() }));
            }
            if sit == Sit::T10 {
                // judged over the runs of all its variants together, paired by seed: met when the experienced
                // animal's time is at most half its twin's in at least 20 of 30 pairs (the same share of any count)
                let all: Vec<usize> = (0..jobs.len()).filter(|&i| jobs[i].mind == *m && jobs[i].sit == sit).collect();
                let half = all.iter().filter(|&&i| t10_half(&results[i].m)).count();
                let need = (2.0 * all.len() as f64 / 3.0 - 1e-9).ceil() as usize;
                text.push_str(&format!("{} T10 over all variants: pairs with the experienced time at most half its twin's {} of {}; mark {} needed: {}\n", m, half, all.len(), need, if half >= need { "met" } else { "not met" }));
            }
            for &i in (0..jobs.len()).filter(|&i| jobs[i].mind == *m && jobs[i].sit == sit).collect::<Vec<_>>().iter() {
                if let Some(t) = results[i].text.as_ref() {
                    descr.push((format!("{}_{}{}_seed{}", m, sit.name(), VNAMES[jobs[i].v], jobs[i].seed), t.clone()));
                }
            }
        }
        timing.push_str(&format!("{}: run seconds summed over the whole command {:.1}\n", m, mind_secs));
    }
    // every run's measures, in job order (repeatable, as the results file)
    let mut runs = String::from("mind situation variant seed: each measure in order; pass\n");
    for (j, r) in jobs.iter().zip(results.iter()) {
        let v = if j.sit == Sit::T5 { r.m.group.map_or("none", |g| VNAMES[g]) } else { VNAMES[j.v] };
        let vals: Vec<String> = r.m.values.iter().map(|&x| num(x)).collect();
        runs.push_str(&format!("{} {} {} {}: {}; pass {}\n", j.mind, j.sit.name(), v, j.seed, vals.join(", "), r.m.pass.map_or("-", |p| if p { "yes" } else { "no" })));
    }
    print!("{}", text);
    if let Some(dir) = std::path::Path::new(&a.out).parent() {
        if !dir.as_os_str().is_empty() {
            std::fs::create_dir_all(dir).expect("out dir");
        }
    }
    std::fs::write(&a.out, text.as_bytes()).expect("write results");
    std::fs::write(format!("{}.runs", a.out), runs.as_bytes()).expect("write runs");
    std::fs::write(format!("{}.timing", a.out), timing.as_bytes()).expect("write timing");
    std::fs::write(format!("{}.causes", a.out), causes.as_bytes()).expect("write causes");
    eprint!("{}", timing);
    if let Some(dir) = a.describe.as_ref() {
        std::fs::create_dir_all(dir).expect("describe dir");
        for (name, t) in descr.iter() {
            std::fs::write(format!("{}/{}.txt", dir, name), t.as_bytes()).expect("write description");
        }
    }
    // how many times each mind has been run through the whole set
    if a.all && a.seeds.0 >= 1 && a.seeds.1 <= 10 {
        let path = "pen/out/tests/tuning-count.txt".to_string();
        let mut counts: BTreeMap<String, u64> = BTreeMap::new();
        if let Ok(s) = std::fs::read_to_string(&path) {
            for line in s.lines() {
                if let Some((k, v)) = line.rsplit_once(' ') {
                    counts.insert(k.to_string(), v.parse().unwrap_or(0));
                }
            }
        }
        for m in a.minds.iter() {
            *counts.entry(m.clone()).or_default() += 1;
        }
        let s: String = counts.iter().map(|(k, v)| format!("{} {}\n", k, v)).collect();
        if let Some(dir) = std::path::Path::new(&path).parent() {
            std::fs::create_dir_all(dir).expect("count dir");
        }
        std::fs::write(&path, s.as_bytes()).expect("write count");
    }
}
