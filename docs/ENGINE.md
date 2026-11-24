# The engine under the rules

Said by the owner on 23 Nov 2026: the rules need an engine and mathematics that hold up at scale,
because on a poor base good behaviour can neither be seen emerging nor tuned. This file is the
plan for that base. It replaces rules written one by one with hand-picked constants.

## The scale it must carry

The vision (owner, 23 Nov 2026): physics, chemistry, materials, traits nobody wrote down, minds,
made things, across billions of years. Not all at once, but nothing built now may block it.

**Arithmetic first.** Today: 41,000 cells at about 800 days a second. A billion years is
365 billion days: fourteen years of running. No engine wins that by being faster. It is won by
not simulating a day when nothing depends on the day.

**Three clocks, one world.**

| Clock | One step | What is simulated | What is averaged |
|---|---|---|---|
| Live | a day or less | every animal, every fire, weather | nothing |
| Ages | a year to a century | populations and their spread of traits per region, forests, soils, climate, peoples and what they know | days and seasons, single lives |
| Deep time | a thousand years or more | continents, mountains wearing down, sea and air chemistry, lineages rising and dying | everything faster |

The slower clocks are not separate games. They step the same stocks with the yearly totals the
live clock measures (decision 2 records exactly those). The player drops from deep time into
live anywhere, any time; individuals are then drawn from the population that the place holds.
Honest cost: one animal's life story exists only while the live clock runs there.

**Sizes to design for.**

| | Today | Target |
|---|---|---|
| Map | 256 by 160 (41,000 cells) | 1024 by 640 (655,000), worked in pieces on all cores |
| Substances per cell | water, one "nutrient" | about 16 |
| Animals alive on the live clock | none | 100,000 |
| Live speed | 800 days a second | a year a second on a PC |
| Deep time | not possible | a billion years overnight on a PC |

The browser gets the same world at a smaller map or slower pace. The long runs want a PC.

**Chemistry, without atoms.** About sixteen substances held per cell in ground, water and air
(water, carbon, oxygen, nitrogen, phosphorus, sulfur, iron, silicon, salt and so on, some bound
into minerals or living matter). A reaction is a row in a table: these amounts in, those out,
this much heat given off or needed, faster when warm. Burning, rusting, rotting, rock turning to
soil, and a leaf building sugar from air and light are all rows. Then:
- Oxygen stops being a dial. Life makes it, fire and rust use it, and an oxygen-rich air is
  something a world earns over deep time, or never does.
- A different chemistry for life (silicon in place of carbon) is a different table, not a new game.
- A material is whatever its makeup gives it: hardness, melting point, whether it burns, whether it
  holds water. Rules read those, never a name.

**Traits nobody wrote down.** A fixed list of genes can only ever give mixtures of that list. Two
changes make room for real surprises:
- A living thing's genes say which reactions it can run and how well. Something that eats
  sulfur, breathes iron or digests wood is then possible without anyone adding it.
- A body is a short list of parts, each with size and material, grown from genes; the list can
  lengthen, shorten and repeat. What a body can do is worked out from its parts.
The observer still does all the naming.

**What this will not be.** Not atoms and molecules, not exact physics, not a forecast of the real
Earth. It is a world whose rules are few, real in kind, and the same at every scale.

## What is wrong with the base today

Found by measurement, not guessed:

- Constants have no units. Nothing says what a step, a cell or a depth of 0.02 stands for, so
  changing the map size or the step length silently changes the world.
- Some stocks have an income and no limit: the sea refills at once, snow only piled up, soil on
  land grows richer for centuries.
- Some effects are flat cuts written by hand (radiation takes 60% off growth) and do not come from
  the thing they claim to model.
- To learn where nutrients go, a worker had to add prints by hand. The engine itself should answer.
- Rows are visited in a fixed order with one shared stream of random numbers, so the work cannot be
  split across processor cores, and a larger map is slower in direct proportion.

## Six decisions

1. **Real units everywhere.** A cell has a width in metres, a step has a length in days, water is
   a depth in metres, heat is in degrees, living mass is kilograms per square metre. Every rule is
   written as a rate per day and per square metre. Test: the same world at twice the resolution, or
   at half the step, gives the same yearly totals within a few percent.

2. **Every rule is a flow between named stocks, with fixed proportions and heat.** A reaction
   table is this same thing. Stocks today: water (sea, standing, ice, soil, air),
   heat, nutrients (rock, soil, living, dead), living mass, dead mass. A rule declares "from, to,
   how much"; the engine moves it. Nothing can be created or lost except through declared sources
   and sinks (the sun, the map edge), so the books balance by construction, and the engine records
   every flow per area and per year. The budget tables come for free, for any stock, at any time.

