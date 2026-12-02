# Choice 9. Arithmetic and exact repeatability

**Status: part of the one proposal (draft 2, 2 Dec 2026).**

## What it decides

**The same start gives the identical world, bit for bit, on any machine and on any number of
processor cores.** This is bought by six rules that every part of the engine keeps.

## Why it matters

- A branch from a saved state is a controlled experiment only if the unbranched run is exactly
  repeatable (D9; vision 2, "Repeatable").
- One machine can check another only if both give the same result.
- A result that differs between two runs of the same world cannot otherwise be told from an effect.

## The alternatives

| | What it is | What is known |
|---|---|---|
| **A. Ordinary floating-point numbers** | The default | Results differ between machines, compilers and thread counts (72). No artificial-life system read states that its runs are exactly repeatable (72) |
| **B. Floating-point numbers under strict rules** | Fixed order of operations; no fused multiply-add; own versions of the mathematical functions | Demonstrated for two physics engines across different processors (72). One wrong compiler setting breaks it silently |
| **C. Integer arithmetic throughout** | Amounts, positions and rates held as integers at a fixed scale (fixed-point) | Adding integers gives the same result in any order on any machine. Demonstrated for one particle library on one architecture (72). Cost not measured |

## The choice: C, with six rules

1. **Integers for everything conserved and everything compared:** amounts of each element in each
   form, oxidant, energy, positions, velocities, potential, pressure, gene products. Conservation
   is then exact: a transfer takes an amount from one place and gives the same amount to another.
2. **No transcendental functions.** No sine, exponential or logarithm in the world or the unit.
   The angle of the sun through the day is a table of slopes. Where a root is needed, an exact
   integer root.
3. **Every piece and every grid cell reads the old state and writes the new.** Nothing sees a
   half-finished update, so the order of computation cannot matter.
4. **Random values are computed from the world's seed, the piece's number, the step and the
   purpose**, not drawn from a shared sequence.
5. **Rounding always goes the same way, and what is rounded off stays with the giver.** Nothing is
   created or lost by rounding.
6. **When several pieces draw on one grid cell that holds too little, each receives in proportion
   to what it asked for**, and the remainder is given out by a value computed afresh from the seed,
   the step and the pieces' numbers. Ties anywhere are settled the same way.

**The number of a piece.** Rules 4 and 6 need each piece to have a number. A daughter's number is
not derived from its parent's, and nothing but random values and ties depends on it, so no law
treats one lineage differently from another (test 6). The reviewer judged this sound on exactly
those two conditions (note 74).

**The graphics card.** These rules are what would let a card give the same result as the
processor. Step 1 measures whether it does and what it costs.

## What this biases

- **Integers at a fixed scale have a smallest amount.** Very small flows move in steps, not
  smoothly. Selection can exploit that (D10), so the test for exploitation at half the time step is
  joined by one at a finer scale of amount.
- **Without transcendental functions, every law is a ratio or a piecewise line.** Laws that in
  nature are exponential, such as the effect of temperature on a rate, are approximated.

## The evidence

| Claim | Grade | Read by |
|---|---|---|
| Floating-point sums depend on the order of addition; graphics cards sum in varying order | Established | A reader (72), from vendors' documentation |
| Identical results across processors, compilers and thread counts for a floating-point physics engine | Demonstrated (Box2D, Rapier) | A reader (72), from the projects' documentation |
| Fixed-point sums give identical trajectories however the work is divided | Demonstrated on one architecture; cost not given | A reader (72) |
| Random values computed from a counter remove dependence on order | Established | A reader (72) |
| Integer bookkeeping gives exact conservation | Argued; general practice; no source read tests it | |
| The cost of these rules for a world like ours | **Not known.** Measured at step 1 | |

## How we would learn it was wrong

- **Step 1:** the same start gives different states on this PC and on the laptop, or with different
  numbers of cores.
- **Step 1:** integer arithmetic makes the body-sized load too slow where floating-point would
  not. Then B is the alternative, with its fragility.
- **Step 2 onward:** lineages are found whose advantage disappears at a finer scale of amount.

## What it leaves open

- The scale: how small the smallest amount and the smallest distance are.
- Whether the graphics card is used (decided at the end of step 1).

## Change log

- 2 Dec 2026: written.
- 2 Dec 2026, draft 2: the rule for rounding and the rule for several pieces drawing on one cell
  added; the sun's angle as a table; the conditions on a piece's number stated (review 74,
  finding 14 and "checked and found sound").
