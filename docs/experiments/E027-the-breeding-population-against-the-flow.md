# E027. The breeding population against the flow's numbers

**Written 5 Dec 2026, before anything is run. Step 1. Nothing is built: four worlds are
made and run with the engine as it stands (build B020), and read with the lead's
scripts.**

## The question

E026's marked run showed that in E025's world (the trial rate, four rolls) every unit
living after 42,000 steps descends from 81 of the 1,361 living at the start, 58 of them
within 42 columns of the one place inside the population where the surface water parts.
Research note 90 gives the reason in a simpler system (Plummer and others 2019, read by
the lead): where a flow has a source at the surface, the lines that last are those within
a short length of it, and that length grows as the flow's rate of parting falls.

The size that selection works with is then the breeding population and not the number
living. Choice 7's search already takes the flow's numbers among those it searches (plan
check 8). So before that search is designed:

**At the trial rate, how does the number of units whose lines last change with the number
of rolls and the speed of the flow, and does the world still meet the criteria?**

It serves plan check 9 and the design of choice 7's search. It sets no constant.

## What the law of circulation gives for each world (worked from the law, not from a run)

Law L11's stream function gives the flow across the top row of cells as
`il x (cw - il) x 65,025 >> cs` in the flow's units, where `il` is the distance in cells
from the roll's edge, and a piece is carried `1 / 2^21` of a cell a step for each unit.
Next to a roll's edge that is a speed of `cw x 65,025 >> cs` units for each cell of
distance, so the surface parts (or meets) there at a steady rate:

| World | `--flow` | Rolls | Greatest surface speed, cells a step | Rate of parting at a source, a step | Steps for a unit's distance from the source to grow by e |
|---|---|---|---|---|---|
| E025's, for comparison | `126,256,15,17,4` | 4 | 0.0038 | 0.000119 | 8,400 |
| A | `63,256,14,17,4` | 8 | 0.0019 | 0.000119 | 8,400 |
| B | `63,256,15,17,4` | 8 | 0.0009 | 0.000060 | 16,800 |
| C | `126,256,17,17,4` | 4 | 0.0009 | 0.000030 | 33,500 |
| D | `252,256,48,17,4` | none | 0 | 0 | never |

(E022's world of two rolls, `252,256,16,17,4`, has the same rate of parting as E025's and
its only sources at the two ends of the world, far from its one patch of units.)

In E025's world the median age of a unit at division in the settled population is about
5,600 steps, which is a doubling at a rate of 0.000124 a step: the top layer near the
source grows as fast as the flow stretches it. With four rolls the sources are at columns
0 and 252 and the surface water meets at 126 and 378. With eight rolls the sources are at
0, 126, 252 and 378 and the water meets at 63, 189, 315 and 441.

## The runs

World E at scale 3 as in E025 (504 by 504 cells, temperature changing no rate, no
scattered light, the unit of thirds, division in equal halves at 315 thousand million, 16
units placed between rows 4 and 60, seed 1), the rate of self-digestion 2304, with each
of the four flows above. 126,000 steps each, a record every 100 and a save every 7,000, 4
threads.

## What is read

For each world, from its saved records:

- the number living and the living matter at every 7,000 steps, and whether the last
  three marks (112,000, 119,000, 126,000) are within 1.10;
- C3 and the mean life over the last 14,000 steps, and the median age at division;
- the columns that hold the middle nine tenths of the living, and the living matter for
  each of those columns;
- **the breeding population, in raw form:** of the units living at step 84,000, how many
  have a living descendant at step 126,000; where those were (top 16 rows or below, and
  by band of 42 columns); how many founders half the living at the end come from; and the
  chance that two units living at step 126,000 share an ancestor among the units of step
  84,000. The same for E025 between steps 84,000 and 126,000, for comparison on the same
  span.

## The checks

| # | Check | Pass |
|---|---|---|
| 1 | The accounts | The three accounts of law L5 never change; no amount is negative |
| 2 | The counts agree | `living` in the record equals what `fe units` counts in every save |

There is no pass line for the question: the predictions are the test.

## Predictions, written before the runs

The lead's confidence is low throughout: the reason is taken from a paper about a flow
too weak to move the density, and ours piles units up. Each prediction names what it is
carried from. All of those are from world E at scale 3, the rate 2304, seed 1.

