# E010. Pieces of matter on the graphics card

**Written 2 Dec 2026, before anything is built or run. Step 1, part "1a, graphics card". Decided
in the first check against the plan (`docs/plan/checks/C001-after-three-laws.md`) after Om asked
why the graphics card was not the target of the engine's design.**

## The question

Does a graphics card compute law L2 (a piece of matter in water: weight, the water's resistance,
contact) with results identical to the engine, on both of this PC's graphics parts, with nothing
leaving the card during a run? And how fast?

It serves: Q3. It is the second graphics-card check of step 1 in the plan (the first, E003, was
for a law on the grid).

## What is built

In the measuring program `gpu/`, not the engine. Bonds (law L3) are not included: they are not
merged yet.

Decided by the lead:

- **Each piece gathers its own sum.** The kernel for one piece reads the old values of the pieces
  near it and writes only that piece's new values. This is how the engine already computes L2.
- **Neighbours are found through a grid of bins held on the card** and rebuilt on the card at
  every step. A bin is at least as wide as the largest reach between two pieces in the world.
  How it is rebuilt is the builder's choice. If any fixed capacity is exceeded the run stops with
  an error; a piece is never dropped.
- **The order of pieces inside a bin must not matter**, and it does not by the law: every sum is
  of integers, the random bit for coincident centres is computed from the two pieces' numbers,
  and the scaling of covers uses the piece's whole sum. The pieces keep their numbers and are
  saved in the order of their numbers.
- **Each property of a piece in its own array** (research note 77).
- **No floating point anywhere in the kernel.** The integer root is computed in integers.
  Division is 64-bit integer division, which rounds toward zero as the law does.
- **Nothing is moved between the card and the processor during a run.** The pieces are read back
  once at the end.
- The engine widens one product (the contact force times a distance) to 128 bits when it does
  not fit in 64. A card has no 128-bit integers. The kernel counts every time that product would
  not fit and the run is not valid if the count is above zero. The builder reports whether any
  input within the law's stated limits can reach it; the law says none can.

## The checks, each with its pass line

| # | Check | Pass |
|---|---|---|
| 1 | Every case of pieces the engine has (`engine/src/cases.rs`), each for the number of steps its test uses, on device 0 and on device 1 | The saved bytes of the pieces equal the engine's, case by case |
| 2 | The heap of 54 for 300 steps and the 5,000 pieces of E004 check 13 | Fingerprints `acb96ebd52d20d83` and `f475c7c1f9712355` on both devices |
| 3 | A heap of 100,000 pieces, 300 steps | The engine's fingerprint, computed in the same session, on both devices |
| 4 | Check 3 five times in one run of the program and in two separate runs | One fingerprint throughout |
| 5 | The counts the engine keeps (moves cut short, pairs with coincident centres) | Equal to the engine's in checks 1 to 3 |
| 6 | The count of products that would not fit in 64 bits | 0 in every check |

## Measured

Piece updates per second (pieces times steps, by the clock, the read-back excluded) for heaps of
1,000, 10,000, 100,000 and 1,000,000 pieces settled for 300 steps first: device 0, device 1, and
the engine on 6 and on 12 threads in the same session. For 100,000 pieces, the share of a step
spent rebuilding the bins.

## Predictions, written before the run

- Checks 1 to 6 pass on both devices. The arithmetic is integers only and E003 showed both
  graphics parts compute 64-bit integer arithmetic alike. The lead is less sure than for E003:
  there are many more operations, with division and a root among them.
- **The GTX 1650 computes 100,000 pieces at between 4 and 10 times the engine on six threads**
  (the engine: 11.8 million piece updates a second), so between 47 and 118 million. Reason:
  research note 77 reports 6 to 17 times against a whole processor for particle codes, and this
  law has 64-bit division and an integer root in it, which a card does slowly.
- **For 1,000 pieces the card is slower than the engine.** A card needs enough work (note 77).
- The AMD part: between a sixth and a third of the GTX 1650, as for spreading.

## What a no would mean

- **A difference on one device or both:** found by the first step and piece where it appears.
  Until it is understood, pieces stay on the processor and the laws are not changed to suit a
  card.
- **Identical but no faster than the processor:** the form of the law (division and root for
  every pair) is what a card does badly. Then the lead looks at which operation takes the time
  before any law is changed.

## What this does not answer

Bonds on the card (after E007). The grid and the pieces on the card together, which law L4
needs. Whether a world's whole step fits in the card's 4 GB.

## Machine time

Under thirty minutes.
