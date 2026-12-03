# E020. The constants: the lifeless world, and units that only grow and divide

**Written 4 Dec 2026, before anything is built or run. Step 1; the last experiment before
step 2. It also does step 1's check "the lifeless world".**

## The question

With every law written so far switched on together, which values of the constants give a
world in which units that do nothing but grow and divide (no genome, no network, one rule
given by hand) multiply, stay in the light, level off for want of light, and return their
dead to the water; and how short can a generation be while that still holds?

It serves: plan check 5 ("the constants, set once"). Until now every law has been tested
alone or beside one other. Nothing has yet shown that they make a world together.

## What is built

By build plan B016, after B015 (the circulation) is merged: three constants of the engine
become values of the world (the capacity of a unit of B; the rate of self-digestion; the
leak of the store), and one command makes a world with units scattered in it. Nothing in a
law changes: with the trial values every result is as before.

## The worlds

- **The lifeless world:** 2,000 by 1,000 cells, the trial amounts dissolved (a thousand
  million of each oxidised form in every cell), light of 4,000 million entering each top
  cell in each waveband, heat, the flow of law L11, no pieces. 200,000 steps.
- **The small world:** 504 by 504 cells, two rolls of 252 by 256 (`cs = 16`, `cq = 17`,
  `nc = 4`), 16 units of thirds (a hundred thousand million of each element, as the case
  `growing`) at places drawn from the seed between rows 32 and 224, each dividing in equal
  halves when its built matter reaches 315 thousand million, adhesion 0. Every law on.
  Three scales, each with the capacity, the light, the dissolved matter, the rate of
  self-digestion and the leak multiplied together:

| Scale | Doubling of a unit alone, once its store has filled (the lead's program) | Steps run (12 such doublings) |
|---|---|---|
| 1 | 3,150 to 3,900 | 42,000 |
| 3 | 1,030 to 1,290 | 14,000 |
| 10 | 320 to 350 | 4,000 |

  (The unit of thirds alone in a world of 24 by 24 cells, not dividing, with self-digestion
  and the leak scaled too: 6,000, 2,400 and 800 steps of `docs/spec/worked/L9.py`. A unit
  that starts with an empty store grows slowly for about one doubling time while it fills:
  at scale 1 it gains 3% in its first 750 steps.)

  The surface loss `ks` is set for each scale from the lifeless world so that the top row
  of blocks settles at the same temperature, and `t0` is that temperature.

## The checks, each with its pass line

| # | Check | Pass |
|---|---|---|
| 1 | The lifeless world: the accounts | The three accounts of law L5 never change in 200,000 steps; no limit counter rises |
| 2 | The lifeless world: does it settle, and does it differ from place to place | Reported, with no pass line: the heat held by depth at 50,000, 100,000 and 200,000 steps; the step after which the top row of blocks changes by under one part in a thousand in 10,000 steps; whether any dissolved species differs between two cells by more than law L1's 7 units |
| 3 | The small world at each scale: the accounts | The three accounts never change; no amount is negative; no limit counter rises except moves cut short, and those number at most 4 for each division |
| 4 | The small world at each scale: the same run twice, and on 1 and 6 threads | The same saved bytes |
| 5 | The small world at each scale: the units multiply | At least 256 units at some record (four doublings of the 16) |

Checks 1, 3 and 4 failing means a fault, and nothing is chosen until it is found.

## Measured, at each scale (from the recorder's files alone)

The number of units at every record; the time to double while there are under 200; the
greatest number and the step it is reached; the share of units whose centre is below row
256 at the end; the least amount of each oxidised form held by the top 256 rows at any
record, as a share of the start; removals (units ended) and the built matter left in units
below row 256 at the end; the temperature of the top row of blocks at the end; moves cut
short against divisions; steps a second in the engine on 6 threads.

## The rule for choosing, written before the run

**The scale taken is the largest of the three at which all of these hold:**

- (a) from 32 units to 200, the time to double is no more than one and a half times the
  greater figure for a unit alone in the table above (the first doubling is left out,
  since the units start with empty stores);
- (b) the number of units stops rising, or its rise slows to under a tenth a doubling time,
  before the top 256 rows have lost nine tenths of any oxidised form: so it is light, and
  not the want of an element, that holds the population;
- (c) fewer than a fifth of all units lie below the rolls at the end.

If none of the three scales passes all of (a) to (c), no scale is taken and the result goes
to a plan check with the numbers.

## Predictions, written before the run

- Checks 1 to 5 pass at every scale.
- The lifeless world: the top row of blocks settles in under 100,000 steps (heat crosses
  the depth in about 60,000). Nothing dissolved differs from place to place, since nothing
  makes or uses it.
- Scale 1: doubling 3,200 to 5,000 steps; levels between 400 and 1,500 units (the budget
  gives 5 to 10 units for each strip four cells wide). Passes (a), (b), (c).
- Scale 3: doubling 1,100 to 1,800; passes (a) and (c); the lead is unsure of (b).
- Scale 10: fails (a) or (b): a unit alone needed all the dissolved matter spreading can
  bring it, and neighbours will share that.
- So the lead expects scale 3 or scale 1 to be taken, and leans to 3.

## What a no would mean

- **An account changes with every law on:** two laws that each pass alone disagree about
  an amount when together. The first step where it changes is found from the records.
- **The units do not multiply at scale 1:** the laws do not yet make a world that carries
  the simplest life. That goes to a plan check before anything of step 2 is built.
- **Units pile up below the rolls:** the flow is too weak or too shallow for the trial
  weight; the weight or the flow is changed, as constants, and the run repeated.

## What this does not answer

The three ways of living that came out too easy (free swelling, a shut surface, a unit made
mostly of C): a second part, written after this one's result, compares units of different
make-up at the scale taken. Whether being held for ever by a flow that never changes makes
life too easy. Anything about heredity.

## Machine time

About an hour in the engine (the lifeless world is most of it). The card cannot run these
worlds until make-up, division and the circulation are on it.

## Added 4 Dec 2026, before any run: Om has agreed the scale

Nothing above is changed. After this file was written Om agreed the lead's leaning: the
generation is that of scale 3 (a doubling of about 1,100 steps). So the experiment no longer
chooses among three; it tests one, and the other two are run as written to show what lies
on either side.

- **Scale 3 passes checks 3 to 5 and (a), (b) and (c):** it is taken, whatever scale 10 does.
  If scale 10 passes too, that is reported to Om as room for a shorter generation, and
  nothing is changed without his word.
- **Scale 3 fails any of them:** it is not taken. The numbers go to Om with the scale the
  rule above would have taken, and the constants are not set until he answers.

The predictions above stand as written, among them that the lead is unsure of (b) at
scale 3.

## Added 4 Dec 2026, before any run: the lifeless world is run narrow, for cost

"About an hour" above was wrong before anything ran. The engine does 10 to 12 steps a
second on the full world, so 200,000 steps are four to five hours, not one. Nothing in a
lifeless world differs from one pair of rolls to the next: no pieces, the same amounts
everywhere, the same light on every top cell, and a flow that repeats every 500 cells. So:

- **The long run is a world 500 by 1,000 cells** (one pair of rolls, the full depth), the
  same amounts, light, heat and flow, 200,000 steps. Checks 1 and 2 are read from it. It
  costs a quarter as much.
- **The full world of 2,000 by 1,000 is run for 20,000 steps.** Check 1 holds for it too,
  and at 10,000 and 20,000 steps its heat by depth is reported beside the narrow world's,
  as the mean for each cell of a row of blocks. Predicted: equal to within one part in a
  thousand. A larger difference means the narrow world does not stand for the full one,
  and the full world is then run the whole 200,000 steps.

Machine time, as a lower bound: an hour and a half for the narrow world, half an hour for
the rest.

## Result, 5 Dec 2026 (engine 7d889f1, branch `engine-1e-constants`, merged)

Run by a builder; the records read by the lead, who also read every save named below with
his own short program. The machine was not quiet (a card job ran beside every run), so the
speeds are low figures. The narrow lifeless world is 504 cells wide, not 500: the heat law
needs whole blocks of 8. `t0` was 64 thousand million, the temperature at which the light
entering equals the heat leaving the top row with `ks = 16`.

### The checks

| # | Check | Result |
|---|---|---|
| 1 | The lifeless world: the accounts | **Pass.** Narrow world, 200,000 steps, and full world, 20,000: the three accounts never change; no limit counter rises |
| 2 | The lifeless world: does it settle | Reported below. It had **not** settled in 200,000 steps |
| 3 | The small world: the accounts | The accounts never change and nothing is negative at any scale. Moves cut short 14, 6 and 0 against 7, 3 and 0 divisions (2 for each). **Fails to the letter:** the counter of spending scaled down for want of energy (law L5) rose to 478,748, 90,524 and 14,049. That counter rises whenever a piece is short of energy; the pass line did not except it |
| 4 | The same run twice, and on 1 and 6 threads | **Pass** at every scale (at scale 1 the run on one thread was 4,000 steps, not the whole 42,000). It passed only after a fault in the engine was mended: see below |
| 5 | The units multiply (256 at some record) | **Fails at every scale.** The greatest numbers were 23, 19 and 16 |

### The lifeless world, measured

- Top row of blocks, thousand millions for a cell: 64.0 at the start, 45.6 at 10,000 steps,
  55.8 at 50,000, 60.6 at 100,000, 63.4 at 200,000. In the last 10,000 steps it still rose
  by 1.8 parts in a thousand.
- Heat by depth at 200,000 steps, every tenth row of blocks from the top: 63, 125, 165,
  190, 207, 219, 226, 232, 235, 238, 240, 241, 242 thousand million. The world started at 64
  everywhere and is nearly four times that at the floor, still rising.
- The full world and the narrow one: the same figure in every row of blocks at 10,000 and
  at 20,000 steps, to the last unit.
- Dissolved matter: the greatest and least cell differ by 131 units in a thousand million
  at 10,000 steps and by 415 at 200,000.
- Engine, 6 threads, not quiet: 46.7 steps a second narrow, 13.1 full.

### The small worlds, measured

| | Scale 1 | Scale 3 | Scale 10 |
|---|---|---|---|
| Steps run | 42,000 | 14,000 | 4,000 |
| Units at the quarters | 23, 23, 23, 23 | 19, 19, 19, 19 | 16, 16, 16, 16 |
| Greatest number, and step | 23 at 6,500 | 19 at 800 | 16 at 0 |
| Divisions; units ended | 7; 0 | 3; 0 | 0; 0 |
| Built matter in all units, thousand millions: start, first quarter, half, end | 4,800; 1,452; 197; 0.0 | 4,800; 150; 0.0; 0.0 | 4,800; 0.0; 0.0; 0.0 (266 at step 400) |
| Time to double from 32 to 200 | never 32 | never 32 | never 32 |
| Share of units below row 256 at the end | 0 | 0 | 0 |
| Least of each oxidised form in the top 252 rows, share of the start | 0.990 | 0.998 | 0.999 |
| Top row of blocks at the end, thousand millions | 61.8 | 51.9 | 37.8 |
| The water at the units at the first quarter, in doublings of rate above `t0` | +0.4 to +3.5 | +1.7 to +5.8 | +3.7 to +9.0 |
| Steps a second, 6 threads, not quiet | 37.3 | 24.2 | 22.0 |

The units did not end: 23, 19 and 16 pieces are still counted at the end, holding next to
nothing (133 units of each element in all 19 at scale 3).

### The rule for choosing

No scale reached 32 units, so (a) cannot be measured and (b) and (c) have nothing to say.
**No scale is taken. The constants are not set.** By the note of 4 Dec the numbers go to
Om, and by "what a no would mean" the result goes to a plan check (`docs/plan/checks/C006`)
before anything of step 2 is built.

### The predictions

| Prediction | Result |
|---|---|
| Checks 1 to 5 pass at every scale | **Wrong.** 5 fails everywhere; 3 fails to the letter |
| The top row of blocks settles in under 100,000 steps | **Wrong.** Not settled at 200,000 |
| Nothing dissolved differs from place to place | **Wrong** by a little: 415 units in a thousand million |
| Scale 1: doubling 3,200 to 5,000 steps, levels at 400 to 1,500 units | **Wrong.** 23 units, then none alive |
| Scale 3 passes (a) and (c) | **Wrong** |
| Scale 10 fails (a) or (b) | Right in the outcome, wrong in the reason |

### A fault found in the engine by check 4

Since the heat law was built (700272b, 4 Dec), the engine on two or more threads read each
piece's temperature multiplier by the piece's place in its thread's share of the pieces and
not by its number. So with temperature changing rates, more than one thread, and pieces in
water of different temperature, the result depended on the number of threads. Mended in
2825c09 (one line). Results on one thread never changed. No recorded result is touched as
far as the lead can find: the full worlds timed on the card were run with temperature
changing no rate, and after the mend every engine test gives what it gave (176 pass and the
one known failure of E017) and the card program's checks are run again against the mended
engine (recorded in E014).

### Two runs outside this experiment, by the builder, to find the cause

Scale 3, 16 units, the same seed.

- **Scattered light on:** the units waste away as above.
- **Temperature changing no rate (`tds = 0`), 8,000 steps:** 34 units at the end. Built
  matter in all units, thousand millions: 4,800 at the start, 3,968 at 5,000 steps (its
  least), 4,255 at 8,000. At 8,000 steps the units above about row 55 hold stores partly
  full; every unit below row 84 holds less than it began with (15 at row 216, from 300).

### What the lead reads from this

1. **The water under the top row of blocks is hot, not cold.** The builder's report gave
   the cold top row as the cause. The saves say otherwise: the top row of blocks cools, and
   every row under about the third warms, because light is absorbed down to 300 cells and
   the heat it makes can leave only by spreading up to the top row. The settled state by
   the lead's arithmetic (`steady.py`, not in the repo; it gives the lifeless world's
   measured figures) is 64 thousand million at the top and, at row 32 where the shallowest
   units were put, 93 at scale 1, 150 at scale 3 and 349 at scale 10: 1.7, 5 and 17
   doublings of rate above `t0`, where the law holds the multiplier at 16 times.
2. **Law L8's own worked figures said this would kill the unit** (0.42 of a doubling warm:
   it barely grows; one doubling warmer: it wastes away). The lead wrote E020's predictions
   without carrying that figure into a deep world. The mistake is the lead's.
3. **Heat is not the whole of it.** With temperature changing no rate the units as a whole
   lost a sixth of their matter in 5,000 steps and had not regained it at 8,000. The
   budget's depth of gain (280 cells) was worked before law L7; here a unit gains only above
   about row 55 at scale 3. That figure is from one run and one seed.
4. **Not known:** how fast a unit near the top grows in open water, as against the unit
   alone in a world of 24 by 24 cells from which the doubling times were taken, where what
   it leaks cannot spread away. Experiment E021 measures it.
