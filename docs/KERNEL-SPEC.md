# The kernel, worked out

KERNEL.md says what the single design is. This file is the thinking behind it carried down to
rules a builder can follow without making design choices. The lead wrote it (owner, 24 Nov 2026:
"you do the thinking work, don't ask an agent to do the thinking work"). A builder may choose
data layouts and the values of constants marked *tune*; everything else here is decided.

Two rules hold for every formula below. No rule reads a name. And no `sin`, `exp` or `pow` in
the simulation: only + − × ÷, `sqrt`, and a cube root done by a fixed number of Newton steps.

---

## 1. Chemistry, rolled per world

### 1.1 Elements and compounds
- **8 elements** (a setting), e = 0..7. Each gets, from the world code: an own energy `h[e]`, and a share of
  the world's matter.
- A symmetric table of **pair energies** `J[e][f]` (negative means the pair binds strongly).
- **48 compounds** (a setting; see 11.1). A compound is a count of each element (0 to 3 of each, 2 to 6 atoms in all).
  Rolled so that every element is in at least three compounds.
- **Stored energy of a compound:** `H = Σ count[e]·h[e] + Σ over pairs count[e]·count[f]·J[e][f]`.
  Because H depends only on makeup, energy around any loop of reactions sums to zero. Nothing can
  be a free energy machine, in any rolled world.

### 1.2 Reactions
- Every exchange `A + B → C + D` (one or two on each side) whose element counts match is a
  reaction. They are found by listing, not rolled.
- Energy given off: `Q = H(A)+H(B) − H(C)−H(D)`.
- **Barrier** `B`: rolled per reaction, never less than the energy it must take in.
- **Speed:** `rate = k · amount_A · amount_B · θ² / (θ² + B_eff²)`, where θ is the warmth of the
  place and `B_eff = B · (1 − help)`. Warm goes faster; a helper (1.4) lowers the barrier.
- Burning, rusting, rotting, souring and a leaf building food are not written anywhere. They are
  whichever reactions this world's roll happens to make fast, slow, or possible only with help.

### 1.3 What a compound is like in bulk
Each property is the atom-weighted mean of a rolled per-element number, so like makeups behave
alike: **density, hardness, stickiness, melting point, how well it dissolves, how readily it
goes into the air, colour (three numbers), harshness** (how it attacks living tissue).
- **Smell** is not a property: a thing smells of whatever in it goes readily into the air.
- **Flammable** is not a property: it is true if the world's list has a reaction between this
  compound and a common air compound that gives off energy over a low barrier.
- **The world's liquid** is the commonest compound that is liquid at the world's usual warmth.
  A roll with none is a dry world and is kept only if the lab finds life can start in it.

### 1.4 Helpers (what a living lining can do)
A lining holds amounts of helpers. A helper is one of three kinds, each aimed at one target:
- **Take up** compound or tissue X: its elements enter the body's pool. Energy `H(X) − ref`
  comes with it, where `ref` is the pool's own energy for those elements (rolled). Positive: the
  body gains (food). Negative: the body must pay (building blocks).
- **Run** reaction R on what is in the lined part, and keep a share of what it gives off.
- **Disarm** compound X: its harshness does no damage while the helper lasts.
Effect of an amount `a` of helper saturates: `a / (a + a_half)`. Each helper costs upkeep.
What a creature can eat, breathe or survive is therefore a list in its recipe that copying errors
can re-aim at any compound in the world, and nobody chose which ones matter.

### 1.5 Light
A **catcher** tissue turns light falling on its area into stored energy at a set share. That is
the only free income of energy in a world. A light-feeder is a thing with catcher area and
take-up helpers for building blocks. Nothing says it must be green or still.

---

## 2. Things

### 2.1 A part
- **Shape:** length, width, thickness, edge (0 blunt to 1 keen), where it joins its parent, and
  how freely that joint bends.
- **Living makeup:** shares of twelve tissues: frame, mover, nerve, store, lining, cover, catcher,
  and four senses (light, sound, smell, touch) plus a sound-maker.
- **Dead makeup:** shares of compounds.
- **Inclusions:** any living part may also hold a share of any compound the body has taken up
  and not broken down. It then takes on that compound's properties in proportion. This single
  rule is shell and bone (a hard compound in the frame), poison (a harsh one in the cover), scent
  and bait (an airy one), colour from diet, and a store of something burnable.

### 2.2 What is worked out, per part and per body
Cached once per distinct recipe and age band.
| Worked out | From |
|---|---|
| Weight | volume × density of its makeup |
| Breaking strength | frame share × cross-section × hardness of frame and inclusions |
| Push | mover share × cross-section |
| Power | mover weight × a constant |
| Swing speed at the tip | `sqrt(2 · push · stroke / moving weight)`; a longer lever is faster and weaker |
| Reach | length along the chain of parts from the body |
| Grip | push of the gripping part, times how far it can close (joint freedom) |
| Flatness | width ÷ thickness; flat mover-driven parts are paddles and wings |
| Surface | sum of part surfaces |
| Sense range | `k · sqrt(sense tissue area)` for each sense |
| Resting cost | `b · weight^0.75`, as `sqrt(sqrt(w))³`, plus upkeep of each tissue (nerve and mover dearest, frame and store cheapest) |
| Heat lost | surface × difference from the surroundings ÷ (1 + cover thickness) ; the liquid steals heat many times faster than air |

