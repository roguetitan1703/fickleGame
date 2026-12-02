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

## L2. A piece of matter in water: weight, the water's resistance, contact

**Status: written 2 Dec 2026 and worked by the lead in integer arithmetic
(`docs/spec/worked/L2.py`). Test: experiment E004, passed on one machine on 2 Dec (engine b056cc7
with one correction); the engine matches the lead's program piece for piece. Final for one
machine; the second-machine check is owed. Its constants are trial values.**

**What it is for, from what is to be seen.** Units are what is looked at, and bodies of tens to a
few thousand of them. Before anything is alive, matter has to do these things by itself: sink or
rise by what it is made of; rest on the floor and on other matter without passing through it; pile
up; and move faster through the water as a compact clump than as single pieces, because that is
one of the four demonstrated routes to bodies (settling, note 56). Holding together, sliding,
turning and pushing are later laws.

**In reality.**

- At the size of a cell, water's resistance is so much greater than inertia that a cell has no
  momentum to speak of: it moves only while a force acts and stops when the force stops. Its speed
  is the force divided by a resistance that grows with its size. (The Reynolds number for a cell
  10 micrometres across moving at 100 micrometres a second is about 0.001, worked by the lead from
  the density and viscosity of water. Purcell 1977 is the standard account; recalled, not opened.)
- So a piece sinks at a steady speed in proportion to its weight in water, divided by its size.
- A compact clump sinks faster than its pieces would singly: its weight grows with every piece,
  the resistance only with its outside, because the water between and next to the inner pieces is
  carried along with them. (Textbook mechanics, recalled; the exact resistance of a clump is not
  computed here or anywhere in our notes.)
- Up to bodies of about a thousand units this holds. For the largest and fastest it begins to
  fail (Reynolds number near 1); that is the edge of this law.

**What this corrects in choice 2.** Choice 2 gave a piece "a position and a velocity" and said
momentum is conserved between pieces. At the scale we observe that is not how matter moves. In
this law a piece has no inertia. Forces between two pieces are still equal and opposite. The
piece keeps its last displacement, but only so that its neighbours can be moved with it.

**The law.**

*What a piece holds for this law.* A number `n`; a position `(x, y)`; a radius `r`; a weight in
water `w`, positive if it sinks; a stiffness `s` from 1 to 1,024; its last displacement
`(ux, uy)`; a carried remainder `(qx, qy)`. Radius, weight and stiffness follow from what the
piece is made of, by laws not yet written; here they are given.

*Units.* One grid cell is 65,536 position units. `x` runs across and wraps round; `y` runs down
from 0 at the water surface to `Yf` at the floor. Two trial constants: `M = 4,096` sets how far a
force moves a piece; the 256 in `K` below lets a contact close at most a quarter of its overlap
in one step.

*For every pair of pieces `i`, `j` near each other*, with `dx`, `dy` from `i` to `j` (`dx` the
short way round the world), `R = r_i + r_j`, `h = min(r_i, r_j) / 4`,
`d = floor(sqrt(dx² + dy²))` and the gap `g = d − R` (pairs with `g ≥ h` do nothing):

- **Cover.** `t = h` if `g ≤ 0`, otherwise `h − g`. Then `c_ij = (1024 × r_j × t) / (3 × R × h)`
  is the share of `i`'s surroundings that is `j`, in 1,024ths, and `c_ji` the same with `r_i`. Two
  equal pieces touching cover 170 of 1,024 of each other, so six neighbours cover a piece
  entirely.
- **Contact.** If `g < 0`, the overlap is `o = −g`, and
  `rr = (r_i × r_j) / R`, `K = (256 × rr) / M`, `s_ij = (2 × s_i × s_j) / (s_i + s_j)`,
  `N = (s_ij × K × o) / 1024`. The force on `j` is `(N × dx / d, N × dy / d)`, rounded toward
  zero, and on `i` exactly the opposite. If the centres coincide, the force is `N` along `x`, its
  sign from one random bit computed from the seed, the step and the two numbers.

*For the floor and the surface.* A piece overlapping the floor by `o = y + r − Yf > 0` is pushed
up by `N = (s × ((256 × r) / M) × o) / 1024`; one overlapping the surface by `o = r − y > 0` is
pushed down likewise.

*Weight.* `w` is added to the downward force.

*Movement.* Let `C_i` be the sum of `i`'s covers. If `C_i > 1024`, each `c_ij` is scaled to
`(c_ij × 1024) / C_i`. With `(Fx, Fy)` the total force on `i`:

`X = Fx × M + r_i × (sum over j of c_ij × ux_j) + qx_i`, `Δx = X / (1024 × r_i)` rounded toward
zero, and the new remainder is `X − Δx × 1024 × r_i`. The same for `y`. No piece moves more than
`r / 8` along either direction in a step; a move cut short sets that remainder to zero and is
counted. Then `x ← x + Δx` (wrapping), `y ← y + Δy`, and `(Δx, Δy)` becomes the last displacement.