| World | What | Predicted | Carried from |
|---|---|---|---|
| A | Columns holding the middle nine tenths of the living | over 400 | four places where the water meets, each gathering from 63 columns on either side; E025's two gathered 284 columns |
| A | Living matter for each of those columns | 350 to 480 | 388 in E025 (light, through shade) |
| A | Number living | 1,500 to 2,600 | the two lines above at E025's 93 thousand million a unit |
| A | Founders with living descendants after 42,000 steps | 150 to 330 | 58 at E025's one inner source; four sources here at the same rate of parting, each with half the width to draw from |
| A | Chance that two living share a founder | 0.012 to 0.035 | 0.059 to 0.069 in E025, over four sources that do not exchange lines |
| B | Founders | 1.2 to 1.8 times A's | the source length goes with one over the square root of the rate of parting (1.41) |
| B | Number living | within 0.8 to 1.2 of A's | the same light |
| C | Founders | 110 to 220 | 81 in E025; twice the source length; the same number of sources |
| C | Level at the last three marks | not predicted | a slow flow gathers units slowly; E023's world without flow was still spreading at step 84,000 |
| D | Level at the last three marks | no | the same |
| D | Founders, as a share of the units of the top 16 rows at step 84,000 | over a third | no flow carries a line out of the light; only crowding does |
| all | Mean life | 11,000 to 17,000 steps | 14,949 in E025; E023 found the flow changes it by a few parts in a hundred |
| all | Cost, as a lower bound | 55 minutes a run on 4 threads | 76 minutes for 168,000 steps in E025; A and B hold more pieces |

## What each outcome would mean

- **Founders rise with more rolls and with a slower flow, and the criteria still hold.**
  The breeding population can be set by the flow's numbers that the search already has.
  Choice 7's search then carries the breeding population as a measure, and the world step
  2 starts in is chosen with it.
- **Founders stay near 80 whatever the flow.** The cause is not the source length. The
  lead then reads the lines themselves (how far a line moves, where it ends) before
  anything else is tried.
- **A world without flow has a large breeding population but does not settle.** The flow
  is what settles the world and what narrows its breeding; the trade is then measured,
  not assumed.
- **A world fails the criteria** (not level, or lives too long or too short). It is not
  a candidate, whatever its breeding population.

## What this does not answer

A wider world, or a flow that changes with time (neither is proposed here: the second
would be a change to law L11). Whether the measure should be the established effective
population size with a stated generation time (note 90, items 16 and 17: not yet read by
the lead at the source). How large a breeding population the law of heredity needs.

## Machine time

In the predictions.

## Result, 5 Dec 2026 (the engine of build B020; the lead's runs and reading)

Four worlds of 126,000 steps, 51 to 71 minutes each on 4 threads with other jobs beside
them. Every figure is from the saved records. Amounts in thousand millions.

**Checks 1 and 2 pass in all four.** The accounts never changed; no amount is negative;
`living` equals what `fe units` counts in 19 of 19 saves of each world.

| World | Rolls | Rate of parting, a step | Living at 126,000 | Living matter at 112,000, 119,000, 126,000 | Mean life, steps | Median age at division |
|---|---|---|---|---|---|---|
| E025's | 4 | 0.000119 | 1,357 | 126,268 at 126,000; level since 28,000 | 14,993 | 5,869 |
| A | 8 | 0.000119 | 2,208 | 197,322; 197,634; 197,847 (1.003) | 15,287 | 6,554 |
| B | 8 | 0.000060 | 2,377 | 201,858; 201,986; 201,973 (1.001) | 15,612 | 5,568 |
| C | 4 | 0.000030 | 2,372 | 202,053; 202,447; 202,460 (1.002) | 15,660 | 6,132 |
| D | none | 0 | 2,197 | 190,896; 198,682; 202,854 (1.063, still rising) | 16,366 | 5,216 |

C3 (matter not living) is 0.0009 to 0.0011 in all four. In all four the living fill the
width (columns 24 to 480) at 435 to 447 of living matter a column, with 726 to 751 units
in the top 16 rows and about twice that below; E025's world filled 284 columns with 454
in the top 16 rows. Under the top layer of worlds B and C the water holds 0.075 to 0.126
of the dissolved matter it started with, in every band.

