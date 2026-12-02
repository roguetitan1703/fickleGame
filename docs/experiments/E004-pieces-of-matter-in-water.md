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

## Result

**Run 2 Dec 2026. Engine at commit b056cc7 (branch `engine-1b-pieces`), built by a Sonnet builder
from plan B004 and merged into `pen-a2`, with one correction by the lead described below. Nothing
above this line was changed after the run.**

**Verdict: yes on one machine. Law L2 in the engine does exactly what was worked by hand.**

| # | Check | Result |
|---|---|---|
| 1 | One step, four pieces | 32, 64, −32, 0 |
| 2 | Weight 1,000 for 32,768 steps | Moved exactly 1,000 |
| 3 | A piece on the floor | 32, 56, 74, 87; never above 128; 128 at steps 200 and 2,000 |
| 4 | Two overlapping pieces | 7,768 each, opposite |
| 5 | Tower of eight | 1,024, 1,792, 1,536, 1,280, 1,024, 768, 512, 256, at rest by step 1,652; none moved sideways |
| 6 | Two touching, sinking | 39,291 for each piece, side by side and one above the other; gap 0 |
| 7 | Forces summed, heap of 54, 20,000 steps | Contacts sum to zero and vertical forces balance at every step |
| 8 | Deepest overlap, moves cut short | 12,264, under the 16,384 allowed; none cut short |
| 9 | Squeezed patch | Energy never rises; none cut short; at rest in 58 steps |
| 10 | Control: contact four times stiffer | 78 moves cut short, so check 9 could have failed |
| 11 | Across the edge | The same moves as check 4 |
| 12 | Same centre | They separate; same on 1, 3 and 12 threads; both directions occur among seeds 1 to 8 |
| 13 | Threads 1, 2, 3, 6, 12 | One fingerprint each: `acb96ebd52d20d83` (heap of 54), `f475c7c1f9712355` (5,000 pieces) |
| 14 | Against the lead's program | Identical in all 13 comparisons run by the lead: every small world at step 300, the tower also at 2,500, the heap of 54 at 3,000 and at 20,000 |
| 15 | Movement off | No piece changes; dissolved matter spreads as before |
| 16 | E001 and E002 | All pass; fingerprints `b6ad282e3e0168c6` and `af1a177b11c2ba3a` unchanged |

The builder ran everything. The lead reran every test and ran check 14.

**Speed** (builder's figures; not rerun by the lead, because another measurement was using the
machine):

| Pieces | Neighbours each | One thread | Six threads |
|---|---|---|---|
| 10,000, not touching | 0 | 11.2 million updates per second | 16.2 million |
| 100,000, not touching | 0 | 11.4 million | 23.5 million |
| 10,000, touching | 7.0 | 3.8 million | 9.4 million |
| 100,000, touching | 7.0 | 4.0 million | not measured |

**Prediction against result.**

- *All sixteen checks pass:* they do.
- *At least 1 million piece updates per second on one core:* 3.8 million with seven neighbours
  each. The prediction held with room.
- *Six threads at least 3 times one for 100,000 pieces:* **not answered.** That run was not
  finished. For 10,000 pieces six threads gave 2.5 times.

**Two faults in the lead's build plan, both found by the builder.**

- The plan put the new movement flag into every world, which would have changed the saved bytes
  and so the fingerprints of E001. The builder kept the old bytes for a world with no pieces.
  That left a fault of its own: such a world, saved and loaded, came back with movement off, so
  pieces added afterwards would not have moved. The lead corrected the loading and added a test
  for it (`e4_saved_flags_round_trip`).
- The plan's speed measurement placed pieces three radii apart, where none touch, and let them
  settle for 2,000 steps, in which a piece sinks half a radius. So it measured pieces in open
  water. The builder reported this and added a run with pieces touching, which is the figure
  that matters.

**What it means.**

- Law L2 is final for one machine. The second-machine check is owed with E001's.
- For Q3: at 3.8 million updates per second, 2,000 bodies of 100 units (200,000 pieces) would
  take about 50 milliseconds a step on one core for this law alone, about 19 steps per second.
  That is workable for a first world and not for a large one. How well it divides over threads is
  not yet known.
- What the law does not do is unchanged: nothing resists sliding, so heaps flow and a ring would
  fold. Adhesion with resistance to sliding and peeling is the next law, and with it the
  prediction that a clump of seven sinks at 74 units a step.

**Departures from the build plan.** The two above.

### Speed in a real heap, measured afterwards (2 Dec 2026, branch `engine-1b-speed`, 1660b99)

Pieces placed touching in a world 256 pieces wide and left 3,000 steps before timing. Engine as
it was before E006, which started its threads anew at every step. Builder's figures, middle of
three, in millions of piece updates per second; not rerun by the lead. The run of 400,000 pieces
had not finished when this was written.

