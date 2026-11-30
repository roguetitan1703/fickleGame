//! Where a brain is registered (docs/CONTRACT.md section 4, review six A1): where it is made by name, where it is loaded
//! by name from what it saved, and the list of brains allowed with plain readings. This file holds nothing else. It is
//! the only existing file of the world's code a brain's author may edit; a brain's own code goes in new files. The list
//! of who may read the world's truth (`boundary::TOOLS`) is not here, and neither are the tools: they are made and
//! loaded by their names in boundary.rs, and this file is asked only for names not on `TOOLS`, so a tool's name written
//! here has no effect (the re-check of review six).

use crate::boundary::{Mind, Random, Still};

/// Agent A's brain (docs/research/26-agent-a-plan.md).
pub mod brain_a;

/// A fresh boundary mind by name; `None` for the table mind or an unknown name.
pub fn make(name: &str) -> Option<Box<dyn Mind>> {
    match name {
        "still" => Some(Box::new(Still)),
        "random" => Some(Box::new(Random::new())),
        "forager" => Some(Box::new(crate::hand::Forager::new())),
        "plan" => Some(Box::new(crate::hand::Plan::new())),
        "c1" => Some(Box::new(crate::c1::C1::new(crate::c1::Variant::Full))),
        "c1-replay" => Some(Box::new(crate::c1::C1::new(crate::c1::Variant::Replay))),
        "c1-one" => Some(Box::new(crate::c1::C1::new(crate::c1::Variant::One))),
        "c2" => Some(crate::c2::new()),
        "c3" => Some(crate::c3::new()),
        "c3b" => Some(crate::c3b::new()),
        "c3c" => Some(crate::c3c::new()),
        "c3d" => Some(crate::c3d::new()),
        "c7" => Some(Box::new(crate::c7::C7::new(crate::c7::Variant::One))),
        "c7-two" => Some(Box::new(crate::c7::C7::new(crate::c7::Variant::Two))),
        "n1" => Some(crate::n1::new()),
        "n2" => Some(crate::n2::new()),
        crate::table::NAME => Some(Box::new(crate::table::TableAnimal::new())),
        crate::kit::COUNTER => Some(Box::new(crate::kit::Counter::new())),
        crate::kit::LOADFLAG => Some(Box::new(crate::kit::LoadFlag { loaded: false })),
        brain_a::NAME => Some(Box::new(brain_a::BrainA::new())),
        brain_a::NAME_PF => Some(Box::new(brain_a::BrainA::named(brain_a::NAME_PF))),
        brain_a::NAME_PVF => Some(Box::new(brain_a::BrainA::named(brain_a::NAME_PVF))),
        brain_a::NAME_N => Some(Box::new(brain_a::BrainA::named(brain_a::NAME_N))),
        brain_a::NAME_REC => Some(Box::new(brain_a::BrainA::named(brain_a::NAME_REC))),
        brain_a::NAME_REC_M => Some(Box::new(brain_a::BrainA::named(brain_a::NAME_REC_M))),
        brain_a::NAME_REC_P => Some(Box::new(brain_a::BrainA::named(brain_a::NAME_REC_P))),
        brain_a::NAME_REC_MP => Some(Box::new(brain_a::BrainA::named(brain_a::NAME_REC_MP))),
        brain_a::NAME_REC_S => Some(Box::new(brain_a::BrainA::named(brain_a::NAME_REC_S))),
        brain_a::NAME_REC_K => Some(Box::new(brain_a::BrainA::named(brain_a::NAME_REC_K))),
        brain_a::NAME_REC_I => Some(Box::new(brain_a::BrainA::named(brain_a::NAME_REC_I))),
        brain_a::NAME_REC_T => Some(Box::new(brain_a::BrainA::named(brain_a::NAME_REC_T))),
        brain_a::NAME_REC_W => Some(Box::new(brain_a::BrainA::named(brain_a::NAME_REC_W))),
        brain_a::NAME_REC_P2 => Some(Box::new(brain_a::BrainA::named(brain_a::NAME_REC_P2))),
        brain_a::NAME_REC_J => Some(Box::new(brain_a::BrainA::named(brain_a::NAME_REC_J))),
        brain_a::NAME_REC_F => Some(Box::new(brain_a::BrainA::named(brain_a::NAME_REC_F))),
        brain_a::NAME_REC_C => Some(Box::new(brain_a::BrainA::named(brain_a::NAME_REC_C))),
        _ => None,
    }
}

