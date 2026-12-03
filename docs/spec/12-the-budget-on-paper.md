# The budget of one unit, on paper

**Status: first working, 3 Dec 2026, by the lead. It uses laws L4, L5 and L6 as written (L5 and
L6 are not yet built in the engine) and their trial constants. It is the test the reviews asked
for at the end of step 0 (review 74, finding 1; review 75, findings 2, 6 and 10). It does not
pass or fail the specification yet: four numbers it needs come from laws that are not written.
It says which, and what each must be.**

Figures marked *run* are from the lead's program (`docs/spec/worked/L6.py`, one unit in a
world of 24 by 24 cells, 2,000 steps). Figures marked *arithmetic* are worked here from them.
Rates are per step, as a share of the unit's built matter.

## The unit

Two cells in radius. A hundred thousand million units of built matter of each element. It
captures 48 in 1,024 of the light crossing each cell of it (about a fifth through its middle).
Capacity rate 2 in 1,024; drives to reduce and to build at 128 for each element. Water with a
thousand million of each oxidised form in a cell: the unit holds what 100 cells of water hold.

## 1. Growth, and what limits it

| Light entering a top cell, each waveband | Water | Surface | Growth | Time to double | Limited by | |
|---|---|---|---|---|---|---|
| 4,000 million | 1,000 million a cell | fully permeable | 0.000224 | 3,090 steps | its capacity | run |
| 1,000 million | same | same | 0.000066 | 10,500 | energy | run |
| 250 million | same | same | 0.000012 | 58,700 | energy | run |
| 62 million | same | same | 0.0000013 | 529,000 | energy | run |
| 4,000 million | same | permeability 64 in 1,024 | 0.000104 | 6,650 | uptake | run |
| 4,000 million | 100 million a cell | fully permeable | 0.000099 | 7,000 | uptake | run |
| 4,000 million | 10 million a cell | fully permeable | 0.000011 | 64,000 | uptake | run |

- **A unit grows by light alone, with every account exact.** That part of the question is
  answered yes for these numbers.
- **Building one unit of matter from the oxidised form costs 18** (16 to reduce, 2 to build),
  and half of captured light is usable. At full growth the unit needs an income of about 1,200
  million a step, so it must capture 2,400 million (arithmetic).
- **Growth falls faster than light.** At a sixteenth of the light it grows at a fiftieth of the
  rate the energy would allow. Reduced matter leaks out through a fully permeable surface
  before it is built. A unit that held its reduced matter would do better; this one cannot
  choose. This is a property of the trial drives, and a real pressure on permeability.

## 2. Decay against growth: how deep the light reaches

With a rate of decay of 64 (a half-time of 11,400 steps with no rebuilding, run):

| Light entering | Net change | |
|---|---|---|
| 4,000 million | +0.000182 | run |
| 250 million | −0.000039 | run |
| 62 million | −0.000055 | run |
| none | −0.000061 | run |

- Growth equals decay at about 850 million entering, a fifth of the surface light (arithmetic,
  between the rows above).
- With the water taking 8 and 4 in 1,024 a cell, light falls to a fifth about 280 cells down
  (arithmetic). **So the unit gains above about 280 cells and loses below, in a world 1,000
  cells deep.** Choice 7's first criterion (a depth of gain that lies inside the world) can be
  met.
- This depth moves with the rate of decay, which is the number in question (section 5).

## 3. How many the light and the elements allow

- A strip four cells wide receives 32,000 million a step. If all of it were captured it would
  feed 13 units at full growth; the water and the half lost at capture leave about 5 to 10
  (arithmetic). **Units shade each other, so light limits the population**: the condition the
  review of closed systems gives for a stable population.
- In a world of 2,000 by 1,000 cells that is about 4,000 units, holding about a fifth of each
  element (arithmetic). So with these amounts the population is limited by light, not by an
  element, and four fifths of each element stays dissolved.

## 4. What ends a unit, and how long it lives

Not one of these has a number yet.

| Cause | Depends on | Law |
|---|---|---|
| Sinking below the light | The unit's weight in water against the water's resistance, from what it is made of | From composition to properties: not written |
| Being carried back up | The circulation of the water | Not written |
| Starving in the dark or in poor water | What happens to a unit with no usable energy | Decay and degradation: not written |
| Division | The size at which it divides and what each half gets | Not written |

- At the weight used in the tests of law L4 a unit sinks a cell in 64 steps, so 48 cells in one
  time to double, and leaves the 280 lit cells in about 6 times to double (arithmetic). That
  would give a life inside choice 7's range of 2 to 20. But that weight was chosen for a test.
- **Dissolved matter does not come back up by spreading.** At a rate of an eighth, matter
  spreads 280 cells in about 310,000 steps, 100 times the time to double (arithmetic). What
  the dead release at depth returns to the light only by the circulation. The specification
  already says so; the budget shows how much rests on it.

## 5. The dead: how fast the world runs down

Research notes 79 and 81: dead matter in sterile water lasts years to millions of years; a
dead cell's own enzymes return part of it in days; the rest needs an organism that degrades
it.

With a population holding a fifth of each element, a life of `L` times to double, and a share
`s` of each dead unit returned, the dead hold half of an element after about
`2.5 × L / (1 − s)` times to double (arithmetic: half the element, over a fifth of it dying
every `L`, of which `1 − s` stays locked).

| Returned from each dead unit | Life of 6 | Life of 20 |
|---|---|---|
| A quarter | 20 times to double | 67 |
| Three quarters | 60 | 200 |
| 95 in 100 | 300 | 1,000 |
| 99 in 100 | 1,500 | 5,000 |

