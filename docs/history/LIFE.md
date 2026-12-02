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

## Animals, first slice as built (November 2026)

A thin first slice on the engine: individuals that live hour by hour, two starting stocks that
differ only in their numbers, the books carrying everything they eat, drink, drop and leave
behind, and an observer that names them and keeps a chronicle. Code: `core/src/animals.rs`
(rules), `core/src/chronicle.rs` (observer: names, sentences, cards), `cli/src/creatures.rs`
(`fickle creatures` trace and `fickle creatures-check`), exports at the end of `web/src/lib.rs`,
page functions in the "animals" block of `web/index.html`.

**A creature** is an id, a position in metres (not snapped to cells), birth hour, sex, mother,
father, its mother's founding line, mass, an energy store (MJ), a water store (kg), nutrients
held (kg), tiredness, chill or heat stress, wounds, what it is doing and why, a heading, a
pregnancy (with the father's genes) and twenty genes:

| Gene | Range | Benefit | Cost |
|---|---|---|---|
| adult mass | 1-5000 kg | slower energy use per kg, range, strength, fewer losses to cold | more food in total, slower growth and breeding |
| leg length | 0-1 | walking and running speed, wading depth | upkeep |
| gut | 0 plants .. 1 flesh | food value is (1-gut)^2 for plants and gut^2 for flesh | a mixed gut does both poorly |
| bite | 0-1 | strength in a fight | upkeep |
| coat thickness | 0-1 | lowers the cold it feels and how much | lowers the heat it can bear |
| eye range | 0-1 | 300-3000 m by day | upkeep |
| nose range | 0-1 | 100-1500 m day and night | upkeep |
| young per birth | 1-8 | more young | the mother pays for each |
| size at birth | 0.01-0.3 of adult | young start larger | the mother pays for each kilogram |
| nine behaviour weights | 0-3 | hunger, thirst, tiredness, fear, urge to breed, near others like itself, near kin, boldness toward smaller bodies, liking for cover | each pulls its choices one way |
| active by night | 0-1 | which hours it is awake; night eyes | cold nights |
| coat colour | 0 pale .. 1 dark | a dark coat warms in sun | and overheats in heat |

A child takes each gene from one parent with a copying error of `gene_sd` times the plants'
copying-error setting (and radiation), mass by ratio.

**Scale.** Each creature stands for `stand_for` (default 20,000) real animals of its body: its
life, genes and choices are one; what it takes from the plants, drinks, drops and leaves as a
carcass is that many times its own. Without this, at real proportions a few hundred animals could
never dent the plants of 64 km2 cells (the map makes about a billion tonnes of plant a year), and
nothing would limit them short of millions. This is a scale choice, stated as a setting, not a cap.

**Time.** Animals step once an hour; the rest of the world daily. The world's step runs the
animals' hours for the day first (`animals::catch_up`), so watching hour by hour
(`animals::advance_hour`, the page's Watch speed) gives exactly the same world as day steps.

**Books.** Three stocks and nine flows were added to the engine: nutrients in animals, nutrients
in carcasses, water in animals; plants eaten by animals, dung, animal deaths, flesh eaten,
carcasses rotting, drunk by animals, breathed and sweated out, and animals carrying nutrients and
water between areas. Plants are touched only through `plants::edible` and `plants::graze`.

**What still does not work** (measured, see the report of `fickle creatures-check`): see the
section below on results.

### Results of `fickle creatures-check` (24 Nov 2026; 10 worlds, 128 wide, 50 years, defaults)

Run on a machine shared with other work (load 7 to 35 on 4 cores); full output in
`out/creatures/creatures-check.txt` of the main checkout.

| Expectation | Result | Numbers |
|---|---|---|
| a. both stocks alive at year 50 in 6 of 10 | MISMATCH | 0 of 10. Hunters die out in years 1-3 in every world |
| b. plant-eater max/min after year 10 within 1.5-20 | MISMATCH | no world with both stocks; plant-eaters alone: 5 of 10 worlds hold 900-3400 at year 50, 4 die out (21, 1, 5, 11), one swings 7-308 |
| c1. no hunters: plant-eaters at year 30 at least 30% higher | PASS | 7 of 10 |
| c2. no hunters: plant mass near fresh water lower | PASS | 8 of 10 |
| d. nearer water in the driest quarter | MISMATCH | 1 of 10; the driest quarter by rain is always spring, the wettest always summer, and plant-eaters are 100-1100 m further from water in spring |
| e. day-active creatures resting at 02:00 | PASS | 70.1% |
| f. coldest world keeps its coat | MISMATCH | coldest world (seed 1) lost all plant-eaters by year 45; in seed 3 coat rose 0.50 to 0.57 |
| g. books | MISMATCH as printed, an artefact | the yearly error of a stock that has emptied (all animals dead) is divided by nearly zero; fixed in the check since. Yearly errors seen in traces: animals 1e-13, carcasses 1e-13, water in animals 1e-10 |
| g. same code twice, 1 and 4 threads | PASS | identical creature fingerprints at year 5 |
| h. 2 ms a day at 1000 | MISMATCH | 4.3 ms at 212, 26 ms at 1060, 150 ms at 5300 (under load) |

Causes found:
- **Hunters**: they now hunt only when hungry and gorge at a kill, but a hunter (a stand-in group)
  eats about half a 96 kg carcass before it rots, kills about 10-15 plant-eaters a year, the herd
  near it collapses in the first year, and with no refuge for prey the hunters starve after it.
  Nothing yet slows a hunter more when prey are scarce than when they are many.
- **Plant-eaters**: limited by thirst and hunger together (seed 7: 17,000 deaths by thirst and
  15,000 by hunger over 50 years at 3,000-4,800 alive). Thirst kills most in dry spells because
  a creature knows water only within 2 cells (4 when very thirsty) and where it last drank.
- **Water in the dry season**: the driest quarter by rain is spring and fresh water lags it, so
  "driest quarter" by rain is not the season of least water; the check should use standing fresh
  water instead.
- **Cost**: about 5 microseconds a creature-hour on this machine: senses read nine cells and the
  bodies there every hour for every creature.
