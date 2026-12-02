# Choice 9. Arithmetic and exact repeatability

**Status: written 2 Dec 2026 as part of the whole; waits for Om.**

## What is asked of Om

To agree that **the same start gives the identical world, bit for bit, on any machine and on any
number of processor cores**, and that this is bought by five rules that every part of the engine
keeps.

## Why it matters

- A branch from a saved state is a controlled experiment only if the unbranched run is exactly
  repeatable (D9).
- One machine can check another only if both give the same result.
- A result that differs between two runs of the same world is otherwise impossible to tell from an
  effect.

## The alternatives

| | What it is | What is known |
|---|---|---|
| **A. Ordinary floating-point numbers, no special care** | The default | Results differ between machines, compilers and thread counts (72). No artificial-life system read states that its runs are exactly repeatable (72) |
| **B. Floating-point numbers under strict rules** | Fixed order of operations, no fused multiply-add, own versions of the mathematical functions | Demonstrated for two physics engines across different processors (72). Fragile: one wrong compiler setting breaks it silently |
| **C. Whole numbers throughout** | Amounts, positions and rates held as integers at a fixed scale | Addition of whole numbers gives the same result in any order, on any machine. Demonstrated for one particle library on a single architecture (72). Cost not measured |

## The choice: C, with five rules

1. **Whole numbers for everything that is conserved and everything that is compared.** Amounts of
   each element, energy, positions, velocities, the activity of gene products. Conservation is then
   exact, not approximate: a transfer takes a whole amount from one place and gives the same amount
   to another.
2. **No transcendental functions** anywhere in the world or the unit. No sine, exponential or
   logarithm. Where a root is needed, an exact whole-number root.
3. **Every piece reads the old state and writes a new one.** No piece sees another's half-finished
   update, so the order in which pieces are computed cannot matter.
4. **Random numbers are computed from the world's seed, the piece, the step and the purpose**, not
   drawn from a shared sequence. Then the order of work cannot change them.
5. **Where order cannot be avoided, it is fixed**: when several pieces give to one grid cell, or two
   pieces would merge with the same third, the outcome is decided by a rule that does not depend on
   which was computed first.

**A consequence to be honest about.** Rules 4 and 5 need each piece to have a number of its own.
Test 6 says no law reads an identity. The number is used only to give each piece its own random
values and to break ties, never to treat one lineage or organism differently from another. The
reviewer is asked to judge whether that keeps test 6.

**The graphics card.** These rules are what let a card give the same result as the processor, if it
can. Step 1 measures whether it does, and what it costs (plan, step 1).

## What this biases

- Whole numbers at a fixed scale have a smallest amount. Anything below it is lost or rounded.
  Rounding is always the same way and conserves, but very small flows behave as steps, not
  smoothly. Selection can exploit that (D10), so the test for exploitation of the time step is
  joined by one that reruns lineages at a finer scale of amount.
- Without transcendental functions, every law has to be a ratio or a piecewise line. Laws that in
  nature are exponential, such as the effect of temperature on a rate, are approximated.

## The evidence

| Claim | Grade | Read by |
|---|---|---|
| Floating-point sums depend on the order of addition; graphics cards sum in varying order | Established | A reader (72), from vendors' documentation |
| Identical results across processors, compilers and thread counts for a floating-point physics engine | Demonstrated (Box2D, Rapier) | A reader (72), from the projects' own documentation |
| Fixed-point sums give identical trajectories regardless of how the work is divided | Demonstrated on one architecture; cost not given | A reader (72) |
| Random numbers computed from a counter remove dependence on order | Established | A reader (72) |
| Whole-number bookkeeping gives exact conservation | Argued; general practice, no source read tests it | |
| The cost of all five rules for a world like ours | **Not known.** Measured at step 1 | |

## How we would learn it was wrong

- **Step 1:** the same start gives different states on this PC and on the laptop, or with different
  numbers of cores.
- **Step 1:** the cost of whole-number arithmetic makes the body-sized load too slow where
  floating-point would not. Then B is the alternative, with its fragility.
- **Step 2 onward:** lineages are found whose advantage disappears at a finer scale of amount.

## What it leaves open

- The scale of the whole numbers: how small the smallest amount and the smallest distance are.
- Whether the graphics card is used (decided at the end of step 1).

## Change log

- 2 Dec 2026: written.
