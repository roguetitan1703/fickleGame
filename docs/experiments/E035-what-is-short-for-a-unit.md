# E035. What is short for a unit in world C?

**Written 5 Dec 2026, 18:40, before the print it needs exists (build B027) and before any
of it is read. By plan check 13's decision 2. A measurement on runs that exist: no new
world run.**

## The question

E034 found that over a range of four in the six drives the divisions of a unit of the lit
rows change by under a fifth. So something other than the drives holds a unit's building
there. **For a living unit of world C, at a step, which of three things holds its
building: its own capacity, the matter in its pools, or its usable energy?**

## How it arises in real organisms

The growth of free cells in a lit, mixed layer is held by light, by a dissolved nutrient,
or by neither (the cell's own machinery), and which one is found by measuring what the
cells hold: the internal store of the nutrient beside what growth needs (Droop's cell
quota), not by the amount in the water alone. The lead has this from memory of the
standard account and has opened no source for it here; it is used only to choose what to
measure, and nothing is concluded from it.

## What is read, as arithmetic

Law L5, part (c), for a unit at the start of a step. With `kt` the world's number (6 in
world C), `cap = (built B × kt) >> 10`, `D` the sum of its drives or 1,024, whichever is
greater (these units drive six acts: to reduce and to build each of A, B and C):

- each act **wants** `(cap × drive) / D`;
- reducing an element is **held** to a quarter of the pool's oxidised form of it;
- building is **held** to an eighth of the pool's reduced form;
- if `16 ×` what is reduced plus `2 ×` what is built is more than the store, both are
  cut to what the store pays.

Each living unit of a save (built matter above a thousand million) is put in one class,
the first that applies:

| Class | Meaning | Rule |
|---|---|---|
| E | energy is short | the cost of what its pools allow is more than its store |
| M-ox | matter from outside is short | not E; for at least one element the oxidised pool holds reducing below its want |
| M-red | reduced matter is short for the moment | not E, not M-ox; for at least one element the reduced pool holds building below its want |
| C | its own capacity | all six acts run at their want |

Also read for each unit: what it builds in the step over what the three building acts
want (0 to 1), and for the units of class M-ox the dissolved oxidised matter of their
cell beside that of the deep water.

Read on the saves of steps 105,000, 112,000, 119,000 and 126,000 of E030's T1 and T2
(hand-made units, drives 128), and of E032's G1 and G2 (units made by the genome), by
`fe units --pools` of build B027. By rows 0 to 7, rows 8 to 15, and row 16 and below.
Reported for each save apart and for each world summed: the number living, the share in
each class, the mean of built over wanted.

## Checks before anything is read as a result

| # | Check | Pass |
|---|---|---|
| 1 | The print adds up | In every save read, each pool column summed over the units equals the totals of that step |
| 2 | The reading rule is the law | For 200 living units of T1's save of step 119,000, run on one step: the built matter each gains is what the rule above gives, less what decayed, to within 2 units for each element |

If check 2 fails the lead's rule is wrong (the order of the cuts, a rounding, an act left
out) and nothing is read until it is right; the correction is dated here.

## Predictions

The lead's, with what each is carried from. Confidence is low: the same lead named the
supply of matter once from records and withdrew it.

| What | Predicted | Carried from |
|---|---|---|
| Rows 0 to 7, T1 and T2: share of the living in class E | under 0.10 | every unit's store is at the law's stop there (plan check 12, finding 4) |
| Rows 0 to 7: share in class M-ox | 0.40 to 0.70 | the top 16 rows hold dissolved matter at an eighth of the deep water's; double the drives shortens the time between divisions by 2% only |
| Rows 0 to 7: share in class C | 0.20 to 0.50 | half the drives lengthens the time between divisions by 49%, so at 128 some units run near their capacity; worked: at drives of 128 a unit wants 0.00073 of its built B a step, and doubling in 1,504 steps needs 0.00046 |
| Rows 8 to 15: share in class E | 0.40 to 0.80 | the store runs from full to empty in rows 8 to 11 |
| Row 16 and below: share in class E | over 0.90 | median store over built of 4 in 1,024 there |
| Built over wanted, mean, rows 0 to 7 | 0.5 to 0.8 | the two lines above |
| G1 and G2 beside T1 and T2 | every share within 0.10 of the hand-made world's | E032: the same level, time between divisions and life |

## What each outcome would mean

- **The lit rows are mostly M-ox.** What is short for a unit that has light is matter
  from the water. A better unit would then be one that gets more of it or needs less;
  which, and whether any such hand-made unit exists within the laws, is for plan check 14.
- **Mostly C.** Capacity holds them, and yet double the drives gained nothing in E034:
  the two do not agree, and the reading rule or E034's reading is looked at again before
  anything else.
- **Mostly E.** Light is short even at the top, against the store's reading: the same.
- **No class holds more than half.** Reported as that. The classes by row and the built
  over wanted say where a gain could come from, and plan check 14 weighs it.

No candidate for a better unit is built, scanned or queued before this is read and plan
check 14 is written.