| Pieces | Neighbours each | 1 thread | 2 | 3 | 6 | 12 | Deepest overlap |
|---|---|---|---|---|---|---|---|
| 10,000 | 5.9 | 4.69 | 5.73 | 6.72 | 9.73 | 10.65 | 6,546 |
| 100,000 | 6.0 | 3.46 | 5.69 | 7.38 | 10.79 | 14.20 | 39,291 |

On one thread 95 to 97% of the time is computing forces and moves; 3 to 5% is finding neighbours.
No move was cut short.

**The prediction left open.** Six threads at least 3 times one for 100,000 pieces: 3.1 times.
Held, narrowly. For 10,000 pieces it is 2.1 times.

**A finding the lead did not ask for.** The heap of 100,000 is about 390 rows deep, and its
deepest overlap after 3,000 steps is 39,291, about a third of a radius, and still growing. The
law says why: each contact carries the weight above it, so the overlap grows by 256 units, about
a five-hundredth of a radius, for every row of depth. At the trial constants a heap 64 rows deep
already squeezes its lowest pieces by an eighth of a radius. So the trial constants are not fit
for deep sediment or for bodies hundreds of units across. The remedy is in the law's own
relation: a lighter piece, which means slower sinking, or more steps of contact for each step of
the world. Which one is the lead's to decide when the constants are set by the criteria of
choice 7, and it has a cost in speed either way.

### Correction to the paragraph above, and the same measurement on the new engine (2 Dec 2026, engine fea203f, merged)

**The lead's reading above was wrong in one part and unsupported in another.**

- *Wrong:* "still growing". Measured since: the deepest overlap in the heap of 100,000 is 33,929
  after 20,000 steps, down from 39,291 after 3,000. It was falling, not growing. The lead wrote
  "still growing" without a second measurement.
- *Unsupported:* that the figure shows the weight of 390 rows pressing on the lowest. Neither
  figure is a settled value: by the law a heap that deep needs several hundred thousand steps to
  settle, and no run was that long. What makes the overlap largest at 3,000 steps has not been
  examined. For the heap of 10,000 (39 rows) the deepest overlap rises from 4,185 at 200 steps to
  6,546 at 3,000.
- *What stands:* the law's relation, 256 units of overlap for each row of depth, is confirmed
  exactly for a tower of eight (check 5) and nowhere deeper. That a heap 64 rows deep would be
  squeezed by an eighth of a radius is a prediction from the law, not a measurement. It is still
  the reason to expect the trial constants to be unfit for deep heaps, and it is to be tested by
  a tower of 64 run to rest before the constants are set.

**Speed on the engine as it now is** (each species in its own block, threads kept; builder's
figures, middle of three, millions of piece updates per second; the lead reran the tests, the
fingerprints, the comparison with the lead's own program, and one speed figure):

| Pieces | 1 thread | 2 | 3 | 6 | 12 |
|---|---|---|---|---|---|
| 10,000 | 3.71 | 5.63 | 7.41 | 12.15 | 13.67 |
| 100,000 | 3.54 | 5.40 | 7.25 | 11.77 | 17.68 |

Six threads now give 3.3 times one thread at both sizes (2.1 and 3.1 times before the threads
were kept). No move was cut short in any run. For Q3: 200,000 pieces, which is 2,000 bodies of
100 units, would take about 17 milliseconds a step on six threads for this law, about 60 steps
per second.

### The tower of 64, run to rest (2 Dec 2026, engine 4a4ee2e, merged)

The prediction written in the correction above, tested. Builder's run and the lead's rerun agree
in every figure.

- It comes to rest at step 125,777, with no piece moved sideways and no move cut short.
- Overlap with the floor: 8,192, which is 64 times 128.
- Overlap of each pair from the bottom up: 16,128, 15,872, 15,616 and so on down by 256 each time
  to 768, 512, 256. Each contact carries exactly the weight above it, as for the tower of eight.
- The largest overlap at any step was 16,129, one unit above the resting value.

**So the prediction holds exactly:** at the trial constants the lowest pair of a tower 64 deep is
squeezed by 16,128 units, an eighth of a radius, and the squeeze grows by 256 units for every row
of depth. The trial constants are unfit for anything much deeper than that. This is now a
measurement, at depth 64.

**Also measured, and slower than the lead's rough figure.** The lead had written that a body `n`
pieces across needs on the order of `n` squared steps to pass a push through. The tower of eight
took 1,952 steps to rest and the tower of 64 took 125,777: about 30 times `n` squared in both.
So a column 64 deep takes over a hundred thousand steps to settle under its own weight. That is
the cost of resolving contact one neighbour at a time, and it bears on how large a body or a bed
of sediment can be before a different way of resolving contact is needed.