### 2.3 Moving, three media, one body
The body has one power budget P. Its speed is whatever these give:
- **On ground:** `v = min(P / (drag_g · weight · pull), stride)`. Stride is leg length × step
  rate; `drag_g` is low on long framed parts under the body and high with none (crawling).
- **In liquid:** thrust needs flat area; `v = cuberoot(2P·share / (density · front area))`,
  share rising with paddle area. A body lighter than the liquid floats, heavier sinks, and
  holding a depth costs power in proportion to the mismatch.
- **In air:** staying up needs `P ≥ weight·pull · sqrt(weight·pull / (2 · air density · wing area))`.
  Short of that, a body with wing area glides: falls slowly and travels far. Otherwise it drops.
`pull` is the world's gravity. Nothing here mentions legs, fins or wings; they are what long
framed parts, flat driven parts and large flat parts do.

### 2.4 Growing, breeding, dying
- A part grows toward its recipe size from its start age, as fast as pool and energy allow.
- A body with store above its breeding level (in its recipe) makes young: each young is a small
  thing with the recipe and a share of store. Many small or few large, by the recipe.
- Breeding alone or with a mate is in the recipe. With a mate, the young's recipe takes each
  section from one parent, matched by ancestry marks; the share of sections with no match is the
  chance the young fails. Kinds that have drifted apart stop being able to breed. No rule
  compares "species".
- Death: no energy, no liquid, too hot or cold for too long, damage beyond the frame's strength,
  harshness taken in, or wear: every tissue's upkeep creeps up with age (*tune*), so nothing is
  given a lifespan and long life can be bought with cheaper upkeep.
- A dead body is a dead thing: its tissues stay as matter others may take up, and break down
  into field compounds by the world's own slow reactions.

---

## 3. The recipe

A list of instructions, each with an **ancestry mark** (a number that copies inherit and
duplications renew). Length is not capped: each instruction is one more chance of a copying
error and a small cost at birth.

| Instruction | Says |
|---|---|
| Part | grow a part on an earlier part: where, mirrored or not, shape, tissue shares, inclusion, start age, growth rate |
| Repeat | grow the next k instructions n times, each scaled by a factor |
| Helper | put this much of this helper in that part's lining |
| Need | where one need sits comfortably and how much it weighs |
| Sketch | one inborn entry of the picture (section 4.3) |
| Habit of mind | learning rate, curiosity, how far to look ahead, how much to trust watching, what features attract in a mate |
| Brood | breeding level, size and number of young, how long young are fed, alone or with a mate |

**Copying errors**, each instruction, each copy, at a rate set by the world (*tune*):
nudge a number (most), shift a timing, re-aim (a helper at a different compound, a part at a
different parent, a sketch at a different feature), duplicate an instruction or a run of them
(new marks), delete.

Duplicate then re-aim is the engine of new things: a second helper drifts onto a new food; a
second pair of limbs drifts flat; a second sketch entry attaches an old response to a new signal.

---

## 4. The mind

### 4.1 Needs and comfort
Eight levels read off the body: energy, liquid, too cold, too hot, damage, tiredness, being
alone, unfamiliarity (falls when new things are tried, creeps up otherwise). For each, the
recipe gives a comfortable level and a weight. **Discomfort** `D = Σ weight · gap²`.
A creature never sees a reward chosen by the designer. Good means D fell.

### 4.2 What it perceives
For up to eight things in range, most salient first (near, moving, unfamiliar): a bundle of
coarse features: size against its own (5 steps), motion (still, slow, fast, coming at me),
colour (6), smell (8, from the airy compounds in it), last sound heard from it (8), feel if
touched (soft, firm, hard), and **how this one has treated me** (unknown, good, bad: 4.5).
Plus two facts about itself: what it is holding (a feature bundle or nothing) and which need
is worst.

### 4.3 The picture
A bounded table. Size is a constant times nerve weight.
- **Key:** (act, which of my parts by ancestry mark, features of the target, what I hold, worst need).
- **Value:** the usual change in D after doing it; how variable that is; how often tried; what
  usually changed in the world (target taken in, broken open, moved, now held, gone; or nothing).
- **Learning:** after each act the entry moves toward what happened, by `max(learning rate,
  1/times tried)`. Credit also goes, fading, to the two acts before, so that walking to water
  earns from drinking.
- **Not knowing the body:** entries are keyed by the part's mark. A part with a new mark (a
  duplicate, or simply a part not yet used) has no entries. When trying it, the creature starts
  from what it knows about its most similar parts, at half trust. So a new limb is first tried
  the way the old ones are used, and then diverges if it is better at something else.