3. **A small set of formula shapes, and no others.** Uptake that saturates as supply grows; a
   tolerance curve for too little and too much; rates that rise with warmth and fall again;
   growth that slows as a limit nears; body costs that scale with size (energy use grows slower
   than weight, which is what makes large and small animals live differently). Every income
   meets a limit and every stock has a way out. No flat cuts and no hard caps.

4. **Boundaries are things, not rules.** The sea is a body of water with a finite amount of heat
   and water in it. The air above the map edge has a stated wetness. The sun is the only income of
   energy. Then "what if the sun were hotter" has an answer that follows, not one I chose.

5. **Built to grow.**
   - Random numbers come from the place and the day (cell, day, purpose), not from one shared
     stream, so the order of work no longer matters and the map can be worked in pieces on many
     cores, with the same result in the browser and on a PC.
   - Fast things step often and slow things rarely: water and air daily, plants weekly, soil
     yearly, each rule written as a rate so its step can change.
   - Animals live in a grid of buckets so each one only looks at its neighbourhood.
   - Target: a map sixteen times today's area at today's speed.

6. **One table of settings, tuned by machine.** Every number in the rules sits in one table with a
   name, a unit, a believable range and a sentence on what it does. A harness runs many worlds
   across those ranges and reports which setting moves which outcome, and searches for the
   settings that meet written targets (rain reaches inland, forests take decades, fires return
   every so many years, soil levels off). Tuning stops being guesswork.

## Step 1 as built (branch `engine`, Nov 2026)

- Units: a cell is `cell_m` metres (reference 4000), a step `dt_days` days. Height and water in
  metres (terrain 0 to 3000 m, sea level 1200 m, until step 3), water in the air as metres in the column, soil
  water as a share of a stated depth, heat in degrees, plant mass and nutrients in kg per square
  metre. Terrain is sampled in metres, so 128, 256 and 512 cells across give the same continents.
- Settings: `core/src/settings.rs`, printed by `fickle settings`, overridden by `--set name=value`.
- Stocks and flows: `core/src/engine.rs`. Every move of water or nutrients goes through one
  function that moves and records it by flow and by area (8 by 5). `fickle budget` prints the books.
- Random numbers in the step come from (seed, purpose, cell, step); the wind's from the day.
- Phases read the previous state and run over bands of rows on threads. One thread and four give
  the same world bit for bit.
- Periods: water and its exchange with the ground every step (surface flow in sub-steps so no
  more than half a cell's water leaves per sub-step), heat and air every step (every second step
  made wet cells flip daily), soil, plants and groundwater flow every 4, census yearly.
- `fickle verify` runs the five checks below (all but the browser comparison), plus f (pour
  test), g (dry season) and h (the old core's faults found by the lab).

## Step 2 as built: water in the ground

- Three layers per land cell: standing water, soil water (root zone, metres held per material) and
  groundwater (metres of water in a layer 30 m thick, 5 m on rock, filling a share of it per
  material; the table is the bottom of that layer plus groundwater over that share).
- Soaking in at the material's conductivity (sand 2, soil 0.3, clay 0.0025, rock 0.0004 m a day,
  the last two tuned down from the planned 0.02 and 0.002 to meet the pour test), times 1 + 2 x
  plant cover, almost nil when frozen, limited by the soil's room plus what can drain on through.
- Soil water above half full drains down at the same conductivity and takes a share of the soil's
  nutrients (half by 10 m of drained water). Groundwater moves by Darcy's rule toward lower tables,
  seeps into the cell's own small streams (spaced 1 km, 8 m below the ground) and comes out as
  springs above the ground, with its nutrients. Sea cells hold the table at sea level.
- Deep roots (the water gene) lift groundwater within 5 m of the surface, at an upkeep cost.
- Flow uses 8 neighbours with weights 2/3 and 1/6; rules fade in over a range instead of
  switching at a line. Fire fronts move at a speed in metres a day.
- The lab (`lab/`) runs on the engine through `lab/src/sim.rs`.

## Step 3 as built: the new land, speed, nutrients

- The land comes from the land generator (`terrain::Terrain::build`, a 1 km grid over 1024 by
  640 km). A map of any size covers that whole extent: each cell takes the mean height and the
  commonest material of the grid cells under it. Heights are metres relative to the generator's
  sea level (the sea floor goes down to about -3800 m); the sea dial is an offset on top of that
  (default 0, -600 to 600 m). Height and water are on one scale, real metres, in the engine and in
  the lab. The ten land controls are settings rows (group "land (birth)", `--set` works on them).
