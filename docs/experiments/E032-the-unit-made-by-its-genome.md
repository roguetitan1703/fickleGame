# E032. The unit made by its genome: is it the hand-made unit, in the engine and in the world?

**Written 5 Dec 2026, before anything is built; the predictions for the world were added
after E030 was read and before any run of this experiment. Step 1, the law of heredity
before change. It tests law L12 (`docs/spec/laws.md`; worked in
`docs/spec/worked/L12.py`, whose print is `L12-figures.txt`). Build plan B024.**

## The question

Law L12 gives a unit a genome and a network, and the starting genome is written to be
the hand-made unit and nothing more: six working drives of 128, a division at 315
thousand millions. Nothing changes a genome yet (that is law L13).

**Does the engine compute law L12 as the lead worked it; and does a world of units made
by the starting genome, with change off, live as the world of hand-made units does?**

Choice 8 asks this of every version of the starting genome before change is switched on:
a version that does not persist with change off is not a starting genome.

## What is built

By build plan B024, in the engine: the process `GENOME`; the patterns placed from the
seed; the genomes of a world as a table and each unit's parts of its machinery; the tick
every 32 steps; the sharing at division; `fe new-world --genome start`; `fe genome`; `fe
change --gene-th`. With no `--genome` the world made and its run are byte for byte what
they were. The card program refuses a world with a genome until its own stage.

## Part 1: the engine against the worked program

B024's tests, read by the lead from the builder's figures and by running them:

| # | Check | Pass |
|---|---|---|
| 1 | Strength, the placed patterns for seeds 1 to 3, the logarithms | Equal to the figures file |
| 2 | The tick on a bare genome: the settled shares and the six drives, as written and after each of the eight single changes | Equal to the figures file |
| 3 | Law L10's growing case by its genome, 2,000 steps, dim | The matter at steps 500 to 2,000, the step and size of each division, the last drives and shares, the energy spent on remaking and the ticks cut short: all equal to the figures file |
| 4 | The same with a tenth gene that drives nothing, and with the three such genes silenced | Equal to the figures file |
| 5 | The accounts and the bounds | No account changes at a tick or anywhere; no part of the machinery is below 0; a unit's parts never add up to more than its built B |
| 6 | Nothing changed by default | A world made with no `--genome`, and its run, are byte for byte what they were |
| 7 | Repeatable, and saved and loaded | 1 thread and 4 threads end in the same bytes; a run saved at a step that is not a tick and loaded ends as the run in one go |

## Part 2: the world

