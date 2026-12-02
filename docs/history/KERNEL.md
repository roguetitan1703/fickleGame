# The kernel: everything in one design

Asked by the owner on 24 Nov 2026: stop adding one logic at a time. Converge the laws, the
engine, LIFE, VERTICALS and WANTS into one design and see how it fits in one go. The process the
owner described is the thing to build: a great many things are tried, by chance, mistake and
watching; a few persist; this repeats without end, and what comes out is new.

This file is that single design. Where it disagrees with an earlier file, this one wins and the
earlier file gets corrected.

## 1. The one idea

**Try, keep, copy, vary** is not a feature of life here. It is the only way anything in this
world gets made, and it runs on four materials at once:

| Loop | What varies | How it is tried | What keeps it | How it is copied | Pace |
|---|---|---|---|---|---|
| Heredity | recipes for bodies and instincts | living | leaving young | at birth, with errors | generations |
| Learning | one creature's picture of what acts do | doing, playing, failing | its needs being met | not copied; dies with it | a life |
| Custom | sequences of acts held by a group | being done in front of others | others taking it up | by watching, with errors | between lives |
| Things | objects and marks left in the world | being used | still being there, and being remade | by makers who saw one | as long as matter lasts |

All four use the same machinery: a store of variants, a way to produce new ones with errors, and
unequal survival. The recorder follows all four with the same tools (a family tree works equally
for a gene, a habit and a kind of tool).

Nothing else in the design is allowed to produce a new thing. No event tables, no unlock lists.

## 2. One grammar

Five nouns and one verb. Everything in the game, from rain wearing down a hill to a creature
tying a stone to a stick, is written with them.

### Substance
- A world has a small set of conserved **elements** (start with 8) and a list of **compounds**
  made of them (start with about 24), each with a stored energy.
- Any exchange between compounds that conserves every element is a possible **reaction**. It
  gives off or takes in the difference in stored energy, and has a barrier that makes it slow
  unless something lowers it (warmth, light for some, or a **helper**: a material that speeds one
  particular reaction).
- A compound's bulk behaviour (density, hardness, melting, dissolving in the world's liquid,
  burning, colour, smell) is worked out from its makeup by fixed formulas.
- **The element list, the compounds, their energies and the formulas' coefficients are rolled
  from the world code.** Neither designer nor player knows a world's chemistry until something
  in that world uses it. The lab filters out rolls that cannot support anything.

### Field
- The map: per cell, amounts of each compound in ground, liquid and air, plus heat and light.
  This is the present engine (stocks, flows, balanced books, real units, one settings table). It
  stays, generalised from "water and nutrient" to the world's compounds.

### Thing
- Anything discrete: a stone, a stick, a seed, a body, a carcass, a nest, a tool.
- A thing is a **tree of parts**. A part has a shape (a few lengths and an edge) and a makeup: for
  dead matter, a mix of compounds; for living matter, a mix of **tissues**.
- Tissues are the bottom layer chosen by the designer, and the honest limit of the design:
  structure, mover, nerve, store, lining (holds helpers for reactions), cover, and sensor or
  emitter for each channel (light, sound, smell, touch).
- Everything a thing can do is **worked out** from its parts where it is: weight, strength, how
  hard it can push, how fast it can move in ground, liquid or air, what it can sense and how
  far, what it can break, what it can digest, how it holds heat. Nothing is declared.
- Worked-out properties are cached per distinct recipe, so a million plants of one kind cost one
  calculation.

### Recipe
- A list of instructions, of any length, that **grows a thing**: add a part here with this shape
  and these tissues; repeat this section; mirror it; start or stop growing this at this age.
- The same recipe also holds what a creature is born with in its head (section 3): where its
  needs sit comfortably, its inborn sketch of the world, how fast it learns, how far ahead it looks.
- Copying errors: nudge a number; shift a timing; **copy a section** (the copy is then free to
  change); lose a section. Two parents: sections are matched by ancestry and taken from one or
  the other.
- Plants and animals are not two systems. A plant is a recipe whose thing has no movers.

### Mind
- Section 3. Present in every living thing in some amount; the amount is nerve tissue, which
  costs food.

### The one verb: meeting
A part of one thing is brought against another thing, part or cell, with some force for some
time. The laws then say what follows:
1. **Mechanical:** push, cut, break, bend, move, by force and edge against hardness and weight.
2. **Holding:** grip holds if grip exceeds load. Released things fall, float or stay.
3. **Taking in and giving out:** matter moves between a thing and another thing or the field.
4. **Chemical:** compounds in contact react where a barrier is overcome or a helper is present.
5. **Heat and light.**
6. **Joining:** two things held together, with a sticky or binding material or a fitting shape,
   become one thing. Its properties are worked out afresh from all its parts.
7. **Signal:** an emitter puts a pattern into a channel; sensors in range receive it.

Eating is 3 then 4 inside a lined part. Grazing, biting, digging, rooting, building, carrying,
fighting, pollinating, burning and a river cutting a bank are all meetings. So is a leaf in
light: a lined part meeting light and air.

## 3. A mind, the same from beetle to builder

1. **Needs** are read off the body: energy, the world's liquid, heat, damage, rest, company,
   and unfamiliarity (wanting to find out). Comfortable levels are inborn.
2. **Sensing** yields bundles of features (size, motion, colour, smell, sound, touch). Never a name.
3. **Acts** are few and primitive: move toward, away from or along something sensed or
   remembered; apply a chosen part to a chosen thing by push, grip, release or taking in;
   emit a signal; rest.
