# The laws, written as arithmetic

A law is listed here only when it is written exactly, has been worked by hand for a small case,
and names the test that makes it final. A law is **final** when that test has passed in the engine.
Until a law is here, it is only named in the choices.

All amounts are integers (choice 9). "Old" means the state at the start of the step; every law
reads old values and writes new ones.

---

## L1. Dissolved matter spreading through open water

**Status: written 2 Dec 2026. Test: experiment E001, passed on one machine on 2 Dec (engine
ca76662); also matched by a separate reimplementation written by the lead. Final for one machine;
the second-machine check is owed.**

**What it is for.** Everything dissolved moves this way: the forms of each element, the oxidant,
the secondary compounds. It is what carries one unit's waste to another, and what a ring of units
would have to hold back.

**In reality.** A dissolved substance spreads from where there is more to where there is less, at a
rate in proportion to the difference (Fick's first law).

**The law.**

- The grid has `W` cells across and `H` cells down. Each cell holds an amount `c` of each dissolved
  species, an integer, never negative.
- Each species has a rate `d`, held as two integers `num / den`, with `8 × num ≤ den`.
- **Two limits, added 2 Dec after E001 measured the speed:** `den` is a power of two no greater
  than 65,536, and no cell ever holds more than 2 to the power 46 of any species (about 70 million
  million). Within these limits the law can be computed in 64-bit arithmetic with a shift in place
  of a division, and gives exactly the same amounts. Every world of E001 is within them.
- A cell has a neighbour to its left, to its right, above and below. Across, the world wraps
  round: the last column's right-hand neighbour is the first column. Up and down it does not: the
  top row has no neighbour above and the bottom row none below.
- In one step, from cell `a` to each neighbour `b`, an amount
  `f(a→b) = (num × (old[a] − old[b])) / den`, rounded toward zero, moves. A negative amount means it
  moves the other way.
- `new[a] = old[a] − (sum of f(a→b) over a's neighbours)`.

**Worked by hand.**

- *Conserving.* Rounding toward zero gives `f(b→a) = −f(a→b)` exactly. What `a` loses to `b`, `b`
  gains. The total over all cells cannot change.
- *Never negative.* A cell loses to a neighbour at most `num × old[a] / den`, since the neighbour
  holds at least zero. It has at most four neighbours and `8 × num ≤ den`, so it loses at most half
  of `old[a]`.
- *Why one eighth and not one quarter.* At exactly one quarter, each cell would become the average
  of its four neighbours, and a chequerboard of high and low cells would swap places every step
  for ever. At one eighth or less a cell keeps at least half of what it held, and that cannot
  happen. This is the lead's reasoning; check 7 of E001 tests it.
- *A small case.* A column of three cells, one cell wide, holding 80, 0, 0, with `d = 1/8`: the first
  step moves `80/8 = 10` from the first to the second, giving 70, 10, 0. The second step moves
  `60/8 = 7` (rounded down from 7.5) from first to second and `10/8 = 1` from second to third,
  giving 63, 16, 1. The total stays 80.
- *Where it stops.* When two neighbours differ by less than `den / num`, nothing moves between
  them. With `d = 1/8` neighbours can rest up to 7 units apart. So a world never becomes perfectly
  even; it comes to rest with small steps left in it. That is the cost of integers (strain S6). If
  a cell typically holds about a thousand million units, 7 units is a difference of under one part
  in a hundred million.

**Does not yet include.** Matter in the way (choice 2); the circulation of the water; anything
alive. Each is a later law.

**What would show it wrong.** E001: the total of any species changes; any cell goes negative; the
state after a number of steps differs with the number of threads or the machine.

---

## Change log

- 2 Dec 2026: created with L1.
