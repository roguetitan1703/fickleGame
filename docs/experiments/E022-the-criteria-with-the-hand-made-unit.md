# E022. Choice 7's criteria read with the hand-made unit, at four rates of self-digestion

**Written 5 Dec 2026, before anything is built or run. Step 1. It follows E021 and plan
check 7.**

## The question

Choice 7 (`docs/spec/07-budget-death-harshness.md`, part four) says how harsh the world is
to be: five criteria, stated before any search, met together by the starting unit in a
world with mutation off. It also says nobody has shown they can be met together.

E021 showed that the unit lives on a thin margin of light, and plan check 7 found that the
trial rate of self-digestion is 10 to 20 times faster against growth than the evidence in
note 81. So:

**Is there a rate of self-digestion at which the hand-made unit of thirds meets the five
criteria together, every other constant at its trial value?**

It serves: plan check 7, decision 5. It does not set the constants: choice 7 sets them
with the starting genome, in step 2. It gives that search its range, and it makes the
recorder measure the criteria.

## What is built

By build plan B018, in the recorder only: the number of living pieces (built matter over
a thousand million) in each record; a line each time a piece falls to that amount or
under it (`waste`) or comes back over it (`regain`); and the figures below in
`fe observe`. No law changes and nothing in the step changes.

## The grid, declared beforehand

The rate of self-digestion (`--kd`, at scale 3): **144, 576, 2304, 4608.**

- 2304 is the trial value: a unit with an empty store loses half its matter in about 950
  steps, 0.7 of its doubling time.
- 144, a sixteenth of it: half in about 11 doubling times, the middle of what note 81
  gives for the return of dead matter (5 to 10% a day where growth is a doubling a day).
- 576 lies between them.
- 4608 is twice the trial value. It is in the grid because the criterion for turnover may
  ask for more death, not less.

Everything else is as E021: world E (504 by 504 cells, two rolls), scale 3, temperature
changing no rate, no scattered light, the unit of thirds, the store's leak at its trial
value.

## The runs

For each rate:

- **Part 1, gain by depth.** 64 units that never divide, placed between rows 4 and 500,
  seeds 1 and 2, 4,000 steps. Built matter at step 4,000 over step 2,000, and at step
  2,000 over step 0, by band of 32 rows.
- **Part 2, a population to its steady size.** 16 units dividing in equal halves at 315
  thousand million, placed between rows 4 and 60, seed 1, 84,000 steps (three times Q3 of
  E021), a save every 7,000.

A rate that meets every criterion is run again in part 2 with seed 2 before anything is
concluded from it.

## The five criteria, and how each is measured here

The first column is choice 7's wording. The second is the lead's measure of it, fixed now.

| # | Choice 7 | Measured as | Met when |
|---|---|---|---|
| C1 | The starting unit gains in the upper water and loses below a depth that lies inside the world | Part 1: the middle unit of each band, both seeds | The middle unit of rows 4 to 35 gains, and the middle unit of some band above row 448 loses, in both seeds |
| C2 | The population reaches a steady size limited by light or by an element, not by space. Which one is reported | Part 2: the built matter of the living at steps 70,000, 77,000 and 84,000; divisions refused; the store of the middle living unit in rows 0 to 15 and rows 16 to 47; oxidised A in the water under the pieces against open water at the same depth | The greatest of the three is at most 1.10 times the least, and no division is refused. What limits it is reported from the stores and the water |
| C3 | The share of each element held in dead matter stays below one half | Part 2, at the end: the share of built matter held by pieces that are not living | Under one half |
| C4 | The starting unit doubles in a time many steps long and far shorter than a run | Part 1: the doubling of the middle unit of rows 4 to 35, from its ratio over 2,000 steps | Between 100 and 10,000 steps |
| C5 | At the steady size a unit's mean life is between two and twenty times its time to double | Part 2, steps 70,000 to 84,000: the mean number living, times 14,000, over the number of `waste` lines; divided by C4's doubling | Between 2 and 20 |

