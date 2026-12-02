# E004. Pieces of matter in water: weight, resistance, contact

**Written 2 Dec 2026, before anything is built or run. Step 1, part 1b of the plan.**

## The question

Does law L2 (`docs/spec/laws.md`), built in the engine, do exactly what the lead worked by hand,
conserve what it should, repeat exactly, and run fast enough for bodies?

It serves: Q15 (how faithful mechanics must be), Q3 (cost), and the settling route to bodies
(note 56), which needs matter that sinks faster as a clump.

## What is built

Pieces of matter in the engine: law L2 and nothing more. No adhesion, no sliding resistance, no
turning, nothing alive. Pieces and dissolved matter do not yet affect each other.

The lead's separate program `docs/spec/worked/L2.py` is the reference. It was written before the
engine's version and the builder ports the test worlds from it, not the law.

## The checks, each with its pass line

A typical piece: radius 131,072, weight 1,048,576, stiffness 1,024.

| # | Check | Pass |
|---|---|---|
| 1 | One step, four pieces apart: typical; twice the radius and four times the weight; weight reversed; no weight | They move 32, 64, −32 and 0 down |
| 2 | A piece of weight 1,000, for 32,768 steps | It has moved exactly 1,000 |
| 3 | A typical piece starting just touching the floor | Overlap 32, 56, 74, 87 after steps 1 to 4; never above 128; exactly 128 at step 200 and at step 2,000 |
| 4 | Two typical pieces overlapping by 62,144, no weight | Each moves 7,768 in the first step, in opposite directions |
| 5 | A tower of eight typical pieces, centres in one vertical line, until nothing has moved for 200 steps | Overlaps from the floor up exactly 1,024, 1,792, 1,536, 1,280, 1,024, 768, 512, 256; no piece has moved sideways |
| 6 | Two typical pieces touching, side by side, and again one above the other: distance sunk between step 100 and step 1,124 | Between 39,280 and 39,300 for each piece (one alone: 32,768); the gap between them still 0 |
| 7 | The heap of 54 (`wide_heap` in the reference), 20,000 steps: at every step, the forces of all contacts summed, and the vertical forces summed | The first is exactly zero; the second equals the weights plus the pushes of floor and surface |
| 8 | The same heap: the deepest overlap at every step, and moves cut short | Never above 16,384 (an eighth of a radius); none cut short |
| 9 | The patch of 19 squeezed to four fifths (`relax` in the reference) | The stored energy of the overlaps never rises; no move cut short |
| 10 | **Control for 9:** the same with contact four times stiffer than the law allows | At least one move cut short. If none, check 9 proves nothing |
| 11 | The pair of check 4 placed across the left and right edge | The same moves as in check 4 |
| 12 | Two pieces with the same centre | They separate; the same result on 1, 3 and 12 threads; among seeds 1 to 8 both directions occur |
| 13 | The heap of 54 for 5,000 steps, and 5,000 pieces for 500 steps, on 1, 2, 3, 6 and 12 threads | One fingerprint each |
| 14 | **Against the lead's program:** the heap of 54 after 20,000 steps, and each small world above, piece by piece | Every position, last displacement and remainder identical |
| 15 | Movement turned off | No piece changes; dissolved matter spreads as before |
| 16 | Every test of E001 and E002 | Pass, with their fingerprints unchanged |

## Measured, with no pass line

Piece updates per second for 10,000 and for 100,000 pieces in a settled heap, on one thread and on
six, and the mean number of neighbours per piece.

## Predictions, written before the run

- All sixteen checks pass. Checks 1 to 6 and 14 are figures from the lead's program, so a
  difference means one of the two programs does not compute the law as written.
- **At least 1 million piece updates per second on one core.** The lead's reason is thin: a piece
  in a heap has about six neighbours, and each costs a square root and a few divisions. Not
  measured; could be wrong by three times either way.
- Six threads give at least 3 times one thread for 100,000 pieces.

## What a no would mean

- **Checks 1 to 6 or 14:** the law as built is not the law as written, or the lead's program is
  wrong. The first differing step and piece is found by hand before anything else is done.
- **Check 7:** contacts are not equal and opposite. Nothing is built on the law until they are.
- **Check 8:** matter can pass through matter at these constants. The constants are the lead's
  to change, by the stated relation between sinking speed and overlap, and the experiment is run
  again.
- **Check 9 fails, or check 10 passes none:** the claim that the law is stable by construction
  is false, or untested.
- **Check 13:** the engine is not repeatable with pieces. Nothing is built on it until it is.
- **Under 1 million updates per second:** 2,000 bodies of 100 units would run at under 5 steps
  per second on one core. Then the card, or a coarser way to find neighbours, before bodies.

## What this does not answer

Whether a clump sinks faster than its pieces: that needs adhesion, the next law. The prediction
is written in L2 (seven pieces: 74 units a step). The cost of a body-sized load with every law
present is a later measurement.

## Machine time

Under twenty minutes.
