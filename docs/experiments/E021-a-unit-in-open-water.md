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

---

## Result, 5 Dec 2026 (engine e317b18, build B017; records read by the lead)

Numbers first. Matter is in thousand millions. Every run was made by the builder on two
threads with a card job beside it, so no timing is from a quiet machine. The lead read the
saves with his own program and looked at pictures of Q3 and P3 at their ends.

### The checks

| # | Check | Result |
|---|---|---|
| 1 | The accounts | **Pass.** In all 15 runs the three accounts never change and no amount is negative |
| 2 | Repeatable | **Pass.** World E of part 1 (4,000 steps), Q3 (4,000 steps) and part 2 at scale 10, seed 1 (1,200 steps): the same bytes on 1 and 6 threads (the lead compared the files again) |
| 3 | The measure agrees with the lead's program | **Fail.** World A: built matter at step 3,000 over step 2,000 is 1.640; the pass line is 1.71 to 1.96 |
| 4 | A population placed in the light multiplies | **Pass.** Q3 holds 341 pieces of more than a thousand million at step 14,000, 722 at 21,000 and 990 at the end; the line is 256 |

### Check 3: why it failed

The lead ran his own program again (`L9.py`, in which pieces do not move), 4,000 steps at
scale 3:

| | Built matter at 1,000, 2,000, 3,000, 4,000 steps | 3,000 over 2,000 |
|---|---|---|
| The program as it was run for the generation length (scattered light on, unit at a cell corner) | 411.0, 741.4, 1,389.8, 2,427.0 | 1.874 |
| The same with the unit where the engine drew it | 430.4, 803.8, 1,498.2, 2,597.7 | 1.864 |
| The same with scattered light off | 410.3, 695.7, 1,173.4, 1,824.7 | 1.687 |
| The engine, world A (scattered light off; the unit sinks 2.4 rows) | 418.2, 718.3, 1,177.7, 1,784.2 | 1.640 |

The pass line was taken from a program with scattered light on. Every world of E021 has it
off, as Om decided for all worlds. With it off the program is within 3% of the engine at
every thousand steps. What is left (1.687 against 1.640) is not separated: the engine's unit
sinks and the program's does not.

**So the doubling of about 1,100 steps that Om agreed scale 3 on was a figure with
scattered light on.** With it off, as the worlds run, the unit of thirds near the surface
doubles in 1,280 to 1,670 steps (world A, thousand by thousand) and in 1,360 to 1,490 (the
middle unit of the top 16 rows in part 2).

### Part 1: closed against open

| World | Built matter at 1,000, 2,000, 3,000, 4,000 | Store at the same | 3,000 over 2,000 | Row |
|---|---|---|---|---|
| A, 24 by 24 | 418.19, 718.26, 1,177.72, 1,784.17 | 1,120, 2,148, 2,914, 3,673 | 1.640 | 12, 12, 13, 14 |
| B, 24 by 256 | the same to the last unit | the same | 1.640 | the same |
| C, 96 by 256 | the same to the last unit | the same | 1.640 | the same |
| D, 504 by 256 | the same to the last unit | the same | 1.640 | the same |
| E, 504 by 504, flow on | 416.52, 703.71, 1,187.82, 1,813.79 | 1,123, 2,132, 3,093, 3,661 | 1.688 | 11, 12, 12, 13 |

At step 4,000 the cell under the unit holds 1.775 of oxidised A in world A and 2.295 in
world D (3.000 at the start); all of world A holds 61.7% of what it began with and world D
99.8%. The unit took the same from both.

### Part 2: gain by depth

Built matter at the end over built matter at the half, for the units whose centre began in
each band of 16 rows (number of units; least, middle, greatest). All 64 units are present at
the half and the end in every run. The interval is 6,000, 2,000 and 600 steps.

Scale 1:

| Rows | Seed 1 | Seed 2 |
|---|---|---|
| 0 to 15 | 6; 2.57, 2.70, 2.90 | 4; 2.19, 2.52, 2.76 |
| 16 to 31 | 6; 1.36, 1.77, 2.25 | 6; 1.91, 2.13, 2.32 |
| 32 to 47 | 1; 1.74 | 3; 0.83, 1.10, 2.06 |
| 48 to 63 | 3; 0.76, 0.88, 1.25 | 5; 0.75, 0.86, 1.05 |
| 64 to 79 | 3; 0.71, 0.84, 0.85 | 5; 0.69, 0.77, 0.97 |
| 80 to 95 | 4; 0.65, 0.86, 0.98 | 6; 0.59, 0.67, 1.03 |
| 96 to 111 | 1; 0.79 | 3; 0.73, 0.99, 1.02 |
| 112 to 127 | 4; 0.58, 0.63, 0.80 | 2; 0.75, 0.85 |
| 128 to 143 | 8; 0.53, 0.59, 0.78 | 6; 0.52, 0.64, 0.76 |
| 144 to 159 | 3; 0.48, 0.55, 0.56 | 4; 0.48, 0.58, 0.62 |
| 160 to 175 | 7; 0.50, 0.54, 0.60 | 3; 0.45, 0.50, 0.53 |
| 176 to 191 | 3; 0.45, 0.45, 0.49 | 3; 0.44, 0.46, 0.48 |
| 192 to 207 | 4; 0.44, 0.47, 0.49 | 5; 0.48, 0.49, 0.50 |
| 208 to 223 | 3; 0.40, 0.46, 0.46 | 4; 0.41, 0.44, 0.46 |
| 224 to 239 | 6; 0.38, 0.41, 0.46 | 2; 0.37, 0.37 |
| 240 to 255 | 2; 0.37, 0.39 | 3; 0.34, 0.39, 0.41 |

Scale 3:

| Rows | Seed 1 | Seed 2 |
|---|---|---|
| 0 to 15 | 6; 2.67, 2.77, 2.80 | 4; 2.51, 2.54, 2.72 |
| 16 to 31 | 6; 0.72, 2.11, 2.28 | 6; 2.11, 2.25, 2.42 |
| 32 to 47 | 1; 0.58 | 3; 0.79, 1.62, 1.77 |
| 48 to 63 | 3; 0.98, 1.05, 1.38 | 5; 0.96, 1.15, 1.52 |
| 64 to 79 | 3; 0.65, 0.82, 0.92 | 5; 0.73, 0.86, 1.00 |
| 80 to 95 | 4; 0.79, 0.82, 0.87 | 6; 0.78, 0.84, 0.93 |
| 96 to 111 | 1; 0.72 | 3; 0.83, 0.87, 0.93 |
| 112 to 127 | 4; 0.52, 0.70, 0.72 | 2; 0.61, 0.75 |
| 128 to 143 | 8; 0.48, 0.62, 0.69 | 6; 0.54, 0.60, 0.67 |
| 144 to 159 | 3; 0.52, 0.60, 0.62 | 4; 0.50, 0.52, 0.56 |
| 160 to 175 | 7; 0.45, 0.57, 0.59 | 3; 0.49, 0.56, 0.56 |
| 176 to 191 | 3; 0.44, 0.46, 0.53 | 3; 0.43, 0.48, 0.49 |
| 192 to 207 | 4; 0.39, 0.44, 0.48 | 5; 0.42, 0.48, 0.51 |
| 208 to 223 | 3; 0.41, 0.43, 0.47 | 4; 0.41, 0.44, 0.45 |
| 224 to 239 | 6; 0.36, 0.43, 0.48 | 2; 0.42, 0.46 |
| 240 to 255 | 2; 0.39, 0.41 | 3; 0.40, 0.40, 0.47 |

Scale 10:

| Rows | Seed 1 | Seed 2 |
|---|---|---|
| 0 to 15 | 6; 2.49, 2.75, 2.84 | 4; 2.52, 2.63, 2.75 |
| 16 to 31 | 6; 1.42, 2.25, 2.36 | 6; 2.18, 2.30, 2.38 |
| 32 to 47 | 1; 0.59 | 3; 0.62, 1.49, 1.80 |
| 48 to 63 | 3; 0.90, 1.12, 1.21 | 5; 1.16, 1.39, 1.51 |
| 64 to 79 | 3; 1.01, 1.02, 1.08 | 5; 0.63, 0.94, 1.03 |
| 80 to 95 | 4; 0.59, 0.81, 0.95 | 6; 0.48, 0.82, 0.87 |
| 96 to 111 | 1; 0.81 | 3; 0.77, 0.83, 0.91 |
| 112 to 127 | 4; 0.59, 0.73, 0.73 | 2; 0.63, 0.70 |
| 128 to 143 | 8; 0.42, 0.65, 0.70 | 6; 0.47, 0.65, 0.68 |
| 144 to 159 | 3; 0.59, 0.61, 0.61 | 4; 0.42, 0.53, 0.67 |
| 160 to 175 | 7; 0.50, 0.55, 0.62 | 3; 0.50, 0.51, 0.52 |
| 176 to 191 | 3; 0.37, 0.41, 0.43 | 3; 0.42, 0.42, 0.48 |
| 192 to 207 | 4; 0.37, 0.51, 0.53 | 5; 0.38, 0.43, 0.50 |
| 208 to 223 | 3; 0.31, 0.33, 0.49 | 4; 0.32, 0.38, 0.40 |
| 224 to 239 | 6; 0.40, 0.41, 0.50 | 2; 0.43, 0.48 |
| 240 to 255 | 2; 0.32, 0.50 | 3; 0.33, 0.42, 0.47 |