- **Forgetting:** when the table is full, the entry that is weakest, rarest and oldest goes.
- **Instinct:** Sketch instructions fill entries at birth with a stated confidence. Experience
  overwrites them at the ordinary rate. An instinct can therefore be unlearned, and a learned
  thing cannot be inherited.

### 4.4 Choosing
Considered: each perceived thing × each act × each of its parts able to do that act, plus rest,
plus going to a remembered place.
`score = −(expected change in D) + curiosity · calm / (1 + times tried)`, where `calm` falls to
zero as the worst need grows. A calm animal explores; a desperate one does what it knows.
**Looking ahead:** with depth d > 0 (a habit of mind; each level multiplies the nerve cost of a
decision), an act's score adds the best score reachable from the world change its entry
predicts, discounted. "Pick up hard thing" scores well only because the picture says holding a
hard thing makes "strike case" open the case, which makes "take in" good. That is planning,
carrying, and using one thing on another, with no notion of tool.
A decision is made only when the current act ends or something salient changes.

### 4.5 Others and places
- **Others:** a small table keyed by an individual's own look and smell: has D tended to fall or
  rise around this one. It feeds the "how this one treated me" feature, so the same act toward a
  friend and toward a cheat are different entries in the picture.
- **Places:** a small table of coarse places: what was found there and how D changed. "Go to
  remembered place" is an act like any other.

### 4.6 Watching
When another in range acts, I see: its act, the part it used (matched to my most similar part;
if I have nothing similar, I learn nothing), its target's features, and what visibly changed
(target opened, taken in, the actor hurt or recoiling). I update **my own** entry for that key
with the world change in full, and with value only weakly (it took something in: mildly good;
it was hurt: bad), all scaled by my trust-in-watching and by how like me the actor looks.
- Sequences spread because world changes are what is copied, and looking ahead strings them.
- Nothing spreads to a body that cannot do it.
- A trick seen once is held weakly and lost unless tried.

### 4.7 Signals
Emit is an act: one of eight patterns on a channel (sound from a sound-maker; colour shown by
exposing a part; smell by releasing an airy inclusion). Receivers get it as the "last sound
heard" feature of the emitter, or as a feature of the scene. No pattern has a meaning. One
acquires meaning for a receiver when outcomes after hearing it differ from outcomes without,
and for a sender when emitting changes what others then do to it. Alarm, threat, courtship,
begging and lying are all that, if they pay.

### 4.8 Surprise
`surprise = |what happened − what the entry said| ÷ its usual variability`. It multiplies the
learning rate, raises the salience of that target, and is the hook for explanation later.

---

## 5. Meetings, resolved

A meeting is (actor part, mode, target thing or cell, effort). Modes: push or strike, grip,
release, take in. Outcomes are computed in this order.
1. **Reach.** The part must reach the target or nothing happens.
2. **Strike or push.** Energy delivered `= ½ · moving weight · tip speed²` (a held thing adds its
   weight and its length to the lever, so a stone on a stick hits harder than either: this is
   the handle, by arithmetic). Depth of damage `= energy · (1 + edge) / (target hardness ×
   contact area)`. A part or thing breaks when damage passes its thickness. The striker takes
   damage too if softer than what it hit. A push that does not break moves the target if push
   beats its weight and hold.