**What these measures cannot do, said now.** There is no genome yet, so "dead" is a piece
at or under a thousand million of built matter, a 300th of the starting unit. By that
measure the dead can hardly hold much, so C3 is weak here; it gets its real form in step
2. "Mean life" is the lead's reading of choice 7: how long the living population takes to
be replaced by deaths. A piece that falls under the line and is removed between two
records is counted by its `remove` line, which is reported beside the `waste` lines.

## The checks, each with its pass line

| # | Check | Pass |
|---|---|---|
| 1 | The accounts, in every run | The three accounts of law L5 never change; no amount is negative |
| 2 | Repeatable | Part 2 at the rate 144, its first 4,000 steps: the same saved bytes and the same recorder files on 1 and 6 threads |
| 3 | The new counts agree with each other | In every run of part 2: pieces minus living at the end equals `waste` lines minus `regain` lines minus the removals of wasted pieces; `living` in the record equals what `fe units` counts in every save |
| 4 | The criteria can be met together | At least one rate of the grid meets C1 to C5 |

Check 1, 2 or 3 failing is a fault, and nothing is read until it is found.

## Predictions, written before the run

Each names the figure it rests on and the switches of the run that figure came from. The
worked figures are the lead's program `L9.py` at scale 3 with **scattered light off**,
**pieces not moving**, one unit alone in a closed world of 24 by 24 cells, lit as water
alone would leave the light at each depth (no units above it). At the trial rate this
program gave the engine's part 2 of E021 at six depths (plan check 7).

Ratio of built matter at step 4,000 over step 2,000, by the program:

| Depth, rows | 144 | 576 | 2304 | 4608 |
|---|---|---|---|---|
| 12 | 3.47 | 3.44 | 2.62 | 2.25 |
| 24 | | | | 1.80 |
| 40 | 3.41 | | 1.72 | 1.10 |
| 56 | 3.23 | 2.64 | 1.06 | 1.08 |
| 72 | 3.00 | | | 1.23 |
| 104 | | 2.05 | 0.84 | 0.27 |
| 136 | 2.23 | 1.77 | 0.64 | |
| 200 | 1.79 | 1.38 | 0.50 | |
| 300 | 1.39 | 1.07 | 0.39 | |
| 400 | 1.18 | 0.95 | | |
| 490 | 1.09 | | | |

- **Checks 1, 2 and 3 pass.**
- **C1.** 2304: met, gain down to about row 60 (E021 measured it). 4608: met, the turn
  between rows 72 and 104. 576: met, gain down to about row 350. **144: not met.** The program's unit still
  gains at row 490, so no band above row 448 has a losing middle unit, unless the units
  above shade it enough; the lead expects some bands to turn but not in both seeds.
- **A thing the ratio hides, found in working these figures.** Units are placed with an
  empty store, and a unit with an empty store is digested at the full rate until its
  store fills. At 4608 the program's unit at row 56 holds 156 of its 300 after 2,000 steps
  and then gains (1.08); at row 72 it holds 75 and then gains (1.23). So part 1 also
  reports built matter at step 2,000 over step 0, and C1 is read from the second ratio as
  written above.
- **C4.** Met at every rate: about 1,710 steps at 4608, 1,400 at 2304 (measured), 1,120
  at 576 and at 144.
- **C2.** 2304: met; the built matter of the living between 100,000 and 150,000 thousand
  million at the end (Q3 of E021 held 98,425 at 28,000 steps and grew 17% in its last
  quarter, the columns it covered rising from 246 to 266 of 504); limited by an element
  at the top of the layers and by light under them, as in E021. 4608: met, at a smaller
  size. **576 and 144: not met by step 84,000:** shaded units keep their matter 4 and 16
  times longer and the size is still rising. No division is refused at any rate.
- **C3.** Met at every rate, under a hundredth.
- **C5.** It rests on two figures. In Q3's last quarter 207 pieces fell under the line
  among about 856 living: a mean life of 29,000 steps, 21 doubling times, in a population
  still growing. And by law L7's page a unit with no income keeps 8.8% of its matter
  after 10,000 steps at scale 1, so at scale 3 it needs about 7,800 steps to fall to a
  300th: 5.6 doubling times, and in proportion longer at a lower rate. So: **2304: 8 to 25
  doubling times, met or just over. 4608: 4 to 12, met. 576: over 25, not met. 144: no
  piece or almost none falls under the line in 84,000 steps (a shaded unit needs about
  125,000), not met.**
