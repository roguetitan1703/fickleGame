# E025. A thousand living at the trial rate

**Written 5 Dec 2026, before it is run and before E023's last run (no flow) was read. Step
1. Nothing is built: one world is made and run with the engine of build B019 (law L5 as
corrected on 5 Dec), once that build is accepted.**

## The question

E022 and E023 gave this, at the two rates of self-digestion that meet choice 7's
criteria:

- The living gather where the flow leaves them at the surface. Under them the water still
  holds 0.12 to 0.63 of the dissolved matter of open water at the same depth, and the
  units in the layer below have empty stores. So the size is limited by light, through
  the shade of the units above.
- Where they are gathered, each column of the world carries about the same living matter
  whatever the flow: 277 and 284 thousand million a column at the rate 4608 with two
  rolls (two seeds, over 45 and 49 columns), 259 with four rolls (over 272 columns). At
  the trial rate 2304 with two rolls: 456 a column over 42 columns.
- So the number living is the number of columns the flow leaves occupied, times what
  light carries in a column: 155 and 304 with two rolls, 800 with four rolls at 4608.

If that reading is right it predicts a world not yet run: **the trial rate with four
rolls holds over a thousand living and meets the five criteria.** If the prediction
fails, the reading is wrong and the lead does not understand what sets the number.

It serves plan check 8 and the choice of the world step 2 starts in. It sets no constant.

## The run

World E as in E022 (504 by 504 cells, scale 3, temperature changing no rate, no scattered
light, the unit of thirds, division in equal halves at 315 thousand million, 16 units
placed between rows 4 and 60, seed 1), the rate of self-digestion **2304**, the flow of
**four rolls** as in E023's run S2 (`126,256,15,17,4`). 168,000 steps, a record every 100
and a save every 7,000, 4 threads.

It is run with the corrected law L5 part (b), so a dead piece is removed when its last
unit has gone. E022's and E023's worlds were run before the correction and kept their
dead as remains of 21 units. E024 measures what the correction does to two of those
worlds; if E024 shows the living changed by it, this run's predictions are read with
that beside them.

## What is read

E022's measures C2, C3 and C5 as written there, read at steps 154,000, 161,000 and 168,000
and over the last 14,000 steps (C1 and C4 are E022's for this rate: met, a doubling of
1,413 to 1,684 steps). Beside them:

- the number living and the living matter at every 7,000 steps, and the first step from
  which three marks 7,000 apart are within 1.10 of each other;
- the columns that hold the middle nine tenths of the living, and the living matter and
  the number living for each of those columns;
- the dissolved oxidised A in the top 16 rows by band of 42 columns, as a share of what
  the water started with;
- the store of the middle living unit in rows 0 to 15 and rows 16 to 47;
- divisions in the last 14,000 steps.

## The checks

| # | Check | Pass |
|---|---|---|
| 1 | The accounts | The three accounts of law L5 never change; no amount is negative |
| 2 | The counts agree | As check 3 of E022 |

There is no pass line for the question: the predictions are the test.

## Predictions, written before the run

Each names the figure it is carried from. All of those are from world E at scale 3, with
temperature changing no rate, no scattered light, division at 315 thousand million and
seed 1, run before the correction to law L5.

| What | Predicted | Carried from |
|---|---|---|
| Columns holding the middle nine tenths of the living at step 168,000 | 240 to 290 columns, between columns 100 and 400 | 272 columns (116 to 387) at 4608 with four rolls |
| Living matter for each of those columns | 380 to 480 | 456 at 2304 with two rolls; four rolls gave 0.93 of two rolls at 4608 (259 against 277) |
| Living matter in all | 100,000 to 140,000 | the two lines above |
| Number living | 1,200 to 2,000 | 6.5 a column at 2304 with two rolls, where two thirds were in the starved layer below; four rolls at 4608 had a fifth there |
| Level (three marks within 1.10) | at the last three marks, and first from some step between 56,000 and 112,000 | By the same measure, 4608: from 42,000 with four rolls and from 70,000 with two (seed 1; not by 84,000 in seed 2); 2304 with two rolls from 91,000 |
| C3 | under 0.01 | 0.0016 |
| C5: mean life | 11,000 to 15,000 steps, which is 7 to 10 doubling times | 13,024 steps at 2304 with two rolls; at 4608 the flow changed it by 3% |
| Divisions in the last 14,000 steps | 1,200 to 2,200 | the number living over the mean life |
| Oxidised A in the top 16 rows, the lowest band of 42 columns | 0.03 to 0.20 of the start; nowhere under 0.01 | 0.12 at 4608 with four rolls; 0.28 at 2304 with two; more living matter a column here than in the first |
| Store of the middle living unit, rows 0 to 15; rows 16 to 47 (4,096 is full) | 1,500 to 3,500; under 50 | 2,722 and 4 |
| Cost, as a lower bound | 80 minutes on 4 threads | 37 minutes for 84,000 steps with 5,650 pieces; here the dead are removed |

## What each outcome would mean

- **Over a thousand living, level, C2, C3 and C5 met, the living matter a column within
  the range.** The reading holds. The trial rate with four rolls is a world that meets
  choice 7's criteria with a population of the size note 88's reading asks for. It is the
  world the three too-easy ways are measured in, and the first candidate for the world
  step 2 starts in.
- **The living matter a column is right but the columns are far fewer.** The flow's
  gathering depends on the rate in a way the lead has not seen; the columns are then read
  at each save to see how.
