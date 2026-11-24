# Life: how far each part goes

Asked by the owner on 24 Nov 2026: get serious about the logic and features of what we are building
now, and say to what level each aspect goes. Not just traits drifting: new kinds of creature, the
way whales came from land animals, and the same for plants. This file is that specification. It
sits on the engine in `docs/ENGINE.md`.

## The test this design has to pass

**A whale.** Nobody may write "can swim" on an animal. A four-legged shore animal that feeds in the
shallows must be able to become, step by small step, something that never leaves the sea, with
every step along the way a creature that makes a living. If the rules allow that, they also allow
bats, moles, snakes, giraffes, and things Earth never had.

For that to happen four things must be true, and each one is a section below:

1. What a body can do is worked out from its parts and where it is, never declared.
2. A change in the genes changes the body in a joined-up way, and can add or remove parts.
3. There is a ladder of in-between places to live, each with food in it.
4. Groups that stop breeding with each other become different kinds by themselves.

## 1. Bodies: what an animal is made of

A body is a short list of parts. Each part is numbers, no names.

| Part | Its numbers | What is worked out from it |
|---|---|---|
| Trunk | length, girth, how many repeats | weight, surface, drag in water, room for gut and young |
| Limb (0 to many pairs) | length, thickness, blade area, grip | walking speed, digging, climbing, paddling, gliding, flight |
| Tail | length, thickness, blade area | balance, swimming thrust, fat store |
| Covering | thickness of fur, fat, plate; colour and marking | heat kept in, protection, weight, being seen |
| Mouth | gape, edge (grind to cut), reach of neck | what can be bitten, cropped, cracked or strained |
| Gut | length, which foods it can break down and how well | energy got from leaf, wood, seed, flesh, rot |
| Breathing | surface for air, surface for water | how long it can work in air, in water, held breath |
| Senses | eye, ear, nose, touch: size of each | how far and what it notices, by day, night, under water |
| Young | number, size at birth, care given | how many survive, how fast numbers grow |
| Brain | size | how much it can learn (see Minds in DESIGN.md) |

The same part does different jobs by its proportions. A limb with a broad blade is a paddle; long
and light with a wide blade it is a wing; short and thick it digs. There is one rule for a limb
pushing against ground, one for pushing against water and one for air, and the animal gets
whatever those give for the limb it has.

**The costs are physics, so they cannot be dodged.**
- Weight goes up faster than surface. A big body holds heat and loses it slowly; a small one must
  eat constantly. Water steals heat many times faster than air, so cold seas reward size and fat.
- Legs carry weight in air; water carries it for free. So the sea allows giants and land limits them.
- Energy used at rest grows more slowly than weight. Big animals live slow and long, small ones fast.
- Every part costs food to grow and to keep. A part that is not earning its keep is selected away.
  That is how the whale loses its hind legs: not by a rule, by the bill.

**Level for this stage:** all ten parts, three media (ground, water, air), limbs up to four pairs,
no internal anatomy beyond gut and breathing surface. Not modelled: bones and muscles as separate
things, blood, individual organs, exact gaits.

## 2. Heredity: how a body is written and how it changes

- Two parents; a child takes each gene from one or the other, with small copying errors.
- Genes do not set parts one by one. They set growth: "how long limbs grow", "how much blade",
  "how many trunk repeats". One change therefore moves all four legs together, and front and hind
  pairs can drift apart only through their own separate gene, which starts as a copy.
- Four kinds of copying error, from common to rare:
  1. **Nudge:** a number moves a little. Most change is this.
  2. **Timing:** growth of a part starts or stops earlier or later (adults that keep the look of
     young, long necks, small eyes).
  3. **Copy:** a part or a gene is doubled (an extra pair of limbs, an extra trunk repeat, a second
     gut ability). The copy is then free to change. This is where new things come from.
  4. **Loss:** a part stops growing. Cheap, common once a part is unused.
- Most errors do harm, a few help (already decided in ENGINE.md). Harm is what the body then
  cannot do, plus a general weakening; nobody labels a gene good or bad.

**Level for this stage:** about 60 growth genes per animal, the four kinds of error, two sexes or
self-copying as a gene. Not modelled: real DNA, dominant and hidden genes (first version uses the
average of two copies), chromosomes.

## 3. The ladder of places to live

A whale needs somewhere to be half a whale. So the world must hold, as quantities:

- **Edges:** shallows, tidal flats, marsh, riverbank, with their own plants and small animals as
  food. Depth of water in a cell and how it changes with the day and season already give most of
  this; tides are a slow rise and fall of sea level by the day.
- **Layers:** in water, the surface, the middle and the bottom; on land, underground, ground,
  the canopy, the air above. An animal is in one layer at a time and the food differs by layer.
- **Food everywhere:** drifting green life in sunlit water, fed by nutrients washed from land;
  small grazers on it; water plants; fallen leaves and carcasses for rot-eaters.
- **Barriers and bridges:** sea between islands, mountains, deserts, ice. They come and go with
  climate and, in deep time, with the land itself.

**Level for this stage:** three water layers and four land layers per cell, tides, drifting green
life as one stock per water cell. Not modelled: currents in three dimensions, single plankton.