- **Check 4 passes, by 4608 and perhaps 2304.** If so, choice 7's criteria pull the rate
  up from what the evidence gives, not down. The lead's confidence in the figures for C2
  and C5 is low: they rest on one run of 28,000 steps.
- **Cost, as a lower bound:** part 1 a quarter of an hour; part 2 about 5 hours of the
  engine on 4 threads, most of it the rate 144, whose pieces are the most.

## What each outcome would mean

- **No rate meets all five.** The criteria cannot be met together by this rate alone with
  the laws there are. Starving is then the only death in this world, and either it is
  fast against the evidence or lives are long against choice 7. That goes to a plan check
  with two candidates: choice 7's range for turnover (note 81 already says it has to be
  looked at again), and the deaths the specification lists that no law gives yet (damage
  by the oxidant, which is highest where the pieces are densest).
- **Only the trial rate or above passes.** The same reading, with a world that can start
  step 2: the trial rate stands as step 2's starting value, and the gap from the evidence
  is stated as our hand in law L7.
- **576 or 144 passes all five.** The middle of the passing range is step 2's starting
  value, and law L7's worked figures are worked again at it.
- **C2 is met nowhere** (no steady size in 84,000 steps). The run is too short to read
  C2 and C5; the rates nearest to steady are run on, on the card if stage W has passed.

## What this does not answer

The other numbers of choice 7 (light at the surface, the water's shares of light, the
totals of each element): they stay at their trial values here. The three too-easy ways of
living. Whether the genome's starting unit behaves as the unit of thirds does.

## Machine time

In the predictions. The lead's cost figures have been too hopeful six times.

## Added 5 Dec 2026, after part 2's four runs were read and before the two runs below

Read from the records before this was written: at step 84,000 the rate 4608 meets C1 to
C5 by the measures above in seed 1; the rate 2304 does not meet C2 (its living matter is
still falling: 44,188, 36,915 and 32,303 thousand million at the three steps). Nothing
above is changed. Two runs follow, in the engine as merged (build B018).

- **Run R1, already asked for above:** the rate 4608, part 2, seed 2, 84,000 steps.
- **Run R2, added:** the rate 2304, seed 1, run on from its end at step 84,000 to step
  168,000, recorded as before. C2 is read again at steps 154,000, 161,000 and 168,000 and
  C5 over steps 154,000 to 168,000. It does not change the reading of C2 at step 84,000,
  which stands as not met. It is to learn whether the trial rate levels off at all, and
  so whether the passing range is one rate or two.

**Predictions for the two runs.** Both rest on seed 1's runs alone (scale 3, temperature
changing no rate, no scattered light, the flow on, division at 315 thousand million), so
the lead's confidence is low.

- R1: C2, C3 and C5 met. At the end 100 to 250 living, all between columns 168 and 336 in
  the top 48 rows; living matter 10,000 to 25,000 thousand million; a mean life of 3 to 8
  doubling times (seed 1: 155 living, columns 210 to 294, 15,288, and 4.1 to 5.1).
- R2: the living matter levels (greatest over least at most 1.10 at the three steps) at
  18,000 to 26,000 thousand million with 110 to 200 living; a mean life of 5 to 10
  doubling times. It rests on this: at step 84,000 the 103 living in rows 0 to 15 hold
  21,644 and the middle one's store is half full, while the 310 in rows 16 to 47 hold
  10,116 with stores almost empty and are expected to waste.
- Checks 1 and 3 pass in both.
- Cost, as a lower bound: 35 minutes each on 4 threads.

## Result of the twelve runs first declared, 5 Dec 2026 (engine b7cf225, branch `engine-1g-living`; merged as df6c807)

