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
| Radiation | yes | More copying errors, slower growth |
| Oxygen | yes | Below about 0.16 nothing burns; more oxygen, fiercer fire |
| Sea level | yes | Where the sea stands |
| Seasons (tilt) | yes | Strength of summer and winter |
| Gravity, life chemistry (carbon or silicon) | no | Planned as profiles on the life layer |

A dial only has effects as deep as the layers that exist.

## Layers

| Layer | What exists there | Status |
|---|---|---|
| Matter and energy | Height, water, heat, soil moisture, nutrients, water in the air, ground material by its properties | built |
| Life: plants | Kinds as eight numbers, each with a benefit and a cost | built |
| Life: animals | Bodies paying an energy bill set by size; senses; drives as quantities; heredity | next |
| Minds | Levels: reacts, learns, tries options in the head, copies and teaches, explains, tests | later |
| Bonds | What individuals feel, owe and teach each other | later |
| Made things | Objects whose use is computed from their properties, never looked up by name | later |

## Three engines that run through every layer

1. **The ledger.** Nothing appears or vanishes; the sun is the only income. The sea is the one
   place water enters or leaves, and the books are checked every run.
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
farthest level woods are drawn as dithered canopy. Plants are drawn from the same eight numbers: the observer's shape picks
the picture, cover decides how many, and the kind's own colour picks the nearest leaf ramp (frost
ramp below freezing). Nothing is drawn that the simulation does not hold. The lenses are flat maps
in palette steps.

## Known gaps in stage 1

- The sea never runs low. Whatever the sun lifts off it is put back at once, so a hotter world
  gets more rain without limit (sun 1.6: sea evaporation 1.8 times, rain 1.65 times, more lakes even
  though the soil is drier). Believable in direction, unbounded in size.
- Ice now creeps downhill (1/25 of the liquid rate, only the part deeper than 0.02) and evaporates
  (1/6 of the open-water rate with the temperature term floored at 1 degree, times insolation).
  Seed 21 land ice volume at winter now levels off at about 85 instead of climbing past 600 in 120
  years. Open: summer ice on seed 7 rose from 2351 to 2751 cells, and the burnt-patch regrowth bar
  dropped from 3/4 to 0/4.
- Radiation harms plants through a flat cut in growth (40% of normal at radiation 2.0), which is
  what collapses plant cover; the extra copying errors only raise the number of kinds. A hotter sun
  offsets the cut, which is why hot plus radioactive keeps more plants than radioactive alone.
  The flat cut is a stand-in: damage should come from the errors themselves.
- The sea is held level by rule: any ground clearly below sea level is treated as sea, so a pit dug
  below sea level far inland fills by itself.
- Nutrients carried off by running water leave the world instead of settling downstream.
- No erosion: water does not cut valleys. World creation fills closed hollows instead.
- Plant regions are reported as a share of land, which overstates plants that live in water.
- Native and browser builds are each repeatable, but have not been checked against each other.
- The regrowth check counts a seedling of a tall kind as tall the moment it sprouts. It should
  measure plant mass.
- Worlds are too alike: the same few kinds lead in most of them.