Taken from the tables:

| | Scale 1 | Scale 3 | Scale 10 |
|---|---|---|---|
| Doubling of the middle unit of rows 0 to 15, steps (seed 1, seed 2) | 4,180, 4,500 | 1,360, 1,490 | 411, 431 |
| The same for rows 16 to 31 | 7,280, 5,490 | 1,860, 1,710 | 514, 499 |
| Deepest band whose middle unit gained, both seeds | 32 to 47 | 48 to 63 | 48 to 63 (seed 1: 64 to 79) |
| What the middle unit of rows 240 to 255 kept | 0.39, 0.39 | 0.40, 0.40 | 0.41, 0.42 |

Water alone has taken 31% of the first waveband and 17% of the second by row 48, and 39%
and 22% by row 64 (law L6's trial shares, 8 and 4 in 1,024 a cell). Units above take more.

### Part 3: a population

| Run | Pieces, and of those over a thousand million, at the start, the quarters and the end | Built matter of all pieces at the same | Divisions | Moves cut short |
|---|---|---|---|---|
| Q3 (scale 3, rows 4 to 60) | 16/16, 96/96, 342/341, 739/722, 1,214/990 | 4,800, 18,130, 53,546, 84,014, 98,425 | 1,198 | 2,403 |
| P3 (scale 3, rows 32 to 224) | 16/16, 31/31, 50/49, 95/92, 213/206 | 4,800, 4,106, 6,705, 13,966, 28,764 | 197 | 394 |
| P10 (scale 10, rows 32 to 224) | 16/16, 32/32, 52/52, 73/68, 121/113 | 4,800, 4,421, 5,011, 7,908, 15,452 | 105 | 210 |
| P1 (scale 1, rows 32 to 224) | 16/16, 25/25, 32/32, 45/45, 58/58 | 4,800, 4,013, 4,683, 6,666, 8,069 | 42 | 84 |

A quarter is 7,000 steps (2,000 in P10; 10,500 in P1). The seed drew every unit of the
three P runs between rows 32 and 143. Moves cut short are two for each division, as E018
found, and seven more in Q3. No piece was removed and no division refused in any run.
The counter of spending scaled down for want of energy rose in every run of parts 2 and 3
(7,629,191 in Q3), as in E020.

**Q3 by depth** (pieces; pieces over a thousand million; built matter):

| Rows | Step 7,000 | Step 14,000 | Step 21,000 | Step 28,000 |
|---|---|---|---|---|
| 0 to 15 | 24; 24; 4,950 | 142; 142; 28,810 | 266; 266; 56,677 | 320; 320; 67,196 |
| 16 to 31 | 29; 29; 6,440 | 102; 102; 13,310 | 308; 305; 19,138 | 509; 480; 24,546 |
| 32 to 47 | 30; 30; 5,218 | 50; 50; 7,397 | 67; 65; 5,491 | 212; 134; 5,439 |
| 48 to 63 | 9; 9; 1,037 | 23; 23; 3,027 | 44; 42; 1,296 | 66; 32; 995 |
| 64 and below | 4; 4; 485 | 25; 24; 1,002 | 54; 44; 1,411 | 107; 24; 249 |

**What Q3 looks like at the end** (pictures of dissolved oxidant, light and oxidised A; the
lead's reading of the saves):

- The pieces lie in two packed layers against the surface, 20 to 30 rows thick, over
  columns 190 to 330 and 370 to 465 of 504. The rest of the surface is empty. Columns with
  a living piece in rows 0 to 47: 91, 184, 246 and 266 of 504 at the four quarters.
- Store over built matter of the middle unit (4 is full): in rows 0 to 15 it is 2.10,
  2.45, 3.96 and 4.00 at the four quarters; in rows 16 to 47 it is 0.45, 0.01, 0.01, 0.01.
- Oxidised A in the water of columns 200 to 320, against columns 20 to 140 at the same
  depth: rows 0 to 3, 0.010 against 2.780; rows 4 to 7, 0.033 against 2.781; rows 8 to 15,
  0.296 against 2.784; rows 16 to 23, 1.211 against 2.790; rows 32 to 47, 2.241 against
  2.815. The least in any cell under the layer: 0.002.
- All the water of the world still holds 95.0% of its oxidised A.

**Time taken** (builder, two threads, not quiet), seconds: part 1 worlds A to E 1, 11, 18,
46, 88; part 2 about 320, 106 and 35 a run at scales 1, 3, 10; Q3 1,100, P3 750, P10 216,
P1 771. The records are 1.4 GB.

**Not done:** nothing of what the file lists. The builder left out the dissolved matter in
the unit's own cell; the lead took it from the saves.

### The predictions

| Prediction | Outcome |
|---|---|
| Checks 1 and 2 pass | Right |
| Check 3 passes | **Wrong** (1.640). The pass line came from a program with scattered light on |
| World D between 1.0 and 1.3 | **Wrong.** World D is world A to the last unit |
| Worlds B and C between A and D | Empty: all four are the same |
| World E within a tenth of D | Right (1.688 against 1.640) |
| At scales 1 and 3, gain above a depth between rows 40 and 100, the two within 30 rows | Right (about rows 48 and 64) |
| At scale 10 the depth is shallower, or no unit gains | **Wrong.** The same as scale 3, or 16 rows deeper |
| Check 4 fails; Q3 reaches 100 to 300 | **Wrong.** 990 |
| P3 reaches 40 to 120 | **Wrong.** 206 |
| P1 and P10 do not double | **Wrong** in units (58 and 113); in built matter P1 grew 1.7 times and P10 3.2 times |

Three right of ten, one empty, six wrong. Five of the six wrong ones expected less than
the world gave.

### Readings (the lead's)

1. **Open water is not what slowed E020's units.** A unit near the surface grows the same
   in a closed world of 24 by 24 cells and in open water, to the last unit: at these
   amounts its uptake does not depend on how much the water holds. The slow doubling seen
   in E020 (10,800 steps) was depth: those units lay between rows 37 and 66.
2. **The unit lives only near the surface.** It gains down to about row 50 to 60, where
   water alone still passes 61 to 69% of the first waveband. Law L7's page already says
   why: a unit is digested in proportion to how far its store is from full, and at an
   empty store faster than it can grow. A third less light is the difference between
   doubling in 1,400 steps and wasting.
3. **Scale changes the generation length and little else.** The doubling in the top rows
   goes as one over the scale (4,300, 1,400 and 420 steps) and the depth of gain is the
   same within 16 rows. What does not scale: how fast pieces sink, the flow, and the
   spreading of what is dissolved.
4. **A population placed in the light multiplies, and what stops it is itself.** Q3's
   built matter doubled in about 3,650 steps over the first quarter and in about 30,000
   over the last. The pieces pack into layers under the surface. At the top of a layer the
   units have full stores and almost no dissolved matter to build with (a 280th of the
   open water's); below row 16 they are shaded and their stores are empty. Nothing moves a
   piece away from its sisters except the push at division and a flow that takes 165,000
   steps to go round (about 118 generations).
5. **The number of pieces is not growth.** P3's pieces doubled in its first quarter while
   their built matter fell by a seventh: a unit placed at 300 divides at 315.
6. **The lead's predictions erred the other way this time.** After E020 he expected too
   little. The figures for parts 2 and 3 rested on one run and said so.

### What it means, by the file's own list

- "World D as world A, and gain only in the top rows": light at depth is the cause. What
  is to be set is the water's taking of light, the rate of self-digestion against growth,
  or where units are placed.
- "Check 4 passes": a population multiplies with temperature taken out and units placed
  high. The constants can be set with those two choices stated as our hand.
- Check 3's failure is the lead's pass line, not the engine. The generation length at
  scale 3 is about 1,400 steps in the best light, not 1,100. That figure goes to Om.

**Verdict: checks 1, 2 and 4 pass; check 3 fails on a pass line the lead drew from the
wrong setting. With temperature changing no rate and units placed in the top 60 rows, the
eleven laws carry a unit that only grows and divides, at every scale tried.** Plan check 7.