- Lakes start with the mean depth of the generator's lake hints under each cell, so every map
  size starts with the same lake volume; the water then finds its level. The old basin-settling
  step is gone. The generator's river hints are used only as a check (verify part i).
- Speed: surface and ground outflows are eight planes of the map with each cell's totals beside
  them; neighbours by fixed offsets inside the map; open sea (a cell and its neighbours held
  fully by the ocean) is skipped by the flow phases; levelling margin 0.9 (was 0.8).
- Nutrients: dissolved nutrients settle at `settle_out` times (1 - speed / `settle_speed`), so
  running water keeps its load; evaporating water leaves its load in the soil ("left behind where
  water dries"); dissolved nutrients soaking in go to the groundwater's load, which comes back up
  with seepage and springs. Soil nutrients still climb (about 17% a century on seed 21).
- Cooling with height is the real rate, 0.0065 C/m. Wind and the air's capacity for water are
  still far from real: at real values the engine is about 30 times slower and most land is dry.
- `fickle run --seasons` saves mid-summer and mid-winter pictures; `core/examples` holds the
  step 3 measurements (calib, diag, fires, lakes, nancheck).

## Step 4 as built: drainage, nutrient sinks, outlines

- The map keeps the land's drainage (`gen::drain_heights`). Mean heights stay the base and are
  only lowered. Each map cell's main stem (the 1 km cell draining most inside it) leaves it into
  a receiving cell; taken from the smallest stem to the largest, the receiver is lowered to
  `drain_slope` x cell width below the cell (default 1e-4: 0.4 m at 4 km), except into or out of
  a lake cell (lake hints cover at least `lake_keep`, 0.2, of it). Then a flood from the sea and
  the border carves any pit left to an outlet in the same steps; lake cells are filled, never
  carved. `drain_fit` (0 to 1) blends back to plain means for comparison. Verify part j measures
  it. Pits fall from 0.3-2.3% of land to 0-0.3%; mean land height falls 0.04-1.9%.
- Weathering halves at `weather_half` 0.3 kg/m2 (the median land soil of seed 21 in years
  150-200; it was 1.0), and the base rates are 1.54 times step 3's, so the typical soil and a
  young world (mean factor 0.750 against 0.751) weather as before and richer soil much less.
- What settles under water deeper than `bed_depth` (2 m, fading in over 1.5-2.5 m) goes to a new
  stock, the lake bed (a sink, like the sea floor; the books check it, stillness does not). Where
  the water over it is shallower, it returns to the soil at `bed_return` (10% a year).
- Continents sit inside a seed's own outline instead of the frame (`terrain::outline`): an
  ellipse (radii 50-55% of width and height, centre up to 6% and 5% off, turned up to about 19
  degrees) seen through a 520 km warp of 70 km and a 220 km warp of 45 km, its radius swelling by
  up to a fifth with a 300 km noise; sea_share also scales it. Open sea is forced only in the
  outer 2% of the frame (plus a shallow push over the outer 10%), measured at a warped position.
  Land over the bounding box of land, 24 seeds: median 0.445 (was 0.564), largest 0.686; border
  cells that are sea 99.0%.
- Rivers are still judged on a snapshot: the simulation's river cells that lie off the hints are
  mostly hillside sheet flow under that day's rain (stems under 150 km2, rain 7-80 times the land
  median), which drainage cannot change. The speed of thin water is the cell's outflow spread
  over the whole cell width (a sheet, `World::water_speed`), not a channel.
- Speed on this machine (4 threads, load about 1.6): 440 days a second at 256 by 160 and 98 at
  512 by 320; the step 3 code measured 408 and 95 in the same conditions, so the bars of 500
  and 100 are missed by the machine, not by step 4.

## Speed, as measured (branch `fast`, 24 Nov 2026)

How to measure: `web/bench.html` (driven headless by `node web/bench-run.cjs`, CPU throttle 1x
and 4x) makes a world and steps it in the browser; `./build-web.sh prof` adds a second build that
times every phase and every piece of the land build with the page's clock. `fickle fp` prints a
fingerprint of every field after making a world and after 720 days (seeds 3 and 21, 128 and 256
wide) with timings; every change below kept those fingerprints, the land fingerprints and the
browser's `fk_hash` identical. All numbers were taken on a shared 4-core machine under load 7 to
20, so compare only numbers taken back to back; the step numbers are the smallest of 12
interleaved rounds (wasm, CPU time, seed 21).

| wasm, one thread | before | after |
|---|---|---|
| ms per day, 96 by 60 | 0.95 | 0.83 |
| ms per day, 128 by 80 | 1.60 | 1.38 |
| ms per day, 256 by 160 | 7.36 | 6.27 |
| land build, s (any map size) | 7.1 | 5.7 |
| wasm memory, MB (peak = size; it never shrinks) | 68 | 50 |