In words: a piece moves through its surroundings in proportion to the force on it, and the part
of its surroundings that is other pieces is itself moving. Every piece reads old values.

*Also defined here for later laws.* The compression on a piece is the sum of its `N`. Its exposed
share is `1024 − C_i`: the part of its surface that faces water. Exchange with the water will use
the same number, so "exposed surface" has one definition (review 75, finding 14).

*Limits.* `r` from 4,096 to 1,048,576; `|w|` at most 2 to the power 40. Within them every product
fits in 64 bits.

**Worked by the lead** (every figure below is from `docs/spec/worked/L2.py`, a separate program in
integers; a typical piece has `r = 131,072`, two cells, and `w = 1,048,576`).

- *Sinking.* The typical piece alone moves `1,048,576 × 4,096 / (1,024 × 131,072) = 32` units a
  step, 4,096 steps to sink its own radius. A piece of twice the radius and four times the weight
  moves 64. One with the weight reversed rises 32. One with no weight stays.
- *No smallest weight.* A piece of weight 1,000 moves exactly 1,000 units in 32,768 steps. The
  carried remainder is what makes this so: without it any weight under 32,768 would never move,
  and a unit could hold its depth for nothing.
- *Resting on the floor.* Overlap after each step: 32, 56, 74, 87, and 126 by step 15, rising
  toward 128, where the floor's push equals the weight exactly (`8,192 × 128 = 1,048,576`). It
  never passes it. 128 is a thousandth of the radius.
- *Two pieces overlapping by 62,144* (a quarter of a diameter) push each other 7,768 units apart
  each in the first step: a quarter of the overlap closed. They come to rest touching.
- *Equal and opposite.* In a heap of 54 pieces over 60,000 steps the forces of all contacts sum to
  zero at every step, exactly.
- *A tower of eight* comes to rest with overlaps, from the floor up, of 1,024, 1,792, 1,536,
  1,280, 1,024, 768, 512, 256: each contact carries exactly the weight above it.
- *Two pieces touching*, side by side or one above the other, sink at 38.4 units a step where one
  alone sinks at 32: `32 / (1 − 170/1024)`. They stay touching.
- *Stable by construction.* A patch of 19 pieces squeezed to four fifths of its spacing relaxes in
  58 steps; the stored energy of the overlaps never rises and no move is cut short. With the
  contact made four times stiffer than the law allows, 78 moves are cut short and the pieces fly
  apart. Because `K` is built from the radii and `M`, no stiffness a piece can have, at any size,
  can do this. That matters under D10: evolution cannot make the mechanics unstable by making
  matter stiff.

**What follows from it that we did not choose.**

- *A clump once it holds together* (it needs adhesion, a later law) sinks at the summed weight
  over the summed exposed shares. Seven pieces in a compact clump: 74 units a step, 2.3 times one
  piece. Predicted here, to be tested with the law of adhesion.
- *Force passes through one contact per step.* A body `n` pieces across needs on the order of `n`
  squared steps to carry a push from one side to the other. Tens of units: a few hundred steps.
  Thousands of units: too slow, and to be faced when bodies of that size are tested. (Measured in
  E004: about 30 times `n` squared. A tower of 8 rests in 1,952 steps, a tower of 64 in 125,777.)
- *Depth squeezes.* Each row of depth adds 256 units of overlap at the trial constants. Measured
  in E004: the lowest pair of a tower of 64 overlaps by 16,128, an eighth of a radius. The
  constants are unfit for anything much deeper, and are the lead's to set (choice 7).
- *Heaps flow.* Nothing here resists sliding, so a heap of loose pieces has no slope it can hold:
  the heap of 54 was still creeping after 60,000 steps. A chain of pieces would have no stiffness
  and a single-layer ring would fold. Real cells joined to each other resist sliding and peeling.
  That is the next law, not this one.

**Does not yet include.** Adhesion; resistance to sliding and turning at a contact; the axis and
turning of a piece; a unit's own force on what it touches; rupture; engulfment; the circulation of
the water (its speed enters the movement as the speed of the uncovered share of the surroundings,
which is zero here); the floor as cover; change of radius. The work done by weight and contact is
not entered in the account of energy: no law lets matter take energy from motion, and what a unit
spends on its own force will be entered when that force is written.

**What would show it wrong.** E004: any figure above differs in the engine; the forces of contact
do not sum to zero; a piece passes through the floor or another piece; the result differs with
the number of threads; or a heap of ten thousand cannot be computed at a useful speed.

---

## Change log

- 2 Dec 2026: created with L1.
- 2 Dec 2026: L2 written and worked by hand. Its first form made a shielded piece easier to push
  as well as faster to sink; worked by hand, a heap eight deep squeezed its lowest pieces by a
  fifth of a radius. The form above replaces it before anything was built.
- 2 Dec 2026: L2 passed E004 on one machine.