The engine builder ran them. Every figure is from the lead's own reading of the saved
records, except check 2 and the stores, which are the builder's. Bands are 32 rows counted
from row 4, as C1 and C4 are written; where a band holds an even number of units both
middle units are given. Amounts are in thousand millions.

### The checks

| # | Result |
|---|---|
| 1 | **Pass.** In all 12 runs the three accounts never changed and no amount was negative |
| 2 | **Pass** (the builder's run). The rate 144, 4,000 steps, on 1 and 6 threads: the end save, the five saves and the five files of the record are the same bytes |
| 3 | **Pass.** In each run of part 2 `living` equals what `fe units` counts in 13 of 13 saves. Pieces less living at the end equals wastes less regains less removals of wasted: 0 = 0 − 0 − 0 (144); 2,151 = 2,231 − 80 − 0 (576); 3,439 = 3,810 − 371 − 0 (2304); 1,954 = 2,008 − 54 − 0 (4608) |
| 4 | Read after run R1, below |

### Part 1: the middle unit by depth

Built matter at step 4,000 over step 2,000, seed 1 / seed 2. In brackets, step 2,000 over
step 0.

| Rows | 144 | 576 | 2304 | 4608 |
|---|---|---|---|---|
| 4 to 35 | 3.92 to 3.96 / 3.94 (3.91 / 3.92) | 3.35 to 3.52 / 3.36 (3.47 to 3.60 / 3.45) | 2.28 to 2.67 / 2.30 (2.09 to 2.20 / 2.08) | 2.12 to 2.34 / 1.99 (1.32 to 1.55 / 1.50) |
| 36 to 67 | 3.40 / 3.16 (3.89 / 3.88) | 2.78 / 2.61 (3.11 / 3.05) | 1.54 / 1.28 (1.40 / 1.21) | 0.96 / 0.91 (0.74 / 0.56) |
| 68 to 99 | 2.51 to 2.55 / 2.63 | 2.02 to 2.09 / 2.14 | 0.81 to 0.82 / 0.86 | 0.24 to 0.32 / 0.32 |
| 132 to 163 | 2.11 / 2.05 | 1.70 / 1.62 | 0.62 / 0.61 | 0.18 / 0.15 |
| 196 to 227 | 1.48 / 1.53 | 1.17 to 1.24 / 1.26 | 0.43 to 0.48 / 0.45 | 0.07 to 0.12 / 0.08 |
| 292 to 323 | 1.12 / 1.28 | 0.89 / 1.01 | 0.32 / 0.35 | 0.08 / 0.13 |
| 324 to 355 | 1.06 to 1.20 / 1.20 to 1.29 | 0.84 to 0.95 / 0.95 to 0.98 | 0.31 to 0.37 / 0.34 to 0.35 | 0.06 to 0.20 / 0.06 |
| 420 to 451 | 1.09 to 1.15 / 1.10 | 0.86 to 0.90 / 0.85 | 0.31 to 0.33 / 0.28 | 0.05 to 0.16 / 0.07 |

- **C1.** 144: **not met**; no band's middle unit loses in either seed (the least middle
  above row 448 is 1.06 and 1.05). 576: met; the middle unit loses from row 324 down in
  both seeds. 2304: met; it loses from row 68 down. 4608: met; it loses from row 36 down.
  The verdicts are the same by either ratio.
- **C4.** Met at every rate. Doubling of the middle unit of rows 4 to 35, from step 4,000
  over step 2,000, seed 1 / seed 2: 1,008 to 1,014 / 1,011 steps (144); 1,102 to 1,147 /
  1,143 (576); 1,413 to 1,684 / 1,669 (2304); 1,628 to 1,846 / 2,016 (4608).

### Part 2: a population, 84,000 steps, seed 1

Living pieces; built matter of the living.

