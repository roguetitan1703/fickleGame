//! One table of settings. Every number the rules use lives here, with a unit, a believable range
//! and a sentence on what it does. Rates are per day; the rule multiplies by its own time step.
//! Lateral rates are given per metre (as a spread in square metres per day, or a speed in metres
//! per day) so that they mean the same at every cell size.

#[derive(Clone, Copy, Debug)]
pub struct Meta {
    pub name: &'static str,
    pub unit: &'static str,
    pub default: f32,
    pub min: f32,
    pub max: f32,
    pub meaning: &'static str,
}

macro_rules! settings {
    ($( $group:literal { $( $field:ident : $unit:literal, $def:expr, $min:expr, $max:expr, $doc:literal; )* } )*) => {
        /// Every setting, as plain numbers the rules read directly.
        #[derive(Clone, Debug)]
        pub struct Settings { $( $( pub $field: f32, )* )* }
        impl Default for Settings {
            fn default() -> Self { Settings { $( $( $field: $def, )* )* } }
        }
        /// The table: (group, meta) for every setting, in a fixed order.
        pub const TABLE: &[(&str, Meta)] = &[ $( $( ($group, Meta { name: stringify!($field), unit: $unit, default: $def, min: $min, max: $max, meaning: $doc }), )* )* ];
        impl Settings {
            pub fn get(&self, name: &str) -> Option<f32> {
                match name { $( $( stringify!($field) => Some(self.$field), )* )* _ => None }
            }
            pub fn set(&mut self, name: &str, v: f32) -> bool {
                match name { $( $( stringify!($field) => { self.$field = v; true } )* )* _ => false }
            }
        }
    };
}