4. **The picture:** a bounded memory of entries "this act, with a part like this, on a thing
   like this, when I am like this: here is what happened to my needs, and how sure I am".
   It starts as the inborn sketch (instinct) and is corrected by what happens. Its size is nerve.
5. **Not knowing its own body:** the picture has no entries for a part until the part is tried.
   The young try everything. A new part from a copying error is discovered, not assigned.
6. **Choosing:** take the act the picture expects to help most, with a pull toward little-tried
   entries when other needs are quiet. With more nerve, run the picture forward a few steps
   first (an entry's outcome can be the starting condition of another), which is all that
   planning, carrying a stone to a nut, or making a thing to make a thing require.
7. **Watching:** seeing another act and what visibly followed adds to my picture, weaker than my
   own experience and weaker still the less the other resembles me. Custom is this, repeated.
8. **Others and places** are remembered as individuals: what happened to me there, with them.
9. **Surprise** is the gap between picture and outcome. It drives attention and learning, and
   with enough nerve the search for a cause among candidates (DESIGN.md, explanations).

Every number above is in the recipe and therefore evolves: comfort levels, inborn sketch,
learning speed, curiosity, depth of looking ahead, how much nerve to grow at all.

## 4. Time and scale

The owner's process needs a million trials over thousands of years. Arithmetic decides the shape.

- **Live clock.** Every individual acts. Decisions are made when something changes for a
  creature, not every tick: a sleeper costs nothing. Target on a PC: tens of thousands of acting
  individuals, plants held as cover per cell by recipe.
- **Ages clock, same rules.** No second rulebook. For each region and each cluster of recipes,
  a sample of individuals is run live for a short season; their measured rates of birth, death,
  eating, learning and copying move the whole population's numbers, recipe frequencies and custom
  frequencies forward by years. New errors are injected in proportion. This is the hardest
  piece and is accepted only if the same century run both ways agrees.
- **Dropping in.** Stopping the ages clock anywhere turns the population there back into
  individuals drawn from its recipe and custom frequencies.

## 5. What is watched

Unchanged in principle (DISCOVER.md): the recorder reads series, fields, populations of recipes
and the stream of meetings, knows nothing of what any of them mean, and flags what is new. With
the kernel it gains what it was missing: a stream of meetings to find new relationships and
habits in, and lineages of customs and things as well as of genes. The health of the whole
project is new kinds of finding per century.

## 6. What happens to what exists

| Exists | Fate |
|---|---|
| Land generator, water, groundwater, air, heat, books, settings, lab | Kept. Fields widen from water and nutrient to the world's compounds. |
| Recorder and museum | Kept, fed by more. |
| Plant kinds as eight numbers; plant bodies now being built | Their cost and gain formulas become the kernel's laws for stems, leaves and roots. The data structure is replaced by recipes. |
| First creatures (sixteen fixed numbers, named actions) | Scaffolding: it puts life on screen and exercises the page, the cards and the chronicle. Its insides are replaced by sections 2 and 3. |
| Pixel art and page | Kept. Sprites are chosen from a body's worked-out proportions, as now. |
| Oxygen as a slider, nutrients as one stock | Replaced by the world's rolled compounds. |

## 7. Built in one go, proved small

The design is one piece and is not to be built a layer at a time. It is also unproven, and a
large unproven thing is how projects die. So: build **all of it at once, tiny**, before any of it
large.

**The dish.** A separate small program: a 64 by 64 patch with flat simple fields, a rolled
chemistry of 8 elements, things of at most 8 parts, recipes of at most 64 instructions, minds
with a few dozen picture entries, up to 2000 individuals, the recorder attached. Every loop of
section 1 present from the first day. It either shows the whole process working or shows where
the design is wrong, in weeks, not after a year of layers.

**What the dish must show, or the design changes:**
1. **Heredity works:** from random workable recipes, the energy a lineage harvests per day rises
   over generations, and bodies change shape as it does.
2. **Chemistry is found:** with two different energy-giving reactions on offer, lineages come to
   specialise on each and coexist, in a fair share of rolled worlds.
3. **Bodies are discovered:** a creature's success with a part rises with its age; a copied part
   comes to be used differently from its original.
4. **One lesson lasts:** one poisonous meal changes that creature's choices for life.
5. **Play:** creatures with needs met act more varied than those in need.
6. **Custom:** a useful sequence of acts known to one individual spreads through those who
   watch it within one generation, and follows who was near whom, not who is kin.
7. **Custom is mortal:** it is lost if its holders die, though their genes remain.
8. **Things:** where food sits inside something hard and loose hard objects lie about, some
   lineages come to use an object to open it. Not forced: reported as how often.
9. **It does not go flat at once:** distinct clusters of recipes and of act sequences keep
   appearing for the length of the run; the curve is reported whatever it shows.
10. **It is affordable:** cost per individual per simulated hour, measured.

Only when the dish passes does the kernel move into the big world, one field at a time.

## 8. Risks, stated

- **Dead chemistries.** Many rolls will support nothing. The lab screens rolls; a share of dull
  worlds is accepted as the price of not knowing the answer in advance.
- **Junk bodies.** Most random recipes grow nothing workable, and most errors harm. Starting
  recipes are searched for by the lab, not written by hand.
- **Minds too dear or too dull.** A picture small enough to afford may be too small to learn
  anything worth copying. The dish measures this directly (items 3 to 7).
- **Tissues, acts and laws are still the designer's.** Nothing can arise that they do not allow.
- **Nobody has built a system whose novelty never runs out.** This is an attempt. Its health is
  measured (item 9), not assumed.