- **The top rows run out of dissolved matter (under 0.01) and the stores there are full.**
  At this rate and width the population passes from a limit of light to a limit of an
  element. That is still within C2; the number living then follows the element and not
  the columns, and the reading is right only for the fast rate.
- **Not level by step 168,000.** The run is too short; it is run on.

## What this does not answer

Whether the two halves of the population exchange living units (the lineage table can
say; not read here). A wider world. Anything about a genome.

## Machine time

In the predictions.

## Result, 5 Dec 2026 (the engine of build B019, 87b33d3; the lead's run and reading)

One run, 4,563 seconds on 4 threads with another engine job beside it. Every figure is
from the saved records. Amounts in thousand millions.

**Checks 1 and 2 pass.** The accounts never changed; no amount was negative. `living`
equals what `fe units` counts in 25 of 25 saves. Pieces less living equals wastes less
regains less removals: 4,133 = 13,348 − 1,215 − 8,000.

**The trial rate with four rolls holds 1,361 living at step 168,000 and meets C2, C3 and
C5** (C1 and C4 are E022's for this rate, met).

| Step | Pieces | Living | Living matter | Removals so far |
|---|---|---|---|---|
| 28,000 | 1,475 | 1,285 | 136,127 | 0 |
| 42,000 | 2,763 | 1,544 | 145,449 | 0 |
| 84,000 | 5,403 | 1,434 | 130,865 | 1,113 |
| 126,000 | 5,555 | 1,357 | 126,268 | 4,462 |
| 154,000 | 5,482 | 1,356 | 126,343 | 6,855 |
| 161,000 | 5,479 | 1,362 | 126,438 | 7,442 |
| 168,000 | 5,494 | 1,361 | 126,045 | 8,000 |

- **C2:** 1.003 at the last three marks; no division refused. By the measure it is level
  from step 28,000; it falls slowly from 145,687 at step 36,700 and stays within 1% from
  step 112,000.
- **C3:** 0.0011.
- **C5:** mean living 1,358, wastes 1,272, regains 117 in the last 14,000 steps: a mean
  life of 14,949 steps (`fe observe`: 14,993), which is 8.9 to 10.6 doubling times.
- **Where they are.** Columns 90 to 414, the middle nine tenths in columns 110 to 393
  (284 columns), with the fewest in the middle where the surface water parts. Living
  matter a column by 42 columns, from column 84: 368, 456, 385, 296, 280, 389, 461, 366;
  388 over the 284 columns. 454 living in rows 0 to 15, 897 in rows 16 to 47, 10 below.
- **What limits it.** The store of the middle living unit is full (4,096) in rows 0 to 15
  and 4 in rows 16 to 47. Oxidised A in the top 16 rows by 42 columns, as shares of the
  start: 0.90, 0.77, 0.19, 0.11, 0.045, 0.026, 0.029, 0.043, 0.11, 0.20, 0.78, 0.90. So
  the top layer is short of an element (full stores, thin water) and the layer below is
  short of light (empty stores). At the rate 4608 with the same flow the top layer's
  stores were a sixth full and the water held 0.12 to 0.34.
- **The dead.** 8,000 removed; 4,133 pieces not living at the end, the middle one holding
  496 units. The number of pieces is level at about 5,500 from step 84,000.

### The predictions

| What | Predicted | Seen | |
|---|---|---|---|
| Columns holding the middle nine tenths | 240 to 290, between columns 100 and 400 | 284, columns 110 to 393 | Right |
| Living matter for each of those columns | 380 to 480 | 388 | Right |
| Living matter in all | 100,000 to 140,000 | 126,045 | Right |
| Number living | 1,200 to 2,000 | 1,361 | Right |
| Level at the last three marks | yes | 1.003 | Right |
| First level from a step between 56,000 and 112,000 | | from 28,000 by the measure | **Wrong**, earlier |
| C3 under 0.01 | | 0.0011 | Right |
| Mean life 11,000 to 15,000 steps, 7 to 10 doubling times | | 14,949 steps, 8.9 to 10.6 | Right in steps, at the top of the range |
| Divisions in the last 14,000 steps: 1,200 to 2,200 | | 1,157 | **Wrong**, by 43 |
| Oxidised A in the top 16 rows, lowest band: 0.03 to 0.20, nowhere under 0.01 | | 0.026 | Wrong by a little; nowhere under 0.01 |
| Store of the middle living unit, rows 0 to 15: 1,500 to 3,500; rows 16 to 47: under 50 | | 4,096 (full); 4 | **Wrong** for the top layer |
| Cost: 80 minutes, as a lower bound | | 76 minutes | 4 minutes under the bound |

Seven right and five wrong of twelve (three of the five by little); the four that carry
the question (columns, living matter a column, living matter, number living) are right.

### What it means, by the list written beforehand

The first outcome: **the reading holds.** The number living is the columns the flow leaves
occupied times what a column carries. The trial rate with four rolls meets choice 7's
five criteria and the sixth of plan check 8 (at least a thousand living). It is the world
the three too-easy ways are measured in (E026), from this run's save at step 168,000, and
the first candidate for the world step 2 starts in.

One thing the list named as another outcome is partly there: the top layer here is short
of an element, not of light. The world sits between the two kinds of plan check 8: light
limits the layer below, an element the layer on top. That is within C2.

### Done differently from what was written

The run was started before build B019 was accepted, when the builder's 29 case outputs
had been found equal to the lead's program, to use an idle slot of the machine. If the
lead's own tests of the merged build fail, the run is repeated.
