# Design

This is the standing design, agreed in conversation. Change it here when it changes.

## The idea

Model the real world's rules at each level, with real proportions, and let everything else be a
consequence. The simulation holds only quantities and individuals. Words like forest, desert,
family, tribe or war never appear in it: a separate observer layer watches the numbers and names
the patterns.

## Dials

Settings on the lowest layer. Everything above reacts with no special cases.

| Dial | Built | Effect so far |
|---|---|---|
| Sun strength | yes | Heat and light everywhere |
| Radiation | yes | More copying errors; most errors lower the new kind's inherited vigour |
| Oxygen | yes | Below about 0.16 nothing burns; more oxygen, fiercer fire |
| Sea level | yes | Where the sea stands |
| Seasons (tilt) | yes | Strength of summer and winter |
| Gravity | yes | Plants pay more to hold a stem up and lift water (in proportion); surface water runs faster (as the square root) |
| Life chemistry (carbon or silicon) | no | Planned as a profile on the life layer |

A dial only has effects as deep as the layers that exist.

## Layers

| Layer | What exists there | Status |
|---|---|---|
| Matter and energy | Height, water, heat, soil moisture, nutrients, water in the air, ground material by its properties | built |
| Life: plants | Kinds as bodies in real units (height, wood, leaf area and thickness, roots, store, seed size, climate genes), costs from physics | built |
| Life: animals | Bodies paying an energy bill set by size; senses; drives as quantities; heredity | next |
| Minds | Levels: reacts, learns, tries options in the head, copies and teaches, explains, tests | later |
| Bonds | What individuals feel, owe and teach each other | later |
| Made things | Objects whose use is computed from their properties, never looked up by name | later |

## Three engines that run through every layer

1. **The ledger.** Nothing appears or vanishes; the sun is the only income. Every change to water
   or nutrients is a flow between named stocks, written in the engine's books by flow and area;
   the engine checks every stock every year (`fickle budget`, `fickle verify`). Things enter or
   leave only through stocks outside the world: the ocean beyond the map, the air beyond its edge,
   rock, smoke and the player's hand.
2. **Copy with errors, keep what works.** Genes now; later skills and the designs of made things.
   This replaces any tech tree.
3. **Living things reshape what shapes them.** Plants already dry the soil they stand on and return
   nutrients when they die or burn.

## Rules of thumb

- Quantities, not types. A brush adds heat; it never paints "desert".
- Rules read properties, never names.
- Every trait has a cost, or everything maxes out.
- No hard caps and no single thresholds that gate behaviour. Pressures build instead.
- Whatever a thing knows or feels must be visible to the player (lenses, Look).
- The same world code and the same inputs replay to the same world. Fork and sharing depend on it.
- Scope: for each stage, pick the few real laws that carry the most weight and leave the rest out.

## Player tools

| Tool | Status |
|---|---|
| Brushes that change quantities | built |
| Lenses | built |
| Look closely at a cell | built |
| Fork a world and compare | built |
| Ask why (trace a cause back) | not built |
| Follow one creature | with animals |

## Stages and their bars

Bars are measured by `fickle check` across many unattended worlds.

**Stage 1, land and plants (current).** Rivers and lakes form with no painting. Both dry and wet
land exist. At least three named plant regions. Plants hold the land without dying out. New kinds
arise and hold ground. Fires start by themselves and go out. Burnt ground regrows short first,
tall later. The books balance. The same code replays. No fire without oxygen.

**Stage 2, animals.** Hunters and hunted last 100 years without collapse in most worlds.
Separated groups measurably diverge. You can follow one creature and see why it did each thing.

**Stage 3, minds.** One body, one problem, one object: a creature uses a found thing as it is,
then changes it, then joins two things, then makes a thing to make another, then keeps and carries
tools. Knowledge lives in individuals, is taught imperfectly, and can be lost. Unexplained events
open a question, and belief in an unseen hand is only one of several possible answers.
Planting is the far edge of this stage, reached through a slow partnership between a thinker and a
plant, not as an invention.

**Checks that apply to every stage.** Can they get anywhere at all (0% means broken, 100% at the
same time everywhere means dictated)? Do worlds end up the same? Do they converge only where the
real world did? Does removing one ingredient change anything?

## Fire

Fire has no rule of its own beyond heat on fuel. Three things keep it from burning everything:

- Wet ground means wet fuel, which needs far more heat to light. Thin growth cannot carry a fire,
  and nothing lights in the rain.
- A fire can only heat its neighbours as hot as it burns itself. A grass fire lights dry grass and
  nothing else; only a big fire in heavy fuel can light damp fuel.
- A fire takes the dry share of what stands there, not all of it. Dry grass burns nearly to the
  ground; a damp wood loses its understorey and stands.

## Drawing