- Where a day goes at 256 by 160 (wasm, after): the surface water's two sub-steps (run out,
  run in) about 40%, the ground phase about 20%, evaporation, heat and rain about 25%, the slow
  phases (groundwater, seep, life, every 4 days) about 15%. The two water sub-steps come from
  `river_speed` over a 4 km cell; at 128 and 96 there is one.
- Gains, all bit-identical: which cells the ocean holds is worked out only when the ground or
  the sea changes (it was every day); settings are copied once per phase instead of re-read after
  every write; the books skip a bounds check and the area comparison inside an area; capacity is
  shared by evaporation and rain; inside the map the eight neighbours are read directly; the
  groundwater table is worked out once per cell; heat keeps its tallies in registers.
- Build flags (one codegen unit, panic abort, wasm SIMD) changed nothing measurable in the step
  or the land and are not used. Bulk memory is already on by default.
- The land build (1024 by 640 km at 1 km, in wasm): skeleton noise 1.9-2.3 s, flood and drainage
  2.3 s (was 3.5: a bucket queue that pops in exactly the binary heap's order), cut 0.7-1.0 s,
  creep 0.4 s (was 0.7: row by row, each cell independent), the rest under 0.1 s. Every one of
  the 60 erosion rounds floods the whole grid again.
- A 2 km land grid (`fickle land2km`, not used): builds in 1.3-1.4 s instead of 5.5-6.5 s
  natively (4.3x). Land and sea differ on 0.2-0.4% of map cells at 96, 128 and 256 across; mean
  height differs by 8-15 m (seeds 3, 21) and 64-75 m (seed 7, rugged); material differs on 2-6%
  of land cells (16% on seed 7).
- Periods (`fickle periods`, 30 years at 256 by 160, one thread): heat and air every 2 days saves
  about 10% but fires nearly stop (burnt cells -99%); water every 2 days saves almost nothing (its
  sub-steps double) and moves evaporation from fresh water +22%, soaking in -11%; life every 7 or
  8 days saves about 5-6%, springs +22 to +29%, plant uptake +2%. With `period_life` 8,
  `fickle verify` gives 76 PASS and 13 MISMATCH against 74 and 15 at 4 (the day-to-day flipping
  of wet cells, h1, falls from 1.46% to 0.14% of them; the dry-season river check moves from 30%
  to 31%), so by the rule set for this work the default is now 8, in its own commit. Fires drop:
  burnt area at 256 by 160 in years 21-30 of the verify run falls from 0.15% to 0.02% of land a
  year (fires are rare and this number is noisy). Revert that commit to go back to 4.
- At 4x throttle in headless Chromium (a stand-in for a mid phone; load 17), 96 by 60: 4.8 ms a
  day at best (about 200 days a second, no drawing); making a world 42 s (was 53), of which the
  land 32 s and the warm-up 9 s. Without load, four times the 1x numbers above gives about 3.3 ms
  a day and about 27 s to make a world. The land is what a phone waits for.
- Headroom at 4x, 20 days a second, simulation alone in the 16 ms frame (48 ms per day): about
  44 ms a day left at 96 by 60 and 42 at 128 by 80; at about 0.6 and 1.1 ms a day per extra
  field costing what the nutrient field costs today (an estimate from the phase split), that is
  room for about 70 and 38 such fields, or about 44,000 animals at an assumed 1 microsecond each.
  Drawing on the same thread (about 10 ms a frame at 1x) leaves nothing at 4x: the step belongs
  in a Web Worker that sends the page the few fields it draws (13 numbers per cell from
  `fk_cells` and 3 from `fk_field`, about 370 KB for a whole 96 by 60 map, every 200 ms).

## How it is checked

- Books balance for every stock, every year.
- Same result at double resolution and at half step, within tolerance.
- Same result on one core and many, and in the browser and natively.
- Each dial moves each outcome in the written direction, alone and in pairs.
- A world left alone for 500 years stops drifting: no stock climbs or falls without end.

## Order of work

1. Units, the stock-and-flow core, place-based random numbers; move water, heat and air onto it.
2. Move plants and fire onto it; settings table; budget report from the engine.
3. The tuning harness and the five checks above.
4. Only then animals, written on this base from their first line.
5. The Ages clock, proven by running the same century on both clocks and comparing totals.
6. Substances and the reaction table; oxygen becomes a stock.
7. Deep time: land that rises and wears down.

The pictures do not wait for this: the art and the view read the same quantities either way.
