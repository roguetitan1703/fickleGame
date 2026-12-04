# E028. Does a line whose units stick together hold the source?

**Written 5 Dec 2026, before anything is built or run. Step 1. Build plan B021 (adhesion
among the levels `fe change` can give; bonds in `fe units`).**

## The question

E026's marked run showed that in the settled world a line lasts only if it starts where
the surface water parts, and that the unchanged unit cannot keep its place there: the 10
and 16 marked units in that place had no and one descendant there 42,000 steps later.
Twice the water did no better at that place.

Om asked on 4 Dec whether units carried away and pushed under cannot move to get out, and
whether those that can should then be the ones that breed. A unit has no movement of its
own (pushing is a later law, not written). Two things in the laws as they stand do change
where a unit ends up: its weight, from what it is made of, and whether it sticks to the
units it touches (law L3). The lighter kind was tried in E026 (building mostly C) and did
not hold the top layer. Sticking has not been tried in a settled world. In stage F of
E014, a young world of joined daughters kept 495 of 496 units living at step 14,000
against 341 unjoined, which the lead predicted the other way and did not explain.

**In the settled world of E025, does a line whose units stick together keep its place
where the surface water parts, and does it take over from the unit that does not stick?**

It serves plan check 10: the choice of the world step 2 starts in, which levels the genome
is given, and whether a law of a unit moving itself is needed before step 2.

## What is built

By build plan B021, in the engine: `fe change --adh F,B`, and the columns `adh_f`, `adh_b`
and `bonds` in `fe units`. No law changes.

## The world and the runs

E025's save at step 168,000 (the trial rate 2304, four rolls), as in E026. Each run goes
on for 42,000 steps with a record every 100 steps and a save every 7,000.

| Run | The changed eighth |
|---|---|
| S0, S1 | **Sticking:** adhesion 1,024 on both halves (`--adh 1024,1024`), in the units of phase 0 and of phase 4 (`--every 8`) |

By law L3 a bond forms only where both facing halves have adhesion above 0, so a changed
unit bonds to changed units only: its sister at division, and other changed units it
comes to touch. The marked runs M0 and M1 of E026 list the same units in the same world
and are the comparison; they are not run again.

## What is read

At each of the seven saves, beside the marked run of the same phase:

- the living descendants of the listed units and their built matter, in three places (the
  top 16 rows of columns 210 to 293; the top 16 rows elsewhere; below row 16);
- of the living changed units, how many are in a bond, and the sizes of the joined groups
  (the greatest and the middle one);
- the changed kind's share of the living and of the living matter.

And over the run: the accounts; the living matter of the whole world at each save; the
number of bonds; the moves cut short; the mean life; the founders of the living at the
end by where they were at the start, as for M0.

## The checks, each with its pass line

| # | Check | Pass |
|---|---|---|
| 1 | The accounts, in both runs | The three accounts of law L5 never change; no amount is negative |
| 2 | The change did only what was asked | At the start the changed units are those M0 and M1 list, hold adhesion 1,024 on both halves and no bond; nothing else differs from E025's end save |
| 3 | Only changed units are in bonds | At every save no unit with adhesion 0 has a bond |

**The reading, fixed now.** Sticking **holds the source** if at step 210,000 the changed
kind has at least 5 living units in the top 16 rows of columns 210 to 293 in both runs
(the marked units have 0 and 1). It is **a gain** if the changed kind has more living
descendants than the marked run of the same units at every save from step 182,000 in both
runs. Both are reported whatever they are; neither is a verdict on whether adhesion is
"too easy", which this experiment does not test.

## Predictions, written before the build

The lead's confidence is low. No worked figure of law L3 exists at this world's size: the
law's page works a ring and a clump of seven at test constants. What is carried is named.