**The breeding population, steps 84,000 to 126,000:**

| World | Living at 84,000 | With living descendants at 126,000 | As a share of the units of the top 16 rows | Chance two living share one | Half the living come from | Greatest line |
|---|---|---|---|---|---|---|
| E025's | 1,434 | 81 | 0.18 | 0.0515 | 6 | 164 |
| A | 2,128 | 133 | 0.18 | 0.0205 | 18 | 124 |
| B | 2,317 | 160 | 0.22 | 0.0085 | 45 | 48 |
| C | 2,286 | 166 | 0.22 | 0.0069 | 58 | 33 |
| D (not yet at its steady size) | 1,553 | 118 | 0.22 | 0.0173 | 35 | 189 |

- In A the founders sit at the four places where the water parts (11 to 17 in each band
  of 42 columns beside a source, 3 or 4 in each band where the water meets), as the law's
  geometry says. In C they sit in every band (9 to 21), and 6 of them were below row 16.
- No unit below row 48 left a line in any world, and in A, B and D none below row 16.
- D's greatest line (189 units) is the one that filled the last empty stretch of the
  surface, between steps 84,000 and 126,000.

### The predictions

| World | What | Predicted | Seen | |
|---|---|---|---|---|
| A | Columns holding the living | over 400 | the whole width | Right |
| A | Living matter a column | 350 to 480 | 435 | Right |
| A | Number living | 1,500 to 2,600 | 2,208 | Right |
| A | Founders | 150 to 330 | 133 | **Wrong**, under |
| A | Chance two share a founder | 0.012 to 0.035 | 0.0205 | Right |
| B | Founders | 1.2 to 1.8 times A's | 1.20 times | Right, at the edge |
| B | Number living | 0.8 to 1.2 of A's | 1.08 | Right |
| C | Founders | 110 to 220 | 166 | Right |
| C | Level | not predicted | level (1.002) | |
| D | Level at the last three marks | no | 1.063 by the measure, and still rising | **Wrong** by the measure |
| D | Founders as a share of the top 16 rows | over a third | 0.22 | **Wrong** |
| all | Mean life | 11,000 to 17,000 steps | 15,287 to 16,366 | Right |
| all | Cost, as a lower bound | 55 minutes | 59, 71, 71 and 51 | D was 4 minutes under |

Eight right and four wrong of twelve.

### What it means, by the list written beforehand

The first outcome: **the founders rise with more rolls and with a slower flow, and the
worlds still settle.** The number of units that leave a line moves less than how evenly
the living are shared among them: about a fifth of the top layer leaves a line in every
world, but half the living come from 6 founders in E025's world and from 58 in C. The
chance that two living units share a founder falls from 0.052 to 0.007, mostly with the
rate of parting (halved in B against A: 0.0205 to 0.0085; quartered in C against E025's:
0.0515 to 0.0069).

The slower worlds also hold more: 2,370 living against 1,361, because the living spread
over the whole width instead of piling where the water meets. What a column carries is
the same (light, through shade).

A world without flow reaches the same size but took over 126,000 steps to fill the
surface, against about 60,000 with a slow flow. The slow flow is what spreads the first
units.

