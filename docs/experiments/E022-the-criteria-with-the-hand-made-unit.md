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
