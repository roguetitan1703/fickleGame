//! Where a brain is registered (docs/CONTRACT.md section 4, review six A1): where it is made by name, where it is loaded
//! by name from what it saved, and the list of brains allowed with plain readings. This file holds nothing else. It is
//! the only existing file of the world's code a brain's author may edit; a brain's own code goes in new files. The list
//! of who may read the world's truth (`boundary::TOOLS`) is not here.

use crate::boundary::{Mind, Random, Still};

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
        "idler" => Some(Box::new(crate::scripted::Idler::new())),
        "grazer" => Some(Box::new(crate::scripted::Grazer::new())),
        "thrifty" => Some(Box::new(crate::scripted::Thrifty::new())),
        "sleeper" => Some(Box::new(crate::scripted::Sleeper::new())),
        "knower" => Some(Box::new(crate::knower::Knower::new())),
        "finder" => Some(Box::new(crate::finder::Finder::new())),
        crate::table::NAME => Some(Box::new(crate::table::TableAnimal::new())),
        crate::kit::COUNTER => Some(Box::new(crate::kit::Counter::new())),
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
        "idler" => Some(Box::new(crate::scripted::Idler::load(bytes))),
        "grazer" => Some(Box::new(crate::scripted::Grazer::load(bytes))),
        "thrifty" => Some(Box::new(crate::scripted::Thrifty::load(bytes))),
        "sleeper" => Some(Box::new(crate::scripted::Sleeper::load(bytes))),
        "knower" => Some(Box::new(crate::knower::Knower::load(bytes))),
        "finder" => Some(Box::new(crate::finder::Finder::load(bytes))),
        crate::table::NAME => Some(Box::new(crate::table::TableAnimal::load(bytes))),
        crate::kit::COUNTER => Some(Box::new(crate::kit::Counter::load(bytes))),
        _ => None,
    }
}

/// The minds that run with plain readings (docs/LOG.md E15 step 2a): those that read no need but water and fullness, or
/// none. Every other mind indexes the seven needs and is refused.
pub fn reads_plain(name: &str) -> bool {
    matches!(name, "still" | "random" | "idler" | "grazer" | "thrifty" | "sleeper" | "knower" | "finder" | crate::table::NAME)
}