The browser view is pixel art (see `docs/ART.md`). The pictures are authored by hand in
`web/art.js`; the page only places them. Each cell is drawn at 4, 8 or 16 art pixels, shown at a
whole-number scale for cell sizes 4, 8, 16, 32, 48 and 64 screen pixels. Ground, water depth, ice
and lying snow change from cell to cell through an ordered dither on the mix of the four nearest
cells, never by blending. Low plants also green the ground with turf by the same dither, and at the
farthest level woods are drawn as dithered canopy. Plants are drawn from their genes: the observer's shape picks
the picture, cover decides how many, and the kind's own colour picks the nearest leaf ramp (frost
ramp below freezing). Nothing is drawn that the simulation does not hold. The lenses are flat maps
in palette steps.

## Known gaps in stage 1

- The new engine (see `docs/ENGINE.md`, "Step 1 as built") keeps the old rules' numbers, converted
  to real units. Some of those numbers are far from real and are now visible as such in the
  settings table: wind about 1 km a day (real: about 400), air holding about 15 times the water
  real air holds, rivers moving 4 km a day. Cooling with height is real since step 3. Real wind and
  real air capacity together slow the engine about 30 times and dry out most land (step 3).
- The sea is a finite ocean (50 times the map's own sea) but on seed 21 the map sends about 100 km3
  a year more out over its downwind edge than comes in over the upwind edge; the ocean pays for it.
  At that rate it would last some 50,000 years.
- Ice creeps downhill (1/25 of the liquid rate, only the part deeper than 0.4 m) and evaporates
  slowly. The burnt-patch regrowth bar is still 0/4.
- Radiation no longer cuts growth. It raises copying errors, and 70% of errors lower the new kind's
  vigour. Selection removes the damaged kinds, so at radiation 2.0 plant mass does not fall (seed
  21: 1031 Mt against 948 at no radiation); only the number of kinds rises (1963 against 68).
- Nutrients do not yet level off (step 4, seed 21, years 151-200 against 251-300): soil +8.6%,
  dissolved +20%, groundwater +24%, even with weathering that slows on rich soil and lake beds
  that keep what settles under deep water (a sink, about 200 kt a year net).
- Rivers on the map follow the land's drainage better (step 4) but the check on a single day is
  spoiled by sheet flow on rainy hillsides: 60-79% of river cells lie on or next to a river hint
  (seeds 21, 14, 9, 3), against 75% wanted. Thin water moves as a sheet across the whole cell.
- Some continents still reach the outer 5% of the frame, where the last open-sea push makes a few
  short straight coasts (terrain preview: 0.90% of coast in straight runs, want under 0.7%).
- Burnt area depends on map size (+92% at 512 by 320 against 256 by 160, 6 seeds, 40 years).
- The sea is held level by an explicit flow from the ocean, but which cells are sea is still a rule:
  the map border and any ground 12 m or more below sea level. A pit dug below sea level far inland
  fills by itself.
- No erosion while a world runs: valleys are cut by the land generator before the world starts,
  and its lake hints start lakes full.
- Plant regions are reported as a share of land, which overstates plants that live in water.
- Native and browser builds are each repeatable, but have not been checked against each other.
- The regrowth check counts a seedling of a tall kind as tall the moment it sprouts. It should
  measure plant mass.
- Worlds are too alike: the same few kinds lead in most of them.
- Plants as bodies (branch `plants`, see LIFE.md "Plants as built"), measured at 128 by 80 with
  the run cut short: seed 9 warm wet lowland 90th-percentile height 0.8 m at year 0, 8.9 m at 100,
  21.4 m at 300, 18.1 m at 375 (land 25.6 m at 300, 27.9 m at 350 and 375); wood share of land
  plants 0.09 to 0.97 by year 350. Not yet measured on the final code: gravity at 19.6 and 4.9,
  frequent fire, seeds 3, 14 and 21, years past 375, `fickle check`.
- Land with under 0.25 m of rain a year is not dry for plants in this engine: its soil was half
  to two thirds full (seeds 9 and 21, year 300), the water table 6 to 9 m down, so plants there
  grow as tall as on wet land (p90 over 20 m against the wanted under 3 m).
- Deep roots do not evolve where the water table is 5 to 20 m down (roots 0.6 m there against
  0.5 m on wet land, seed 21, year 300): roots gain nothing until they are within 2 m
  (`root_fade`) of the table, and they cost in proportion to depth, so there is no path up.
  The soil is one bucket that any root drinks from in full.
- Selection within a stand judges a new kind by what it would have left over in four readings of
  the year; seed size and spread are judged only by seed cast elsewhere, which is far rarer.
- Fires are rarer: 15 cells burnt in 100 years on seed 9 at 128 by 80 against 349 on main;
  plants now cover 97% of land (66% on main), mountains included.
- The regrowth check and the observer's "tall" read 5 m or more; at year 60 few stands are that
  tall, so the regrowth bar measures little.
