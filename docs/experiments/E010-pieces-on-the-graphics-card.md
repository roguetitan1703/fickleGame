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

---

## Result, 3 Dec 2026

**Identical: yes, on both graphics parts. Speed: 3.6 to 4.0 times the engine on six threads, at
or just under the bottom of the lead's prediction.** Built on branch `gpu-pieces-e010` (program
ec287ba), merged 3 Dec after the lead reran the checks on both devices.

### A fault in this file, found by the builder

Check 2 as written named the wrong case: `acb96ebd52d20d83` is the heap of 54 after 5,000 steps
(E004 check 13), not after 300. At 300 steps the engine and the card both give
`793efbe3b89d00b3`. The builder checked the 5,000-step run against the recorded fingerprint. The
mistake was the lead's.

### The checks

| # | Result |
|---|---|
| 1 | Pass on both devices: 21 runs of the engine's cases (from 1 to 32,768 steps), each with the card's saved bytes equal to the engine's |
| 2 | Pass on both: `acb96ebd52d20d83` (heap of 54, 5,000 steps) and `f475c7c1f9712355` (5,000 pieces, 500 steps) |
| 3 | Pass on both: 100,000 pieces, 300 steps, card and engine `85b3fbe7849c6e6a` |
| 4 | Pass: five times in one run, and in separate runs, one fingerprint |
| 5 | Pass: moves cut short 94 on the card and 94 in the engine; pairs with coincident centres 16 and 16, over 28 runs |
| 6 | Pass: 0 products that would not fit in 64 bits |

The lead's rerun: 26 lines pass and none fail on each device. The builder also showed that no
input within law L2's limits can make that product exceed 64 bits: the largest is 2 to the power
55 (two pieces of the largest radius and stiffness, centres one radius apart), against a limit of
2 to the power 63. So the engine's widening to 128 bits is never needed, as the law says.

### Speed, in million piece updates per second

Heaps settled for 300 steps first. The builder's table; another builder was using the processor
during the engine's runs.

| Pieces | GTX 1650 | AMD part | Engine, 6 threads | Engine, 12 threads |
|---|---|---|---|---|
| 1,000 | 10.54 | 5.66 | 6.13 | 3.47 |
| 10,000 | 38.81 | 14.99 | 11.36 | 12.65 |
| 100,000 | 40.07 | 14.18 | 11.25 | 13.91 |
| 1,000,000 | 37.58 | 13.29 | 11.36 | 15.53 |

The lead's rerun at 100,000: GTX 40.25, AMD 14.25, engine on six threads 10.17. Rebuilding the
bins takes 3.5% of a step on the GTX 1650 (0.086 of 2.485 ms).

### The predictions

- Checks pass on both devices: **right.** The first build gave no difference from the engine.
- The GTX 1650 at 4 to 10 times the engine on six threads: **3.6 by the builder's figures, 4.0
  by the lead's rerun.** At or just under the bottom of the range; the lead counts it as wrong.
- The card slower than the engine at 1,000 pieces: **wrong.** It is 1.7 times faster. It is,
  though, a quarter of its own speed at 10,000 and above.
- The AMD part between a sixth and a third of the GTX 1650: **wrong by a little.** It is 35%.

### What it means

- **Law L2 is repeatable on a graphics card, across two makers, and nothing has to leave the
  card.** With E003 that is now shown for one law on the grid and one law of pieces. The order of
  pieces inside a bin differs from run to run on the card and the result does not, as the law
  was written to ensure.
- **The gain for pieces is about 4 times, not the 17 times of spreading.** The AMD part alone
  (14 million) is faster than the processor on six threads (11 million).
- **Where the card's time goes is not known.** The lead's guess, not measured: the 64-bit
  division and the integer root for every pair. It is to be measured before any law is changed.
- A step of 100,000 pieces takes 2.5 ms on the GTX 1650; a step of spreading in a world of 2,000
  by 1,000 with 16 species takes 3.3 ms (E003). So on the card the two are of the same order.

### What the builder added that the lead did not ask for

A limit of 64 pieces in a bin and 64 neighbours within reach of one piece; a run stops with an
error if either is passed (neither was). The second limit is not in the engine. Counters on the
card are 32-bit.

### One repair by the lead

After law L3 was merged, the program no longer compiled: it built a piece without L3's fields.
The lead added the five default values (`gpu/src/pcs.rs`); the checks above were rerun after
that.

### Added 3 Dec, late: where the card's time goes (branch `gpu-split-fault`)

Milliseconds for a step of 100,000 pieces, the kernel altered for timing only (the altered
kernels do not compute the law, and their pieces drift apart from the true ones over the 100
timed steps, so the figures are rough).

| Kernel | GTX 1650 | AMD part |
|---|---|---|
| True | 2.552 | 7.046 |
| Root replaced by the larger of two distances | 2.042 | 4.955 |
| Divisions replaced by shifts | 3.135 | 3.271 |
| Both | 3.557 | 4.207 |
| Only reading the neighbours and summing | 0.751 | 1.681 |
| Only rebuilding the bins | 0.084 | 0.235 |

A piece examines 12.26 neighbours and 5.99 are within reach. **Reading the neighbours is 29% of
the step on the GTX 1650 and 24% on the AMD part; the arithmetic of contact is the rest.** The
integer root is about a fifth of the step on the GTX 1650. The lead's guess that division was
the cost is not supported on the GTX 1650 (the altered kernel was slower, probably because its
pieces moved differently) and is supported on the AMD part (less than half the time).