So the breeding population can be set by the flow's numbers, which choice 7's search
already has, and world C (four rolls at a quarter of E025's speed) is the candidate for
the world step 2 starts in. It is from one seed; a second seed of C is run before plan
check 10 chooses.

### Done differently from what was written

Worlds B and D were to follow A and C in one machine slot. A stop of the lead's did not
take, so they ran in the second slot from 20:12, beside builders' jobs. The run script
was edited while worlds C and B were running, and their logs end with a garbled line and
a false "exit 127"; each world's end file equals its save at step 126,000 and both pass
the checks.

## Added 5 Dec 2026: world C from a second seed (run after the result above was written)

The same world from seed 2, 126,000 steps, 71 minutes. Checks 1 and 2 pass.

| | Seed 1 | Seed 2 |
|---|---|---|
| Living at 126,000 | 2,372 | 2,364 |
| Living matter at 112,000, 119,000, 126,000 | 202,053; 202,447; 202,460 (1.002) | 202,082; 202,182; 202,331 (1.001) |
| C3 | 0.0011 | 0.0010 |
| Mean life, steps | 15,660 | 15,788 |
| Median age at division | 6,132 | 6,362 |
| Units in the top 16 rows | 751 | 748 |
| With living descendants after 42,000 steps | 166 | 181 |
| Chance two living share one | 0.0069 | 0.0068 |
| Half the living come from | 58 founders | 60 |
| Greatest line | 33 | 49 |
| Dissolved matter under the top layer, as a share of the start, by band | 0.075 to 0.126 | 0.071 to 0.119 |

The two seeds agree on every figure read. In seed 2 the living matter passes 200,000 at
step 84,000; in seed 1 at step 63,000.

## Added 5 Dec 2026, before it is run: world C carried on for a second span

World C has been level for about 60,000 steps (seed 1) and 42,000 (seed 2). The
experiments of step 2 run for many times that. So seed 1 is carried on from its end
(step 126,000) for 126,000 more steps, with the same records, on the engine of build B021
(which changes no law). No code is written for it. It serves plan check 10's choice of
world; the check is filed before this is read, and is revised if this fails.

**First, read from the saves already there** (no new run): how the founders thin out with
the length of the span, all spans ending at step 126,000.

| Span, steps | Seed 1: with living descendants | Chance two living share one | Half the living from | Seed 2: with living descendants | Chance | Half from |
|---|---|---|---|---|---|---|
| 21,000 | 289 | 0.0047 | 77 | 306 | 0.0046 | 78 |
| 35,000 | 185 | 0.0062 | 64 | 203 | 0.0062 | 64 |
| 42,000 | 166 | 0.0069 | 58 | 181 | 0.0068 | 60 |
| 49,000 (three mean lives) | 155 | 0.0076 | 52 | 168 | 0.0073 | 55 |
| 63,000 | 137 | 0.0088 | 43 | 126 | 0.0161 | 30 |

Over 49,000 steps, 152 and 165 of the founders were in the top 16 rows and 3 and 3 in
rows 16 to 47 (of 1,543 and 1,464 living there). The spans of 63,000 steps start while
the surface was still filling (in seed 2 one line of 180 filled the last stretch), so
they are not the settled world. In seed 1 the chance rises by about 0.0007 for each 7,000
steps past the first 21,000.

**Checks:** 1 and 2 as before (the accounts; `living` equal to what `fe units` counts at
every save).

**Predictions** (the lead's; carried from the table above and from seed 1's last 60,000
steps):

| What | Predicted |
|---|---|
| Checks 1 and 2 | pass |
| Living at every save from 133,000 to 252,000 | 2,300 to 2,450 |
| Living matter at every save | within 1.02 of 202,460 either way |
| Mean life over the last 14,000 steps | 15,000 to 16,500 |
| C3 at the end | under 0.002 |
| Founders of step 126,000 with living descendants at 168,000 (42,000 steps) | 150 to 195 |
| ... and the chance two living share one | 0.006 to 0.008 |
| Founders of step 126,000 with living descendants at 252,000 (126,000 steps) | 70 to 120 |
| ... the chance two living share one | 0.011 to 0.022 |
| ... half the living from | 18 to 34 founders |
| Dissolved matter under the top layer, as a share of the start, by band, at the end | 0.06 to 0.13 |
| Cost, as a lower bound | 71 minutes on 4 threads |

**What each outcome would mean.** Level and the founders as predicted: world C is steady
over the span a first experiment of step 2 needs, and the rate at which lines are lost is
known for it. A slow drift (the living matter leaving the band, or the water under the
top layer falling at every save): the world is not yet at its steady state and the choice
of plan check 10 is revised before step 2 uses it. The chance rising much faster than
predicted: a few lines are taking the world over without heredity, and the reason is
found from where they are before anything else is done.

## Added 5 Dec 2026: what the column "median age at division" is

It is the age of the piece that divided, as `fe observe` prints it. The front daughter
keeps the parent's step of making (law L10), so it is not the time since the last
division. From the events, over steps 84,000 to 126,000, the time between divisions in
world C is 1,486 steps at the median and 2,996 at the mean (seed 2: 1,497 and 3,070); in
E025's world over its last 42,000 steps 1,748 and 3,562. Of world C's 6,014 divisions in
that span, 4,393 were by pieces that had divided before. Research note 90 (the lead's
addition of 5 Dec) has the rest.

## Result of the second span, 5 Dec 2026 (world C, seed 1, steps 126,000 to 252,000)

One run of 126,000 steps from world C's end, 72.6 minutes on 4 threads beside other jobs,
on the engine of build B021. Every figure is from the saved records.

**Checks 1 and 2 pass.** The five accounts never changed; no amount is negative; `living`
equals what `fe units` counts in 19 of 19 saves.

**The world is level in size.** Living at the 18 saves from 133,000: 2,338 to 2,386.
Living matter at the saves: 202,780 to 203,505 (the greatest at any record 203,607). Mean
life over the last 14,000 steps 15,636. C3 0.00099. Time between divisions over the last
42,000 steps: median 1,458, mean 2,670.

**The lines are not level.** The founders of step 126,000, read at three later steps, and
two other spans of the same lengths:

| Span | Steps | With living descendants | Chance two living share one | Half the living from | Greatest line |
|---|---|---|---|---|---|
| 126,000 to 168,000 | 42,000 | 157 | 0.0075 | 53 | 36 |
| 203,000 to 252,000 | 49,000 | 139 | 0.0088 | 44 | 46 |
| 126,000 to 210,000 | 84,000 | 105 | 0.0153 | 24 | 106 |
| 168,000 to 252,000 | 84,000 | 107 | 0.0153 | 23 | 104 |
| 126,000 to 252,000 | 126,000 | 75 | 0.0323 | 11 | 192 |

- **Of the 75 founders over 126,000 steps, 70 are pieces that are still living as the
  same piece at the end** (the upper daughter at every division, law L10), and their
  lines hold 2,326 of the 2,372 living.
- **They sit where the surface water parts.** World C has two such places, at columns 0
  and 252. The four bands of 42 columns beside them hold 46 of the 75 founders and 2,059
  of the 2,372 descendants; the other eight bands hold 29 founders and 313. The twelve
  greatest lines (56 to 192 units) all start within 18 columns of column 0 or 252, in
  rows 1 to 4, and their living members lie 20 to 75 columns downstream.
- All 75 were in the top 16 rows. The oldest piece that divided in the last 42,000 steps
  was made at step 25.

### The predictions

| What | Predicted | Seen | |
|---|---|---|---|
| Checks 1 and 2 | pass | pass | Right |
| Living at every save | 2,300 to 2,450 | 2,338 to 2,386 | Right |
| Living matter at every save | within 1.02 of 202,460 | 202,780 to 203,505 | Right |
| Mean life over the last 14,000 steps | 15,000 to 16,500 | 15,636 | Right |
| C3 at the end | under 0.002 | 0.00099 | Right |
| Founders over 42,000 steps; the chance | 150 to 195; 0.006 to 0.008 | 157; 0.0075 | Right |
| Founders over 126,000 steps | 70 to 120 | 75 | Right, at the edge |
| ... the chance two living share one | 0.011 to 0.022 | 0.0323 | **Wrong**, above |
| ... half the living from | 18 to 34 founders | 11 | **Wrong**, under |
| Dissolved matter under the top layer, by band | 0.06 to 0.13 of the start | 0.085 to 0.140 | Above the range in four bands |
| Cost, as a lower bound | 71 minutes | 72.6 | Right |

### What it means, by the list written beforehand

Two outcomes at once. The world is steady in size over the span a first experiment of
step 2 needs. And the third outcome: the chance rose faster than predicted, and "the
reason is found from where they are before anything else is done". It is found. **World C
still has the belt of E025's world, four times slower.** Over 42,000 steps the founders
are in every band, which is what plan check 10 read. Over 126,000 steps the lines that
are left are those of about 70 pieces that hold the top rows at the two places where the
surface water parts, each of them the upper daughter at every one of its divisions. The
lead's steady rate of 0.0000001 a step (research note 90) was read from spans too short
to show it: the chance is 0.0075, 0.0153 and 0.0323 at 42,000, 84,000 and 126,000 steps,
doubling each time.

Two things make such a piece: the flow has places that are sources for ever (law L11 is a
flow that does not change in time), and a unit never turns, so the daughter set above
stays above (E029). Law L11's page names both as not yet included. Plan check 10's choice
of world is read again at plan check 11, with E029.