- **A run meant to show evolution needs thousands of generations.** So with one kind of unit
  and nothing that degrades the remainder, the world runs down long before that unless
  self-digestion returns 99 in 100 or more. The evidence read (70 to 80% of phosphorus, 20 to
  30% of nitrogen, walls left) is far below that.
- Choice 7's criterion (the dead hold under half of each element at the steady size) therefore
  **cannot be met by a slow decay and self-digestion alone.** It needs one of:
  1. a unit, from the start, that releases a compound which degrades dead matter (choice 3 has
     the compound; choice 8's starting unit does not make it);
  2. a second kind placed that lives on the dead (choice 8, alternative C);
  3. a decay in still water far faster than real (what the specification has now).
- The first two are both what real living things do. The third is our hand against the
  evidence, and it also makes living on the dead need no ability at all.

## What the budget says

1. **Growth in the light: yes**, on these numbers, with the accounts exact.
2. **A lit depth inside the world: yes**, about 280 cells of 1,000.
3. **A population limited by light through shading: yes**, on these amounts.
4. **Turnover: not answerable yet.** It waits on weight from composition, the circulation,
   division, and what happens to a unit with no energy.
5. **Persistence of a closed world with one kind: no, on the evidence**, unless something
   degrades what self-digestion leaves. This is the finding to take to Om with Q7.

## What has to be written before the budget can close

In this order, because each is a number above: what happens to a piece with no usable energy,
and decay and degradation (section 5); from composition to properties, at least weight, the
optical numbers, the rates of capacity and decay (sections 1, 2, 4); division; the circulation
of the water; heat leaving at the surface. Sound, electrical potential, engulfment, rupture, a
unit's own force and change of volume are not needed for it.

## Our hand in this working

Every constant. One unit alone in a small world for the runs, so no shading in them. A steady
population assumed, not shown. The population's share of each element taken from the light
limit by arithmetic, not from a run.

---

## Added 4 Dec 2026: how short a generation the laws allow

A first working, by the lead, for the setting of the constants (plan check 5). Not a decision.
Figures marked *run* are from the lead's program (`docs/spec/worked/L9.py`, the unit of thirds
alone in a world of 24 by 24 cells, with the capacity of a unit of B, the light and the
dissolved matter each multiplied by hand); the rest is arithmetic from laws L1, L2 and L11.

| Capacity, light and dissolved matter, times the trial values | Growth a step | Time to double | |
|---|---|---|---|
| 1 | 0.000224 | 3,090 steps | run (section 1) |
| 3 | 0.000625 | about 1,100 | run, 600 steps |
| 10 | 0.00226 | 307 | run, 400 steps |
| 30 | 0.00658 | 105 | run, 200 steps |
| Capacity and light 10, dissolved matter 1 | 0.00101 | 684 | run: uptake limits it |
| Capacity and dissolved matter 10, light 1 | 0.000086 | 8,100 | run: energy limits it |

- **No law stops a unit doubling in a hundred steps.** No amount was held to a limit and no
  spending was cut in the first four rows. So the length of a generation is ours to set.
- **What a shorter generation costs is movement.** Spreading, sinking and the flow each have
  a greatest speed fixed by a law (an eighth of the difference a step; an eighth of a radius
  a step; a 128th of a cell a step), and they are already at or near it. In one doubling:

| Time to double | The typical unit sinks | The water goes round a roll | Dissolved matter spreads about | Generations an hour on the GTX 1650, full world and small world |
|---|---|---|---|---|
| 3,090 steps | 0.75 of its radius | a 53rd of a round | 28 cells | 100 and 720 |
| 1,100 | 0.27 | a 150th | 17 cells | 285 and 2,000 |
| 307 | 0.075 | a 540th | 9 cells | 1,020 and 7,200 |
| 105 | 0.026 | a 1,570th | 5 cells | 2,980 and 21,000 |

  (Arithmetic: sinking 32 units a step against a radius of 131,072; a round of 165,000
  steps; the square root of a quarter of the steps; 87 and 616 steps a second.)
- **In nature the first three columns are thousands of radii, many rounds and the whole
  mixed layer.** Our world is already far short of that at the trial values. Shortening
  the generation moves it further: toward units that stay where they were born and feed on
  what spreads to them, as in a colony on a surface, and away from cells mixed through
  water.
- **Other numbers must move with it,** or their meaning changes: self-digestion and the
  leak of the store are rates a step, so a dead piece that is half gone in one doubling
  time at the trial values would last ten at a tenth of the generation; the heat that
  leaves at the surface must match the stronger light.
- **A unit holds less against its water.** At the trial values a unit holds what 100 cells
  of water hold of each element; at 10 times the dissolved matter, what 10 cells hold.

**The lead's leaning, to be tested and not yet set:** 3 times the trial values, a doubling
of about 1,000 steps. It triples what a run can show and keeps a third of the movement in
a generation. The constants are set once, from runs in the engine with the flow on.

**Corrected the same day.** The runs in the table above left self-digestion and the leak
of the store at their trial values, and the 3,090 steps of section 1 is from before law L7
existed. With laws L7 to L9 on and every rate scaled together, the unit of thirds alone,
not dividing, doubles in 3,150 to 3,900 steps at scale 1, in 1,030 to 1,290 at scale 3 and
in 320 to 350 at scale 10, once its store has filled (*run*: 6,000, 2,400 and 800 steps).
Filling the store from empty takes about one doubling time, during which it barely grows.
The table of what a generation costs in movement stands with these figures in place of its
first column.

**Agreed by Om, 4 Dec 2026:** the leaning above, 3 times the trial values. E020 runs all
three scales as written and tests this one against its rule; see the note added to E020.