3. **Grip.** Holds if grip ≥ weight × pull. A gripped living thing may break free by its own push.
4. **Take in.** The part must have lining. What fits (smaller than the part's width) goes in.
   Then helpers act: taken up, run, disarmed; anything harsh and not disarmed damages; anything
   untouched passes out as it was.
5. **Release.** The thing falls, floats or stays. **Released against another thing it joins it**
   if the contact is sticky enough for the load (stickiness of either surface × area), or if a
   keen hard part is pushed into a softer one (holds by depth × friction). The joined thing is
   one thing; its properties are worked out afresh.
6. **Heat and reaction** between what is now in contact, by section 1.
7. **Marks.** Every meeting with the ground changes the cell: compaction where weight passes,
   loosening where it is dug, matter added where things are dropped or die.

---

## 6. The four loops, in terms of the above

- **Heredity:** recipes, copied at birth with the errors of section 3.
- **Learning:** picture entries, changed by 4.3, gone at death.
- **Custom:** picture entries that exist in many heads because of 4.6. The recorder finds a
  custom as a run of acts and world changes that recurs across individuals who were near each
  other, and can follow its line of descent the way it follows a recipe's.
- **Things:** joined and shaped things persist by section 2 and are remade by those who watched
  one being made or used. A kind of tool is a cluster of things with like parts.

## 7. What the recorder gets
Every meeting is logged as (time, place, actor's recipe cluster, part features, mode, target
features, what changed, change in the actor's D). From that alone it can find who eats whom,
partners, riders, new habits, new uses of a part, customs and their spread, and kinds of made
thing, without being told any of those words.

## 8. The dish, exactly
- 64 × 64 cells of 10 m. One hour a step, 24 hours a day, 64 days a year with a mild season in
  light and warmth. A pond of the world's liquid covering about a tenth; ground elsewhere.
- Field per cell: amounts of the 24 compounds in ground and in liquid; one shared box of air.
  Slow spreading between neighbours. Books for all 8 elements and for energy, checked yearly.
- Up to about 2000 living things, each an individual, plants included.
- Start: recipes found by search (random recipes grown and tested for making a living), never
  written by hand. At least one light-feeder and one mover that feeds on other matter.
- Ten proofs: KERNEL.md section 7. Each has its measure fixed before it is run.

## 9. What I expect to go wrong, and what I would change
- **Random recipes rarely live.** Expected: under 1 in 10,000. If far worse, the search starts
  from single-part things and grows them by the game's own copying errors under selection.
- **Rolled chemistry too flat or too violent.** If energy differences are small nothing is worth
  eating; if barriers are low everything reacts at once and the world is ash. Both show in the
  roll survey. The fix is in the ranges of `h`, `J` and barriers, never in a special case.
- **The picture explodes in size.** Keys are a product of several features. If creatures cannot
  learn within a life, features are coarsened before the table is enlarged.
- **Watching copies noise.** If customs never hold, trust-in-watching is too low or sequences too
  long to survive one-trial holding; if everything is copied, there is no selection on customs.
  Proof 6 and its control separate these.
- **Looking ahead is too dear to evolve.** Then tools never appear and the dish says so. That
  would be a finding about the cost model, to be argued, not patched.
- **It works and is dull.** The recorder's curve of new things per century is the judge.

## 10. What the plant trial taught (24 Nov 2026)

A trial of plants with real bodies on the old engine (branch `plants`, parked, not merged) ran
to a thousand years and was measured. Its lessons bind the kernel.

- **Bodies do evolve from costs.** From under 1 m, canopies reached about 25 m in 300 years and
  wood appeared unasked because tall stems do not pay without it. Then nothing changed for 700
  years: one hill, climbed once. Height alone is not an open road.
- **A cost that scales with a dial must be most of the bill, or the dial does nothing.** Gravity
  changed height by 20%, then by 4% after other costs were added; the plants answered with more
  or less wood instead. Fixed upkeep per kilogram and wind swamped the term that read gravity.
  In the kernel every mechanical cost goes through weight × pull.
- **Anything a living thing uses must leave a stock.** Growth used no water at all: wetness only
  scaled it. Fires vanished and forests stood on dry land. In the kernel nothing is "scaled by"
  a resource; it is taken, through the books.
- **Without an absolute effect of warmth, adaptation erases climate.** A tree at −2 C on a
  4,000 m peak grew as well as one in the tropics once its preferred temperature had drifted.
  Reaction speed must depend on warmth for everything (section 1.2 does this).
- **Selection inside one place makes noise, not kinds.** Letting each patch replace itself with
  its own mutant gave 1,400 kinds in 1,300 groups. With two parents and pollen from nearby the
  20 largest groups held 35 to 39% of the land. Kinds need mixing over distance and failure to
  breed when far apart (section 2.4), and errors rare enough for mixing to keep up.
- **A gain that only begins at a threshold cannot be evolved toward.** Roots never deepened
  because groundwater paid nothing until almost reached. Every gain in the kernel must have a
  slope from the first step.
- **A real-world number charged on the wrong base starves the world.** Water per kilogram was a
  figure for growth kept, charged on growth made; only 36% is kept. Units must say which.
- **Expectations must be posed where the answer is not built in.** "Soil under tall stands is
  dry" was measured where only wet ground has tall stands.

## 11. Changes after the first dish (24 Nov 2026). These override the sections above.

The first build ran. Books balanced and runs repeated exactly, but one world of the four tried
could start both ways of life, its movers lived by eating the ground, light-feeders died out,
generations took over a year each, and nothing chained two acts. The causes are in the design,
not the building. Decisions, by the lead:

### 11.1 Chemistry
1. **Default is 8 elements and 48 compounds.** Measured: 8 with 24 gives about 2 reactions a world
   and 70% of compounds inert; 8 with 48 gives 37 reactions and 84% of compounds linked. The
   lead's guess of three compounds per element was wrong; it takes about six.
2. **The ground is ash, not food.** Before life is placed, every reaction whose barrier is low
   enough to run unaided at the world's usual warmth is run to exhaustion across the field. What
   is left can only react with help.
3. **Taking up never gives energy.** The pool energy of each element is set, per world, to the
   highest energy per atom of any compound containing it. Take-up of a field compound therefore
   costs energy or is free. Energy comes from three places only: light on catcher tissue; a
   **Run** helper carrying out a reaction on what is in the lined part and keeping a share; and
   breaking down tissue, which gives back a share of what it cost to build.
4. **Vents.** Two cells of the dish steadily release the two reactants of the world's most
   energetic helped-only reaction, a declared source in the books. This is the second free
   income after light, and it is local.
5. **Everything smells of itself.** Tissue has a small fixed readiness to go into the air, so
   every living thing has a smell from its own formula and inclusions even in a world with no
   airy compound.
6. **Harshness must bite.** Its scale is tuned so one mouthful of an undisarmed harsh compound
   does damage of about a fifth of a lining's thickness.

### 11.2 Recipe
7. **Every recipe has a fixed head:** one Brood block, the block of Needs, the block of Habits of
   mind. Their numbers vary by copying error; the blocks cannot be lost or duplicated. The list
   that follows holds only Part, Repeat, Helper and Sketch instructions.
8. **A fifth copying error, rarest: a new instruction** of one of those four kinds with small
   random values. Without it nothing can ever gain a kind of helper its ancestors lacked.
9. **A fourth helper kind, Keep X in part P:** what is taken in and matches is laid down in that
   part as an inclusion. This is how inclusions arise.
10. **Helper upkeep is real:** an amount equal to the half-effect amount costs 5% of the upkeep of
    the lining it sits in. Piling up copies then stops paying.
11. **Bodies hold liquid:** a store in proportion to volume, lost through surface and by use.

### 11.3 Mind
12. **A ninth need: brood pressure,** rising when store is above the breeding level. With a mate,
    breeding happens in a touch meeting between two ready, compatible bodies, and relieves it.
13. **A tenth primitive act: move on.** Keep going, with drift, when nothing sensed is worth
    going to. It has entries and is learned like any act.
14. **The picture stores what happened to each need, not one number.** An entry's value is the
    usual change in each of the nine levels. When choosing, those changes are weighed by how far
    each need is from comfort now. "Worst need" leaves the key. A thing learned while calm then
    applies when desperate, and a thing watched while calm applies when hungry.
15. **Entries at several grains.** Each experience updates four entries: (act, part, full
    features, held), (act, part, size and feel only, held), (act, part, held), (act). Lookup uses
    the finest grain that has been tried at least three times, blended with the next coarser.
    This is how "a thing like this" generalises.
16. **Chains without planning.** After an act, the entry also takes on a discounted share of the
    value of the best act known in the situation that resulted. Carrying a stone becomes worth
    doing because striking with it became worth doing because eating what was inside is worth
    doing, one link learned at a time. The two-acts-back credit of section 4.3 is dropped.
17. **Looking ahead is a budget, not a depth.** A habit of mind gives a number of extra
    imagined steps per decision; each costs a little nerve energy when used. From zero, each
    added step can pay a little. (The old depth multiplied cost and paid nothing until a whole
    chain existed: a threshold nothing could evolve across.)
18. **Watching** writes the watched world change at all four grains and feeds rule 16, so a
    watcher who already values the food values the act that exposes it.

### 11.4 Dish
19. **No limit on numbers.** Light, vents and elements are what limit life. The program stops
    loudly above 50,000 living things, which would mean the limits are not working.
20. **Pace.** Constants marked tune are set so the median generation is at most 20 days for
    light-feeders and 30 for movers. Aging by creeping upkeep is the lever, not a lifespan.
21. **Cost.** A thing with no mover and no nerve makes no decisions and must cost almost
    nothing. Target: 3 microseconds per living thing per hour on average.
22. **Starting recipes** are found the way the first build ended up doing it, and that is now the
    method: single-part things grown by the game's own copying errors, selected first on young
    made, then on readiness to breed, then on energy gained per weight.
23. **Proofs 1 and 2 run to generation 100**, proof 9 to 300. Proof 3a compares the share of
    meetings after which discomfort fell only among meetings made while the creature's needs
    were at a like level, early life against late.

### 11.5 Still accepted from the first build
One living formula per world with a build cost per tissue; breaking when one strike's depth
passes the thickness; the frame as the hard tissue; mating without a special act.

## 12. Changes after the second dish (24 Nov 2026). These override sections 1 to 11.

The second build could not start life at all: both ways of life were found in 0 of 30 worlds.
The lead over-corrected in section 11. Three of its rules made a world where nothing can pay
its way: building blocks priced against the dearest compound in the world, every compound
somewhat poisonous, and movers sought from nothing in a dish with nothing to eat.

1. **Building blocks are priced against living matter, not against the dearest compound.**
   The pool's energy for an element is that element's share of the stored energy of the world's
   living formula. Taking up a compound costs the gap up to living matter, if there is one, and
   is free if the compound is already as rich or richer. It still never gives energy (11.1 item 3
   stands): a richer compound only pays if a Run helper carries out a reaction on it first.
2. **Harshness is worked out, not rolled.** A compound is harsh if the world's reaction list has
   an energy-giving reaction between it and living matter, and as harsh as that reaction is fast
   at body warmth. Most compounds are then harmless to life and a few attack it, differently in
   each world. The rolled per-element harshness number is removed. (Flammable is already defined
   this way against air.)
3. **A lining is selective toward the field.** From ground, liquid and air, a lined part takes in
   only compounds it holds a Take-up, Run or Keep helper for, and only as fast as the pool has
   room. Swallowing a thing is different: everything in the thing comes in. So a root is not
   poisoned by the soil it sits in, and a mouth can be poisoned by what it bites.
4. **The first ancestor is defined by rule, the same rule in every world.** One small round part
   with equal shares of every tissue; one Take-up helper for each living element, aimed at the
   commonest field compound that holds it; default head. The search for a workable light-feeder
   starts from this, by the game's own copying errors under selection, as before. If the rule's
   ancestor cannot live, that is a dead world.
5. **Movers come from light-feeders, in a living dish.** No mover is sought from nothing. The
   world's light-feeder is first let fill the dish. The search for a mover then starts from that
   light-feeder's own recipe, in that dish, selecting as before, and counts as found when a line
   with mover tissue gains more than half its energy from breaking down tissue it took in.
   Every step on that road can pay: moving toward light, taking in dead matter as well as
   catching light, then giving up the catcher.
6. **The energy scale is anchored, then left alone.** Constants are set once so that, in a world
   of typical roll: (a) a thin part that is half catcher, in full light with free building
   blocks, earns four times its own resting cost over a day; (b) a newborn's reserve lasts at
   least three days at rest. The builder reports, over 100 rolls, how many days of that surplus
   it takes to build a body's own weight from that world's ground. Worlds where it is under 1 or
   over 60 are reported as too easy or dead, not adjusted.
7. **Sections 11.2, 11.3 and 11.4 stand,** except 11.4 item 22, replaced by items 4 and 5 here.

What I expect now, stated before the run: a light-feeder in at least 40 of 100 worlds, a mover in
at least a third of those, and a light-feeder dish that holds its numbers within a factor of
three from year 2 to year 5 with deaths spread across starving, cold, wear and being eaten, not
one cause. If fewer than 10 worlds give both, the proofs run on what there is.

## 13. Changes after the third dish's first half (25 Nov 2026). These override sections 1 to 12.

The third build started life from the rule-defined ancestor in 34 of 100 worlds (expected at
least 40: a near miss). The dishes then failed in two opposite ways, and both are holes in the
lead's rules, not in the build:

- **Light was not a limited thing.** Every catcher was paid full light however crowded its cell.
  Nothing then limits numbers, and three of the first ten dishes passed 50,000 living.
- **Drinking needed a helper.** Item 12.3 made the lining take in only what it holds a helper
  for, and the body's liquid went through the same door. A line whose helpers happened not to
  point at the world's liquid could never drink. Thirst was 64 to 91% of deaths.

1. **Light is shared within a cell.** A cell receives light on its own ground area and no more.
   With `A` the summed catcher area of the living in the cell and `G` the cell's ground area,
   the crowding is `c = A / (A + G)`. A body with catcher area `a` and height `h` is paid
   `light × catch share × a × (1 − c) × [ (1 − c) + c × (h + h0) / H ]`, where `H` is the
   catcher-area-weighted mean of `(h + h0)` in the cell and `h0` is 1 cm. Summed over the cell
   this never exceeds what falls on `G`. Alone, a body is paid as before. Crowded, each is paid
   less and the taller take from the shorter. Height is the body's worked-out top above the
   ground (or above the pond bed in the pond). `A`, and `Σ a·(h + h0)`, are kept per cell and
   refreshed once an hour, so the cost is one pass.
2. **The world's liquid soaks in without a helper.** A body's liquid store is refilled through
   its lining at `soak (tune) × lining area × wetness`, up to the store's size, where wetness is
   1 in the pond and otherwise the world's liquid's share of the matter in the cell's ground.
   What is soaked up is taken from the cell and what a body loses goes back where the build now
   sends it, so the books stay balanced. This fills the body's liquid only. Using the liquid
   compound as a building block still needs a Take-up helper, as in 12.3.
   `soak` is tuned once, so that the first ancestor on ground of typical wetness refills in a
   day what it loses in a day through an uncovered surface. Dry ground, a large bare surface or
   a thin lining can still kill by thirst.
3. **Two ways of feeding itself count, and are reported apart.** A line that is alive, has made
   young and takes more than half its energy from light is a light-feeder, as before. A line
   that is alive, has made young and takes more than half its energy from reactions it runs on
   field compounds is a **ground-feeder**. Both are life that started without help. The search
   reports, per world: light-feeder, ground-feeder, alive without young, or dead and of what.
   Steps 4 to 6 use the light-feeder where there is one and otherwise the ground-feeder.
4. **The 50,000 stop stays,** and a trial candidate in the search that reaches it is scored as
   failed without ending the search.
5. **Pace is measured, not yet tuned.** The first dishes gave generations of 65 to 121 days
   against the target of 20. Report the median again under items 1 and 2 before any change to
   wear: with light scarce, the crowded die sooner and the figure will move by itself.

What I expect, stated before the run: some life (either kind) in at least 45 of 100 worlds;
no dish above 50,000; thirst under a third of deaths in most dishes; living numbers in years 2
to 5 within a factor of three in at least half the dishes; starving becomes the largest cause,
because that is what losing the contest for light looks like. Mean body height in a crowded
dish rises over the five years.

## 14. One record, many bodies (25 Nov 2026). Overrides sections 1 to 13 where they differ.

Section 13 made life start in 97 of 100 worlds (36 light-feeders, 61 ground-feeders), and then
its dishes failed: 9 of 31 passed 50,000 and 2 of 31 held steady. Measured cause: the evolved
adults weigh about 20 g and carry 5 cm² of catcher, and the dish is 41 hectares. Shading it
takes hundreds of millions of bodies. 50,000 is what the computer can carry, not what the world
can hold, so no limit of the world was ever reached. The lead chose the dish's size and the
ancestor's size without working this out.

The same gap will be far wider in the big world (1 km cells), so it is settled here as a rule of
the kernel, not as a patch to the dish.

1. **A record stands for a count of identical bodies.** Every thing, living or dead, carries a
   whole number `n ≥ 1`: that many bodies with the same recipe, in the same cell, in the same
   state, doing the same thing. Everything is worked out for one body. Whatever passes between
   a record and the field (light, take-up, soaking, what it gives off, heat, its matter at
   death) is multiplied by `n`. The crowding sums of 13.1 use `a × n`. A record has one mind;
   its bodies are taken to have lived the same life.
2. **How many, at birth.** A recipe's full count is
   `N = max(1, round(cover (tune, 1.0) × cell ground area ÷ adult footprint))`, the footprint
   being the ground shadow of the recipe's full-grown body. So one full record of small bodies
   is about one cell's carpet of them, and a body as wide as a cell is alone. `N` is worked out
   once per recipe with the other cached properties.
3. **Breeding conserves bodies.** A record of `n` parents making `k` young each makes `n × k`
   young bodies. Copying errors are drawn per young record, as now, and decide its recipe and
   so its `N`. The young are laid down as records of `N` bodies each, the last one holding the
   remainder. Store and matter handed over are per body times bodies, so the books balance.
   With a mate, the pairs are counted as in item 4.
4. **Meetings between records pair bodies off.** When a record of `n_a` acts on a record of
   `n_b`, `p = min(n_a, n_b)` pairs meet. The outcome is worked out once, for one pair.
   The acted-on record takes it `p` times: bodies killed or swallowed whole lower `n_b` by `p`;
   matter bitten off or damage done is spread evenly over its `n_b` bodies. The acting record
   gains `p ÷ n_a` of the one-pair gain per body. A record whose count reaches zero is gone.
5. **Death takes the whole record,** since its bodies are identical. A dead record becomes a
   dead thing with the same `n`.
6. **What is laid in a dish by hand** (stones and shells for proof 8, the starting population)
   is given the full count of the living it is laid for.
7. **The loud stop of 11.4 item 19 counts records,** and stays at 50,000.
8. **What is reported** counts both: records and bodies.

This is a known method (ecologists call the records super-individuals). It is a statement
about how finely the dish is sampled, not a law of the world: `cover` can be lowered on a
faster machine and the results should hold. That is checked once: one world run at cover 1.0
and at 0.25, compared.

Ground-feeders: in 35 of the 61, the ground holds none of at least one reactant at the start,
and where their income comes from was not traced. Until it is, they are suspect. The builder
traces it for three of them before their dishes are run (which reaction, which compounds, from
ground, pond, air or dead matter, mol per day) and reports any income the books do not cover.

What I expect, stated before the run:
- No dish passes 50,000 records.
- Light-feeder dishes: living bodies within a factor of three over years 2 to 5 in at least half
  of the 36; starving the largest cause in most; mean crowding in occupied cells above 0.2.
- Height: in dishes where mean crowding passes 0.3, mean height at year 5 is above year 1 in
  at least half. This is the weakest of my guesses.
- Ground-feeder dishes: most die out within two years, having eaten a stock nothing refills.
  Of the 16 fed by vents, at least half still live at year 5, gathered around the vents.
- The cover check: body totals at 1.0 and 0.25 agree within a factor of 1.5 at year 5.

## 15. Records, corrected (25 Nov 2026). Overrides section 14 where they differ.

Section 14 was built correctly (books balance, bodies conserved, a count of one behaves as
before) and every expectation but one failed: 9 of 36 light-feeder dishes passed 50,000
records, 8 held steady, crowding stayed under 0.1 in most, and the result changed with `cover`.
Reading the per-world lines, four faults, all the lead's:

- **The count was set by ground shadow, but light is caught by catcher area,** which is 4 to 40
  times smaller. A cell needed that many full records before light ran short.
- **A record died all at once.** A full record alone in its cell is already at its limit. One
  bad hour then killed every body in it (worlds 14 and 31 lost all 300 records, with no births).
- **Nothing ever joined records back together,** so strikes, matings and leftovers left tens of
  thousands of records of a few bodies each (world 57: 36,306 records, 150 bodies apiece).
- **Young could not leave.** They land within 2 m, the cell is 10 m, so a carpet's young fell
  under the carpet.

1. **The count is set by energy** (replaces 14.2). A recipe's full count is
   `N = max(1, round(cover (tune, 0.25) × P_cell ÷ P_body))`, where `P_cell` is the year's mean
   light power on one cell's ground times the catch share, and `P_body` is the adult body's
   resting cost plus upkeep. Four full records of a light-feeder then burn about what a cell
   can catch, whatever their shape. A body that alone burns a quarter of a cell's light or more
   is counted singly. The same rule serves eaters.
2. **Hunger and thirst thin a record; they do not end it** (replaces 14.5 for these two causes).
   When the bodies' energy reserve is empty and the hour's cost cannot be met, the share of the
   cost left unpaid is the share of the bodies that die that hour (at least one). The same with
   an empty liquid store and the hour's loss. The dead become a dead record of that count in
   the cell. Other causes act as in section 14.
3. **Like joins like.** Two living records in one cell with the same recipe, whose bodies'
   weights are within a factor of two (tune), become one record when their counts together do
   not pass `N`. The new state is the count-weighted mean of every per-body amount, so the books
   stay exact. The mind kept is that of the larger. Checked once an hour per cell. Dead
   records of the same recipe in one cell join the same way without the weight test.
4. **Young spread from a carpet.** A record's bodies are taken to lie evenly over its cell.
   Of the young of one laying, the share thrown over each of the four edges is
   `throw ÷ (2 × cell side)`, at most a quarter, `throw` being the present mean landing distance
   for that body. Those are laid as records in the neighbouring cells; the rest stay. Young of
   a record of one body land as now.
5. **Copying errors come singly.** A laying of `m` young bodies is laid with the parent's
   recipe unchanged. Separately, with chance `min(1, m × the error rate per young)`, one more
   record of **one** body is laid carrying a changed recipe, its matter taken from the laying.
   A new kind therefore starts as one body and has to multiply. (Under section 14 every error
   was born tens of thousands strong.)
6. **Laid by hand** (replaces 14.6): a starting population is given as a number of **bodies**
   and a list of cells, and is cut into records by `N`. So two runs at different `cover` start
   from the same bodies in the same places.
7. **The cover check** is run from such an equal start, at `cover` 0.25 against 0.0625, to
   year 3.

**How this round is run.** Not 36 worlds first. Four worlds, reported within the hour, then the
lead decides: world 4 (steady before), 14 (died whole in year 1), 29 (filled up), 58 (crowded).
Each starts from 5 million bodies spread over 300 cells.

What I expect of the four, stated before the run:
- No dish passes 50,000 records; records at year 5 are under 15,000.
- World 14 is alive at year 5.
- Occupied cells rise year on year until the dish is full or the run ends.
- Mean crowding over occupied cells sits between 0.3 and 0.75.
- Bodies over years 3 to 5 stay within a factor of three in at least three of the four.
- Hunger is the largest cause of death by bodies in at least three.
- Records of one body with a changed recipe: most gone within 30 days; at least one line that
  began as one body passes 1,000 bodies in at least two worlds.
- Cover check (world 4): bodies at year 3 agree within a factor of 1.5.
- Cost stays under 10 microseconds per record per hour where no mover is present.

## 16. Where the dish stopped (25 Nov 2026)

Section 15 was built (branch `dish`, commit 2136d04; results in `out/dish6/`) and tried on four
worlds. Two of nine expectations passed. Work on the dish is paused here at the owner's
request (cost), with no further round ordered.

Holds: books balance and bodies are conserved through every rule; life starts from the
rule-made ancestor in 97 of 100 worlds (36 light-feeders); the result no longer depends on
`cover` (bodies at year 3 agree within 1.08 between 0.25 and 0.0625); one world (4) holds
within a factor of 1.14 over years 3 to 5.

Fails, with the lead's reading:
- **15.5 floods the dish.** A full laying has tens of thousands of young, so every laying adds
  one single-body record with a new recipe, which can never join another. Worlds 29 and 58
  passed 50,000 records inside a year. The singles survive (95% at 30 days) but none multiplied
  past 333 bodies. The error chance must be per laying, not per young body, and a single
  must be able to grow or die fast.
- **Crowding never bites** (0.0001 to 0.10). The equal start of 5 million bodies is a tenth of
  a record per cell in worlds with cheap bodies, and populations fall or stall before filling.
  No dish has yet reached the state the light rule was written for.
- **Records still outrun bodies** when hunger thins while young keep being laid (world 14:
  12,893 records for 0.2 million bodies).

Next step, not yet done: the lead takes one world (4 or 14) apart hour by hour, by hand, before
writing any further rule. Five rounds of rules written from summaries have each failed on
something a close look at one world would have shown.