## 4. New kinds, not just drift

A species is never stored. The observer finds it.

- Whether two animals can have young together is worked out from how different their genes and
  bodies are, and whether they will is worked out from where they are, when they breed and
  what they find attractive (a gene too).
- When a group is cut off (an island, a valley, a different depth, a different season) its genes
  wander away from the rest. Past a certain distance pairs fail more and more, then always.
- The observer watches who breeds with whom and what they look like, and names clusters. It keeps
  the family tree, so you can pick any animal and ask **"where did this come from?"** and be shown
  its line back through every split, with pictures and the place and time of each.
- The same happens without a wall: two ways of feeding in one lake (bottom and surface) pull one
  kind into two, if mates are chosen by likeness.

What should then appear, unasked, and what the checks look for:

| Pattern | What it needs |
|---|---|
| Land to sea (whale, seal, turtle) and sea to land | sections 1 and 3 |
| Many kinds from one arrival on empty islands | isolation, unused food |
| Unrelated animals ending up alike (fish shape, mole shape) | the physics of section 1 |
| Giants on predator-free islands, dwarfs on poor ones | costs by size |
| Losing what is unused (eyes in caves, legs in the sea, flight on islands) | every part costs |
| Hunter and hunted growing faster, tougher, cleverer in step | section 5 |
| Mass dying, then a burst of new kinds | catastrophes, empty niches |

**Level for this stage:** clusters named by the observer, full family tree kept for every living
line and thinned for dead ones. Not modelled: hybrids with special traits, genes jumping between
kinds.

## 5. Plants, to the same depth

A plant is parts too: root (depth, spread), stem (height, wood), leaf (area, thickness, how long
kept), store (water or food), seed (size, number, coat), and how seed and pollen travel.

- **Shape from competition and cost:** height wins light and costs wood; deep roots reach water
  and cost growth; thick leaves survive drought and frost and earn slowly. Trees, grass, succulents,
  vines (tall without wood, by leaning on another plant), and floating plants all fall out of the
  same numbers. A land plant going back into water is the plant's whale.
- **Travel:** seed carried by wind (light, many), by water (floats), by fur (hooks), or through a
  gut (fruit: the plant pays an animal in food). Pollen by wind or by a visiting animal (flowers
  and nectar: paid again).
- **Defence:** tough, thorny, poisonous, or simply growing back faster than it is eaten. Each costs.
- **New kinds:** exactly as in section 4; plants also allow self-seeding and doubling of the whole
  gene set, which makes a new kind in one step.

**Level for this stage:** the six parts, four ways of travel, three defences, about 30 growth
genes. Plants stay as cover per cell (not one object per plant) except tall ones near the camera.

### Plants as built (branch `plants`, Nov 2026)

One kind holds a cell at a time, as before; what a kind is has changed. A kind is a body in real
units, written by twelve genes (`core/src/plants.rs`):

| Gene | Unit | Range | Changed by a copying error |
|---|---|---|---|
| stem height | m | above 0, no upper end | times or divided by 1 + x, x about `size_step` (0.2) |
| wood share of the stem | 0..1 | 0..1 | plus or minus about `gene_step` (0.07) |
| leaf area per ground area | m2/m2 | above 0, open | ratio step |
| leaf thickness | mm | above 0, open | ratio step |
| root depth | m | above 0, open | ratio step |
| store | kg/m2 | above 0, open | ratio step |
| seed size | kg | above 0, open | ratio step |
| best temperature, tolerance width, wanted wetness, defence, lives in water | 0..1 | 0..1 | as before |

Sizes stop where their cost stops them; nothing caps them. Founders are all under 1 m (0.08 to
0.8 m) with roots 0.1 to 0.8 m. `found_rich` = 1 starts with the old mix instead (25 m and 20 m
woods), for quick tests.

**A full stand.** Mass = low growth (`mass_min`) + stems (`stem_kg` x height) + roots (`root_kg` x
depth) + leaves (area x thickness x `leaf_kg`) + store. A stand grows toward that mass as before.