## What this does not answer

Why half-drive units last longer below the lit rows. What a kind's share answers to over
many generations. Anything on the card.

## Machine time

Minutes: prints of 16 saves and one run of one step.

## Result, 5 Dec 2026, 19:39

Read with the program of build B027 as its builder made it (`fe-b027.exe`, commit
1866898; the builder's run of the tests: 248 pass and the known failure; the lead's own
run was still going when this was read, and the merge waits for it).

### The checks

**Check 1 passes:** in all 16 prints each of the seven pool columns sums to the totals of
that step.

**Check 2 failed at the first try and passes after two corrections of the lead's reading
rule**, as the file allows. Neither changes the classes' meaning:

- the decay of a step uses the rate of law L7 worked from the state at the start of that
  step, with world C's own number (2,304) in place of 768; the printed `kd` is the rate
  of the step before;
- the store's leak of law L7 (3 parts in 4,096 in world C, at least 1) is taken before
  the acts, so class E compares the cost with the store less that leak.

With both: of 600 readings (200 units of T1's save of step 119,000, run on one step) the
gain in built matter is the rule's figure in 314 and one less in 286 (the decay's draw);
none outside. Over all 1,708 living units of that save that build anything, the rule
gives what each built exactly.

### The classes (each world: its four saves summed)

| World | Rows | Living | E | M-ox | M-red | C | Built over wanted, mean |
|---|---|---|---|---|---|---|---|
| T1 | 0 to 7 | 1,354 | 0.000 | **1.000** | 0.000 | 0.000 | 0.258 |
| T2 | 0 to 7 | 1,360 | 0.000 | **1.000** | 0.000 | 0.000 | 0.254 |
| G1 | 0 to 7 | 1,331 | 0.000 | **1.000** | 0.000 | 0.000 | 0.265 |
| G2 | 0 to 7 | 1,417 | 0.000 | **1.000** | 0.000 | 0.000 | 0.274 |
| T1 | 8 to 15 | 1,565 | 0.532 | 0.300 | 0.000 | 0.169 | 0.787 |
| T2 | 8 to 15 | 1,568 | 0.543 | 0.293 | 0.000 | 0.165 | 0.783 |
| G1 | 8 to 15 | 1,582 | 0.536 | 0.294 | 0.000 | 0.171 | 0.786 |
| G2 | 8 to 15 | 1,654 | 0.554 | 0.278 | 0.000 | 0.168 | 0.781 |
| T1 | 16 and below | 6,322 | 0.909 | 0.000 | 0.001 | 0.091 | 0.346 |
| T2 | 16 and below | 6,318 | 0.898 | 0.000 | 0.001 | 0.102 | 0.356 |
| G1 | 16 and below | 6,281 | 0.897 | 0.000 | 0.001 | 0.102 | 0.356 |
| G2 | 16 and below | 6,461 | 0.899 | 0.000 | 0.001 | 0.100 | 0.356 |

Each of the 16 saves apart gives the same picture: in rows 0 to 7 the share in M-ox is
1.000 in every one (328 to 365 living), and in every unit of that class all three
elements are short. The store of the middle unit there is at the law's stop. The
dissolved oxidised A of the cell of the middle unit is 32 to 39 million in rows 0 to 7,
531 to 577 million in rows 8 to 15, and 1,660 to 1,724 million below; the water began at
3,000 million everywhere.

### Beside the predictions

| What | Predicted | Found | |
|---|---|---|---|
| Rows 0 to 7: class E | under 0.10 | 0.000 | Right |
| Rows 0 to 7: class M-ox | 0.40 to 0.70 | 1.000 | Wrong (the direction, not the size) |
| Rows 0 to 7: class C | 0.20 to 0.50 | 0.000 | Wrong |
| Rows 8 to 15: class E | 0.40 to 0.80 | 0.532 to 0.554 | Right |
| Row 16 and below: class E | over 0.90 | 0.909 in T1; 0.898 in T2 | Right in T1, just under in T2 |
| Built over wanted, rows 0 to 7 | 0.5 to 0.8 | 0.254 to 0.274 | Wrong |
| G1 and G2 beside T1 and T2 | within 0.10 | within 0.03 on every share | Right |

### By the list written beforehand

"The lit rows are mostly M-ox": in the top 8 rows every living unit, at every save read,
in four worlds, has usable energy at the stop and builds a quarter of what its machinery
wants, because its pools of oxidised matter do not hold more; and the water there holds
about a fiftieth of what the deep water holds. In rows 8 to 15 about half the units are
short of energy, three in ten of matter, and one in six runs at its capacity.

This agrees with what E034 measured and could not explain: a unit with half the drives
still wants twice what its pools give in the top 8 rows, and a unit with double gains
nothing there.

What it does not say: that matter is what a kind's share answers to. Two thirds of the
divisions are in rows 8 to 11 (plan check 12), where three things are short at once.
Which unit would be better, and whether one exists within the laws, is for plan check
14. Nothing is built, scanned or queued here.
