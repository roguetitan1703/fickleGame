# E021. A unit in open water: closed against open, by depth, and as a population

**Written 5 Dec 2026, before anything is built or run. Step 1. It follows E020's no and plan
check 6.**

## The question

E020's units wasted away. Part of the cause is measured (the heat law in deep water).
With that part taken out (temperature changing no rate), three things are not known:

1. Does the unit of thirds grow in open water as it does in the closed world of 24 by 24
   cells from which every doubling time so far was taken?
2. Down to what depth does a unit gain, at each scale?
3. Does a population placed where units gain multiply, and what stops it?

It serves: plan check 6, decisions 2 and 5; the setting of the constants.

## What is built

By build plan B017, a small addition to the engine: the rows between which `fe new-world`
places units become an option, and `fe units` prints every piece of a save as a line.
Nothing in a law changes.

## In every run

Temperature changes no rate (`tds = 0`); heat is made, spread and lost as law L8 says.
No scattered light. Units are the unit of thirds of E020 (a hundred thousand million of
each element, store empty). Scale `s` multiplies the capacity, the light, the dissolved
matter, the rate of self-digestion, the leak and `ks`, as in E020. `t0` is 64 thousand
million.

## Part 1: closed against open

One unit that never divides, placed between rows 8 and 16, scale 3, 4,000 steps, a save
every 1,000 steps. Five worlds:

| World | Cells, across by down | Flow |
|---|---|---|
| A | 24 by 24 | off |
| B | 24 by 256 | off |
| C | 96 by 256 | off |
| D | 504 by 256 | off |
| E | 504 by 504 | on (two rolls, as E020) |

Measured: the unit's built matter and store at each save; its row; the dissolved reduced
matter and oxidant in the unit's own cell and in all the world at the end.

## Part 2: gain by depth

World E at scales 1, 3 and 10, each with seeds 1 and 2: 64 units that never divide, placed
between rows 4 and 252. Steps: 12,000, 4,000 and 1,200, a save at every quarter.

Measured, for each unit: its row, its built matter at the half and at the end, its store
at the end. Reported by band of 16 rows: the number of units, and the least, middle and
greatest of built matter at the end over built matter at the half.

## Part 3: a population

World E, 16 units dividing in equal halves at 315 thousand million, seed 1:

| Run | Scale | Units placed between rows | Steps |
|---|---|---|---|
| P1 | 1 | 32 and 224 (as E020) | 42,000 |
| P3 | 3 | 32 and 224 (as E020) | 28,000 |
| P10 | 10 | 32 and 224 (as E020) | 8,000 |
| Q3 | 3 | 4 and 60 | 28,000 |

Measured as E020 lists, and besides: the number of pieces holding more than a thousand
million of built matter at each quarter (E020 showed that a wasted piece is still counted).

## The checks, each with its pass line

| # | Check | Pass |
|---|---|---|
| 1 | The accounts, in every run | The three accounts of law L5 never change; no amount is negative |
| 2 | Repeatable | World E of part 1, run Q3 for its first 4,000 steps, and one run of part 2: the same saved bytes on 1 and 6 threads |
| 3 | The measure agrees with the lead's program | In world A the unit's built matter at step 3,000 is 1.71 to 1.96 times that at step 2,000 (a doubling of 1,030 to 1,290 steps, the lead's figure for the closed world once the store has filled) |
| 4 | A population placed in the light multiplies | Run Q3 holds at least 256 pieces of more than a thousand million of built matter at some quarter or at the end |

Check 1 or 2 failing is a fault, and nothing is read until it is found. Check 3 failing
means the lead's doubling times were not what the engine gives even in the closed world,
and they are measured again before anything else. Check 4 is the old check 5 of E020 for a
world with temperature taken out and the units placed high.

## Predictions, written before the run

Each names the worked figure it rests on, as plan check 6 asks.

- **Checks 1 and 2 pass.**
- **Check 3 passes.** It rests on `L9.py` at scale 3 (the engine equals it to the last
  unit after 600 steps in build B016's test 2).
- **Part 1: the unit in open water grows much more slowly than in the closed world.** World
  A: the ratio of check 3. World D: built matter at step 3,000 over step 2,000 between 1.0
  and 1.3. Worlds B and C between A and D, B nearer A. World E within a tenth of D (the
  flow moves the water a 150th of a round in a doubling). It rests on one figure only: in
  E020's run with temperature taken out, seven units between rows 37 and 66 and their
  daughters doubled their built matter in about 10,800 steps. The lead does not know that
  open water is the cause; depth is the other candidate, and part 2 separates them. **If
  world D gives what world A gives, open water is not the cause.**
- **Part 2: at scales 1 and 3 units gain above a depth between rows 40 and 100 and lose
  below it;** the two depths lie within 30 rows of each other, since everything that feeds
  and wastes a unit is multiplied together. At scale 10 the depth is shallower, or no unit
  gains: uptake cannot be multiplied (the budget, 4 Dec: at capacity and light 10 times and
  dissolved matter 1, uptake limits). The budget's 280 cells (from before law L7) is wrong.
- **Part 3: check 4 fails.** Q3 reaches 100 to 300 pieces of more than a thousand million
  by 28,000 steps. P3 reaches 40 to 120. P1 and P10 do not double.
- **The lead's confidence in the figures of parts 2 and 3 is low.** They rest on one run.

## What each outcome would mean

- **World D far below world A:** every doubling time so far was a closed-world figure. The
  generation length is worked again from open water, and the numbers go to Om, who agreed
  scale 3 on the closed-world figure.
- **World D as world A, and gain only in the top rows:** light at depth is the cause, and
  what is to be set is the water's taking of light, the rate of self-digestion against
  growth, or where units are placed.
- **Check 4 passes:** a population multiplies with temperature taken out and units placed
  high. The constants can then be set with those two choices stated as our hand.
- **Check 4 fails and nothing gains anywhere:** the trial unit, with drives it cannot
  change, does not live in open water under these laws. That goes to a plan check: the
  candidates are the constants of self-digestion and the leak, and whether a unit with
  fixed drives is a fair first test at all.

## What this does not answer

Whether temperature should change rates in the first worlds, and how a world starts at its
settled heat (plan check 6, decisions 3 and 4). The three too-easy ways of living. Anything
about heredity.

## Machine time

As a lower bound: two hours in the engine with the card idle. The lead's cost figures have
been too hopeful six times.
