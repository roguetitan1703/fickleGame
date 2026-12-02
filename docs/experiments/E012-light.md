# E012. Light: by depth, through matter, captured, and scattered once

**Written 3 Dec 2026, before anything is built or run. Step 1, part 1b. It is built after E011
(the chemistry) is merged, because what a piece captures is the income of law L5.**

## The question

Does law L6 (`docs/spec/laws.md`), built in the engine, account for every unit of light that
enters (heat made, usable energy given, and what leaves through the surface), never go
negative, and give the figures the lead worked? Does matter shade what is under it, and does
the same matter receive different light when arranged differently? And what does it cost?

It serves: Q3 (cost), and three checks of step 1: "energy and each element conserved",
"arrangement and light" and "scattered light".

## What is built

In the engine, by build plan B009. Two new processes that can each be switched off: light, and
scattered light. The world gains the energy entering each top cell for two wavebands, the
water's share for each, and a table of hours. A piece gains three optical numbers for each
waveband, given by hand, and what its front and back halves captured in the last step.

## The checks, each with its pass line

Every figure is from `docs/spec/worked/L6.py`, the lead's separate program. A thousand million
units enter each top cell in each waveband unless said. "Captured" is in one step.

| # | Check | Pass |
|---|---|---|
| 1 | Every earlier test of the engine, and every earlier fingerprint | Unchanged: `b6ad282e3e0168c6`, `af1a177b11c2ba3a`, `acb96ebd52d20d83`, `f475c7c1f9712355`, `ce30539dd3caa0a9`, `5cf394fdf1a27dd8`; old saved files load and save byte for byte |
| 2 | No pieces, 64 rows (`empty`), one step | Heat in a cell of rows 0, 31, 62 and 63: 35,156,250; 15,139,128; 7,429,518; 916,784,822 |
| 3 | The same at a slope of one cell a row and of half a cell (`empty_slant`, `empty_half`) | Rows 0, 31, 62: 49,713,134; 15,537,594; 6,599,639. And 39,310,454; 15,414,766; 7,181,326 |
| 4 | One capturing piece, front half up, down, sideways (`one`, `one_down`, `one_side`) | Captured 869,722,238 in each. Front half: 459,819,526; 409,902,712; 434,861,119 |
| 5 | The same piece under light at a slope of one cell a row; an opaque piece (`one_slant`, `one_dark`) | Captured 1,144,709,056, front half 600,420,044. Opaque: captured 0, all 32,000,000,000 entering is heat |
| 6 | One piece under another; the upper moved aside; the upper opaque (`stack`, `stack_aside`, `stack_dark`) | The lower captures 664,731,456; 791,838,744; 279,897,858 |
| 7 | Twelve capturing pieces laid flat (`flat`) | 891,023,872 each |
| 8 | The same twelve as a hollow ring (`ring`) | 9,481,481,122 in all; the least 623,861,685 and the most 933,454,164 |
| 9 | The ring with the pieces pointing every way (`mixed`) | Each piece captures what it does in `ring`; front halves from 467 to 532 in 1,000 where the ring's are 463 to 537 |
| 10 | The ring of dense pieces (`ring_dense`) | From 530,514,447 to 3,611,430,526; 778,813,396 leaves through the surface |
| 11 | A piece above a floor of pale grains; no grains; grains with scattered light off (`bed`, `bed_bare`, `bed_once`) | Captured 1,008,871,180; 933,454,164; 933,454,164. Leaving through the surface: 1,657,347,258; 0; 0 |
| 12 | A piece beside a lit pale grain under a roof; without the grain (`beside`, `beside_bare`) | Captured 462,872,182 (the half facing the grain 231,797,390) and 402,308,336 |
| 13 | A day of twelve hours of four steps (`day`), 48 steps | Captured in the first step of each hour: 0, 0, 0, 286,177,257, 674,621,042, 869,722,238, 869,722,238, 674,187,390, 286,177,257, 0, 0, 0 |
| 14 | L5's piece growing by light (`grow`) | Income 1,866,908,339 a step. Built matter of each element 100,479,976,858 at 30 steps and 124,800,725,122 at 1,000 |
| 15 | At every step of every case | What entered equals heat made plus usable energy given plus what left through the surface. The three accounts of law L5 hold. No amount is negative |
| 16 | Every case on 1, 6 and 12 threads; and saved in the middle, loaded and run on | The same saved bytes |
| 17 | Light off in `grow`; scattered light off in `bed` | With light off: no heat, no income, and the world equal byte for byte to the same world without the new fields. With scattered light off: check 11's third figure |
| 18 | The lead's own: for every case, `fe case NAME --steps N` against `python docs/spec/worked/L6.py dump NAME N` at 1, 30 and 700 steps | Every line the same |

## Measured

- A world of 2,000 by 1,000 cells with 16 species and no pieces: steps per second on 1 and 6
  threads with light off and on.
- The same world with 100,000 pieces in a heap, exchange and chemistry on, every piece with the
  numbers (48, 8, 16) in both wavebands: steps per second on 1 and 6 threads with light off, with
  light on, and with scattered light on too; and the share of a step in each.

## Predictions, written before the run

- Checks 1 to 18 pass. The likeliest difference from the lead's program: which cell a line is
  in at a negative slope (the shift must round downward), and the order in which the heat of a
  step is added (after spreading, from what was there at the start).
- **With no pieces, light costs under 15% of a step of spreading with 16 species** on one
  thread. It is two passes over the grid with two multiplications a cell, against sixteen
  species spread.
- **Scattered light costs several times what direct light does:** sixteen more passes. With
  100,000 pieces the whole step runs at **70 to 90%** of its speed with light off.
- The lead's last two predictions of this kind were too hopeful, and this one may be too.

## What a no would mean

- **Light is not accounted for, or an amount goes negative:** the law as written is wrong; it is
  corrected in `laws.md` and worked again before anything is built on it.
- **A figure differs with the account exact:** the engine and the lead's program read the law
  differently; the law's text decides which is wrong.
- **A piece under another receives as much as one in the open:** the cover of cells by pieces
  is wrong.
- **The cost is far above the prediction:** scattered light is the first thing looked at. It is
  the part whose stated reason (telling the direction of light) the law's own working found
  not to hold; whether it is kept at that cost is then a question for the plan.

## What this does not answer

How a piece's optical numbers follow from what it is made of. Whether a unit can live on these
amounts: the constants are set later. Heat's movement and leaving: until that law, all light
ends as heat that stays, so no long run with light means anything. Damage by light. The
graphics card. The second machine.

## Machine time

Under twenty minutes.
