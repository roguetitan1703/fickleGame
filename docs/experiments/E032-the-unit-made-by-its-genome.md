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

## Result, 5 Dec 2026, 18:33: both runs of part 2, made again with the corrected tick

The fault above was in law L12's tick (a unit that could not pay); the law, `L12.py` and
the engine were corrected (pen-a2 0268e8d, test 15 of `b024.rs`) and both runs made again
with the program built from that commit (`fe-b024c.exe`). **One run for each of two
seeds.** Both ran to step 126,000 with exit 0.

### The checks

| # | Check | G1 (seed 1) | G2 (seed 2) | |
|---|---|---|---|---|
| 8 | The accounts | one value of the five over 1,261 records; no negative amount | the same | pass |
| 9 | The recorder against the saves | equal at 19 saves | equal at 19 saves | pass |
| 10 | The start is the hand-made world | differs from E030's in `syn_a`, `syn_b`, `syn_c` only (0 before the first tick, 128 by hand) | the same | pass |
| 11 | One genome, and the shares hold | one genome at every save; **34 living units outside the line** | one genome; **28 outside** | **fails** |
| 12 | Division at the law's size | 15,361 divisions, all between 300 and 330 (304.9 to 326.7) | 15,199 divisions, **0.136 between 300 and 330** (292.1 to 313.8) | **fails in G2** |

Check 11, read as its dated addition says (each save run on to one step after its next
tick): every unit outside the line is a daughter of a division at that very tick, and
they come as the two daughters of one division (17 pairs in G1, 14 in G2; built matter
153 to 155 thousand millions each in G1, 146 to 149 in G2). Their dividing share is 11
to 15 of 1,024 where the line says 0 to 10, and their six working shares are 126 or 127.
Of the back daughters made at those ticks, 17 of 66 (G1) and 14 of 72 (G2) are outside;
the others are inside. No other living unit is outside the line at any save. The line's
"0 to 10" was the lead's, from the worked cases ("up to 8 of the 1,024 parts"); the world
gives up to 15. Not traced further.

### The figures beside the predictions

| What | Predicted | G1 | G2 | E030's T1, T2 | |
|---|---|---|---|---|---|
| Checks 8 to 12 | pass | 11 fails | 11 and 12 fail | | Wrong |
| Living at the end; level | 2,200 to 2,400; yes | 2,301 (2,264 to 2,330 over steps 84,000 to 126,000) | 2,381 (2,309 to 2,417) | 2,298; 2,324 | Right at the end; G2 passes 2,400 at times |
| The living matter passes 200,000 | steps 46,000 to 66,000 | 68,000 | 96,000 | 48,200; 60,500 | Wrong |
| Median time between divisions, steps 84,000 to 126,000 | 1,480 to 1,620 | 1,504 | 1,504 | 1,504; 1,515 | Right |
| The parent's built matter at division: median | 306 to 320 | 308.9 | 295.8 | 315 by hand | Right in G1, wrong in G2 |
| Mean life over the last 14,000 steps; C3 | 15,000 to 16,500; under 0.002 | 15,706; 0.00103 | 15,945; 0.00109 | 15,683; 15,821 | Right |
| Founders, steps 63,000 to 126,000; chance two living share one | 95 to 135; 0.009 to 0.016 | 107; 0.0126 | 116; 0.0118 | 111; 117 | Right |
| Share of the living from founders in the four bands | 0.50 to 0.70 | 0.62 | 0.61 | 0.63; 0.61 | Right |
| Energy spent on remaking, beside the energy of building | 0.02 to 0.10 | 0.335 by the worked program's own figure | 0.318 | | Cannot be scored as written; see below |
| Cost, as a lower bound | 60 minutes a run | 56.5 minutes | 57.0 minutes | | Wrong (under the bound, with other programs running beside) |

Five lines right, four wrong, one that cannot be scored.

Also read: the living matter at the end is 200,800 (G1) and 200,733 (G2) thousand
millions, beside T1's 201,736. Ticks at which a unit could not pay for all its remaking:
261,272 and 254,978. Energy spent on remaking: 1,183,145,815,098,120 and
1,121,609,582,834,344.

### The energy of remaking: the lead's error in the prediction

The worked program's figure is the energy spent on remaking over 18 times the built
matter standing at the end less the start. Its cases are a unit that grows. World C is
level for some 80,000 steps while matter is built, lost and built again and remaking
goes on, so the matter standing at the end is not the matter that was built: by that
figure the runs give 0.335 and 0.318, outside the band, and the figure does not mean
there what it means in the worked case. All the matter built over a run is not
recorded. Beside the matter built in order to divide alone (half the parent's built
matter, summed over all divisions) the energy of remaking is 0.028 in both runs, which
is an upper bound of the like-for-like figure. The lead carried a growing case's figure
into a level world without saying what it is divided by there.

### The size at division depends on the seed, in the worked program too

Run after the read, to trace the one figure of G2 outside its band (the outcome list
below names the size at division): `L12.py`'s growing unit by its genome, at four seeds
(script `gen/e032seed.py` in the lead's folder):

| Seed | Built matter of the parent at its first division: dim, bright |
|---|---|
| 1 | 318, 311 |
| 2 | 307, 304 |
| 3 | 309, 306 |
| 4 | 318, 311 |

So the same starting genome (the same levels, strengths and decays; only the patterns
are placed from the seed) divides at a smaller size in seed 2 by the law's own
arithmetic, and the engine is not shown wrong by check 12. The band of check 12 and of
the prediction was written from seed 1's worked cases alone. In the worlds the median is
below the worked bright figure in both seeds (308.9 against 311; 295.8 against 304).
**Why the seed changes the size is not traced**: the dividing gene's own numbers are the
same in all four seeds.

*(Added 5 Dec 2026, 18:37, two traces in the worked program, for plan check 13. First,
the patterns (`gen/e032leak.py`): at seed 2 the reading of built B and the product for
reducing C each lie within 4 bits of the dividing gene's site (a strength of 4 in
1,024), and the product for building C within 5 (a strength of 1); at seed 3 four
readings lie within 5 bits; at seeds 1 and 4 nothing the starting unit holds does. The
seeds with a match are the seeds with the smaller size. The size was not computed from
the strengths. Second, check 11 (`gen/e032share.py`): one step after the tick of its
first division the worked program's two daughters hold a dividing share of 8 in six of
eight cases (seeds 1 and 2, the light at 4, 16, 64 and 256), 9 in one and 11 in one
(seed 2, light 64), with working shares of 127. So daughters carrying the parent's
dividing product, and a share above 10, are the law's own arithmetic; 12 to 15 is not
reproduced in it.)*

### By the list written beforehand

"Part 2 lives but at figures outside the bands. The difference is traced to one of the
three things that differ by the law (the size at division, the cost of remaking, the
tick)." Both worlds persist at the hand-made world's level of living units, time
between divisions, mean life, founders and bands. Outside the bands: the size at
division in seed 2 (traced to the law: it depends on the seed, by a way not yet found),
and the step at which the living matter passes 200,000 in both seeds (the living matter
stands about 0.5% below the hand-made world's at the end, and 200,000 lies inside that
difference; whether the cost of remaking is the reason is not shown).

Whether version 2 of the starting genome is a starting genome by choice 8, with a size
at division that differs from seed to seed, is for plan check 13. Nothing is changed and
no next run is chosen here.

