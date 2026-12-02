# E007. Bonds between pieces, and the turning of a piece

**Written 2 Dec 2026, before anything is built or run. Step 1, part 1b of the plan.**

## The question

Does law L3 (`docs/spec/laws.md`), built in the engine, do exactly what the lead worked by hand,
keep forces equal and opposite, and repeat exactly?

It serves: the settling route to bodies (note 56), which needs a clump that sinks as one; Q15
(how faithful mechanics must be for arrangement to matter); Q22 (whether bodies can be more than
clumps), since a filament or a ring needs a joint that resists bending.

## What is built

Law L3 in the engine, on top of L2: an axis and turning for every piece, the adhesion of its two
halves, and bonds. Nothing alive. The lead's separate program `docs/spec/worked/L3.py` is the
reference; it was written before the engine's version.

## The checks, each with its pass line

Typical pieces as in E004, adhesion 1,024 on both halves unless said.

| # | Check | Pass |
|---|---|---|
| 1 | Seven pieces in a compact clump, 600 steps, then 1,024 steps measured | 12 bonds, none broken; every piece sinks between 76,050 and 76,075 (one piece alone: 32,768) |
| 2 | **Control for 1:** the same with adhesion 0 | No bonds; the seven sink by different amounts, the least under 62,000 |
| 3 | Two bonded pieces pulled apart with 50% and 90% of the bond's strength, 4,000 steps | Not broken; gaps 16,384 and 29,490 |
| 4 | The same at 110% and 200% | Broken, at steps 22 and 8 |
| 5 | A chain of six bent by forces at its ends for 3,000 steps, then let go for 20,000 | 5 bonds throughout, none broken; bend under load 289,481; bend 20,000 steps after release 11,642 |
| 6 | A ring of twelve on the floor at the full trial weight, 30,000 steps | Height 81, 74, 72, 72, 72, 72 percent of the start at each 5,000 steps; 12 bonds, none broken |
| 7 | **Control for 6:** the same with adhesion 0 | Height 25 percent or less at 30,000 steps |
| 8 | Every bond, every step, in checks 1, 5 and 6 | The forces of a bond on its two pieces sum to zero exactly; the forces of all bonds and contacts sum to zero |
| 9 | Every check above on 1, 3, 6 and 12 threads | One fingerprint each |
| 10 | **Against the lead's program:** every world above, piece by piece and bond by bond | Every position, axis, last displacement, remainder and bond identical |
| 11 | A piece with front adhesion 1,024 and back adhesion 0, touched by a second piece first at its front and, in another world, at its back | A bond forms at the front and none at the back |
| 12 | A world saved with bonds, loaded and saved again; a run of 500 steps against 500 single steps | Byte for byte the same; one fingerprint |
| 13 | Every test of E001, E002, E004 and E006 | Pass, with their fingerprints unchanged |

## Predictions, written before the run

- All thirteen checks pass. Checks 1 to 7 are figures from the lead's program, so a difference
  means one of the two programs does not compute the law as written.
- **Speed: bonds cost less than half as much again.** For 100,000 bonded pieces in a heap, at
  least 2.3 million piece updates per second on one thread (L2 alone: 3.5 million). The lead's
  reason is thin: a piece has about six contacts and about three bonds of its own, and a bond
  costs about what a contact does.

## What a no would mean

- **Checks 1 to 7 or 10:** the law as built is not the law as written, or the lead's program is
  wrong. The first differing step, piece or bond is found by hand before anything else.
- **Check 8:** a bond is not equal and opposite. Nothing is built on the law until it is.
- **Check 9 or 12:** the engine is not repeatable with bonds. Nothing is built on it until it is.
- **Check 2 or 7 fails to differ from its partner:** bonds are not what holds the clump or the
  ring, and checks 1 and 6 prove nothing.

## What this does not answer

Whether a body parts by itself as it grows: that needs change of volume. Whether bending breaks
a bond at less than a straight pull: expected from the law, not yet worked by the lead, so not
tested here. What weight and stiffness should be: both E004 and the ring here say the trial
weight is too heavy, and that is settled when the constants are set.

## Machine time

Under twenty minutes.