/// A mind of a named kind, from what `save` gave (which begins with the name).
pub fn load_named(name: &str, bytes: &[u8]) -> Option<Box<dyn Mind>> {
    match name {
        "still" => Some(Box::new(Still::load(bytes))),
        "random" => Some(Box::new(Random::load(bytes))),
        "forager" => Some(Box::new(crate::hand::Forager::load(bytes))),
        "plan" => Some(Box::new(crate::hand::Plan::load(bytes))),
        "c1" => Some(Box::new(crate::c1::load(crate::c1::Variant::Full, bytes))),
        "c1-replay" => Some(Box::new(crate::c1::load(crate::c1::Variant::Replay, bytes))),
        "c1-one" => Some(Box::new(crate::c1::load(crate::c1::Variant::One, bytes))),
        "c2" => Some(crate::c2::load(bytes)),
        "c3" => Some(crate::c3::load(bytes)),
        "c3b" => Some(crate::c3b::load(bytes)),
        "c3c" => Some(crate::c3c::load(bytes)),
        "c3d" => Some(crate::c3d::load(bytes)),
        "c7" | "c7-two" => Some(crate::c7::load(bytes)),
        "n1" => Some(crate::n1::load(bytes)),
        "n2" => Some(crate::n2::load(bytes)),
        crate::table::NAME => Some(Box::new(crate::table::TableAnimal::load(bytes))),
        crate::kit::COUNTER => Some(Box::new(crate::kit::Counter::load(bytes))),
        crate::kit::LOADFLAG => Some(Box::new(crate::kit::LoadFlag::load(bytes))),
        brain_a::NAME => Some(Box::new(brain_a::BrainA::load(bytes))),
        brain_a::NAME_PF => Some(Box::new(brain_a::BrainA::load(bytes))),
        brain_a::NAME_PVF => Some(Box::new(brain_a::BrainA::load(bytes))),
        brain_a::NAME_N => Some(Box::new(brain_a::BrainA::load(bytes))),
        brain_a::NAME_REC => Some(Box::new(brain_a::BrainA::load(bytes))),
        brain_a::NAME_REC_M => Some(Box::new(brain_a::BrainA::load(bytes))),
        brain_a::NAME_REC_P => Some(Box::new(brain_a::BrainA::load(bytes))),
        brain_a::NAME_REC_MP => Some(Box::new(brain_a::BrainA::load(bytes))),
        brain_a::NAME_REC_S => Some(Box::new(brain_a::BrainA::load(bytes))),
        brain_a::NAME_REC_K => Some(Box::new(brain_a::BrainA::load(bytes))),
        brain_a::NAME_REC_I => Some(Box::new(brain_a::BrainA::load(bytes))),
        brain_a::NAME_REC_T => Some(Box::new(brain_a::BrainA::load(bytes))),
        brain_a::NAME_REC_W => Some(Box::new(brain_a::BrainA::load(bytes))),
        brain_a::NAME_REC_P2 => Some(Box::new(brain_a::BrainA::load(bytes))),
        brain_a::NAME_REC_J => Some(Box::new(brain_a::BrainA::load(bytes))),
        brain_a::NAME_REC_F => Some(Box::new(brain_a::BrainA::load(bytes))),
        brain_a::NAME_REC_C => Some(Box::new(brain_a::BrainA::load(bytes))),
        _ => None,
    }
}

/// The minds that run with plain readings (docs/LOG.md E15 step 2a): those that read no need but water and fullness, or
/// none. Every other mind indexes the seven needs and is refused. One name a line, so registering a brain only adds a
/// line (the second re-check of review six).
pub const PLAIN: &[&str] = &[
    "still",
    "random",
    crate::table::NAME,
    crate::kit::LOADFLAG,
    brain_a::NAME,
    brain_a::NAME_PF,
    brain_a::NAME_PVF,
    brain_a::NAME_N,
    brain_a::NAME_REC,
    brain_a::NAME_REC_M,
    brain_a::NAME_REC_P,
    brain_a::NAME_REC_MP,
    brain_a::NAME_REC_S,
    brain_a::NAME_REC_K,
    brain_a::NAME_REC_I,
    brain_a::NAME_REC_T,
    brain_a::NAME_REC_W,
    brain_a::NAME_REC_P2,
    brain_a::NAME_REC_J,
    brain_a::NAME_REC_F,
    brain_a::NAME_REC_C,
];

pub fn reads_plain(name: &str) -> bool {
    PLAIN.contains(&name)
}