settings! {
"dials" {
    sun: "x Earth", 1.0, 0.3, 2.0, "Strength of the star; heat and light everywhere scale with it.";
    radiation: "x", 0.0, 0.0, 3.0, "Hard radiation from the star; raises the copying-error rate of plants.";
    oxygen: "share of air", 0.21, 0.0, 0.5, "Oxygen in the air; below about 0.16 nothing burns, above 0.21 fire is fiercer.";
    sea_level: "m", 0.0, -600.0, 600.0, "Height of the sea surface above the land generator's own sea level (0: the coasts it drew).";
    tilt: "x Earth", 1.0, 0.0, 3.0, "Strength of the seasons.";
    gravity: "m/s2", 9.8, 2.0, 30.0, "Pull of the ground. Plants pay more to hold a stem up and to lift water as it rises; surface water runs faster downhill (as its square root).";
}
"land (birth)" {
    sea_share: "0..1", 0.5, 0.0, 1.0, "How much of the world is sea when it is made (moves the coast on the continent field).";
    continent_size: "0..1", 0.5, 0.0, 1.0, "Size of the big lands, from about 300 km (0) to 1100 km (1).";
    fragmentation: "0..1", 0.5, 0.0, 1.0, "From a few big lands (0) to many islands and sea channels (1).";
    mountain_height: "0..1", 0.5, 0.0, 1.0, "Peak relief of the mountains; 0.5 is about 2500 m.";
    mountain_share: "0..1", 0.5, 0.0, 1.0, "How much of the land is mountainous.";
    ruggedness: "0..1", 0.5, 0.0, 1.0, "Sharpness of ridges and roughness of plains.";
    valley_depth: "0..1", 0.5, 0.0, 1.0, "How deeply side valleys cut, and how long running water wears the land.";
    plateau_share: "0..1", 0.5, 0.0, 1.0, "How much of the land is flat-topped table-land with steep edges.";
    coast_raggedness: "0..1", 0.5, 0.0, 1.0, "How ragged coastlines are.";
    island_scatter: "0..1", 0.5, 0.0, 1.0, "Island groups and arcs on the shallow shelf.";
    drain_fit: "0..1", 1.0, 0.0, 1.0, "How far map heights are lowered to keep the land's drainage (0: plain means of the ground under each cell).";
    drain_slope: "m/m", 0.0001, 0.0, 0.01, "Least fall from a cell to the cell its main stream flows into, per metre of cell width.";
    lake_keep: "share", 0.2, 0.0, 1.0, "A map cell this much under the land's lake hints may hold a lake: it is filled, never carved.";
}
"machine" {
    threads: "count", 0.0, 0.0, 256.0, "Worker threads for the per-cell rules; 0 means all cores. Never changes the result.";
}
"periods" {
    period_water: "steps", 1.0, 1.0, 8.0, "Water flow runs every this many steps (its time step grows to match).";
    period_air: "steps", 1.0, 1.0, 8.0, "Heat and air run every this many steps.";
    period_life: "steps", 4.0, 1.0, 16.0, "Soil and plants run every this many steps.";
}
"sun and heat" {
    insol_base: "x", 0.40, 0.0, 1.0, "Sunlight at the pole as a share of the sun dial.";
    insol_lat: "x", 0.60, 0.0, 1.5, "Extra sunlight from pole to equator as a share of the sun dial.";
    eq_base: "C", -15.0, -40.0, 10.0, "Settling temperature with no sunlight at sea level.";
    eq_sun: "C", 45.0, 10.0, 80.0, "Degrees of settling temperature per unit of sunlight.";
    lapse: "C/m", 0.0065, 0.004, 0.03, "Cooling with height above the sea (the real rate; it was 0.01833 until step 3).";
    season_amp: "C", 11.0, 0.0, 30.0, "Summer-to-mean temperature swing at tilt 1, before the latitude cut.";
    season_lat: "x", 0.6, 0.0, 1.0, "How much weaker the seasons are at the equator than at the pole.";
    settle_land: "/day", 0.04, 0.005, 0.5, "Share of the gap to the settling temperature closed per day on land.";
    settle_water: "/day", 0.015, 0.001, 0.5, "Same, under standing water deeper than water_deep.";
    water_deep: "m", 0.4, 0.01, 5.0, "Water deeper than this changes temperature at the slow water rate.";
    shed_hot: "/day", 0.125, 0.01, 1.0, "Settling rate for cells hotter than hot_line (fire heat leaves fast).";
    hot_line: "C", 60.0, 30.0, 200.0, "Above this a cell sheds heat at shed_hot.";
    heat_spread: "m2/day", 360000.0, 0.0, 5000000.0, "How fast heat spreads sideways between cells.";
    sea_mix: "/day", 0.002, 0.0, 0.1, "Share of the gap to the open-ocean temperature closed per day in sea cells.";
    sea_heat_memory: "days", 3600.0, 30.0, 100000.0, "Time for the open ocean's mean temperature to follow the map's sea cells.";
}
"water on the ground" {
    freeze: "C", -1.0, -5.0, 2.0, "Standing water colder than this is ice or snow.";
    level_spread: "m2/day", 4000000.0, 10000.0, 40000000.0, "How fast standing water levels out between neighbours.";
    river_speed: "m/day", 4000.0, 100.0, 100000.0, "Farthest standing water travels in a day at Earth's gravity (real rivers: about 80000); it goes as the square root of gravity.";
    run_share_max: "share", 0.5, 0.05, 1.0, "Most of a cell's water that may leave in one water sub-step; smaller is more accurate and slower.";
    ice_creep: "x", 0.04, 0.0, 1.0, "Ice and snow move at this share of the liquid rate.";
    ice_stays: "m", 0.4, 0.0, 5.0, "Depth of ice that stays where it fell; only the part above slides.";
    sea_margin: "m", 12.0, 0.1, 200.0, "Ground this far below sea level is held level by the ocean in full; shallower, the hold fades to none at sea level.";
    ocean_offmap: "x", 50.0, 1.0, 1000.0, "Ocean beyond the map, as a multiple of the map's own sea volume.";
}
"air" {
    wind_turn: "days", 60.0, 1.0, 360.0, "The wind changes every this many days.";
    wind_jitter: "m/day", 320.0, 0.0, 2000.0, "Largest random change to each wind component at a turn.";
    wind_pull: "x", 0.12, 0.0, 1.0, "Share of the way back to the prevailing wind at each turn.";
    wind_max: "m/day", 1700.0, 100.0, 20000.0, "Largest wind speed (sum of components). Real wind is about 400000.";
    wind_min: "m/day", 500.0, 0.0, 5000.0, "Below this sum of components the wind is pushed east.";
    wind_prevail: "m/day", 1000.0, 0.0, 5000.0, "Strength of the prevailing wind along its main axis.";
    cap_base: "m", 0.2, 0.01, 1.0, "Water the air column can hold at -10 C and sea level.";
    cap_per_deg: "m/C", 0.018, 0.0, 0.1, "Extra water the air can hold per degree of warmth.";
    cap_tmin: "C", -10.0, -40.0, 0.0, "Below this the air holds no less.";
    cap_tmax: "C", 45.0, 20.0, 80.0, "Above this the air holds no more.";
    cap_height: "m", 2000.0, 300.0, 10000.0, "Height above the sea at which air forced up would hold nothing.";
    cap_min: "m", 0.04, 0.0, 0.5, "The least water any air column can hold.";
    edge_vapour: "m", 0.24, 0.0, 1.0, "Water carried by the air that blows in over the map edge.";
    evap_water: "m/day/C", 0.000225, 0.0, 0.002, "Evaporation from open water per degree above zero.";
    evap_ice: "m/day", 0.0000375, 0.0, 0.001, "Ice and snow returning to the air, times sunlight.";
    evap_soil: "m/day/C", 0.00015, 0.0, 0.002, "Evaporation from full soil per degree above zero.";
    soil_dry_line: "share", 0.02, 0.0, 0.5, "Soil drier than this gives nothing to the air.";
    cover_shade: "share", 0.7, 0.0, 1.0, "Share of soil evaporation a full stand's cover shades away.";
    rain_over: "/day", 0.175, 0.0, 1.0, "Share of the water above what the air can hold that falls per day.";
    rain_humid: "share", 0.3, 0.0, 1.0, "Air fuller than this share drizzles as it travels.";
    rain_drizzle: "/day", 0.002, 0.0, 0.05, "Share of carried water that drizzles out per day from full air.";
    rain_memory: "/day", 0.05, 0.001, 1.0, "How fast the recent-rain reading forgets.";
    lightning: "/km2/day", 0.000000015, 0.0, 0.000001, "Lightning strikes per square kilometre per day.";
    strike_heat: "C", 450.0, 0.0, 2000.0, "Heat a strike adds to the cell it hits.";
    storm_humid: "share", 0.3, 0.0, 1.0, "Strikes only land under air at least this full.";
    storm_dry: "m", 0.08, 0.0, 1.0, "Strikes only land on ground with less standing water than this.";
}
"ground" {
    soil_cond: "m/day", 0.3, 0.0, 10.0, "How fast water passes through soil (soaking in, draining down, flowing underground).";
    sand_cond: "m/day", 2.0, 0.0, 50.0, "Same for sand.";
    rock_cond: "m/day", 0.0004, 0.0, 1.0, "Same for rock.";
    clay_cond: "m/day", 0.0025, 0.0, 1.0, "Same for clay.";
    root_open: "x", 2.0, 0.0, 10.0, "Full plant cover multiplies soaking in by 1 + this (roots and litter open the ground).";
    frozen_soak: "x", 0.02, 0.0, 1.0, "Share of the soaking rate left in frozen ground.";
    field_share: "share", 0.5, 0.05, 0.95, "Share of a full soil that it holds against draining; only water above this drains down.";
    soil_gw_room: "share", 0.15, 0.01, 0.5, "Share of the ground below soil that groundwater can fill, soil.";
    sand_gw_room: "share", 0.25, 0.01, 0.5, "Same for sand.";
    rock_gw_room: "share", 0.02, 0.001, 0.5, "Same for rock.";
    clay_gw_room: "share", 0.05, 0.01, 0.5, "Same for clay.";
    soil_gw_depth: "m", 30.0, 1.0, 200.0, "Thickness of ground below the surface that can hold groundwater, soil.";
    sand_gw_depth: "m", 30.0, 1.0, 200.0, "Same for sand.";
    rock_gw_depth: "m", 5.0, 1.0, 200.0, "Same for rock.";
    clay_gw_depth: "m", 30.0, 1.0, 200.0, "Same for clay.";
    gw_start: "share", 0.3, 0.0, 1.0, "How full the ground below is with groundwater when a world is made.";
    stream_gap: "m", 1000.0, 100.0, 10000.0, "Spacing of the small streams inside a cell that groundwater seeps out into.";
    stream_cut: "m", 8.0, 0.0, 50.0, "How far those small streams lie below the cell's ground.";
    nutr_hold_depth: "m", 10.0, 0.1, 1000.0, "How strongly soil holds nutrients against water draining through: the depth of drained water that takes half.";
    root_fade: "m", 2.0, 0.1, 30.0, "Roots reach groundwater in full once they go this far below the water table (none at the table itself).";
    root_half: "m", 0.5, 0.01, 20.0, "Root depth that reaches half of the soil's water (roots of depth r reach r / (r + this) of it).";
    soil_hold: "m", 0.4, 0.01, 2.0, "Water a full soil holds.";
    sand_hold: "m", 0.14, 0.01, 2.0, "Water a full sand holds.";
    rock_hold: "m", 0.04, 0.01, 2.0, "Water a full rock surface holds.";
    clay_hold: "m", 0.52, 0.01, 2.0, "Water a full clay holds.";
    soil_weather: "kg/m2/day", 0.0000154, 0.0, 0.001, "Nutrients soil releases from its minerals per day, on ground whose soil holds no nutrients yet (halved at weather_half).";
    sand_weather: "kg/m2/day", 0.00000616, 0.0, 0.001, "Same for sand.";
    rock_weather: "kg/m2/day", 0.0000246, 0.0, 0.001, "Same for rock.";
    clay_weather: "kg/m2/day", 0.0000123, 0.0, 0.001, "Same for clay.";
    soil_fertile: "kg/m2", 0.5, 0.0, 5.0, "Nutrients a new soil starts with.";
    sand_fertile: "kg/m2", 0.12, 0.0, 5.0, "Nutrients a new sand starts with.";
    rock_fertile: "kg/m2", 0.04, 0.0, 5.0, "Nutrients a new rock surface starts with.";
    clay_fertile: "kg/m2", 0.4, 0.0, 5.0, "Nutrients a new clay starts with.";
    weather_half: "kg/m2", 0.3, 0.01, 20.0, "Soil nutrients at which weathering runs at half speed (0.3: the typical land soil of a 150 to 200 year old world).";
    bed_depth: "m", 2.0, 0.1, 50.0, "What settles under standing water deeper than this is laid down on the lake bed (a sink), not in the soil (fading in from three quarters to five quarters of it).";
    bed_return: "/day", 0.000278, 0.0, 0.01, "Share of a lake bed's nutrients that returns to the soil per day where the water above is shallower than bed_depth (0.000278 is 10% a year).";
    dry_memory: "/day", 0.003, 0.0, 1.0, "How fast the record of the driest the soil has lately been climbs back toward the soil as it is (it falls with the soil at once).";
    seep_spread: "m2/day", 240000.0, 0.0, 5000000.0, "How fast soil water spreads sideways from wet soil to dry.";
    leach: "/day", 0.0002, 0.0, 0.01, "Share of soil nutrients standing or running water dissolves per day.";
    leach_depth: "m", 0.08, 0.0, 2.0, "Water must be at least this deep to dissolve nutrients.";
    settle_out: "/day", 0.02, 0.0, 1.0, "Share of dissolved nutrients that settle into the ground per day in still water.";
    settle_speed: "m/day", 1000.0, 10.0, 100000.0, "Water running this fast or faster lets nothing settle; settling falls in a straight line from still water to this speed.";
    scorch_fade: "/day", 0.00375, 0.0, 0.1, "How fast the look of burnt ground fades.";
}
"plants" {
    grow: "kg/m2/day", 0.2, 0.0, 2.0, "Most a full stand can make per day per square metre of ground, in full sun, with leaves catching all the light, among neighbours of its own height.";
    nutr_half: "kg/m2", 0.15, 0.001, 5.0, "Soil nutrients at which growth runs at half speed.";
    water_per_kg: "m/(kg/m2)", 0.3, 0.05, 1.0, "Water a plant breathes out for each kilogram per square metre it makes, with paper-thin leaves (see leaf_water_save); a stand makes no more than the water its roots reach allows.";
    leaf_water_save: "share", 0.5, 0.0, 1.0, "Share of that water that very thick leaves save (half of it at leaf_seal thickness).";
    grow_cold: "C", 0.0, -20.0, 20.0, "Below this temperature no plant takes up water or makes anything, whatever it is adapted to.";
    grow_best: "C", 25.0, 5.0, 50.0, "Temperature at which making runs fastest for any plant (the engine's warmth curve from grow_cold); a kind's own best temperature applies on top.";
    water_half: "share", 0.25, 0.01, 5.0, "Wetness (soil fullness, with groundwater the roots reach) at which a kind with leaves leaf_seal thick grows at half speed (paper-thin leaves: twice this): plants take in air only as fast as they can afford to lose water.";
    nutr_content: "kg/kg", 0.012, 0.001, 0.1, "Nutrients locked in each kilogram of plant mass.";
    sprout: "kg/m2", 0.08, 0.0, 2.0, "Growth from nothing: a stand grows as if it had this much more mass.";
    t_opt_low: "C", -10.0, -40.0, 20.0, "Best temperature of a kind whose temperature gene is 0.";
    t_opt_span: "C", 50.0, 10.0, 100.0, "Best temperature added by a temperature gene of 1.";
    t_wid_low: "C", 4.0, 0.5, 20.0, "Tolerance width of a kind whose width gene is 0.";
    t_wid_span: "C", 18.0, 0.0, 50.0, "Tolerance width added by a width gene of 1.";
    width_cost: "x", 0.35, 0.0, 1.0, "Peak growth lost by tolerating the widest temperature range.";
    wood_cost: "x", 0.05, 0.0, 1.0, "Growth lost by a kind whose stems are all wood (wood is slow to make).";
    defence_cost: "x", 0.35, 0.0, 1.0, "Growth lost by the best-defended kind.";
    mass_min: "kg/m2", 2.0, 0.1, 50.0, "Mass of a full stand that is not stem, root, leaf or store (the low growth every stand has).";
    stem_kg: "kg/m2/m", 1.0, 0.0, 20.0, "Mass of a full stand's stems per metre of height.";
    root_kg: "kg/m2/m", 0.3, 0.0, 20.0, "Mass of a full stand's roots per metre of depth.";
    leaf_kg: "kg/m2/mm", 0.12, 0.0, 2.0, "Mass of leaf per square metre of leaf per millimetre of thickness.";
    upkeep: "/day", 0.0025, 0.0, 0.05, "Upkeep of the low growth (mass_min), per kilogram per day.";
    leaf_keep: "/day", 0.02, 0.0, 0.5, "Upkeep of leaf, per kilogram per day.";
    leaf_area_keep: "kg/m2/day", 0.0015, 0.0, 0.05, "Upkeep of leaf per square metre of leaf per day, however thin (veins and skin).";
    stem_keep: "/day", 0.0001, 0.0, 0.05, "Upkeep of stem, per kilogram per day.";
    wood_keep: "/day", 0.0001, 0.0, 0.05, "Extra upkeep of stem that is all wood, per kilogram per day.";
    root_keep: "/day", 0.002, 0.0, 0.05, "Upkeep of root, per kilogram per day.";
    store_keep: "/day", 0.002, 0.0, 0.05, "Upkeep of the store, per kilogram per day.";
    support: "kg/m2/day/m2", 0.0001, 0.0, 0.01, "Cost of holding a full stand's stems up, per square metre of height above any standing water, at Earth's gravity, with no wood; it grows with gravity.";
    wood_props: "x", 0.97, 0.0, 1.0, "Share of the cost of holding stems up that stems of all wood save.";
    lift: "kg/m2/day/m", 0.00002, 0.0, 0.01, "Cost of lifting water to the leaves, per metre of height above any standing water and per unit of leaf area per ground area, at Earth's gravity from full soil; it grows with gravity.";
    lift_dry: "share", 0.25, 0.01, 10.0, "Lifting from soil this full costs about twice what it costs from full soil (dry soil holds its water tighter).";
    wind_cost: "kg/m2/day/m", 0.00005, 0.0, 0.01, "Breakage by wind per metre of height, at the reference wind on ground at sea level.";
    wind_rise: "m", 1000.0, 10.0, 10000.0, "Height above the sea at which the wind breaks twice what it breaks at sea level.";
    water_light: "m", 3.0, 0.1, 100.0, "Depth of standing water over a plant's top that halves the light reaching it (and so what it makes).";
    lai_half: "m2/m2", 1.5, 0.05, 20.0, "Leaf area per ground area at which a stand catches half the light it could.";
    shade_floor: "m", 0.05, 0.001, 5.0, "Height added to both sides when a stand's height is weighed against its neighbours' for light.";
    leaf_slow: "mm", 3.0, 0.01, 10.0, "Leaf thickness at which growth runs at half the rate of a paper-thin leaf.";
    leaf_hardy: "mm", 0.4, 0.01, 10.0, "Leaf thickness that halves losses to drought, frost and heat.";
    leaf_seal: "mm", 0.3, 0.01, 10.0, "Leaf thickness that halves the water breathed out through leaves.";
    store_half: "kg/m2", 0.5, 0.01, 20.0, "Store that halves losses to drought, frost and heat.";
    harsh_z: "widths", 2.2, 0.5, 10.0, "Temperature this many tolerance widths from the best kills tissue.";
    harsh_loss: "/day", 0.015, 0.0, 0.5, "Mass lost per day to harsh cold or heat.";
    drown_fit: "x", 0.3, 0.0, 1.0, "Wetness fit below which a plant starts to lose mass to drowning or thirst, more the further below.";
    drown_loss: "/day", 0.01, 0.0, 0.5, "Mass lost per day when drowned or parched.";
    die_mass: "kg/m2", 0.1, 0.0, 2.0, "Below this mass a stand is gone.";
    wet_line: "m", 0.12, 0.0, 2.0, "Standing water deeper than this counts as flooded ground for wetness.";
    wet_full: "m", 1.0, 0.01, 10.0, "Water depth at which flooding counts in full.";
    wet_width: "x", 0.32, 0.05, 2.0, "How far from its preferred wetness a plant does well.";
    water_wants: "x", 1.6, 1.0, 2.0, "Wetness a fully aquatic plant wants.";
    seed_ripe: "x", 0.35, 0.0, 1.0, "Share of its largest mass a stand needs before it seeds.";
    seed_spend: "share", 0.1, 0.0, 1.0, "Share of what a stand makes that goes into seed; the number of seeds is that over the seed size.";
    seed_chance: "/day", 0.03, 0.0, 1.0, "Chance per day a ripe stand that makes very many seeds casts some to another place.";
    seed_half_n: "/m2/day", 1.0, 0.0001, 10000.0, "Seeds made per square metre per day at which a ripe stand casts at half that chance.";
    seed_reach: "m", 4000.0, 0.0, 50000.0, "How far the largest seeds land.";
    seed_reach_small: "m", 28000.0, 0.0, 200000.0, "Extra reach of the smallest seeds.";
    seed_drift: "days", 6.0, 0.0, 60.0, "Days of wind that carry the smallest seeds.";
    seed_small: "kg", 0.00001, 0.0000000001, 1.0, "Seed size that gets half the extra reach and drift of the smallest seeds.";
    seed_big: "kg", 0.001, 0.0000000001, 10.0, "Seed size whose seedling gets half the extra start mass and does without half of what the largest seeds do without on poor ground.";
    seed_shade: "kg/m", 0.000002, 0.0000000001, 1.0, "Seed size, per metre of the canopy a seedling starts under, at which it takes ground at half the best rate (deep shade needs large seeds).";
    seed_poor: "x", 0.5, 0.0, 1.0, "Share of the least fit for establishing that the largest seeds can do without (poor ground).";
    take_fit: "x", 0.22, 0.0, 1.0, "Least fit to the ground for a seed to establish.";
    weak_stand: "x", 0.15, 0.0, 1.0, "A stand below this share of its largest mass can be taken over.";
    overtop_chance: "x", 0.40, 0.0, 1.0, "Chance a seedling grows over a stand, times how much taller it grows ((h1 - h2) / (h1 + h2)) and how well its seed does in that stand's shade.";
    weak_chance: "x", 0.3, 0.0, 1.0, "Chance a seedling takes ground from a weak stand.";
    seed_mass: "kg/m2", 0.3, 0.0, 5.0, "Mass of a seedling stand from the smallest seeds.";
    seed_mass_big: "kg/m2", 0.7, 0.0, 5.0, "Extra mass of a seedling stand from the largest seeds.";
    seed_from_parent: "x", 0.3, 0.0, 1.0, "Largest share of the parent's mass a seedling can take.";
    copy_error: "x", 0.012, 0.0, 1.0, "Chance a seed crop carries a copying error, with no radiation.";
    copy_error_rad: "x", 10.0, 0.0, 100.0, "Extra copying errors per unit of radiation, as a multiple.";
    gene_step: "x", 0.07, 0.0, 0.5, "Typical size of a copying error in a gene that is a share (climate, wood, defence, water).";
    size_step: "x", 0.2, 0.0, 2.0, "Typical size of a copying error in a size gene (height, roots, leaf area, leaf thickness, store, seed), as a share of the size.";
    pollen_range: "cells", 3.0, 0.0, 20.0, "How far pollen travels: a crop's second parent is drawn from stands within this many cells, nearer and heavier ones likelier (mass / (1 + distance squared)), its own stand included.";
    breed_gap: "x", 4.0, 0.0, 100.0, "Two parents further apart than this many steps of likeness (kin_size on each size gene, gene_step on each share gene) give no crop.";
    kin_size: "share", 0.1, 0.0, 1.0, "One step of likeness on a size gene: sizes within this share of each other.";
    select: "x", 100.0, 0.0, 10000.0, "How surely a crop unlike the stand it falls on (at home, or on another stand of its home kind) takes it over: with d = this x (a - b) / (|a| + |b|), a and b what full stands of each would have left over there through the year, the chance is d / (1 + d). Large because a stand is a huge population in which the same new kind arises again and again.";
    harm_chance: "x", 0.70, 0.0, 1.0, "Chance a copying error damages the kind's vigour.";
    harm_max: "x", 0.15, 0.0, 1.0, "Largest share of vigour one damaging error takes.";
    help_chance: "x", 0.05, 0.0, 1.0, "Chance a copying error raises vigour.";
    help_max: "x", 0.05, 0.0, 1.0, "Largest share one helpful error adds to vigour (it mends earlier damage: vigour never goes above 1, no damage).";
    found_fit: "x", 0.22, 0.0, 1.0, "Least fit for a founder to be placed on a new world.";
    found_start: "x", 0.45, 0.0, 1.0, "Founders start at this share of their largest mass, times fit.";
    found_rich: "0/1", 0.0, 0.0, 1.0, "1: a new world starts with the old rich mix of founders, tall woods included (for quick tests). 0: small plants only, all under 1 m, so forests must evolve.";
}
"fire" {
    fuel_min: "kg/m2", 1.0, 0.0, 10.0, "Less plant mass than this cannot carry a fire.";
    fire_wet: "m", 0.06, 0.0, 1.0, "Standing water deeper than this stops fire.";
    fire_rain: "m/day", 0.0003, 0.0, 0.01, "Recent rain above this stops anything lighting.";
    fire_rain_out: "m/day", 0.0006, 0.0, 0.01, "Recent rain above this puts a fire out.";
    burn_line: "share", 0.16, 0.0, 0.5, "Oxygen at or below which nothing burns.";
    light_heat: "C", 150.0, 20.0, 1000.0, "Heat that lights dry fuel.";
    light_wet: "C", 520.0, 0.0, 2000.0, "Extra heat needed to light fuel on full soil.";
    bark: "C", 140.0, 0.0, 1000.0, "Extra heat needed to light a grown stand whose stems are all wood.";
    bark_grown: "x", 0.5, 0.0, 1.0, "Share of its largest mass at which a stand has bark.";
    oxygen_ref: "share of air", 0.21, 0.05, 0.5, "Oxygen at which lighting needs exactly the stated heat.";
    thin_air_max: "x", 2.0, 1.0, 10.0, "Most that thin air can multiply the heat needed to light.";
    rich_air_max: "x", 2.0, 1.0, 10.0, "Most that rich air can multiply a fire's push.";
    burn_dry: "x", 0.75, 0.0, 1.0, "Extra share of the stand a fire takes on dry ground.";
    burn_least: "x", 0.25, 0.0, 1.0, "Share of the stand a fire takes on full soil, before wood.";
    wood_shelter: "x", 0.35, 0.0, 1.0, "Share wood keeps from fire on wet ground.";
    crown_fire: "x", 0.4, 0.0, 1.0, "Extra share of a stand a fire takes when its stems carry the fire up into the crown (tall, no wood).";
    crown_h: "m", 10.0, 0.1, 100.0, "Height at which a stand with no wood gives a fire half of crown_fire.";
    burn_share_min: "x", 0.15, 0.0, 1.0, "Least share of a stand a fire takes.";
    burn_share_max: "x", 0.9, 0.0, 1.0, "Most share of a stand a fire takes.";
    fire_floor_push: "x", 0.4, 0.0, 2.0, "A fire's push at zero intensity, as a share of fire_push.";
    fire_wind: "x", 0.3, 0.0, 2.0, "How much the wind stretches how hot a fire makes cells downwind.";
    fire_wind_push: "x", 1.2, 0.0, 5.0, "How much the wind strengthens the push downwind.";
    fire_diag: "x", 0.7, 0.0, 1.0, "Push to corner neighbours as a share of the push to side neighbours.";
    wind_ref: "m/day", 2000.0, 100.0, 100000.0, "Wind speed counted as 1 when wind bends a fire or carries seed.";
    rich_air_reach: "x", 1.5, 1.0, 10.0, "Most that rich air can multiply how hot a fire makes neighbours.";
    fire_dies: "kg/m2", 0.2, 0.0, 5.0, "A burning stand with less mass than this is gone.";
    burn_base: "kg/m2/day", 0.3, 0.0, 5.0, "Fuel a fire eats per day, at least.";
    burn_rate: "/day", 0.10, 0.0, 1.0, "Share of what is left to burn that a fire eats per day.";
    ash_keep: "x", 0.6, 0.0, 1.0, "Share of burnt nutrients that stay as ash; the rest goes up in smoke.";
    fire_heat: "C", 350.0, 100.0, 2000.0, "Temperature of a burning cell.";
    fire_push: "C/day", 60.0, 0.0, 500.0, "Heat a fire gives each neighbour per day, at low intensity.";
    fire_reach: "C", 130.0, 0.0, 1000.0, "Hottest a weak fire can make a neighbour.";
    fire_reach_hot: "C", 280.0, 0.0, 2000.0, "Extra a strong fire can make a neighbour.";
    fire_speed: "m/day", 1600.0, 0.0, 100000.0, "How fast a fire front moves into fuel hot and dry enough to light.";
    fire_full: "kg/m2/day", 0.7, 0.01, 10.0, "Burning rate counted as a full-strength fire.";
    fire_done: "kg/m2", 0.1, 0.0, 2.0, "A fire with less than this left to burn goes out.";
    scorch_heat: "C", 400.0, 100.0, 2000.0, "Bare ground heated above this shows as scorched.";
}
}

impl Settings {
    /// Apply "name=value" overrides. Returns an error naming the first one that fails.
    pub fn apply(&mut self, pairs: &[String]) -> Result<(), String> {
        for p in pairs {
            let (k, v) = p.split_once('=').ok_or_else(|| format!("expected name=value, got {}", p))?;
            let v: f32 = v.parse().map_err(|_| format!("not a number: {}", p))?;
            if !self.set(k, v) {
                return Err(format!("no setting called {}", k));
            }
        }
        Ok(())
    }
}

/// Print the table.
pub fn table_text() -> String {
    let mut s = String::new();
    let mut last = "";
    for (g, m) in TABLE {
        if *g != last {
            s.push_str(&format!("\n[{}]\n", g));
            last = g;
        }
        s.push_str(&format!("  {:<18} {:>12} {:<10} range {} .. {}  {}\n", m.name, fmt(m.default), m.unit, fmt(m.min), fmt(m.max), m.meaning));
    }
    s
}

fn fmt(v: f32) -> String {
    if v != 0.0 && (v.abs() < 0.001 || v.abs() >= 100000.0) { format!("{:e}", v) } else { format!("{}", v) }
}