| Step | 144 | 576 | 2304 | 4608 |
|---|---|---|---|---|
| 0 | 16; 4,800 | 16; 4,800 | 16; 4,800 | 16; 4,800 |
| 14,000 | 1,386; 301,899 | 1,136; 228,622 | 341; 53,546 | 130; 16,840 |
| 28,000 | 2,160; 437,610 | 1,995; 301,827 | 990; 98,355 | 336; 35,458 |
| 42,000 | 2,806; 516,379 | 2,855; 342,410 | 1,100; 94,187 | 358; 34,593 |
| 56,000 | 3,358; 539,869 | 3,133; 340,173 | 873; 67,263 | 243; 21,850 |
| 70,000 | 3,889; 549,561 | 3,177; 321,935 | 623; 44,188 | 165; 16,132 |
| 77,000 | 4,195; 567,820 | 3,173; 314,785 | 506; 36,915 | 156; 15,205 |
| 84,000 | 4,571; 598,864 | 3,122; 310,649 | 424; 32,303 | 155; 15,288 |
| Greatest living matter, at step | 598,864 at 84,000 | 345,689 at 46,500 | 101,969 at 33,700 | 38,265 at 33,000 |
| Pieces at the end | 4,571 | 5,273 | 3,863 | 2,109 |

| | 144 | 576 | 2304 | 4608 |
|---|---|---|---|---|
| **C2:** greatest over least of the living matter at steps 70,000, 77,000, 84,000 | 1.090 (rising) | 1.036 (falling) | **1.368 (falling)** | 1.061 |
| Divisions refused | 0 | 0 | 0 | 0 |
| C2 by the measure | met | met | **not met** | met |
| **C3:** share of built matter not in the living, at the end | 0 | 0.0013 | 0.0021 | 0.0009 |
| **C5:** mean living, steps 70,000 to 84,000 | 4,206 | 3,168 | 513 | 156 |
| Wastes; regains; removals in those steps | 0; 0; 0 | 886; 39; 0 | 664; 64; 0 | 266; 5; 0 |
| Mean life, steps | no waste | 50,055 | 10,816 | 8,225 |
| Mean life in doubling times (C4's range) | none | 44 to 45 | 6.4 to 7.7 | 4.1 to 5.1 |
| C5 by the measure | **not met** | **not met** | met, but the size is not steady | met |
| Store of the middle living unit, rows 0 to 15 and rows 16 to 47 (4,096 is full; the builder's figures) | 4,096 and 4,096 | 4,096 and 4,096 | 2,057 and 4 | 689 and 0 |
| Oxidised A in the top 16 rows over the whole width (24,192 at the start) | 194 | 88 | 19,089 | 21,761 |
| Columns holding the living at the end (of 504) | all | all, four fifths of them in columns 168 to 335 | 415 of 424 in columns 210 to 293 | all 155 in columns 210 to 293 |
| Living in rows 0 to 15; 16 to 47; below | 243; 423; 3,905 | 294; 551; 2,277 | 103; 310; 11 | 99; 54; 2 |

**By the measures fixed above, in seed 1: the rate 4608 meets C1 to C5. No other rate
does.** 144 fails C1 and C5; 576 fails C5; 2304 fails C2.

**What limits the size (C2 asks for it).** At 144 and 576 it is an element: every store is
full and the top 16 rows hold under a hundredth of the dissolved matter they started with.
At 2304 and 4608 the upper units have part-full stores and the units under them have
empty ones, as in E021. The water under the pieces against open water at the same depth
**was not measured**: the recorder gives the water by depth over the whole width, and at
these two rates the living fill a sixth of the width.

### Three things in the records that the experiment did not ask for

1. **At 2304 and 4608 the whole population ends as one patch at the middle of the
   surface.** The 16 units start spread over the width. At step 28,000 no living unit is
   left of column 168, and at the end 570 of the 579 living at the two rates are within 84 columns round
   column 252, where
   the two rolls of the flow meet at the surface. At 576 and 144 units live over the whole
   width and down to row 220 and row 250.
2. **A wasted piece is never removed.** No run has a single removal. At 2304 the middle
   piece of the 3,439 not living holds 21 units of built matter, and so does the middle
   one of the 1,954 at 4608: 7 of each element, where law L5's whole-number breakdown
   takes nothing more. Law L7's page has the figure (a hundred single units leave 7, 9 and
   8) and says a piece goes "in the end completely"; in whole numbers it does not. These
   pieces lie between rows 64 and 255. They hold almost no matter (C3) but they are
   pieces: at the end they are 89% of the pieces at 2304 and 93% at 4608, and their
   number only rises.
3. **The populations at the two faster rates rise to a peak near step 33,000 and then
   fall:** to 40% of the peak and level at 4608, to 32% of it and still falling at 2304.

4. **Where the living are gathered they lie nearly as tight as discs can.** In the top 16
   rows, over the columns that hold the middle nine tenths of the living there, their
   discs cover 0.72 of the cells at 4608 and 0.79 at 2304 (48 and 65 columns), against
   0.33 at 576 and 0.28 at 144 over nearly the whole width. No division was refused, so
   C2's measure of "not by space" passes; the measure does not see this.

### The predictions for these runs

| Predicted | Seen | |
|---|---|---|
| Checks 1, 2, 3 pass | Pass | Right |
| C1: met at 2304, 4608, 576; not met at 144 | The same | Right |
| C1 at 4608: the turn between rows 72 and 104 | Between rows 36 and 67: the middle unit of rows 36 to 67 loses in both seeds, by both ratios | Wrong, too deep |
| C1 at 576: gain down to about row 350 | Down to about row 320 | Right within a band |
| C1 at 144: some bands turn, not in both seeds | None turns | Wrong |
| The program's ratios at depth | 576, 2304: within 0.2 down to row 100, the engine lower below. 144 at row 12: 3.47 predicted, 3.92 to 3.96 seen; the cause is not checked. 4608 at row 72: 1.23 predicted, 0.24 to 0.32 seen | Part right |
| C4: 1,710 (4608), 1,400 (2304), 1,120 (576 and 144) | 1,628 to 2,016; 1,413 to 1,684; 1,102 to 1,147; 1,008 to 1,014 | Right for three; 144 is a tenth faster |
| C2 at 2304: met, 100,000 to 150,000 at the end | Not met. 101,969 at step 33,700, then 32,303 at the end and falling | **Wrong** |
| C2 at 4608: met, at a smaller size | Met, 15,288 | Right |
| C2 at 576 and 144: not met, still rising | 576: level in number since step 49,000 and falling 3.5% in living matter over the last 14,000 steps. 144: rising 9%, which the measure passes | **Wrong** for 576; for 144 the measure is too loose |
| No division refused | None | Right |
| C3: under a hundredth everywhere | 0 to 0.0021 | Right |
| C5: 8 to 25 doubling times at 2304; 4 to 12 at 4608; over 25 at 576; almost no waste at 144 | 6.4 to 7.7; 4.1 to 5.1; 44 to 45; none | Right for three; 2304 just under |
| Check 4 passes by 4608 and perhaps 2304 | 4608 in seed 1; 2304 not | Right so far |
| Cost: part 1 a quarter of an hour; part 2 about 5 hours | Part 1: 12 minutes (8 runs of 90 s). Part 2: 2 hours 12 minutes (four runs of 31 to 35 minutes) | Part 2 was overestimated |

Nine right, one right in part and five wrong, of fifteen. The two that matter most were wrong, both about
where a population settles: the lead expected the trial rate to hold what it reached and
the slow rates to keep rising.

### Done differently from what was written

- The builder's tables band the rows from row 0 and take the upper middle unit; the
  lead's reading above bands from row 4 and gives both. No verdict differs.
- The builder's life line counts 141 records and 661 wastes at 2304; the lead's counts
  the events of steps 70,000 to 83,999 (664) over 140 records. Mean life 10,844 against
  10,816 steps.
- "Oxidised A under the pieces against open water at the same depth" was not reported;
  see above.

## Result of the two further runs, 5 Dec 2026 (the merged engine, df6c807; the lead's runs)

Every figure is from the lead's reading of the saved records. Amounts in thousand millions.
R1 took 2,061 seconds and R2 2,196 on 4 threads, with a card job beside them for part of
the time.

**Checks 1 and 3 pass in both.** The accounts never changed and no amount was negative.
`living` equals what `fe units` counts in 13 of 13 saves of each. Pieces less living equals
wastes less regains less removals: 3,963 = 4,097 − 134 − 0 (R1); 5,346 = 5,963 − 617 − 0
(R2, over its 168,000 steps).

| | R1: 4608, seed 2, to step 84,000 | R2: 2304, seed 1, steps 84,000 to 168,000 |
|---|---|---|
| Living; living matter at the three steps read | 289; 25,256 at 70,000. 216; 19,431 at 77,000. 177; 16,805 at 84,000 | 302; 25,748 at 154,000. 305; 25,635 at 161,000. 304; 25,076 at 168,000 |
| **C2:** greatest over least; divisions refused | **1.503, falling; 0. Not met** | 1.027; 0. Met |
| The greatest living matter, and when | 77,655 at step 35,600 (833 living) | 32,303 at step 84,000; between 24,441 and 25,748 from step 126,000 on |
| **C3** at the end | 0.0011 | 0.0016 |
| **C5:** mean living; wastes; regains; removals in the last 14,000 steps | 220; 439; 12; 0 | 303; 326; 33; 0 |
| Mean life, steps (`fe observe` gives 7,064 and 13,173) | 7,030 | 13,024 |
| Mean life in doubling times (C4's range: 1,628 to 2,016; 1,413 to 1,684) | 3.5 to 4.3. Met, but the size is not steady | 7.7 to 9.2. Met |
| Living in rows 0 to 15; 16 to 47; below, at the end | 105; 70; 2 | 83; 215; 6 |
| Living matter in rows 0 to 15; 16 to 31; 32 to 47 | 16,311; 484; 7 | 17,415; 7,286; 365 |
| Store of the middle living unit, rows 0 to 15 and 16 to 47 (4,096 is full) | 753 and 10 | 2,722 and 4 |
| Columns holding the living (of 504) | all 177 in columns 210 to 293 | all 304 in columns 210 to 293 |
| Cover of the top 16 rows where they are gathered | 0.72 (52 columns) | 0.79 (53 columns) |
| Pieces at the end; not living; the middle one's built matter | 4,140; 3,963; 21 units | 5,650; 5,346; 21 units |

### Check 4, and the criteria by rate

**Check 4 passes by its pass line:** the rate 4608 meets C1 to C5 in seed 1 at step 84,000.
It is not a firm pass. The same rate in seed 2 does not meet C2 at step 84,000: its
population peaked twice as high (77,655 against 38,265), later fell further, and was still
falling 14% in the last 7,000 steps. The trial rate 2304 did not meet C2 at step 84,000
and meets C1 to C5 at step 168,000. By C2's measure (three marks within 1.10) it is level
from step 91,000 on, while still falling slowly; from step 126,000 it stays within 5%.

| Rate | C1 | C2 | C3 | C4 | C5 | |
|---|---|---|---|---|---|---|
| 144 | not met | met by the measure, rising 9% | met | met | not met (no waste) | fails |
| 576 | met | met | met | met | not met (44 to 45) | fails |
| 2304 | met | not met at 84,000; met at 168,000 (1.027) | met | met | met (7.7 to 9.2 at 168,000) | meets all five at 168,000, not at 84,000 |
| 4608, seed 1 | met | met (1.061) | met | met | met (4.1 to 5.1) | meets all five |
| 4608, seed 2 | met | not met at 84,000 (1.503) | met | met | met (3.5 to 4.3), size not steady | not at 84,000; not run on |

### The predictions for the two runs

| Predicted | Seen | |
|---|---|---|
| R1: C2 met | 1.503, still falling | **Wrong** |
| R1: C3 and C5 met | 0.0011; 3.5 to 4.3 | Right |
| R1: 100 to 250 living at the end | 177 | Right |
| R1: all between columns 168 and 336 in the top 48 rows | Columns 210 to 293; 175 of 177 in the top 48 rows | Right but for 2 units |
| R1: living matter 10,000 to 25,000 | 16,805, not level | Right in figure |
| R1: mean life 3 to 8 doubling times | 3.5 to 4.3 | Right |
| R2: level, at 18,000 to 26,000 | 1.027; 25,076 | Right |
| R2: 110 to 200 living | 304 | **Wrong** |
| R2: mean life 5 to 10 doubling times | 7.7 to 9.2 | Right |
| Checks 1 and 3 pass | Pass | Right |
| Cost: 35 minutes each, as a lower bound | 34 and 37 minutes | Right |

Eight right, one right but for 2 units and two wrong, of eleven. Both wrong ones are
again about settling: the lead took seed 1's 84,000 steps to be long enough for any seed,
and expected the units under the top layer at 2304 to waste, where 215 of them live on
with empty stores and 7,651 of living matter between them.

### What it means, by the list written beforehand

The outcome is the second of the list, **"only the trial rate or above passes"**, with one
thing the list did not foresee: 84,000 steps is not long enough to read C2 and C5. One run
of three at the two fast rates was level by then; the trial rate took 91,000 steps by the
measure.
By the list, the world can start step 2 at the trial rate and the gap from the evidence
is stated as our hand in law L7. Which rate step 2 starts from is choice 7's to say
(the middle of the passing range) and is decided in plan check 8, with these readings
beside it, which are the lead's and not results of this experiment:

- At both rates that pass, the steady population is one patch about 84 columns wide at
  the place where the flow's two rolls meet at the surface. Its top layer is 83 to 105
  units holding 16,000 to 17,500 of living matter in all three runs read (99 units at
  4608 in seed 1), packed to a cover of 0.72 to 0.79, with part-full stores. What differs
  between the rates is the layer under it: 215 units at 2304, 70 and 54 at 4608, with
  empty stores.
- No division was refused, so C2 is met by its measure. C2 asks for a size "limited by
  light or by an element, not by space". A layer packed to 0.72 to 0.79 of the cells, at
  the one place the flow gathers what floats, is not shown to be limited by light or by
  an element, and the measure cannot tell. E023 separates the rate from the flow.
- The slower rates (144, 576, and 1152 in E023) fail on C5's upper bound alone. Note 81
  already doubts C5's bounds.

### Not done, and what is left

- R1 was not run on, so whether the rate 4608 levels in seed 2 is not known.
- The water under the pieces against open water at the same depth is still not measured.
- The folders: the builder's twelve runs in `D:/Work/Delpat/builds/tmp/e022/`, the two
  further runs in the lead's temp folder. Both are deleted by the lead when build B019 and
  plan check 8 no longer need them.

## Added later on 5 Dec 2026: the water under the pieces, measured from the saves

C2's measure lists "oxidised A in the water under the pieces against open water at the
same depth". The recorder does not give it. The lead read it from the saved worlds (the
cells of the last save of each run, summed by band of 42 columns; the sum over the width
agrees with the recorder's table to the unit). Shares of what the water started with; B
and C are the same as A to three places.

| Run | Top 16 rows, the two bands under the patch (columns 210 to 293) | Top 16 rows, the other ten bands | Rows 16 to 47 under the patch |
|---|---|---|---|
| 4608, seed 1, step 84,000 | 0.55 and 0.53 | 0.93 to 0.99 | 0.94 |
| 4608, seed 2, step 84,000 | 0.54 and 0.63 | 0.89 to 0.96 | about 1.0 |
| 2304, step 168,000 | 0.29 and 0.28 | 0.87 to 0.98 | 0.85 |
| 576, step 84,000 | 0.000 | 0.000 to 0.024 | not read |

**What limits the size at the two fast rates is light, through the shade of the units
above.** The units in rows 16 to 47 have empty stores (0 to 10 of 4,096) in water that
holds 0.85 or more of open water's dissolved matter, and the top layer's water is not
used up. At 576 it is an element, as written above. So C2 is met in its own words at the
rates where its measure passed, and "which one is reported" is now reported.

This withdraws the doubt the lead wrote two sections up ("is not shown to be limited by
light or by an element"). In a world that is a vertical slice, units limited by light
through each other's shade lie packed under the surface; a high cover is what that looks
like, and is not a sign of a limit of space. What the flow sets is how many columns hold
them. E023 and E025 follow that.
