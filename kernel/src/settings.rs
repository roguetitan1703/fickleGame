//! Every constant of the dish in one table: name, unit, range, one sentence, and whether its
//! value was found by trial ("trial") or set once from the spec's scale ("set").

macro_rules! settings {
    ($( $name:ident = $def:expr, $unit:expr, $lo:expr, $hi:expr, $how:expr, $say:expr; )*) => {
        #[derive(Clone, Debug)]
        pub struct Settings { $( pub $name: f64, )* }
        impl Default for Settings {
            fn default() -> Self { Settings { $( $name: $def, )* } }
        }
        impl Settings {
            pub fn set(&mut self, k: &str, v: f64) -> Result<(), String> {
                match k {
                    $( stringify!($name) => {
                        if v < $lo || v > $hi { return Err(format!("{} out of range {}..{}", k, $lo, $hi)); }
                        self.$name = v; Ok(()) } )*
                    _ => Err(format!("no setting {}", k)),
                }
            }
            pub fn rows(&self) -> Vec<(&'static str, f64, &'static str, f64, f64, &'static str, &'static str)> {
                vec![ $( (stringify!($name), self.$name, $unit, $lo, $hi, $how, $say), )* ]
            }
        }
    };
}

settings! {
    // ---- world roll ----
    elements = 8.0, "count", 2.0, 16.0, "set", "Number of elements a world has (spec 1.1; lead's addition: a setting).";
    compounds = 48.0, "count", 4.0, 96.0, "set", "Number of compounds a world has (11.1 item 1: default 48).";
    h_lo = -150.0, "kJ/mol", -1000.0, 0.0, "set", "Lowest own energy of an element.";
    h_hi = 150.0, "kJ/mol", 0.0, 1000.0, "set", "Highest own energy of an element.";
    j_lo = -80.0, "kJ/mol", -1000.0, 0.0, "set", "Strongest pair binding (most negative pair energy).";
    j_hi = 30.0, "kJ/mol", -100.0, 1000.0, "set", "Most repulsive pair energy.";
    ash_speed = 0.01, "speed factor", 0.0, 1.0, "set", "A reaction runs unaided at usual warmth (and is exhausted by the ash step) when warmth^2/(warmth^2+B^2) is at least this, i.e. a barrier under about ten times the warmth.";
    vent_rate = 50.0, "mol/day", 0.0, 1e9, "trial", "Each vent releases this much of each reactant of the world's most energetic helped-only reaction per day.";
    tissue_airy = 0.05, "0..1", 0.0, 1.0, "set", "Readiness of living tissue to go into the air (11.1 item 5): everything living smells of itself.";
    tissue_return = 0.5, "share", 0.0, 1.0, "set", "Share of a tissue's build cost given back when another body breaks it down (11.1 item 3); the rest is heat.";
    barrier_hi = 200.0, "kJ/mol", 1.0, 2000.0, "set", "Highest extra barrier rolled for a reaction (uniform from 0).";
    warmth_lo = 8.0, "kJ/mol", 0.1, 100.0, "set", "Usual warmth of a world, low end of the roll (same scale as barriers).";
    warmth_hi = 14.0, "kJ/mol", 0.1, 100.0, "set", "Usual warmth, high end.";
    fast_share = 0.5, "share", 0.0, 1.0, "set", "A reaction counts as fast at usual warmth when warmth^2/(warmth^2+B^2) exceeds this (survey only).";
    flam_barrier = 2.0, "x warmth", 0.1, 100.0, "set", "A barrier counts as low (for flammable) below this many times the usual warmth.";
    volatile_air = 0.6, "0..1", 0.0, 1.0, "set", "A compound this airy or more lives in the air box and gives smell.";
    liquid_volatile_max = 0.6, "0..1", 0.0, 1.0, "set", "A compound liquid at usual warmth must be less airy than this.";
    atom_kg = 0.015, "kg/mol", 0.001, 0.1, "set", "Mass of one mol of atoms of any element.";
    atoms_per_cell = 40000.0, "mol", 1.0, 1e12, "trial", "First tried 4000: a root drew a ten-thousandth of what one young needs per hour; then 1e6: food taken up from the ground outweighed light a hundredfold. Atoms of matter per cell at the start (all elements together).";
    ground_depth = 0.5, "m", 0.01, 10.0, "set", "Depth of the ground layer that things take matter from.";
    pond_depth = 1.0, "m", 0.01, 10.0, "set", "Depth of the pond.";
    pond_share = 0.1, "share", 0.0, 0.5, "set", "Share of the dish covered by the pond.";
    // ---- field ----
    k_react = 0.002, "1/(mol h)", 0.0, 10.0, "trial", "Speed constant k of every reaction in the field.";
    k_react_in_body = 2.0, "1/h", 0.0, 100.0, "trial", "Speed of a reaction run by a helper inside a lined part, per hour at full help.";
    spread = 0.02, "1/day", 0.0, 1.0, "set", "Share of the difference between neighbouring cells that spreads per day (ground slower: x0.1).";
    loose_settle = 0.05, "1/day", 0.0, 1.0, "set", "Share of a cell's loose matter that settles into compounds per day.";
    rot = 0.03, "1/day", 0.0, 1.0, "set", "Share of dead tissue that rots to loose matter per day.";
    season_amp = 0.15, "share", 0.0, 0.9, "set", "Mild season: light and warmth swing by this share over the year.";
    day_warm_amp = 0.05, "share", 0.0, 0.9, "set", "Warmth swing between day and night.";
    light_peak = 500.0, "W/m2", 0.0, 5000.0, "set", "Light at noon at mid season.";
    // ---- bodies ----
    catch_share = 0.1872, "share", 0.0, 1.0, "set", "Share of light on catcher area stored. Set by anchor 12.6(a) (`anchors`): a 5x5 cm, 1 mm part, half catcher, earns 4x its resting cost over a mid-season day at typical density 2707 kg/m3. Earlier builds: 0.05, then 0.25 by trial.";
    build_frame = 400.0, "kJ/kg", 0.0, 1e6, "trial", "All build costs first tried 10x higher (4000..16000, like real dry matter): a leaf needed two months to double. Energy to build 1 kg of frame (kept in it; given back to whoever takes it up).";
    build_mover = 800.0, "kJ/kg", 0.0, 1e6, "trial", "Energy to build 1 kg of mover.";
    build_nerve = 1200.0, "kJ/kg", 0.0, 1e6, "trial", "Energy to build 1 kg of nerve.";
    build_store = 1600.0, "kJ/kg", 0.0, 1e6, "trial", "Energy to build 1 kg of store tissue.";
    build_other = 600.0, "kJ/kg", 0.0, 1e6, "trial", "Energy to build 1 kg of any other tissue.";
    store_density = 3000.0, "kJ/kg", 1.0, 1e6, "trial", "Free energy one kg of store tissue can hold.";
    store_base = 311.0, "kJ/kg", 0.0, 1e5, "set", "Free energy any kg of body can hold besides store tissue. Set by anchor 12.6(b): a 1 cm newborn of equal tissue shares holds 3 days of resting cost. Earlier builds: 200, 2000, 300 by trial.";
    water_cap = 0.5, "share of volume", 0.0, 5.0, "set", "Liquid a body can hold, as a share of its volume (11.2 item 11).";
    water_loss = 0.0005, "kg/(m2 h)", 0.0, 1.0, "trial", "First tried 0.002: thin leaves died of thirst within a week. Liquid lost per m2 of surface per hour out of the liquid.";
    rest_b = 0.3, "W/kg^0.75", 0.0, 100.0, "trial", "First tried 3.4 (warm-blooded animal): no thin leaf could pay for itself. Base resting cost b in b*weight^0.75.";
    upkeep_nerve = 4.0, "W/kg", 0.0, 1000.0, "set", "Upkeep of nerve tissue.";
    upkeep_mover = 2.0, "W/kg", 0.0, 1000.0, "set", "Upkeep of mover tissue.";
    upkeep_other = 0.5, "W/kg", 0.0, 1000.0, "set", "Upkeep of lining, cover, catcher, senses, sound-maker.";
    upkeep_cheap = 0.1, "W/kg", 0.0, 1000.0, "set", "Upkeep of frame and store.";
    helper_half = 1.0, "units", 0.001, 1000.0, "set", "Helper amount at which its effect is half (a/(a+a_half)).";
    wear = 0.0002, "1/h", 0.0, 1.0, "trial", "Upkeep of every tissue creeps up by this share per hour of age.";
    push_per_m2 = 200000.0, "N/m2", 0.0, 1e9, "set", "Push of a part per m2 of mover cross-section.";
    power_per_kg = 100.0, "W/kg", 0.0, 1e5, "set", "Power per kg of mover tissue.";
    drag_low = 0.05, "", 0.0, 10.0, "set", "Ground drag with long framed parts under the body.";
    drag_high = 1.0, "", 0.0, 10.0, "set", "Ground drag with none (crawling).";
    step_rate = 1.5, "1/s", 0.0, 100.0, "set", "Steps per second; stride speed = leg length times this.";
    pull = 9.8, "m/s2", 0.0, 100.0, "set", "Gravity.";
    air_density = 1.2, "kg/m3", 0.0, 100.0, "set", "Density of the air.";
    move_hours_max = 1.0, "h", 0.1, 24.0, "set", "A move act lasts at most this long before the creature decides again.";
    sense_k = 500.0, "m/sqrt(m2)", 0.0, 1e5, "trial", "First tried 30: a 1 cm body with a tenth of light-sense saw 40 cm. Sense range = this times sqrt(sense tissue area).";
    heat_k = 200.0, "W/(m2 unit)", 0.0, 1e5, "trial", "First tried 0.05 then 10: bodies cooked. Heat lost per m2 per warmth unit of difference in air.";
    liquid_heat = 20.0, "x", 1.0, 1000.0, "set", "The liquid steals heat this many times faster than air.";
    heat_cap = 0.3, "kJ/(kg unit)", 0.001, 1e4, "trial", "Heat needed to warm 1 kg of body by one warmth unit.";
    lethal_band = 0.6, "share of warmth", 0.0, 10.0, "trial", "Body warmth more than this share away from usual warmth is harmful.";
    lethal_hours = 48.0, "h", 1.0, 10000.0, "set", "Hours beyond the band before death.";
    heal = 0.002, "m/h", 0.0, 1.0, "trial", "Damage depth healed per hour (costs build energy of frame for the healed volume).";
    pool_buffer = 3.0, "x", 0.0, 100.0, "set", "A body keeps elements for this many times its own living mass; more is passed out as loose matter.";
    intake = 2.0, "m3 per m2 of lining surface per h", 0.0, 1e5, "trial", "Cell matter drawn in per hour per m2 of lining surface. Built first per m3 of lining volume (2000, then 20000): too slow for gram-scale bodies, then absurd for 4 cm ones.";
    harsh_damage = 0.13, "m per (mol x harshness)", 0.0, 100.0, "set", "Damage depth per mol of harsh matter taken in, times its harshness. Set by 11.1 item 6 with the yardstick (SPEC GAP 61) one mouthful = 2 g of the compound (what fits a 1 cm lined part), harshness 0.5: 2 mm, a fifth of a 1 cm lining. First tried 0.5 with a mouthful of ground at mean concentration as the yardstick: every root died within hours. First build: 0.02.";
    run_keep = 0.5, "share", 0.0, 1.0, "set", "Share of energy given off by a run reaction that the body keeps.";
    strike_eff = 0.25, "share", 0.01, 1.0, "set", "Share of spent energy that is delivered by a strike.";
    meeting_cost = 1.0, "x", 0.0, 100.0, "set", "Energy cost of a strike or push, in units of its delivered energy divided by strike_eff.";
    // ---- recipe and copying ----
    err_rate = 0.03, "per instruction per copy", 0.0, 1.0, "trial", "Chance of a copying error per instruction per copy.";
    instr_cost = 0.01, "kJ", 0.0, 1e5, "trial", "First tried 2 kJ: a 64-instruction recipe cost 128 kJ per young, more than a gram-scale body holds. Energy cost at birth per instruction.";
    max_parts = 8.0, "count", 1.0, 64.0, "set", "Dish size: parts per thing.";
    max_instr = 64.0, "count", 1.0, 1000.0, "set", "Dish size: instructions per recipe.";
    // ---- mind ----
    picture_per_kg = 20000.0, "entries/kg nerve", 0.0, 1e9, "trial", "Picture size = this times nerve weight.";
    picture_max = 48.0, "entries", 1.0, 10000.0, "set", "Dish size: a few dozen picture entries.";
    others_size = 8.0, "entries", 0.0, 1000.0, "set", "Size of the table of others.";
    places_size = 8.0, "entries", 0.0, 1000.0, "set", "Size of the table of places.";
    decide_cost = 2.0, "kJ per kg nerve", 0.0, 1e6, "trial", "Energy of one decision per kg of nerve at depth 0.";
    discount = 0.8, "", 0.0, 1.0, "set", "Discount of what looking ahead finds, per step.";
    calm_scale = 0.05, "D units", 1e-6, 1e6, "trial", "calm = max(0, 1 - worst weighted need / this).";
    watch_in = 0.01, "D units", 0.0, 10.0, "set", "Value given to a watched act whose actor took something in (mildly good).";
    watch_hurt = 0.05, "D units", 0.0, 10.0, "set", "Value given to a watched act whose actor was hurt (bad).";
    unfam_rise = 0.005, "1/h", 0.0, 1.0, "set", "Unfamiliarity creeps up per hour.";
    unfam_drop = 0.1, "", 0.0, 10.0, "set", "Unfamiliarity falls by this when a new entry is tried.";
    alone_rise = 0.01, "1/h", 0.0, 1.0, "set", "Being alone rises per hour with nobody like me in sight.";
    alone_drop = 0.05, "1/h", 0.0, 1.0, "set", "Being alone falls per hour in company.";
    tired_rate = 0.0005, "per W/kg per h", 0.0, 10.0, "set", "Tiredness rises with power spent per kg.";
    tired_rest = 0.1, "1/h", 0.0, 10.0, "set", "Tiredness falls per hour of rest.";
    rest_hours = 3.0, "h", 1.0, 100.0, "set", "A rest act lasts this long unless something salient happens.";
    mate_like = 0.67, "share", 0.0, 1.0, "set", "Share of look features that must match for 'like me' (company) to count.";
    soak = 0.3944, "kg per m2 of lining per h at wetness 1", 0.0, 1e6, "set", "13.2: the world's liquid soaks in through the lining. Set by its anchor (`anchors`): typical ground wetness 0.0152 (median of 67 worlds with a liquid, by mass); the first ancestor on such ground refills in a day what an uncovered surface loses in a day.";
    cover = 0.25, "share", 1e-12, 100.0, "set", "15.1: a record's full count N = max(1, round(cover x P_cell / P_body)), P_cell the year's mean light on one cell's ground x catch share, P_body the adult's resting cost plus upkeep (tune, 0.25).";
    join_weight = 2.0, "factor", 1.0, 100.0, "set", "15.3: two living records of one recipe in a cell join when their bodies' weights are within this factor (tune, 2).";
    water_use = 0.0002, "kg per kJ", 0.0, 1.0, "trial", "Liquid used per kJ of upkeep paid (11.2 item 11, lost by use).";
    brood_rise = 0.02, "1/h", 0.0, 1.0, "set", "Brood pressure (ninth need) rises by this per hour while the store is above the breeding level.";
    step_cost = 0.5, "x", 0.0, 100.0, "set", "Each imagined step adds this share of a decision's base nerve cost (11.3 item 17).";
    emit_cost = 0.1, "h of resting cost", 0.0, 100.0, "trial", "A signal costs this many hours of the body's resting cost. First tried a flat 0.1 kJ: small things that signalled at random starved.";
    feed_share = 0.05, "1/h", 0.0, 1.0, "set", "Share of the parent's spare energy given per hour to each young being fed.";
    // ---- world size ----
}