World C with the turning of law L11, part (c) (E030's command), with `--genome start` in
place of `--divide-at`, 126,000 steps, a record every 100 steps and a save every 7,000,
on 4 threads.

| Run | Seed | Beside |
|---|---|---|
| G1 | 1 | E030's T1 |
| G2 | 2 | E030's T2 |

What differs from the hand-made unit by the law, and is not a fault: a unit divides at a
tick, at a size that depends a little on how fast it grows (318 in the dim worked case,
311 in the bright one, against 315 at any step); what is taken apart and made again
costs usable energy (0.10 of the energy of building in the dim case, 0.02 in the bright
one); for a few ticks before a division the dividing gene's product holds up to 8 of the
1,024 parts of the machinery.

Read, for both runs, as E030: the number living and the living matter at each save; the
step at which the living matter passes 200,000; the mean life; the time between
divisions; the founders over steps 63,000 to 126,000 and the chance that two living
share one; the share of the living whose founder was in the four bands beside the places
where the water parts. Read also, for the law: at every save the shares of every unit's
machinery (`fe genome`); the built matter of every parent at its division; the energy
spent on remaking beside the energy of building over the run.

| # | Check | Pass |
|---|---|---|
| 8 | The accounts, in both runs | The accounts of law L5 never change; no amount is negative |
| 9 | The recorder against the saves | `living` equals what `fe units` counts at every save |
| 10 | The start is the hand-made world | The start file equals E030's of the same seed in every column of `fe units` but the six drives and the size for division (which the first tick sets) |
| 11 | One genome, and the shares hold | At every save the table holds one genome; every living unit's six working shares are 127 or 128, its three other lasting shares 84 to 86, and its dividing share 0 to 10 |
| 12 | Division at the law's size | Of all divisions of a run, the parent's built matter is between 300 and 330 thousand millions in at least 0.99 |

**Added 5 Dec 2026, 13:19, before any run of part 2: how check 11 is read.** As written,
check 11 reads the shares at every save. A save is not taken at a tick (step 7,000 is 24
steps after one), the parts are fixed between ticks and the built B is not, so a unit
that lost built matter since the tick reads 129 and one that gained reads 127 or less:
build B024's test 14 met this, and the fault was the plan's wording, not the engine. The
pass line is kept and the reading is fixed: each save is run on to one step after its
next tick (`d + 1` steps, where `d` is what the save's step lacks to a multiple of 32)
and `fe genome` is read there. The count of living units by working share at the save
itself is reported beside it, with no pass line.

## Predictions, written before the build

The lead's, for part 1. Those for part 2 are added below once E030 is read.

| What | Predicted | Carried from |
|---|---|---|
| Checks 1 to 7 | pass, perhaps after one round on the widths of products of large numbers | `L12.py`; B023 passed its worked case at the first try |
| The cost of the tick in the engine | under 2% of a step's time in test 10's world | a few sums over 10 genes for each unit, once in 32 steps |

**Added 5 Dec 2026, after E030 was read and before anything is built: the predictions
for part 2.** Beside E030's runs of the same seeds (T1, T2), whose own difference from
seed to seed is the measure of chance.

| What | Predicted | Carried from |
|---|---|---|
| Checks 8 to 12 | pass | the worked program; E030's checks |
| Living at the end, both seeds; level | 2,200 to 2,400; yes | T1 2,298 and T2 2,324; the drives are the same 128 |
| The living matter passes 200,000 | between steps 46,000 and 66,000 | T1 48,200 and T2 60,500: the seeds differ by 12,000 steps, so this figure cannot tell the two kinds of unit apart |
| Median time between divisions, steps 84,000 to 126,000 | 1,480 to 1,620 | 1,504 and 1,515; a division waits for a tick (up to 32 steps) and a little of the energy goes to remaking |
| The parent's built matter at division: median | 306 to 320 thousand millions | the worked cases: 318 dim, 311 bright |
| Mean life over the last 14,000 steps; C3 | 15,000 to 16,500; under 0.002 | 15,683 and 15,821; a unit with no energy pays nothing for remaking |
| Founders over steps 63,000 to 126,000; the chance two living share one | 95 to 135; 0.009 to 0.016 | 111 and 117; 0.0114 and 0.0117 |
| Share of the living from founders in the four bands | 0.50 to 0.70 | 0.63 and 0.61 |
| Energy spent on remaking, beside the energy of building, over the run | 0.02 to 0.10 | the worked cases: 0.022 bright, 0.103 dim; the units that build are in the light |
| Cost, as a lower bound | 60 minutes a run with nothing else on the machine | E029's runs; the tick is a few sums once in 32 steps |

## What each outcome would mean

- **Part 1 passes and part 2 gives the hand-made world's figures within the bands.** The
  starting genome, version 2, is a starting genome by choice 8, and law L12 goes to the
  laws that are final for one machine. Law L13 (copying with change) is next.
- **Part 2 lives but at figures outside the bands.** The difference is traced to one of
  the three things that differ by the law (the size at division, the cost of remaking,
  the tick). If it is the cost of remaking, the decay of the starting genome is the
  number to change, and that is a new version of the starting genome, counted.
- **Part 2 does not persist** (the living fall and do not recover). The version is not a
  starting genome. The reason is found before another version is written.
- **A check of part 1 fails.** The build is wrong, or the worked program and the page
  disagree: nothing of part 2 is read until it is settled.

## What this does not answer

Whether a change to a genome spreads (law L13 and the first runs of step 2; experiment
E031 measures by hand what a gain of a tenth does). Whether a gene that drives nothing is
lost. Anything on the graphics card.

## Machine time

Part 1 is the builder's tests. Part 2 is two runs of about an hour and a quarter, both at
once if the machine is free, one after the other if a builder holds a place.

## Result so far, 5 Dec 2026, 15:01: part 1 passes; both runs of part 2 stopped on a fault

**Part 1** (the engine of build B024 against the worked program): checks 1 to 7 pass, by
the 14 tests of `b024.rs` on the lead's own run (234 tests pass and the one known
failure). The growing case by its genome equals `L12-figures.txt` on every figure. Two
tests were changed by the second builder and accepted; build plan B024 says why.

**Part 2. Neither run finished.** Both stopped with the program's error "attempt to
divide by zero" in the tick, G1 after step 27,000 (the last record) and G2 after step
30,500. Nothing of part 2 is read as a result, and no prediction is scored.

What the lead traced, in G2, from the save of step 28,000 run on in single steps:

| Step | Unit 545: built A, B, C | Store of usable energy |
|---|---|---|
| 30,493 | 88,353,728; 88,353,755; 88,353,766 | 3,415 |
| 30,494 | 88,289,247; ... | 11 |
| 30,496, before its tick | 88,160,300; 88,160,329; 88,160,340 | 9 |
| 30,497 | 88,095,814; ... | **-3** |
| 30,528, at its tick | | the program stops |

- The unit is a remnant: 0.26 thousand millions of built matter, below the line for
  living, in row 22, losing built matter at every step.
- Its store goes below zero in the step that holds a tick. At the next tick the cost of
  remaking is 0, the store is below it, and the law's cut divides by that cost.
- **Where the three units of energy go is not found.** The lead's first reading (the
  tick's cut leaves a cost of a few units made of rounding) did not reproduce in the
  worked program: none of 7,600 cases of a shrinking unit with a store of 0 to 18. A
  builder is tracing the step in the engine with that save.
- Whichever law it is, an amount went below zero, which no law allows. The law's page
  and `L12.py` say nothing of a store below zero and would fail in the same way.

Up to where they stopped the runs looked like this, for what it is worth and no more:
living 1,690 at step 27,000 (G1) and 1,573 at step 30,500 (G2); living matter 179,002 and
155,346 thousand millions.

By the list written beforehand this is nearest "a check of part 1 fails: the build is
wrong, or the worked program and the page disagree: nothing of part 2 is read until it
is settled". The runs are made again when the fault is found and corrected, and the
correction is counted as a change after a failed run, with its class.