**What it makes, kg/m2/day** (`economy`): `grow` x sunlight x temperature fit x the scarcer of
wetness fit and nutrients x water (wetness over wetness + `thirsty`, where thick leaves need less
water) x light caught (leaf area over leaf area + `lai_half`) x thick-leaf slowness
(1 / (1 + thickness / `leaf_slow`)) x (1 - `wood_cost` x wood) x (1 - `defence_cost` x defence) x
the light it wins against the neighbours, (2h + f) / (h + H + f) with H the neighbours' mean
canopy (height times cover) and f `shade_floor`: 1 among equals, up to 2 with no neighbours,
toward 0 under much taller ones, over 1 + (water over the plant's top) / `water_light`. Roots reaching below the water table make the soil seem fuller
by `table_wet` of the gap. A tenth (`seed_spend`) goes to seed.

**What it pays, kg/m2/day for a full stand** (`Species::new`, `stand_cost`): upkeep of each tissue
by its mass (low growth, leaves, stems, wood, roots, store); a fixed upkeep per square metre of
leaf; holding the stem up, `support` x g / 9.8 x h² x (1 - `wood_props` x wood); lifting water,
`lift` x g / 9.8 x h x leaf area x (1 + `lift_dry`) / (wetness + `lift_dry`); wind breakage,
`wind_cost` x windiness x h, windiness rising with the wind and with height above the sea. The
part of a stem under standing water is carried by the water. Harsh heat or cold and thirst
take mass as before, less for thick leaves and a store (`leaf_hardy`, `store_half`).

**Fire.** A grown stand needs `bark` x wood more heat to light; a fire takes an extra
`crown_fire` x (1 - wood) x h / (h + `crown_h`) of a tall stand with no wood.

**Seed.** Seeds made per square metre per day = what goes to seed over seed size. A ripe stand
casts with chance `seed_chance` x n / (n + `seed_half_n`); small seeds go further
(`seed_small`); large seeds start bigger, do without part of the fit needed on poor ground
(`seed_big`, `seed_poor`) and take ground under a canopy better: seed / (seed + `seed_shade` x
canopy). A seedling grows over a stand with chance `overtop_chance` x (h1 - h2) / (h1 + h2) x
that, or takes a weak stand as before.

**Selection within a stand.** Every cast also drops a crop at home. A crop of N seeds holds a new
kind with chance N mu / (1 + N mu), all but certain on a cell of kilometres. The new kind takes
the stand over with chance d / (1 + d), d = `select` x (a - b) / (|a| + |b|), where a and b are
what full stands of the new kind and the parent would have left over there, averaged over four
readings of the year: now, the coldest and warmest time of year, and the soil as dry as it has
lately been (`World::dry`). This is where heights, wood, roots and leaves are worked out; the
seed cast elsewhere still spreads them and still finds dispersal and shade traits. A helpful
copying error now only mends earlier damage: vigour stays at or below 1.

**Gravity** is read in two places only: `stand_cost` (holding up and lifting, in proportion) and
`flows::river_speed` (the speed limit of surface water, as its square root).

**Seeing it.** `fickle observe` adds to series.csv and areas.csv, per area and sample: mean and 90th
percentile height (weighted by plant mass), mean roots, leaf thickness, seed size, wood, and
kinds present, and writes tallest.csv (tallest kind alive each summer with its genes).
`fickle plants-check` runs the written expectations; `fickle plants-probe` prints one world by
region. The browser's `fk_field` 8, 9, 10 give the standing kind's height (m), canopy (m) and
root depth (m); `fk_probe` adds heightM, rootM, leafMm, leafArea, store, seedKg, wood.

## 6. Living together

Nothing here is a special rule; each is two bodies meeting.

- **Eating:** what a mouth and gut can take from what a plant or animal body offers. Grazing shapes
  plants; plants shape teeth and guts.
- **Hunting:** speed, senses, cover, numbers, weapons against the same on the other side.
- **Paying partners:** fruit for carrying seed, nectar for carrying pollen, cleaning, shelter.
- **Riders:** small things living on or in a host, taking a share (parasites and sickness). One
  stock per host kind in this stage, not single germs.
- **Engineers:** animals that change the place for everyone: grazing keeps land open, digging
  turns soil, dams hold water, dung moves nutrients uphill from the water.

## 7. How an animal decides

Level for this stage (minds come later, see DESIGN.md):
- Needs as quantities: hunger, thirst, heat, fear, tiredness, urge to breed, care for young.
- Each moment it scores what its senses show against those needs and does the best-scoring thing.
  The weights are inherited and change by copying error, so behaviour evolves like a leg does.
- With enough brain it also learns in its own life: this place had food, that shape hurts.
- Living in groups, herding, pack hunting and migration are not features; they are what those
  weights produce when being near others pays.

## Where it stops, honestly

- The kit of part types is mine. Evolution can reshape, repeat, repurpose and delete them without
  limit, but it cannot invent a kind of part that is not in the kit (a wheel, an electric organ)
  until I add one. Ten parts with free proportions is already a very large space.
- A real whale took about ten million years and millions of animals at a time. Single animals are
  followed only on the live clock; over ages, a region holds a population as a spread of gene
  values and a head count, stepped by the same rules averaged. That averaging is the hardest
  thing in this whole design to get right and will be tested by running both clocks on the same
  century and comparing.
- Nothing guarantees a whale in every world. The check is that it happens in some worlds without
  help, and that when it does not, the tree shows why.

## Checks to write before building

1. **Whale check:** start a shore-feeding four-legged kind on a coast with food in the sea. In at
   least a third of 30 worlds, within a set span on the ages clock, some descendant line lives its
   whole life in water and has lost at least one pair of limbs.
2. **Island check:** one kind placed on an empty island chain becomes at least four kinds that
   feed differently.
3. **Alike-by-need check:** fast swimmers from unrelated lines end up closer in body shape to each
   other than to their own land cousins.
4. **Use-it-or-lose-it check:** a kind shut in darkness loses eye size over generations.
5. **Arms-race check:** with hunters present, prey speed or armour rises; remove the hunters and it
   falls again.
6. **No-cheating check:** no rule anywhere reads the name of a shape or a habit.