| What | Predicted | Carried from |
|---|---|---|
| Checks 1 to 3 | pass | |
| Daughters join | at step 175,000 over half of the living changed units are in a bond | law L3: touching halves that both adhere bond; sisters touch at division (law L10) |
| Holds the source | yes in both runs: 5 or more units in that place at the end | a joined group that lies across the place where the water parts is pulled both ways and stays; a single unit is carried off at 0.000119 of its distance a step (E027's worked rate) |
| A gain | yes in both runs; 1.5 to 6 times the marked run's living descendants at the end | stage F's F7: 495 living against 341 at step 14,000, in a young world |
| Where the changed kind is at the end | more of it in the top 16 rows than the marked run's 8 and 17 units | the same |
| The greatest joined group at the end | 8 to 60 units | F7: 496 pieces, 580 bonds, at most 5 bonds on a piece, in a world of joined units only |
| Sinking | joined groups are found below row 48 more often than single units (over a tenth of the changed living, against 10 of 1,361) | law L2: a clump sinks faster than its pieces singly |
| Cost, as a lower bound | 22 minutes a run on 4 threads | 19 to 21 minutes in E026; bonds add work |

## What each outcome would mean

- **Holds the source and gains.** A level the laws already carry lets a line win a place.
  Heredity then has a way to answer the flow without a new law, and the genome's level of
  adhesion matters from the first generation. Whether a world where the first thing
  selected is sticking together is the world wanted for step 2 goes to plan check 10 and
  to Om.
- **Gains but does not hold the source.** Joined units do better on the way out (as twice
  the water did) and the line still ends. The place is then not held by anything a unit
  has, and a law of a unit moving itself comes forward in the plan.
- **Neither.** The same, and stage F's young world is explained by something else.
- **Joined groups sink out of the light.** Sticking costs the light; the trade is then
  read from the rows the groups end in.

## What this does not answer

Adhesion on one half only, or weaker. A unit that moves itself. What a genome would do
with the level. Whether adhesion is charged enough for what it gives (law L9 limits it by
what the surface is made of; no test of that here).

## Machine time

In the predictions.

## Result, 5 Dec 2026 (the engine of build B021; the lead's runs and reading)

Two runs of 42,000 steps from E025's save at step 168,000, 24 and 20 minutes on 4 threads.
Every figure is from the saved records and the saves' lists of bonds.

**Checks 1 to 3 pass.** The accounts never changed and no amount is negative. At the start
every piece equals the marked run's in every column but adhesion; the 171 and 170 units
with adhesion are exactly the listed ones and none has a bond. At no save does a unit
without adhesion have a bond.

**By the reading fixed beforehand: sticking is a gain in both runs and holds the source in
neither.**

Living descendants of the listed units (the sticking run beside the marked run of the same
units), and of those the units in the top 16 rows of columns 210 to 293:

| Step | S0 | M0 | S0 at the source | M0 at the source | S1 | M1 | S1 at the source | M1 at the source |
|---|---|---|---|---|---|---|---|---|
| 168,000 | 171 | 171 | 10 | 10 | 170 | 170 | 16 | 16 |
| 182,000 | 257 | 176 | 5 | 6 | 163 | 159 | 7 | 6 |
| 189,000 | 322 | 167 | 2 | 5 | 120 | 104 | 9 | 5 |
| 196,000 | 404 | 117 | 0 | 0 | 68 | 61 | 5 | 3 |
| 203,000 | 450 | 83 | 0 | 0 | 69 | 43 | 1 | 1 |
| 210,000 | 560 | 69 | 0 | 0 | 73 | 40 | 0 | 1 |

**What else happened, which the fixed reading does not name.**

- **In S0 the sticking kind took the outer end of the population and kept it.** In the top
  16 rows of columns 84 to 125 (where water arrives from the far source) it held 7 of 49
  units at the start, 42 of 46 at step 189,000 and 40 of 41 at the end. In S1 it had 3 of
  49 there at the start and none by step 189,000.
- **That hold is one joined body from one founder.** At step 210,000 S0's greatest joined
  group has 883 pieces, 536 of them living, in rows 1 to 43; all 536 descend from a
  single unit of step 168,000. The next groups have 38, 32, 26 and 21 pieces. In S1 the
  greatest group has 50 pieces. A group keeps its dead members: 347 of the 883 are under
  the living line and still joined.
- **The world holds more with it.** S0 ends with 1,715 living and 173,039 of living matter
  against 1,378 and 126,017 in the marked world, and still rising. S1 ends at 1,360 and
  125,951.
- Nearly every living sticking unit is in a bond from step 182,000 (255 of 257; 156 of
  163). The most bonds on one piece is 6.
- No joined group sank out: no living sticking unit is below row 48 at the end of either
  run.
- 112,486 moves were cut short in S0 against 15,788 in the marked run (15,016 in S1): the
  large group is pressed.

### The predictions

| What | Predicted | Seen | |
|---|---|---|---|
| Checks 1 to 3 | pass | pass | Right |
| Daughters join: over half the living changed units in a bond at 175,000 | | 145 of 189; 125 of 171 | Right |
| Holds the source in both runs (5 or more units there at the end) | yes | 0 and 0 | **Wrong** |
| A gain in both runs | yes | yes | Right |
| ... 1.5 to 6 times the marked run's living descendants at the end | | 8.1 times and 1.8 times | Right in one run, above the range in the other |
| More in the top 16 rows than the marked run's 8 and 17 | | 209 and 29 | Right |
| The greatest joined group at the end: 8 to 60 units | | 883 and 50 | **Wrong** in one run |
| Joined groups sink: over a tenth of the changed living below row 48 | | none in either run | **Wrong** |
| Cost: 22 minutes a run, as a lower bound | | 23.6 and 20.3 | One run under the bound |

### What it means, by the list written beforehand

The second outcome, with something the list did not name. **Sticking gains and does not
hold the place where the surface water parts**: there the joined units were carried off
as the single ones were. But at the outer end of the population, where the flow presses
units inward and fresh water arrives, one founder's joined descendants became a body of
883 pieces that held nearly every place there over the last 21,000 steps and was still
growing. Twice the water
took the same place in E026 (29 of 29 units in run W0), and in both cases only the phase
that began with 7 units there did it.

So: a level the laws already carry does let a line keep a place, but not the place where
most lines start, and by growing into one body, not by staying put. Whether the genome is
given adhesion from the first generation, and whether a law of a unit moving itself is
needed before step 2, go to plan check 10 with this and E027. One thing is new for the
plan and is said to Om: this is the first body of many joined units that arose and lasted
in a settled world, from one unit, with nothing but division and adhesion.

### Done differently from what was written

Nothing. The sizes of joined groups were read from the saves' bond lists with a script of
the lead's, since `fe units` gives only the number of bonds on a piece.
