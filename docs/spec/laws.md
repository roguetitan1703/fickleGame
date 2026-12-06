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
the same number, so "exposed surface" has one definition (review 75, finding 14). **Changed by
L4, 2 Dec:** exchange does not use this number; see L4, "Our hand".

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

## L3. Bonds between pieces, and the turning of a piece

**Status: written 2 Dec 2026 and worked by the lead in integer arithmetic
(`docs/spec/worked/L3.py`, which includes L2 unchanged). Test: experiment E007, passed on one
machine on 3 Dec (engine 475ac5b); the engine matches the lead's program piece for piece and bond
for bond. Final for one machine; the second-machine check is owed. Its constants are trial
values. Bonds as built make a step three times slower; see E007.**

**What it is for, from what is to be seen.** Daughters that stay together; a clump that sinks as
one body; a filament, a sheet or a ring that keeps its shape; a body that parts when a joint
fails.

**In reality** (research note 76; Jacobeen et al. 2018 read by the lead).

- In four of the six simplest many-celled organisms read, cells are joined at division and never
  separate; in two, surfaces that meet adhere. The joint sits at one place on each cell.
- In snowflake yeast the joint has a width: a ring of chitin whose diameter sets the least
  spacing of the two cells. Its force at breaking is the same at every cluster size, and one
  broken joint can part a cluster. Branches held bent by crowding straighten when released, so
  the joint is elastic against bending. How stiff is not measured in any source read.

**What a piece holds in addition.** An axis: a direction fixed in the piece, held as a unit
vector at scale 2 to the power 30. A remainder for turning. The adhesion of its front half and of
its back half, each from 0 to 1,024 (from what it is made of, by a law not yet written).

**What a bond is.** A bond joins two pieces. It holds two places on each piece, each a vector
from the centre written in that piece's own frame, so the places turn with the piece.

**The law.**

- **Forming.** For two pieces with gap `g ≤ 0`, centres apart, and no bond between them: let `n`
  be the unit direction from `i` to `j` and `t` the direction across it. The half of each piece
  facing the other is its front if the direction to the other has a positive part along its
  axis, otherwise its back. If both facing halves have adhesion above 0, a bond forms. With
  `a = min(r_i, r_j) / 4`, its two places are, from `i`'s centre, `r_i × n + a × t` and
  `r_i × n − a × t`, and from `j`'s centre `−r_j × n ± a × t`. A new bond acts from the next step.
- **The force of each place.** Let `e` be the vector from `i`'s place to `j`'s place. Split it
  into the part along the line of centres and the part across. If the part along is negative it
  is dropped: a bond pulls and does not push (pushing is law L2). The force on `i` is `kb × e`
  with `kb = (s_ij × K) / (4 × 1024)`, `K` and `s_ij` as in L2; on `j` the opposite. Each force
  also turns its piece: the torque is the place (as a vector from the centre) crossed with the
  force.
- **Breaking.** The bond's strength is `S = min(adhesion of the two facing halves) × 65,536`. If
  either place carries a force above `S / 2`, the bond breaks: it is removed and exerts nothing in
  that step.
- **Turning.** With `T` the total torque on a piece: `Y = (T / r) × M + remainder`,
  `st = Y / (1024 × r)` rounded toward zero, remainder kept as in L2; `st` is how far the surface
  moves, and is cut short at `r / 8`. The axis turns by the angle `st / r`: with
  `w = st × 2^30 / r`, the axis `(ax, ay)` becomes `(ax − ay × w / 2^30, ay + ax × w / 2^30)`,
  brought back to unit length with an exact integer root. No sine or cosine is used.
- Movement of the centre is L2's, with the forces of bonds added to the total force.

**Worked by the lead** (typical pieces as in L2; every figure from `L3.py`).

- *A clump of seven sinks as one body at 74.28 units a step,* every piece the same. L2 predicted
  74 before bonds existed. Without bonds the same seven drift apart at 58 to 70.
- *Breaking is by force.* Two bonded pieces pulled apart with 50% and 90% of the strength hold,
  with gaps of 16,384 and 29,490; at 110% the bond breaks at step 22.
- *A joint with width is elastic against bending.* A chain of six, bent by forces at its ends and
  let go, straightens: its bend halves about every 5,000 steps (7,421, then 3,748, 1,923, 978,
  491, 243, 113).
- *A ring of twelve keeps its shape.* On the floor under a sixteenth of the trial weight it holds
  97% of its height and stays there; without bonds it is at 88% after 40,000 steps and falling.
  At a sixty-fourth of the weight it holds 99%.

**The first form was wrong, and why.** The lead first gave a bond one place on each piece. It
held and broke correctly, but it was a hinge: the bent chain barely straightened (9,646 to 9,428
in 60,000 steps) and the ring with bonds collapsed at the same rate as without. A joint needs
width to resist bending. A yeast bud neck is about a fifth of the cell's width; the trial value
here is a quarter of the smaller radius to either side.

**What follows from it that we did not choose.**

- *Weight against stiffness, again.* At the full trial weight the bonded ring sags to 72% of its
  height before it holds. With the tower of 64 in E004 this is the second sign that the trial
  weight is too heavy for the trial stiffness. Real cells do not deform under their own weight.
- *Bending a joint loads one of its two places more than the other, so a bond should break under
  bending at less than its strength in a straight pull.* Expected from the law; not yet worked.
- *A body can part without anything written for it:* pieces added inside push by L2, the push is
  carried by bonds, and a bond over its strength breaks. This needs change of volume, a later law.

**Our hand, stated.** The stiffness of a bond is a fixed share of the stiffness of contact, not a
property of the matter; only its strength follows adhesion. The width of a joint is a constant.
Pieces are discs and cannot lengthen, which is the route by which snowflake yeast evolved larger
size. A bond forms wherever two adhesive surfaces touch, whatever the pieces are (tests 3 and 4).

**Does not yet include.** A unit changing its own adhesion; a limit on bonds per piece; turning
carried by neighbours as movement is; resistance to sliding without a bond, so loose heaps still
flow; a unit's own force on what it touches.

**What would show it wrong.** E007: any figure above differs in the engine; a bond's forces on
its two pieces are not equal and opposite; the result differs with the number of threads.

---

## L4. Pieces and the water: matter in the way, and exchange

**Status: written 2 Dec 2026 and worked by the lead in integer arithmetic
(`docs/spec/worked/L4.py`, which includes L1 unchanged). Revised 3 Dec after research note 78 was
read, before anything was built: what closes the way through a body is no longer the permeability
of its surface. Test: experiment E009, passed on one machine on 3 Dec (engine 450f629); the
engine matches the lead's program in every case. Final for one machine; the second-machine check
is owed. Its constants are trial values.**

**What it is for, from what is to be seen.** A unit taking up what is dissolved, and the water
round it growing poorer. What one unit releases reaching another. The inner units of a clump
receiving less than the outer ones. A closed ring of units holding inside it water that differs
from the water outside. Laws L2 and L3 gave bodies; this law gives a body an inside and a supply.

**In reality** (research note 78, read in full by the lead; the lead opened none of its sources).

- *One cell.* The most a cell can take up is set by diffusion toward it, in proportion to its
  radius and not its surface (Berg and Purcell 1977, read in full by the reader). A cell reaches
  half of that with under a thousandth of its surface absorbing. Established.
- *The surface.* Measured permeabilities of membranes span about thirteen orders of magnitude by
  substance: small gases cross about as fast as through water, sugars and ions hardly at all, and
  a transporter raises a sugar's rate a million times. Established that the span is very large.
  So for most substances a cell's intake is its own transport, not leakage.
- *Inside a clump.* Dissolved matter moves through biofilms and tissue at 0.2 to 0.8 of its rate
  in water, about 0.4 on average, because cells and what lies between them are in the way.
  Established for small substances. Oxygen runs out 30 to 80 micrometres into a biofilm and about
  230 into a tumour spheroid (reported; one cell line for the second).
- *Sealing is separate from holding together and from the cell's own surface.* A placozoan has
  only adhering junctions and small molecules pass between its cells (snippet only). Cells that
  adhere without sealing leave a cleft of 15 to 20 nanometres. Sponge cultures do seal (resistance
  300 to 5,500 ohm cm², a 5 kDa tracer kept out) without the usual sealing proteins; the mouse
  embryo seals with tight junctions that need adhesion first; plants with a ring of lignin
  between the cells. Reported, one source each; not measured in volvocine algae, choanoflagellates
  or cnidarians.
- *Direct channels between neighbours* exist where cells never fully separated at division
  (Volvox, choanoflagellates, plants, fungi) and as gap junctions in animals. Sponges and
  placozoans have none. Reported.
- *Flow made by the organism* is how the largest volvocine colonies escape the limit of diffusion
  (Short et al. 2006; Solari et al. 2006, growth 4.3 micrometres less without it). This world
  has no such flow (choice 3), so that route does not exist here.
- *Other simulations.* None read lets cells push the water aside; one lowers the rate of spreading
  where there is biomass by a fixed fraction; none states exact conservation, and three set
  negative amounts to zero or a floor, which creates matter.

**What a piece holds in addition.** Three numbers from 0 to 1,024, each from what it is made of,
by a law not yet written: the **passage** it leaves, `pt`, to what spreads past it; and the
permeability of its front half and of its back half, `pf` and `pb`. A **pool**: an amount `m` of
each dissolved species inside it, an integer, never negative.

**What a species holds in addition.** Its **ease** `e` of passing a surface, from 0 to 1,024, set
with the chemistry.

**The law, part (a): matter in the way.**

- Law L1 moves matter between two neighbouring cells. Call the straight line between their two
  centres the **path**. Across, the last column's path leads to the first column.
- Each path has a factor `g` from 0 to 1,024. A path **touches** a piece if the nearest point of
  the path to the piece's centre is no farther than `r` (compared as squares; no root is taken).
  `g` is the least `pt` over the pieces the path touches; 1,024 if it touches none.
- The amount moved along the path is L1's amount, then cut: `f0 = (num × (old[a] − old[b])) / den`
  and `f = (f0 × g) / 1024`, each rounded toward zero.

**The law, part (b): exchange.**

- A piece has **eight places** round it, at 22.5, 67.5, 112.5 ... degrees from its axis, so four
  belong to the front half and four to the back. Each lies at a distance `r + 49,152` from the
  centre: three quarters of a cell outside the surface. The directions are worked from the axis
  with the integers 30,274 and 12,540 (cosine and sine of 22.5 degrees at scale 32,768).
- A place exchanges with the cell it lies in. A place above the water surface or below the floor
  exchanges with nothing.
- For each cell, `n` is the number of places lying in it (of all pieces), and
  `sh = 2 + ceil(log2(n))`.
- For a piece: its volume in 1,024ths of a cell is `Vk = (r × r × 201) >> 28`. For each species
  its pool, as an amount for one cell, is `u = (m × 1024) / Vk`. For each half and species,
  `k = (((p × r × 201) >> 24) × e) >> 10` with `p` that half's permeability.
- At each place, into the piece: `f = (k × (old[cell] − u)) / 65,536`, rounded toward zero. If
  `f` is positive it is at most `old[cell] >> sh`. If negative, its size is at most `m >> 4`.
- The cell loses `f` and the pool gains `f`.

In words: what spreads is slowed where a piece is, by a number that belongs to the piece and is
not its surface's permeability. A piece exchanges with the water just outside each part of its
surface, in proportion to that half's permeability, the species' ease, the length of surface, and
the difference between the water and its pool. All eight places exchange whatever the piece's
neighbours are; what a crowded piece lacks is supply, by part (a).

**Worked by hand.**

- *Conserving.* Both parts move an amount from one holder to another, so the total of each
  species in water and pools cannot change. `L4.py` checks it at every step of every case.
- *Never negative.* A cell loses at most half to its neighbours (L1; the factor only reduces
  it) and at most `n × (old >> sh)`, a quarter, to places. A pool loses at most
  `8 × (m >> 4)`, half.
- *With no piece, or pieces of passage 1,024, part (a) is L1 exactly.*
- *A row or ring of touching pieces of passage 0 lets exactly nothing through.* Any way from one
  side to the other must cross the line joining the centres of two neighbouring pieces. Where two
  pieces touch, every point of that line is inside one of them, so the path that crosses it
  touches a piece. This holds however the pieces lie on the grid.
- *The rate.* For the typical piece (`r = 131,072`) `Vk = 12,864` (12.56 cells) and at full
  permeability and ease `k = 1,608`, so each place moves 2.45% of the difference a step and the
  pool goes a sixty-fourth of the way to the water each step while the water is kept supplied.
  In general that share is `2p / r`; at the smallest radius it is a half.
- *The least difference that moves.* Nothing moves at a place while the difference is under
  `65,536 / k`: 41 units for the typical piece at full permeability, against a thousand million
  in a cell.

**Worked by the lead** (every figure from `L4.py`; cells hold a thousand million units where
there is dissolved matter; the rate of spreading is one eighth).

- *A wall.* Eight touching pieces right across the world, dissolved matter above only, 2,000
  steps. Below the wall: with no pieces 104,865,833,024; passage 1,024 the same to the last unit;
  512 gives 101,572,157,344; 410 gives 99,492,311,088; 64 gives 48,706,854,592; 0 gives
  exactly 0.
- *A closed ring holds, and only if it is tight.* Twelve touching pieces of passage 0 round a
  patch of 52 thousand million: nothing outside at 500 or 2,000 steps, 35,862,069,432 near the
  centre at both. Near the centre at 2,000 steps otherwise: one piece taken out, 14.4 thousand
  million; passage 64, 8.7; laid flat under the patch, 3.6; passage 410, 2.2.
- *A ring closed outward and open inward.* The same ring of passage 0, each piece's axis pointing
  at the centre, front half of permeability 1,024 and back half 0: at 2,000 steps the twelve
  pools hold 26,961,220,688 of the 52 thousand million, between 2,246,227,874 and 2,247,038,649
  each, and exactly nothing is outside.
- *One piece in even water.* Its pool as a share of the water, in 1,024ths, after 16, 64, 128,
  256, 640 steps: 215, 599, 820, 955, 1,006. Supply unlimited would give 650 at 64 steps; the
  difference is the water near it grown poorer. With only the front half open: 113, 365, 583,
  813, 986. With permeability 16: 3, 15, 31, 61, 146.
- *It comes to rest even.* After 40,000 steps the pool stands at 987,880,499 for one cell and
  every cell between 987,880,520 and 987,880,712.
- *A slower species is taken up slower, and one of low ease far slower.* Two species spreading at
  an eighth and a sixteenth: after 64 steps the pool holds 7,351,983,568 and 7,096,089,320. Two
  species of ease 1,024 and 64: 7,351,983,568 and 752,414,408.
- *Inside a clump.* Nineteen touching pieces, empty, in even water; pools as a share of the
  water, in 1,024ths.

  | Passage, permeability | Steps | Centre | Six round it | Outer twelve |
  |---|---|---|---|---|
  | 512, 512 | 200 | 535 | 562 to 565 | 614 to 648 |
  | 512, 512, part (a) off | 200 | 561 | 584 to 586 | 624 to 650 |
  | 410, 64 (loose body, tight surfaces) | 1,000 | 519 | 533 to 534 | 556 to 569 |
  | 410, 64 | 3,000 | 824 | 834 to 835 | 852 to 861 |
  | 0, 64 (sealed body) | 1,000 | 365 | 365 | 434 to 496 |
  | 0, 64 | 3,000 | 398 | 398 | 620 to 753 |

- *A crowd.* 800 pieces of the smallest radius in four cells of poor water (100,000 a cell): up
  to 840 places in one cell; the limit at the cell acts 12,710 times in the first ten steps and
  not after; no cell goes below 70,103; nothing is lost.

**What follows from it that we did not choose.**

- *A wall of loose matter hardly slows anything* (passage 410: 5% less below it after 2,000
  steps), and a ring of it holds nothing. What limits is the long way through the water. Only a
  tight wall matters.
- *A sealed body starves its own inside.* With passage 0 the inner seven of the nineteen stop at
  398 while the outer twelve go on rising: the inner ones have only the water shut in between
  them. A loose body feeds its inside nearly as well as its outside when nothing is being used
  up (519 against 556 to 569).
- *How much the inside of a body is starved will depend on how fast units use what they take,*
  which is the chemistry (L5). In reality oxygen runs out some ten to twenty cells deep.
- *The smallest pieces follow the water within a few steps*; their pools hold almost nothing.

**The first form was wrong, and why.** The lead first made the way through a piece depend on
the permeability of its surface (the lesser of its two halves). Then any unit that keeps what
is in its pool, which needs a surface of low permeability, would also have sealed every clump
it was part of, and its inner neighbours would have starved. Note 78 shows the two are separate
in real organisms: bodies of cells stay open to what spreads (0.2 to 0.8 of the rate in water)
whatever the cells' own surfaces let through, and a seal is a further structure at the
contacts. This also changes a line of choice 4, which listed obstruction under permeability.

**Our hand, stated.**

- **The water is not pushed aside by a piece.** The cells under a piece still hold dissolved
  matter. In a section through a world of three dimensions this stands for the fluid round the
  piece in the third. No simulation read does otherwise.
- **The passage is one number for the whole piece,** not a property of each contact. In reality
  a seal is made at the contacts between two cells.
- **A path that touches a piece at all is cut.** So a piece is in the way of slightly more than
  its own area, and two pieces lying a little apart can close the way between them, depending on
  how they lie on the grid. The lead's estimate from the geometry, not worked: up to about half
  a cell in each case. Pieces that touch always close it, however they lie.
- **Eight places, three quarters of a cell out, and the rate** (a sixty-fourth a step for the
  typical piece fully open). The volume of a piece is taken from its radius alone.
- **Two touching pieces have no direct passage between their pools.** What one releases reaches
  the other through the water between them, as in sponges and placozoans. Choice 4 named a
  direct passage; it is left until division is written, where pieces that never fully separated
  could keep one, as in Volvox.
- **This changes a note in L2.** L2 said exchange would use the exposed share of a piece. It
  does not: a piece exchanges at all eight places and a covered piece is short of supply instead.

**Still to decide, not needed for this law's arithmetic.** Whether a unit can change the passage
it leaves by its own action, as it can its permeability and adhesion. That would be one more
quantity in the closed list of choice 4. Decided when the law from composition to properties is
written.

**A form a graphics card can compute** (the rule from the check against the plan, 2 Dec).

- Every amount moved is worked from old values of one cell and one piece, or of two cells, and
  comes out the same from either side.
- `g` is a least value and `n` a count over pieces: both give the same result in any order.
- Each piece holds a fixed amount of data: three numbers, eight places, one pool for each
  species. Each cell holds two factors and one count.
- One division by a number that is not a power of two for each piece and species in a step
  (`u`). Everything else is multiplication, shifts and comparisons. No root.
- Nothing has to leave the card.

**Does not yet include.** Transport by a unit against the difference, at a cost in energy (after
L5): by the evidence above this, not leakage, is how most substances will enter a unit. The
circulation of the water. Direct passage between touching pieces. Electrical potential.

**What would show it wrong.** E009: any figure above differs in the engine; a total changes; an
amount goes negative; anything passes a closed ring; the result differs with the number of
threads.

---

## L5. The chemistry: three elements, an oxidant, built matter, and the account of energy

**Status: written 3 Dec 2026 and worked by the lead in integer arithmetic
(`docs/spec/worked/L5.py`, which includes L1 and L4 unchanged), after research note 79 was read.
Passed E011 on one machine, 3 Dec: final for one machine. Every constant is a trial value. The secondary
compounds and the law of degradation (choice 3) are a later part and are not in this law.**

**What it is for, from what is to be seen.** A unit that grows in the light, taking up what is
dissolved and releasing oxidant. A unit that lives in the dark on what others released. The dead
giving back what they held. And, for us, an account that closes: the second review found that the
budget of one unit could not be set up, because no transformation was written as arithmetic
(review 75, findings 2 and 10).

**In reality** (research note 79, read in full by the lead. Nothing in that note was read as full
text: every figure is from a page extract or a search summary, and the lead opened no source).

- *Oxidant released.* Oxygenic photosynthesis releases one molecule of oxygen for each carbon
  dioxide fixed. Established.
- *How much energy is kept.* Aerobic respiration keeps 33 to 58% of the energy of glucose as ATP,
  by the value taken for ATP; the rest is heat. Making sugar from the products of the light
  reactions keeps about a third (a textbook cascade, reported). Chemosynthesis on sulfur keeps 1
  to 23%.
- *What growing dissipates.* Across more than a hundred kinds of metabolism, growing one unit of
  biomass dissipates a median of 470 to 500 kJ per mole of carbon (demonstrated; one data set).
  That is of the order of what the biomass itself holds (the lead's comparison with the heat of
  combustion of biomass, recalled, not in the note).
- *What staying alive costs.* Maintenance is about 10% of the energy flow at moderate growth and
  most of it at very slow growth. In one model of a minimal cell, remaking its own proteins is
  about 83% of it (argued). A protein left alone in water lasts centuries; the damage that makes
  a cell remake it is tied to the cell's own activity.
- *With no energy* cells last days to weeks, and populations for years by living on their dead.
- *Oxidation without life* is first order in the reduced substance and in oxygen (ferrous iron,
  sulfide). Its rate runs from minutes (ferrous iron at pH 8) through days (sulfide in clean
  water) to no measurable rate at ordinary temperature (ammonia, hydrogen, methane, most organic
  matter). Organisms run the same oxidations a thousand to ten thousand times faster.
- *Dead matter without organisms* hardly decays: half-times in sterile water are about 4 years
  for RNA, 400 for protein, 140,000 for DNA and millions for cellulose-like links. With
  decomposers the same matter goes in weeks to years.
- *What cells are made of.* Carbon, nitrogen and phosphorus near 106 to 16 to 1, varying widely.
  Phosphorus-rich ribosomes go with fast growth in several organisms and not in others.
- *Other simulations.* None read tracks heat, and none conserves both energy and each element
  with prices for each transformation in an evolving population. Evolving creatures have
  repeatedly found and lived on errors of accounting ("free energy" from a simulator's rounding).

**What exists.**

- In the water and in every pool, for each of the three elements A, B and C: an **oxidised** form
  and a **reduced** form. And the **oxidant**.
- **Heat**, an amount in each cell of the water. A piece holds no heat: what it makes goes at once
  to the cell its centre lies in. (A cell-sized body in water cannot stay warmer than the water
  for more than about a thousandth of a second; the lead's working from the thermal diffusivity
  of water, recalled.)
- In a piece: **built matter**, an amount of each element; and **usable energy** `E`.
- **Energy held, in whole units, by one unit of matter:** oxidised 0; reduced 8; built 9.
- **One efficiency, one half.** An act that stores energy costs twice what it stores. An act that
  frees energy yields half of it as usable energy. The other half is heat in both cases.

**Three accounts that never change.**

1. Each element: its oxidised and reduced forms in water and pools, and its built matter.
2. The oxidant, less all reduced and built matter.
3. Energy: 8 for each unit of reduced or built matter, 1 more for each unit of built matter,
   usable energy, and heat; less the energy that has come in from outside.

**The law.** Every part reads the state at the start of the step.

*Part (a): oxidation by itself, in every cell of the water.* For each element with reduced
amount `R`, and the oxidant `O` of that cell (nothing happens if `O` is under 65,536):
`q = (((R >> 16) × (O >> 16)) >> 8) × k`, at most `R >> 3` and at most `O >> 4`, where `k` is a
rate for that element. The cell's `R` and `O` each fall by `q`, its oxidised form rises by `q`,
its heat by `8 × q`. With `R` and `O` both at a thousand million and `k = 1`, about a thousandth
of `R` goes in a step.

*Part (b): decay of built matter.* For each element with built amount `b` and the piece's rate
of decay `kd` (from what it is made of, by a law not yet written): `v = b × kd`,
`q = v >> 20`, plus 1 if the low 20 bits of a number drawn from the world's seed, the step, the
piece and the element are less than the low 20 bits of `v`; at most `b >> 3`, **or at most 1
where `b` is from 1 to 7**. Built matter falls by `q`, the pool's reduced form rises by `q`, and
`q` units of heat are made. The draw means a small piece decays at the right rate on average and
is never stuck.

*Corrected 5 Dec 2026 (plan check 8; test E024).* As first written the limit was `b >> 3`
alone. That is zero where `b` is under 8, so the last 7 units of an element could never go, the
sentence "never stuck" was false, and a piece could never reach the "no built matter" at which
law L10 removes it. E022 showed it: in 84,000 steps no dead piece was removed, and they came to
nine tenths of all pieces. Breaking down by a piece's own action (part (c)) keeps its limit of
an eighth, which is zero there; so the two together still take at most what is held.

*Part (c): what a piece does by its own action.* A piece has a capacity
`cap = (built B × kt) >> 10` and, for each element, four drives from 0 to 1,024: to reduce, to
oxidise, to build and to break down. In a living unit the drives will come from its network; in
this law they are given. With `D` the sum of the twelve drives or 1,024, whichever is greater,
each act wants `(cap × drive) / D`, and is held to what is there:

| Act | Matter | Held to | Usable energy | Heat |
|---|---|---|---|---|
| Reduce | pool oxidised → pool reduced, and as much oxidant into the pool | a quarter of the pool's oxidised form | costs 16 | 8 |
| Oxidise | pool reduced + pool oxidant → pool oxidised | an eighth of the pool's reduced form, an eighth of its oxidant | yields 4 | 4 |
| Build | pool reduced → built | an eighth of the pool's reduced form | costs 2 | 1 |
| Break down | built → pool reduced | an eighth of the built amount | none | 1 |

If reducing and building together would cost more than the piece's usable energy `E`, both are
cut by `f = (E × 1024) / cost`: each amount becomes `(amount × f) >> 10`. Then
`E ← E − cost + 4 × (amount oxidised) + income`, where income is energy from outside (light, law
L6; given by hand until then). A piece can hold `4 ×` its built matter of usable energy; anything
above becomes heat.

**Worked by hand.**

- *The three accounts.* Each act moves matter between two forms of one element, so account 1
  holds. Reducing adds one to reduced matter and one to oxidant; oxidising takes one from each;
  the rest leave both alone: account 2. Energy: reducing stores 8, costs 16, makes 8 heat;
  oxidising frees 8 as 4 usable and 4 heat; building stores 1, costs 2, makes 1 heat; breaking
  down and decay free 1 as heat. Each sums to zero, so only income changes account 3. `L5.py`
  checks all three at every step of every case, and that nothing goes negative.
- *Never negative.* In a cell the reduced form can lose a half by spreading, a quarter by
  exchange and an eighth here; the oxidant a half, a quarter and three sixteenths. In a pool the
  oxidised form can lose a half by exchange and a quarter here; the reduced form a half and two
  eighths; the oxidant a half and three eighths. Built matter two eighths. Usable energy is never
  spent beyond what is held.
- *No cycle gains.* Reducing a unit and oxidising it again costs 16 and returns 4. More exactly:
  with no energy from outside, usable energy plus 4 times all reduced and built matter can
  never rise. Reducing a unit changes it by −16 + 4, oxidising by +4 − 4, building by −2,
  oxidation by itself by −4, breaking down and decay by 0, and energy above the store's limit
  leaves it.
- *Living on reduced matter.* Building one unit from reduced matter costs 2, which oxidising
  half a unit provides. So two thirds of what such a piece takes up can become built matter.

**Worked by the lead** (figures from `L5.py`; cells hold a thousand million units where there is
dissolved matter).

- *Oxidation by itself, evenly mixed* (`k = 1`): of the reduced form 916,571,306 are left after
  100 steps, 523,561,514 after 1,000 and 99,072,832 after 10,000; the heat is 8 times what has
  been oxidised (7,207,417,344 at 10,000 steps).
- *Different rates for the elements* (`k` of 4, 1 and 0, one oxidant for all three): after
  10,000 steps 275,473,964 of A's reduced form are left, 724,591,559 of B's and all of C's, and
  the oxidant is used up to the last 65,523.
- *A piece of built matter in empty water* (`kd = 64`, about a sixteen-thousandth a step): built
  matter falls from 100 to 54.3 thousand million of each element in 10,000 steps; what it held
  is in its pool and the water as reduced matter. A piece of 100 units of each decays to 52, 61
  and 55 in the same time: the draw works for small amounts.
- *Fed energy by hand, in water of oxidised forms.* It takes them up, reduces them, builds, and
  releases oxidant: built matter goes from 100 to 271.3 thousand million of each element in 5,000
  steps, 512 thousand million units of oxidant are in the water, and of 10 million million units
  of energy given, 5.2 have become heat.
- *The same with no energy:* nothing is built and no oxidant appears.
- *In the dark, in water of reduced forms and oxidant.* It oxidises A and builds from B and C:
  from 100 to 146.6 thousand million of each of B and C, stopping when the oxidant in the water
  is gone (45 million left of 576 thousand million).
- *The same with no oxidant:* nothing is built.
- *More energy than it can hold:* the store stops at 4 times its built matter and the rest is
  heat.
- *A store and no income, reducing A and oxidising it again:* usable energy falls from 100 to
  38.8 thousand million in 100 steps and to under a million in 3,000; usable energy plus 4 times
  the reduced and built matter rises at no step; 97 of the 100 thousand million are heat.
- *A piece decaying while it sinks:* the heat of each step is in the cell its centre was in at
  the start of that step.

**What follows from it that we did not choose.**

- *Growth in the dark ends when the oxidant ends.* The oxidant is the only thing that makes
  reduced matter worth anything in the dark, and only reduction, which needs energy from
  outside, makes more of it.
- *A piece given energy outgrows it.* Its capacity grows with its built matter and its spending
  is then cut at every step (1,448 times in 5,000 steps in the case above).

**What the evidence says against our numbers and choices, to be settled when the constants are
set** (the lead's reading of note 79).

- **Dead matter.** Choice 7 has built matter decay by itself so that the dead return to
  circulation with no decomposer placed. In reality dead matter in sterile water lasts centuries
  to millions of years, and it is organisms that return it. A fast decay by itself would leave
  no living to be made from the dead; a true one would lock elements away in a world whose first
  inhabitant cannot degrade anything. This is the condition for a closed world persisting
  (choice 3) and it is open. It goes to the budget on paper and to Om.
- **What makes a living unit rebuild** is, in reality, damage tied to its own activity and to
  the oxidant, not decay in still water. That is the law of degradation, a later part.
- **Oxidation by itself** really runs from minutes to never, by substance. So `k` is a number
  for each element, and giving the three elements different values is our hand.
- **Efficiency.** One half is inside the measured range for respiration (33 to 58%) and above
  the third reported for making sugar. Growth here dissipates about a third of what it stores,
  where real growth dissipates about as much as it stores.

**Our hand, stated.** One efficiency for every act, and its value. The energy held by reduced and
built matter, the same for all three elements. The store of usable energy. A capacity set by
built B alone (choice 4; ribosome-rich cells do grow faster in several organisms, not all).
Drives as shares of one capacity. Heat leaving a piece at once.

**A form a graphics card can compute.** Part (a) reads and writes one cell. Parts (b) and (c)
read and write one piece and add heat to one cell; that sum is of integers, so its order does
not matter. Two divisions by a number that is not a power of two for each act of a piece
(`D`, and `cost` when spending is cut). The draw is a function of the seed, the step, the piece
and the element, the same on any machine.

**Does not yet include.** The eight secondary compounds. Degradation of built matter by the
oxidant and by compounds. Oxidation by itself inside pools. How heat spreads, passes through
matter and leaves at the surface (as built, heat would be stopped by a piece of passage 0, which
is wrong). Light. How a piece's radius, weight and other properties follow from its built matter.
Transport against a difference. Division.

**What would show it wrong.** Any of the three accounts changes in the engine; an amount goes
negative; a piece grows with no energy from outside and no oxidant; any figure above differs.

---

## L6. Light: down through water and matter, captured, and scattered once

**Status: written 3 Dec 2026 and worked by the lead in integer arithmetic
(`docs/spec/worked/L6.py`, which includes L1, L4 and L5 unchanged), after research note 80 was
read. Passed E012 on one machine, 4 Dec: final for one machine. Every constant is a trial value. How a
piece's three optical numbers follow from what it is made of is a law not yet written.**

**What it is for, from what is to be seen.** Light that fades with depth, so that there is a lit
upper water and a dark below. A unit that grows by light. Matter that shades what is under it.
The same pieces receiving different light when arranged as a hollow and when laid flat. Pale
matter that sends light back, so that what is near it is lit from that side. A day.

**In reality** (research note 80, read by the lead in sections 1 to 8. Nothing in that note was
read as full text).

- *By depth* light falls exponentially. Absorption sets the rate; scattering adds 10 to 50% in
  two worked cases. The depth of 1% light is 1 to 2 m in turbid water and 100 to 200 m in the
  clearest. Red is gone in 5 to 10 m; blue goes deepest. All that water absorbs becomes heat.
- *The hour.* Refraction keeps direct light under water within 48 degrees of straight down, so
  a path is at most 1.5 times the depth. The loss by depth hardly changes between a sun at 40
  degrees and overhead. What changes is the amount entering: half by 60 degrees from overhead.
- *One cell* about 3 micrometres across absorbs at most a fifth of the light crossing it. Light
  falls to a third in about 100 micrometres of biofilm; an inner cell 1 mm down in tissue gets
  a tenth to an eighteenth of an outer one.
- *Scattering.* Single cells send 98 to 99% of what they scatter forward. Bright sediment
  reflects 28 to 30%. Inside dense scattering tissue the light just under the surface is 1.8 to
  2 times the incoming.
- *Use.* It saturates at 2 to 15% of full sun. At most 9 to 26% of absorbed energy is conserved;
  63 to 99.5% becomes heat.
- *Telling where light comes from* is done by focusing or by a screen on one side with
  rotation, not by one side of a cell being shaded.
- *No model read computes light in whole numbers.* The cheapest keeps no angle and no
  scattering. Real-time graphics carry light across a grid in a fixed number of directions.

**What exists.**

- **Light**, an amount of energy in whole units, in two wavebands. It is not held anywhere: all
  that enters in a step has been absorbed or has left by the end of that step.
- For the world: the energy entering each cell of the top row in a step, for each waveband; the
  share the water takes in one cell, for each waveband (`kw`, in 1,024ths, at most 512); and a
  table of hours, each an amount in 1,024ths and a slope.
- For a piece, for each waveband, three numbers in 1,024ths: what it **captures**, what it
  **absorbs as heat**, and what it **scatters**, of light crossing one cell of it. They come
  from what it is made of, by a law not yet written; here they are given.
- A piece **covers** a cell if the cell's centre lies within its radius. A covered cell lies in
  the piece's front half if `dx × ax + dy × ay` is 0 or more (`dx, dy` from the piece's centre
  to the cell's centre, `ax, ay` its axis), and otherwise in its back half.

**The law.** Everything is worked from where the pieces are at the start of the step, for each
waveband separately.

*A line crossing a cell.* A line arrives with `I`. Its path through the cell is `pl`, in
1,024ths of a cell: 1,024 straight, 1,145 at half a cell sideways for each row, 1,448 at one.

1. The water takes `aw = (((I × pl) >> 10) × kw) >> 10`, which is heat in that cell. `I ← I − aw`.
2. With `t` the sum of all three numbers of all pieces covering the cell (nothing more happens
   if `t` is 0): `J = (I × pl) >> 10`, `D = 1024 + ((t × pl) >> 10)`, and the pieces intercept
   `loss = (J × t) / D`.
3. Of that, on a line of direct light, `sc = (loss × ts) / t` is scattered, `ts` being the sum
   of the scattering numbers. On a line of scattered light nothing is scattered again.
4. Each covering piece captures `u = (J × its capturing number) / D`, counted to its front or
   back half by where the cell lies.
5. The rest, `loss − sc − (all u)`, is heat in that cell. `I ← I − loss`.

*Direct light.* The hour is `(step / steps in an hour)` modulo the number of hours in the
table. Each cell of the top row receives `(entering × amount) >> 10`. The line from top cell
`x0` is, in row `j`, in the cell `x0 + ((j × k) >> 1)` (wrapped), `k` being the hour's slope of
−2 to 2 half cells; so every cell of every row is crossed by exactly one line. What reaches
the floor is heat in the last cell.

*Scattered light.* What a cell scattered is sent once, an eighth (`>> 3`) along each of eight
directions: up, down, left, right and the four diagonals (the remainder of up to 7 units is
heat in that cell). A line of scattered light starts at 0, crosses each cell as above and then
adds that cell's eighth. Lines going down end at the floor as heat. Lines going up leave
through the surface. Lines going sideways go twice round the world, adding eighths on the first
round only, and what is left is heat in the last cell.

*What a piece gets.* With `U` all it captured in the step: its income of usable energy for law
L5 is `U >> 1`, and `U − (U >> 1)` is heat in the cell of its centre. The amounts captured by
its front half and by its back half are part of its state.

**Worked by hand.**

- *Nothing is lost or made.* Each amount taken from a line goes to exactly one of: heat in a
  cell, a piece's capture, the scattered amount of a cell. All scattered light is then put on
  lines. So what entered equals heat made, plus usable energy given, plus what left through the
  surface. `L6.py` checks this at every step, and law L5's account of energy with it.
- *Never negative.* `kw × pl` is at most `512 × 1448`, under `1024 × 1024`, so the water takes
  less than `I`. `J × t / D` is less than `I`, since `D` is more than `t × pl / 1024`. The
  scattered part is at most `loss`. The pieces' captures sum to at most `J × tc / D`
  (`tc` the sum of capturing numbers), and `loss − sc` is a whole number more than that less 1.
- *Size of numbers.* For each waveband a piece's three numbers sum to at most 1,024. Light on
  a line stays under 2 to the power 46 and `t` under 2 to the power 16; a run stops with an
  error if either is passed. With `pl` under 2 to the power 11 the largest product is then
  under 2 to the power 63.
- *The share lost in a cell* is `t / (1024 + t)` for a straight path: close to `t / 1024`
  when `t` is small, and never all. A piece of capturing number 48 and heat number 8, two
  cells in radius, takes about a fifth of the light through its middle.

**Worked by the lead** (figures from `L6.py`; a thousand million units enter each top cell in
each waveband; the water takes 32 and 4 in 1,024 unless said).

- *No pieces, 64 rows.* Heat made in a cell of row 0: 35,156,250; of row 31: 15,139,128; of
  row 62: 7,429,518. At a slope of one cell a row: 49,713,134; 15,537,594; 6,599,639.
- *One capturing piece* (48, 8, 0), front half up: captures 869,722,238, its front half
  459,819,526 (528 in 1,000). Front half down: 471 in 1,000. Front half sideways: exactly half.
- *One piece under another:* the lower captures 664,731,456. With the upper moved aside:
  791,838,744. Under an opaque piece (0, 400, 0): 279,897,858.
- *Twelve capturing pieces.* Laid flat: 891,023,872 each, 10,692,286,464 in all. As a hollow
  ring: 9,481,481,122 in all, from 623,861,685 (low in the ring) to 933,454,164 (at its top);
  front halves, which face inward, take from 463 to 537 in 1,000. The same ring with the pieces
  pointing every way: the same amounts for each piece, front halves from 467 to 532. With dense
  pieces (300, 50, 50): from 530,514,447 to 3,611,430,526, front halves from 291 to 707.
- *Above a floor of pale grains* (0, 16, 96): a piece captures 1,008,871,180, against
  933,454,164 with no grains; 1,657,347,258 of 32,000,000,000 leaves through the surface.
- *Beside a lit pale grain, under a roof:* 462,872,182 against 402,308,336 without the grain.
  The half facing the grain takes 231,797,390 and the other 231,074,792.
- *A day of twelve hours* (amounts 0, 256, 724, 1,024 and back; slopes 2, 1, 0, 0, −1, −2):
  captured 0 at night; 286,177,257; 674,621,042; 869,722,238 at midday.
- *Growing by light* (L5's piece in water of oxidised forms, 4 thousand million entering):
  income 1,866,908,339 a step; built matter from 100 to 124.8 thousand million of each element
  in 1,000 steps, the same as when the energy was given by hand.

**What follows from it that we did not choose.**

- *The two halves of one piece receive nearly the same.* 528 against 472 in 1,000 for a piece
  that takes a fifth of the light; only a dense piece differs much. This agrees with real
  cells, and it means a unit cannot tell where light comes from by its halves alone.
- *Light from a pale neighbour arrives on both halves almost equally* (a difference of 1 in 600
  above). The specification added scattered light so that the direction of light would be worth
  telling (review 74, finding 5). In this law it adds light near pale matter (8% above a pale
  floor, 15% beside a lit grain) and tells a nearly transparent unit almost nothing about
  direction. That reason for it does not hold; the reason that sediment lights what is above
  it does.
- *A hollow costs light.* The ring takes 11% less than the same pieces laid flat, and its
  lowest pieces a third less than its highest.

**What the evidence says against it, and what it leaves out.**

- **Scattering is single and in eight directions.** A lit cell lights only the cells in line
  with it along those eight. The doubling of light just under the surface of dense tissue needs
  many scatterings and does not appear.
- **Real cells scatter forward; here the scattered part goes equally all ways.** Right for pale
  grains, wrong for cells.
- **Direct light has five slopes, to 45 degrees.** Real direct light under water reaches 48.
- **A piece covers whole cells.** A piece smaller than a cell covers one cell or none.
- **Nothing here damages what captures light.** In reality damage is in proportion to the light
  absorbed. It belongs to the law of decay and degradation.
- **Use does not saturate in this law.** It does in L5: a piece's capacity and its store limit
  what it can do with its income, and the excess is heat.

**Our hand, stated.** Two wavebands. The table of hours. One half of captured light becoming
usable energy (with L5's one half at reduction, a quarter is kept: the top of the measured
range). The form `t / (1024 + t)` for the share a cell's pieces intercept. Eight directions and
a single scattering. Light settling within the step.

**A form a graphics card can compute.** Three passes. Pieces add their numbers to the cells
they cover: sums of integers, in any order. Then each line is worked by one thread from its
first cell to its last, independent of every other line: one set of lines for direct light and
eight for scattered light, for each waveband, each cell crossed once by each set (twice
sideways). Then each piece gathers from the cells it covers. Three divisions for a cell on a
line and one for each piece covering it.

**Does not yet include.** The optical numbers from composition. Damage by light. Heat's own
movement and its leaving at the surface: until then all light ends as heat that stays. Seasons.

**What would show it wrong.** What entered differs from heat, usable energy and what left, at
any step; an amount goes negative; a piece under another receives as much as one in the open;
any figure above differs.

---

## L7. Self-digestion: where the rate of breakdown comes from, and the store that does not keep

**Status: written 3 Dec 2026 (night) and worked by the lead in integer arithmetic
(`docs/spec/worked/L7.py`, which includes L1 and L4 to L6 unchanged), after research notes 79
and 81 were read and after Om said the dead should go back to what they are made of. Test:
E013, passed on one machine on 4 Dec (engine ccc104c); the engine matches the lead's program in
every case. Final for one machine. Every constant is a trial value.**

**What it is for, from what is to be seen.** The dead giving back what they held, so that a
closed world does not run down. A unit short of energy wasting away, and a fed one not. A shell
that outlasts its contents.

**In reality** (notes 79 and 81; nothing in them was read as full text).

- Dead matter in sterile water lasts years to millions of years. With decomposers, weeks to
  years; soluble contents first, walls last.
- A dead cell is digested by its own enzymes. In life they are held back by the cell's membrane
  energy: stopping respiration raised self-digestion in one bacterium and feeding it lowered it
  (demonstrated; reported for a second and for animal cells). What the holding back costs: not
  found.
- Killed algae gave up 70 to 80% of their phosphorus in days and 20 to 30% of their nitrogen;
  yeast a quarter of its dry weight in six hours at 45 C (reported; weak).
- Nine tenths of one starved bacterium die in 6 days; the mean over many kinds is 17 days.
- Staying alive costs about a tenth of a cell's energy at moderate growth, most of it remaking
  its own proteins in one model; keeping ions in balance is the largest cost of starving cells
  in another (reported).

**The law.** It replaces the rate `kd` of law L5, part (b), which was given by hand. Both parts
read the state at the start of the step.

*The rate.* For a piece with built matter `b` of A, B and C, total `T`, and usable energy `E`:
`cat = (b[B] × 1024) / T`, at least 32. `base = (768 × cat) >> 10`. `top = 4 × T` (the store
of law L5). `lack = top − E`, at least 0. Then `kd = (base × lack) / top`.

*The store does not keep.* Each step a piece with usable energy loses `E >> 12` of it, at
least 1 unit, as heat in the cell of its centre.

So a piece with no usable energy is broken down at the full rate of what it is made of; a piece
with a full store is not broken down; pure wall matter (no B) goes at a thirty-second of the
rate of matter that is all B, and in the end completely. What is broken down becomes the
reduced forms in the piece's pool, as in L5, and leaves through its surface.

**Worked by hand.** The three accounts of L5 hold: the rate changes nothing in L5's arithmetic,
and the loss from the store moves energy from usable to heat. `kd` is at most 768, so L5's limit
of an eighth a step is far off. `base × lack` is under 2 to the power 10 times 2 to the power
46.

**Worked by the lead** (figures from `L7.py`, in thousand millions; a piece of 100 of each
element unless said).

- *No energy:* built matter of each element 78.4 after 1,000 steps, 48.2 after 3,000, 8.8
  after 10,000; all of it is in the water as reduced forms.
- *All wall* (300 of A): 293.2 after 1,000 steps, 238.6 after 10,000.
- *Twice the B and no C:* 61.4 and 122.8 after 1,000 steps; under 1% left after 10,000.
- *A hundred single units of each:* 4, 9 and 8 left after 10,000 steps; the last unit of A,
  B and C goes at step 14,462, 17,433 and 14,433. (As first written, before the correction
  to law L5 part (b) of 5 Dec: 7, 9 and 8 at 10,000 steps, where A had already stopped for
  good.) Seven units of each: gone at steps 5,060, 9,121 and 7,073. Twenty-one units of
  wall alone: 15 left after 10,000 steps, 2 after 100,000, none at step 208,137.
- *A full store and nothing coming in:* 97.5 after 1,000 steps, 83.4 after 3,000, 30.1 after
  10,000, 0.56 after 30,000. The store has leaked to a thousandth by then.
- *Living in full light:* 105.1 after 1,000 steps, 117.7 after 2,000, 147.3 after 4,000
  (without this law: 124.8 and 156.6 at 1,000 and 2,000).
- *Living in a sixteenth of that light:* 80.4 after 1,000 steps, 65.0 after 2,000. It wastes
  away almost as fast as in the dark (78.4).

**What follows from it that we did not choose.**

- *One rule gives the return of the dead and the cost of being short of energy.* There is no
  separate death: a unit that cannot keep its store up is digested, quickly if it is mostly
  machinery.
- *A unit must keep its store nearly full to hold its matter.* The trial unit in full light
  runs at about half a store and loses a third of its growth to this.
- *A shell outlasts what it enclosed by about ten times.*

**Our hand, stated, and where it departs.**

- **Wall matter returning by itself** is against the evidence, where walls last until something
  degrades them. It is there by Om's decision of 3 Dec, so that nothing locks away for ever. It
  also means degrading the dead is not an ability any unit needs.
- **The store leaking** is a charge for holding energy. Choice 7 said nothing is charged for
  staying alive. Without the leak a dead piece with a full store would never be digested. The
  evidence supports a cost of staying alive; its size here is ours.
- **The holding back is in proportion to the store held.** The evidence says energy holds the
  enzymes back; the proportion is ours.
- **Catalytic matter is the built B** (choice 4).

**A form a graphics card can compute.** One piece at a time; two divisions.

**Does not yet include.** Damage in proportion to light absorbed and to activity (notes 79 and
80). Degradation by the oxidant and by compounds a unit releases (choice 3): with this law
they are not needed for the world to keep running, and whether they stay is a question for
the plan. Temperature.

**What would show it wrong.** Any account of L5 changes; a piece with no energy keeps its
matter; a piece with a full store and an income loses it; any figure above differs.

---

## L8. Heat: held in blocks, spreading fast, leaving at the surface, and changing rates

**Status: written 4 Dec 2026 and worked by the lead in integer arithmetic
(`docs/spec/worked/L8.py`, which includes L1 and L4 to L7 unchanged), after research note 82
was read. Test: E015, passed on one machine on 4 Dec (engine 700272b); the engine matches the
lead's program in every case. Final for one machine. Every constant is a trial value.**

**What it is for, from what is to be seen.** Water that is warmer where light is absorbed and
by day, and cooler at depth and by night. Living things that work, and waste away, faster
where it is warm. A world that takes energy in as light and gives it back as heat, so that it
neither heats for ever nor needs the heat removed by hand.

**In reality** (research note 82, read in full by the lead; the lead opened none of its
sources).

- Heat spreads through water 68 to 90 times faster than oxygen does (established).
- A cell cannot be warmer than its water: a hundred-thousandth of a degree by the standard
  calculation (argued; the measurements that claim more are disputed). The matter of cells
  conducts heat 2 to 4 times worse than water. A body must be millimetres across and working
  hard to be one degree warmer.
- The temperature of water is set by the column: where light is absorbed, what leaves at the
  surface (most by evaporation; all of it faster from warmer water), and mixing.
- Rates of living chemistry rise about twofold for 10 degrees (established for the growth of
  phytoplankton). Capture of light and the spreading of dissolved matter respond little.
- No model read computes heat in integers with exact conservation.

**What exists.**

- The world is divided into **blocks** of `B` by `B` cells, `B = 2^hs` (`hs = 3`, so 8 by 8;
  the width and depth of the world must be whole blocks). Each block holds an amount of heat
  `h`, an integer, never negative and under 2 to the power 60.
- For the world: `ks`, the share of a top block's heat that leaves in a step, in 1,024ths, at
  most 512; `t0`, the temperature at which every rate is as the other laws write it; `tds`,
  from 10 to 50: a rate doubles for every `2^tds` of temperature (0: temperature changes no
  rate).
- The **temperature** of a cell is its block's heat for one cell: `t = h >> (2 × hs)`.
- Cells no longer hold heat from one step to the next, and heat is not a dissolved species.

**The law.** Every part reads the state at the start of the step.

*Part (a): where heat goes when it is made.* Laws L5, L6 and L7 make heat in a cell. At the
end of the step all heat made in a cell is added to the cell's block.

*Part (b): spreading.* Law L1's arithmetic on the grid of blocks, with the rate one eighth:
from block `a` to each neighbour `b`, `f = (old[a] − old[b]) / 8`, rounded toward zero. Across,
the world wraps round; the top row has no neighbour above and the bottom row none below.
Pieces are not in the way.

*Part (c): leaving.* Each block of the top row loses `(old[a] >> 10) × ks`. It is counted as
heat that has left the world.

*Part (d): what temperature does.* With `d = t − t0` and `n = d >> tds` (rounded down, also
when `d` is negative) and `fr = (d − (n << tds)) >> (tds − 10)`:

- `warm = 16,384` if `n ≥ 4`; `64` if `n < −4`; otherwise `(1,024 + fr) << n`, or
  `(1,024 + fr) >> −n` when `n` is negative.

So `warm` is 1,024 at `t0`, doubles for each `2^tds` above and halves for each below, in
straight pieces between the doublings, and is held between a sixteenth and sixteen times. It
multiplies three rates, each by the `warm` of the cell concerned (for a piece, the cell of its
centre at the start of the step):

- Oxidation by itself (L5, part a): after `q` is found and held to its limits,
  `q ← (q × warm) >> 10`, held again to `R >> 3` and `O >> 4`.
- A piece's capacity (L5, part c): `cap ← (cap × warm) >> 10`.
- The rate of self-digestion (L7): `kd ← (kd × warm) >> 10`.

It does not multiply the capture of light, spreading, exchange, or the leak of the store.

In words: heat is one amount for a patch of water 8 cells across, because across less than
that it is always even. It moves between patches 64 times as fast as the fastest dissolved
matter. It leaves from the top in proportion to how much is there. Where the water is warmer,
chemistry is faster, the living work faster and the dead return faster.

**Worked by hand.**

- *Nothing is lost or made.* Part (a) moves heat from cells to their block. In part (b),
  rounding toward zero gives `f(b→a) = −f(a→b)`. Part (c) moves heat to the count of what has
  left. So account 3 of law L5 becomes: energy held, plus light that has left, plus heat that
  has left, less what has entered, never changes. `L8.py` checks it at every step.
- *Never negative.* A block loses at most four eighths by spreading and, in the top row, at
  most `ks/1024`, a half.
- *Why blocks of 8.* An eighth of the difference between blocks 8 cells apart is 64 times the
  spreading of an eighth between cells 1 apart, since the rate goes with the square of the
  distance. The measured ratio of heat to a small dissolved molecule is 68 to 90. A single
  amount for 64 cells also costs a sixty-fourth of the work of one dissolved species.
- *Blocks of one cell are law L1.* In a world of 4 by 4 cells with blocks of one cell, the
  figures are those of 4 by 4 blocks of 8, to the last unit.
- *The rates stay inside their limits.* `q × warm` is under 2 to the power 43 times 2 to the
  power 14. `cap × warm` is under 2 to the power 60 while `kt` is at most 1,024. `kd` becomes
  at most 12,288 in 2 to the power 20, about 1.2% a step, under L5's limit of an eighth.
- *Where it stops.* Two blocks differing by under 8 units exchange nothing: 8 units in a
  block holding thousands of millions.

**Worked by the lead** (every figure from `L8.py`).

- *Heat in one block of 16, dark and closed* (64 thousand million in one block): after 10
  steps the least block holds 0.85 and the most 8.16 thousand million; after 100 steps 3.9966
  and 4.0034; after 1,000 steps every block is within 16 units of 4,000,000,000. The total
  never changes.
- *A column 8 blocks deep, heat in the top block:* after 10 steps, from the top, 29.7, 20.3,
  9.7, 3.3, 0.8, 0.14, 0.02, 0.001 thousand million; after 100 steps 10.3 down to 5.8; after
  1,000 steps even. With `ks = 16`: 6.3 of the 64 has left after 10 steps, 21.0 after 100,
  53.3 after 1,000, 63.5 after 3,000.
- *Light on a column of water, 8 cells by 64, `ks = 16`.* 16 thousand million enter each
  step. After 4,000 steps 15.96 thousand million leave as heat each step and the top block
  holds 1,021 thousand million (the level at which loss equals income is 1,024). The floor
  block is the warmest (1,600), because in so shallow a world much light reaches the floor.
  With `ks = 0` the same world holds 1,600 thousand million after 100 steps and 64,000
  after 4,000, and keeps rising.
- *The wall of law L4* (eight touching pieces of passage 0 right across): after 2,000 steps
  none of the dissolved matter above it has passed, and the heat above it is even over the
  whole depth (85 thousand million in each row of blocks).
- *The multiplier.* At `t0` less 5, 4, 3, 2, 1 and 0 doublings and plus 1 to 5: 64, 64, 128,
  256, 512, 1,024, 2,048, 4,096, 8,192, 16,384, 16,384. Half-way between `t0` and one
  doubling above: 1,536.
- *Oxidation by itself* (reduced A and oxidant at a thousand million in a cell): at `t0` one
  step takes 909,400 of the reduced A; one and a half doublings warmer, 2,728,200; three
  doublings colder, 113,675. The warm water heats itself by 2% in 100 steps.
- *A dead piece* (law L7's, 100 thousand million of each element): one doubling warmer its
  rate is 510 and 61.3 is left after 1,000 steps and 37.5 after 2,000; one doubling colder
  the rate is 127 and 88.6 and 78.5 are left. At `t0`: 255, and 78.4 after 1,000.
- *The growing unit of law L7 in full light,* in a world of 24 by 24 cells where the light
  and `ks = 16` hold the water at 64 thousand million for a cell at the top and 71 where the
  unit is. With temperature changing no rate it holds 105.1 thousand million of each element
  after 1,000 steps and 117.7 after 2,000, as in law L7. With `t0` at 64 (the unit's water
  is 0.42 of a doubling warm): 102.2 and 103.0, its store all but empty. One doubling warmer
  still: 77.3 and 63.3; it wastes away. One doubling colder: 106.6 and 123.2, with its store
  nearly full.

**What follows from it that we did not choose.**

- *The trial unit does better in cold water than in warm.* Its income is light, which
  temperature does not change; its spending and its self-digestion both rise with warmth. In
  warm water it spends its store down and is then digested faster. This is the direction
  measured in nature (respiration responds to temperature more than photosynthesis does),
  and here it comes from one multiplier and not from two.
- *The world sets its own temperature.* Heat held settles where what leaves at the top
  equals what light brings in: `(h >> 10) × ks` for each top block against the light
  entering above it. So `ks` and the light fix the temperature, and `t0` says what that
  temperature is to the chemistry.
- *The floor of a shallow, clear world is its warmest place,* and the top its coolest, since
  heat leaves only at the top. Real still water is warmest at the top; a real column cooled
  from above overturns. That overturning is the law of circulation.
- *Reduced matter that oxidises by itself warms its water, which speeds the oxidation.* The
  effect is small at the amounts tried.

**Our hand, stated, and where it departs.**

- **Heat is even across 8 cells at once.** True to the evidence for bodies of the size of our
  pieces. It means no unit can warm itself or its neighbours apart from the rest of its
  block, and heat cannot be a signal between neighbours (choice 11 lists that use as one we
  have no pathway for; this law closes it at the scale of a few bodies).
- **Matter does not slow heat.** Choice 2 said it would, by composition. The evidence is a
  factor of 2 to 4 against the hundred thousand needed to matter. Choice 2 is amended.
- **One multiplier for all chemistry,** as most models of seas use. In nature different
  reactions respond differently, and performance falls above an optimum because proteins
  unfold. Neither is here; the second belongs with the law from make-up to properties.
- **Loss at the surface in proportion to the heat held** stands for evaporation, radiation
  and conduction to the air together. The air has no temperature of its own; heat never
  enters from above except as light.
- **Spreading and exchange do not respond to temperature.** In nature they rise by a
  quarter for 10 degrees.
- **Doubling in straight pieces.** Choice 9 allows it. It is exact at each doubling and at
  most 6% above the true curve between.

**A form a graphics card can compute.** Part (a) is a sum of 64 cells for each block. Parts
(b) and (c) are law L1 on a grid a sixty-fourth of the size. Part (d) is shifts and one
multiplication for each cell and piece.

**Does not yet include.** Heat carried by moving water (the law of circulation). Seasons. An
upper limit of temperature for living matter. Damage by heat. Any effect of temperature on
the water's resistance or on spreading.

**What would show it wrong.** Energy held plus what has left differs from what has entered,
at any step; a block's heat goes negative; a wall of pieces holds heat back; any figure
above differs.

---

## L9. From what a piece is made of to its properties

**Status: written 4 Dec 2026 and worked by the lead in integer arithmetic
(`docs/spec/worked/L9.py`, which includes L1 and L4 to L8 unchanged), after research note 83
was read (and notes 76, 78 and 80 before it). Test: E016, passed on one machine on 4 Dec (engine 5a0e965); the engine matches the lead's
program in every case. Final for one machine. Every constant
is a trial value, and this law has more of our hand in it than any other.**

**What it is for, from what is to be seen.** A unit that grows taking more room. Units of
different make-up differing in what they can do: one heavy and stiff, one fast and short-lived,
one light. A unit becoming more of a wall, an absorber or a store by what it builds. Until this
law every property of a piece was a number given by hand.

**In reality** (research note 83, read in full by the lead; no source in it was read as full
text).

- Cells are 60 to 80% water. A whole cell is 8 to 14% denser than water, and that is set
  mostly by its share of water. Of dry matter, wall and mineral are the heaviest (0.6 to 1.7
  above water), protein 0.35 above, lipid 0.1 below.
- The rate of growth follows the share of working machinery in a straight line.
- Strength comes from a wall. For a given inner pressure the wall's share of the cell does
  not depend on the cell's size (the reader's arithmetic).
- What passes a cell's surface is set by channels and transporters, which are machinery in
  the surface, and by the substance; not by the bulk make-up. Walls pass everything small.
- Machinery turns over in hours; walls are kept.
- Size is free over eight orders of magnitude.
- No model or simulation read derives density, stiffness and permeability from what a body
  holds.

**What a piece holds for this law.** Its built matter `A`, `B`, `C` (law L5). `sw`: the water
it holds against its normal amount, in 1,024ths (1,024 is normal; set by the law of change of
volume, not yet written; here it is given). Five **levels** from 0 to 1,024, which a living
unit's network will set and which here are given: the permeability of its front half and of
its back half, the adhesion of each half, and how far it seals.

**The law.** At the start of each step, for each piece, with `T = A + B + C`:

- Shares, in 1,024ths: `a = (A × 1024) / T`, and `b`, `c` likewise. Packing:
  `pk = 1,048,576 / sw`.
- **Volume and radius.** `Vk = (T × sw) / (VOL × 1024)` in 1,024ths of a cell, with
  `VOL = 23,320,000`. `r = floor(sqrt((Vk << 28) / 201))`, held between 4,096 and 1,048,576.
- **Weight in water** (law L2). `w = (12 × A + 7 × B − 2 × C) >> 21`, rounded down. The water
  a piece holds weighs nothing in water, so `sw` is not in it.
- **Stiffness** (law L2). `s = 64 + ((a × pk) >> 10) × 3`, at most 1,024.
- **What its surface can do.** `smax = (4 × b × pk) >> 10`, at most 1,024.
- **Adhesion of each half** (law L3): its level, at most `smax`.
- **Permeability of each half** (law L4): its level, at most `smax`, and at least 64.
- **Passage it leaves** (law L4): `pt = (410 × (1024 − seal)) >> 10`, where `seal` is its
  level of sealing, at most `smax`.
- **Capacity** (law L5): `kt = 2` for every piece, so capacity is in proportion to built B.
- **Light, for one cell of the piece crossed** (law L6), in 1,024ths: captured in the first
  waveband `(b × pk × 144) >> 20`; captured in the second `(c × pk × 144) >> 20`; absorbed as
  heat in each `(pk × 8) >> 10`; scattered in each `(a × pk × 96) >> 20`.
- A piece with no built matter has the least radius, no weight, stiffness 64, no adhesion,
  permeability 64, passage 410 and takes no light.

In words: a piece is as large as its matter and its water make it. A is heavy, stiffens it
and scatters light. B is the machinery: it gives capacity, captures the first waveband, lets
the surface open, close, hold and seal, and is what self-digestion takes first (law L7). C is
light enough to lift, and captures the second waveband. Everything a piece does per cell of
itself is in proportion to how tightly it is packed, so a unit that takes in water becomes
larger, softer and more transparent without weighing more.

**Worked by hand.**

- *The typical piece.* A hundred thousand million of each element at normal water:
  `Vk = 3 × 10^11 / 23,320,000 = 12,864`, the volume of a disc of radius two cells, and
  `r = 131,072`. Twice the matter: `r = 185,363`, the square root of two times as much.
- *Nothing here creates or destroys.* The law writes properties only. Matter, energy and
  the accounts of law L5 are untouched.
- *Limits.* `T × sw` is under 2 to the power 47 times 2 to the power 12. `Vk << 28` is under
  2 to the power 63 while `Vk` is under 2 to the power 35, which the greatest radius
  guarantees. Every other product is under 2 to the power 40.

**Worked by the lead** (every figure from `L9.py`; matter in thousand millions; light figures
are captured, heat, scattered for the first waveband and then the second).

| Piece | A, B, C | Radius | Weight | Stiffness | Surface | Light |
|---|---|---|---|---|---|---|
| Thirds | 100, 100, 100 | 131,072 | 810,623 | 1,024 | 1,024 | 47, 8, 31 and 47, 8, 31 |
| Worker | 50, 200, 50 | 131,072 | 905,990 | 574 | 1,024 | 95, 8, 15 and 23, 8, 15 |
| Walled | 200, 50, 50 | 131,072 | 1,263,618 | 1,024 | 680 | 23, 8, 63 and 23, 8, 63 |
| Storer | 50, 50, 200 | 131,072 | 262,260 | 574 | 680 | 23, 8, 15 and 95, 8, 15 |
| All C | 0, 0, 300 | 131,072 | −286,103 | 64 | 0 | 0, 8, 0 and 144, 8, 0 |
| Floater | 10, 50, 300 | 143,583 | −61,989 | 148 | 568 | 19, 8, 2 and 119, 8, 2 |
| Thirds, twice the water | 100, 100, 100 | 185,363 | 810,623 | 574 | 682 | 23, 4, 15 and 23, 4, 15 |
| Thirds, half the water | 100, 100, 100 | 92,681 | 810,623 | 1,024 | 1,024 | 95, 16, 63 and 95, 16, 63 |
| Thirds, doubled | 200, 200, 200 | 185,363 | 1,621,246 | 1,024 | 1,024 | as thirds |
| Dead wall | 300, 0, 0 | 131,072 | 1,716,613 | 1,024 | 0 | 0, 8, 96 and 0, 8, 96 |

The same units growing in full light for 2,000 steps, with laws L5 to L7 as they stand (heat
as in those laws):

| Unit | Built A, B, C at 2,000 steps | Radius | Store | Rate of self-digestion |
|---|---|---|---|---|
| Thirds | 116.1, 116.1, 116.1 | 141,219 | 777 | 112 |
| Worker | 73.9, 140.1, 73.9 | 128,400 | 59 | 354 |
| Walled | 186.4, 65.6, 65.6 | 134,843 | 448 | 102 |
| Storer | 76.3, 76.3, 218.7 | 145,834 | 1,486 (full) | 0 |
| Thirds, twice the water | 121.6, 121.6, 121.6 | 204,404 | 1,161 | 52 |
| Thirds, surface shut to the least | 122.8, 122.8, 122.8 | 145,220 | 1,473 (full) | 0 |

**What follows from it that we did not choose.**

- *The worker loses machinery.* With two thirds of its matter as B it can spend four times
  what the thirds unit can, runs its store down, and is digested three times as fast; its B
  falls from 200 to 140 while the others rise. More machinery than income can feed is lost.
- *The storer does best of the four make-ups.* It captures the second waveband, which water
  absorbs least, keeps a full store, and is not digested at all. It also sinks at a third of
  the speed. Whether that is too easy a way to live is a question for the constants.
- *A swollen unit grows faster than a normal one* in open water (121.6 against 116.1): it
  is larger, so it meets more light and more water, at no weight. What swelling costs is in
  the law of change of volume, not yet written. Until then this is a gift.
- *A unit that shuts its surface grows faster than one that leaves it open* (122.8 against
  116.1): an open surface lets out the reduced matter the unit has made. So opening the
  surface has a cost without any charge being set for it.
- *A unit can float only if it is almost all C* (ten parts of C to one of A and B together
  as weighed). Units of ordinary make-up sink, at about a radius in 4,000 to 5,000 steps.
- *Light captured changes in jumps as a unit grows,* because a piece shades the cells whose
  centres it covers (law L6): 3,611 million a step until the radius passes a cell centre,
  then 4,729.

**Our hand, stated, and where it departs.** This law is our hand throughout: no source gives
its form. The parts that lean on evidence, and the parts that do not:

- **A is structure, B machinery, C stores** is choice 4, and matches the three-way division
  the evidence shows. **C lighter than water** takes lipid as the store; carbohydrate, the
  other common store, is heavier than protein.
- **C captures the second waveband** has no basis in the evidence. It is there so that the
  two wavebands ask for different matter (choice 4).
- **The surface's abilities come from B** follows the evidence that channels, transporters
  and adhesion proteins are machinery. **A piece cannot close its surface below a
  sixteenth** stands for the leak every membrane has; it also lets what self-digestion
  frees leave a dead piece.
- **Stiffness from the share of A** follows the evidence on walls; the numbers do not.
- **Permeability is no longer lowered by A** as choice 4 said: walls pass everything small.
- **Sealing is a sixth thing a unit can set** (law L4 left this open). It is separate from
  adhesion and from the surface's own permeability, as in real tissues.
- **Capacity in a straight line with B.** The evidence supports the straight line. Choice 4
  asks for curved laws so that specialising pays. The curves here come from the other laws:
  light captured saturates with what a piece holds (L6), uptake goes with radius and not
  volume (L4), and machinery beyond what income feeds is digested (L7).
- **A piece smaller than the least radius is given the least radius,** so a speck is drawn
  larger than its matter. When a piece stops being a piece belongs with the law of division.

**A form a graphics card can compute.** One piece at a time: three divisions for the shares,
one for packing, one for volume, one square root of a whole number, the rest shifts.

**Does not yet include.** What sets `sw` and what changing it costs. What setting a level
costs. An upper temperature for B. Crowding inside a tightly packed piece. The strength at
which a piece ruptures.

**What would show it wrong.** Any account of law L5 changes when this law is on; a property
differs from the table; a piece's radius leaves law L2's limits.

---

## L10. Division, and the end of a piece

**Status: written 4 Dec 2026 and worked by the lead in integer arithmetic
(`docs/spec/worked/L10.py`, which includes L1 and L4 to L9 unchanged), after part A of research
note 84 was read. Test: E017, run 4 Dec (engine abcd20c): 13 of 14 pass; one clause of check 7 fails (two moves cut
short by law L2 in the first step after a division). Its own arithmetic matches the lead's
program in every case. Plan check 5 found that the clause asked for what the laws do not give. E018, run 4 Dec (engine bb758ea), predicted the moves cut short for an unequal split not yet run, and got them. Final for one machine. The genome is not in
this law: copying it
and sharing it are the law of heredity's, in step 2.**

**What it is for, from what is to be seen.** One unit becoming two. Daughters that are equal,
or one large and one small. Daughters that stay together or part. A lineage. And the last of
a digested piece disappearing.

**In reality** (research note 84, part A, read in full by the lead; no source opened).

- When to divide is decided inside the cell from something it counts: most bacteria and
  mammalian cells add a fixed amount between birth and division, yeasts divide nearer a fixed
  size (established for the bacteria).
- Contents are shared in proportion; things present in few copies by chance.
- Unequal division is real and controlled (a yeast bud can be a fifth of its mother).
- No cost of the act of division was found. Copying the genome is under 2% of building a
  cell (argued).
- Whether daughters part is a separate matter from dividing.

**What a piece holds for this law.** A **drive to divide**, on or off, and a **share** `sh`
from 0 to 1,024. In a living unit both come from its network. Here the drive is on when the
piece's built matter reaches an amount given by hand.

**The law.** Both parts are worked at the start of a step, before law L9 and every other
law, on pieces in the order of their numbers.

*Part (a): the end of a piece.* A piece that holds no built matter is removed. Its pools are
added to the cell of its centre, its usable energy to that cell as heat, and its number
becomes free.

*Part (b): division.* A piece whose drive is on becomes two. For every amount `X` the parent
holds (the built matter of each element, each pool, the usable energy), the **front
daughter** takes `(X × sh) >> 10` and the **back daughter** the rest.

- If either daughter would hold less than `2^28` of built matter in all, or the world
  already holds as many pieces as it can, the piece does not divide, and the refusal is
  counted.
- Each daughter keeps the parent's axis, its water `sw`, its five levels and its drives.
  Its radius and other properties follow from law L9 in the same step.
- With `r` the parent's radius and `rf`, `rb` the daughters': the front daughter's centre
  is the parent's moved `r − rf` along the axis, the back daughter's `r − rb` against it.
  Each daughter lies inside the parent's outline and touches it.
- The front daughter keeps the parent's number. The back daughter takes the lowest free
  number, or the next new one.
- A bond of the parent (law L3) goes to the daughter in whose half its place lies, and the
  place is written again from that daughter's centre.

Law L2 then moves the daughters apart, since they overlap. Law L3 joins them if the back
half of the front daughter and the front half of the back daughter adhere. Nothing else is
done to keep them together or to part them.

**Worked by hand.**

- *Nothing is lost or made.* The back daughter takes `X − ((X × sh) >> 10)`, so each amount
  is shared to the last unit. Removal moves pools and energy to one cell. `L10.py` checks
  the accounts of law L5 across both parts at every step.
- *Sizes.* Equal halves of the typical piece have radius 92,681 each, the parent's divided
  by the square root of two: the two together cover what the parent covered. Their centres
  lie 38,391 either side of the parent's, 76,782 apart, where touching would be 185,362: they
  overlap by 108,580, and law L2 closes at most a quarter of an overlap a step, so they are
  clear of each other in about 20 steps.
- *The store.* A daughter's share of usable energy can exceed four times its built matter by
  a few units of rounding; law L5 turns the excess into heat in the same step.

**Worked by the lead** (every figure from `L10.py`; the typical piece of 100 thousand million
of each element, 400 of usable energy and pools of a thousand million, at the centre of a
world of 24 by 24 cells, front upward).

- *Equal halves:* two pieces of radius 92,681 at 38,391 above and below the parent's centre,
  each with 50,000,000,000 of each element and 200,000,000,000 of usable energy.
- *A quarter and three quarters:* the front daughter has radius 65,536 and lies 65,536
  above; the back daughter has radius 113,511 and lies 17,561 below.
- *Front pointing sideways:* the same halves, side by side.
- *Too small:* a piece of 300 million in all does not divide; one refusal is counted.
- *A piece told to divide whenever it holds 10 thousand million:* 2, 4, 8, 16 and 32 pieces
  after 1 to 5 steps, and no more: the 32 hold 9.4 thousand million each.
- *A piece with pools and no built matter:* removed in the first step; all it held is in
  the water of one cell.
- *The growing unit of law L9, dividing at 315 thousand million:* it divides once, between
  steps 1,000 and 1,500; at 2,000 steps the daughters hold 172.7 and 169.7. (This program
  does not move pieces, so the two stay overlapped and one shades the other; in the engine
  law L2 parts them.)

**What follows from it that we did not choose.**

- *The front daughter of an upward-pointing parent is the one nearer the light,* and stays
  so while the two remain joined. Unequal fortunes of sisters come from where they lie.
- *Dividing costs a unit nothing but makes two smaller bodies:* each sinks more slowly (law
  L2: speed goes with radius), meets more water for its matter (law L4: uptake goes with
  radius), and shades itself less (law L6). So small size is favoured until something else
  favours large.

**Our hand, stated, and where it departs.**

- **When to divide is the unit's.** The evidence gives no one rule, so none is placed in
  the world. The unit placed at the start (choice 8) will have a rule in its network.
- **Sharing is exact and in proportion,** never by chance. True for amounts of thousands of
  millions. The genome is the exception, and is not in this law.
- **No energy is charged for the act.** No measured cost was found. Choice 7 says an action
  costs the physical work it does; the work here is the genome's copying (step 2) and the
  moving apart, which law L2 does without charge to anyone. That last is a gift, and is
  small: the daughters move less than one radius.
- **Daughters start inside the parent's outline,** overlapping, and are pushed apart. In a
  crowd the push passes to the neighbours; that is how a growing body presses outward.
- **A piece ends only when its built matter is nothing.** A piece of a few units is still a
  piece of the least radius (law L9).

**A form a graphics card can compute.** Each piece decides from its own state. The new
numbers come from a running count over the pieces in order, which a card computes in
parallel. Division is rare, so its cost is the count.

**Does not yet include.** The genome and its copying. Shedding a piece with no genome.
Gene products. Pieces held inside a piece. What the daughters' levels should be when the
network sets them differently for each.

**What would show it wrong.** Any account of law L5 differs across a division or a removal;
a daughter's centre lies outside the parent's outline; two runs give the daughters different
numbers.

---

## L11. The circulation of the water: a given flow that carries what is dissolved and the pieces together

**Status: written 4 Dec 2026 and worked by the lead in integer arithmetic
(`docs/spec/worked/L11.py`, which includes L1 and L4 to L10 unchanged, and law L2's movement
for a piece alone), after part B of research note 84 and research note 85 were read. Test:
E019, run 4 Dec (engine bb758ea): every check passes with every figure exact, and the engine
equals the lead's program in 18 comparisons of the water and 3 single pieces. Final for one
machine. Every constant is a trial value, to be set by E020.**

**What it is for, from what is to be seen.** Units that stay in the lit water though they are
heavier than it. Floating matter drawn into lines. What has sunk and gone back into solution
brought up again. Water that mixes with nothing in it made or lost, and without bodies
piling up where the mixing is weak. Check 4 found the need: an ordinary unit sinks its own
radius in about 4,100 steps and doubles in about 3,100, so in still water every lineage
leaves the light.

**In reality** (research notes 84, part B, and 85, read in full by the lead; the lead opened
none of their sources; both rest on extracts and search summaries).

- Water does not swirl below about a millimetre (established). A cell is 50 to 500 times
  smaller. It is carried with its neighbourhood, in a flow that changes smoothly from place
  to place.
- Wind makes rolls in the upper layer: water goes down along lines 1 to 300 metres apart at
  2 to 10 centimetres a second and is stopped by the layer below. Rolls are about as wide as
  they are deep (reported). Floating matter gathers along the lines where water goes down.
- Cells sink 100 to 10,000 times more slowly than that water moves (the reader's arithmetic).
- A roll that does not change holds slowly sinking bodies for ever in the part where water
  rises, and floating bodies in the part where it goes down (Stommel 1949, as later papers
  state it; reported, not read). When the flow changes in time nothing is held for ever
  (demonstrated in models).
- A sinking population lasts only between a least and a greatest mixing: too little and it
  sinks out, too much and it is carried below the light (a model result; no numbers found).
- A small body turns with the water, at half the water's vorticity (established).
- Water moving past a cell of this size changes what it takes up by a few parts in a hundred
  (demonstrated). So a cell and the water it feeds from travel together.
- Models that spread the water and move bodies by a separate random walk pile the bodies up
  where mixing is weak. Bodies carried by a flow without divergence cannot be gathered by it.
  No model of a sea was found that carries matter in whole numbers.

**What exists.**

- For the world: a whole number `psi` at every corner of the grid of cells, zero along the
  surface and along the floor. Corner `(i, j)` is the upper left corner of cell `(i, j)`;
  across, corner column `W` is corner column 0. And two shifts, `cq` and `nc`.
- The **flow across a side** is the difference of `psi` at its two ends. Across the left
  side of cell `(i, j)`, counted positive to the right: `U(i, j) = psi(i, j+1) − psi(i, j)`.
  Across its upper side, counted positive downward: `V(i, j) = psi(i, j) − psi(i+1, j)`.
- Two limits on `psi`, checked when the world is made: no flow is greater than
  `2^(cq + nc − 7)` either way; and for every cell the flows that leave it sum to at most
  `2^(cq − 1)`.
- **The trial flow: rolls.** The top `cd` rows are divided into rolls `cw` cells wide, an
  even number of them round the world. In a roll, at the corner `i` across from its left
  edge and `j` down, `psi = (i × (cw − i) × j × (cd − j) × (cd − j)) >> cs`, with the sign
  reversed in every second roll. Below row `cd`, `psi` is zero. The water is fastest along
  the surface and still along the bottom of the roll. For a full world: `cw = 250`,
  `cd = 256`, `cs = 16`, `cq = 17`, `nc = 4`.

**The law.**

*Part (a): the water.* In every step whose number is a multiple of `2^nc` (the first step is
number 0), before every other law of that step: across each side with flow `F`, an amount
`(old[d] × |F|) >> cq` of each dissolved species moves out of the cell `d` that the flow
leaves and into the cell it enters. Every side reads the amounts as they were before this
part. Pieces are not in the way.

*Part (b): the pieces.* In every step, the water round a piece moves by
`wx = ((U(i, j) + U(i+1, j)) × 32,768) / 2^(cq + nc)` across and
`wy = ((V(i, j) + V(i, j+1)) × 32,768) / 2^(cq + nc)` downward, rounded toward zero, where
`(i, j)` is the cell of the piece's centre at the start of the step. This is the speed of the
uncovered share of the piece's surroundings, the place law L2 left for it. Law L2's movement
becomes

`X = Fx × M + r_i × (sum over j of c_ij × ux_j) + r_i × (1024 − C_i) × wx + qx_i`

with `C_i` the sum of the covers after law L2 has scaled them (so at most 1,024), and the
same for `y` with `wy`. Everything else of law L2 is unchanged, its limit of an eighth of a
radius included.

In words: the water goes round in a pattern that is given with the world, as the light is.
Every sixteenth step each cell passes a share of what is dissolved in it to the next cell
downstream. A piece is moved with the water round it every step, and sinks or rises through
that water as it would through still water.

**Worked by hand.**

- *Nothing is made or lost.* Each transfer is taken from one cell and given to its
  neighbour. `L11.py` checks every total at every act.
- *What flows into a cell equals what flows out,* whatever numbers `psi` holds: adding the
  four flows of a cell, each of its four corner numbers appears once with each sign. So an
  even field stays even, up to the rounding of each transfer (under one unit for each side).
- *Never negative.* A cell gives up at most `old × (flows leaving) >> cq`, at most half of
  what it holds, by the second limit.
- *A piece alone* has `C = 0`, so `Δx = (Fx × M) / (1024 × r) + wx`: the water's move plus
  its own sinking, with the remainder carried as before.
- *A group moves as it would in still water, plus the water's move.* Where the water moves
  evenly at `w` and every piece's last move was `w + u_j`, the sum becomes
  `r × (sum of c_ij × u_j) + r × 1024 × w`: the still-water formula, plus `w`.
- *The water alone never has a move cut short.* The first limit holds every flow to a 128th
  of a cell a step, 512 units, an eighth of the least radius a piece can have.
- *The blur it adds is small.* Passing a share `v` of a cell's content downstream blurs
  like a spreading of `(v / 2) × (1 − v)` for each act (the standard result for this way of
  carrying; note 85, not opened). At the fastest place of the trial flow `v` is 0.12 each
  16 steps: 0.003 a step, against the eighth a step of law L1.

**Worked by the lead** (every figure from `L11.py`; the small world is 32 by 16 cells with
two rolls of 16 by 16, `cs = 4`, `cq = 13`, `nc = 4`; the typical piece has radius 131,072
and weight 1,048,576 and sinks 32 units a step in still water).

- *The trial flow of a full world.* The greatest flow across a side is 15,503 of 131,072
  each 16 steps. The water of the top row at the middle of a roll moves 484 units a step
  across; a third of the way down it does not move across; two thirds down it moves 162
  the other way; in the last row of the roll, 1. Along one edge of a roll, a third of the
  way down, it rises 295 units a step, and along the other it sinks 295. The edge where it
  sinks is shared with the next roll, and so is the edge where it rises. The moves of the
  water in two neighbouring cells never differ by more than 8 units a step, the roll's
  bottom included.
- *An even field stays even.* A thousand million of four species in every cell of the small
  world: after 4,000 steps every cell holds between 999,999,979 and 1,000,000,020.
- *A blob and a piece travel together.* 64 thousand million in one cell near the top of a
  roll, with spreading turned off; and a piece of no weight started at the same place. In
  cells from the left edge and the surface, the centre of the dissolved matter and the
  centre of the piece: after 160 steps (9.04, 2.56) and (9.05, 2.54); after 800 steps
  (10.79, 3.19) and (11.01, 3.13); after 1,600 steps (11.85, 4.66) and (12.04, 4.66); after
  3,200 steps (11.12, 7.70) and (10.89, 8.04). By then the blob has spread over 244 cells
  and its centre lies inside the curve the piece follows.
- *Acting every 16 steps or every step is the same to a hundredth of a cell.* With
  spreading on, the centre of the blob after 160 steps is at (11.453, 5.390) acting every
  16 steps and (11.451, 5.391) with the same flow carried every step.
- *In a small world spreading does the work.* Dissolved matter in the two lowest rows of the
  small world: after 200 steps the top four rows hold 5.72 thousand million with the flow
  and 5.65 without; after 1,000 steps 15.79 and 15.77; both are even by 4,000.
- *In a still column 256 rows deep spreading is slow.* Matter in the lowest 16 rows: the top
  64 rows hold 0.7% of it after 20,000 steps and 10.9% after 60,000 (25% is even). The
  engine will give the figure with the flow.
- *Going round.* In the full flow a piece of no weight started 60 cells from the edge where
  water rises, at mid depth, goes round between 30 and 157 cells of depth and is back
  within two cells of its start after 165,000 steps. The typical piece from the same place
  goes round between 36 and 145 cells and is back after 158,000 steps. No move is cut short.
- *Which pieces a roll keeps.* 64 single pieces started on a lattice over one roll, each run
  until it is below the roll or for 600,000 steps. Kept: 43 of the typical piece (sinking 32
  units a step); 31 of a piece sinking 64; 16 at 128; 2 at 256; none at 512. Those lost
  start near the edge where water sinks and in the lowest quarter of the roll; those kept
  go round on the side where water rises. The water rises at most 295.
- *A piece that rises* 32 units a step: started 15 cells from the edge where water rises, it
  is at the surface on the line where water goes down after 300,000 steps, resting against
  the surface. Three started nearer the middle are still going round under that line.

**What follows from it that we did not choose.**

- *A roll holds a unit for ever, or loses it within one round.* What decides is where the
  unit is and how fast it sinks against how fast the water rises. The part of a roll that
  holds shrinks as sinking quickens: two thirds of it for the typical piece, a quarter at
  four times that speed, none at sixteen times. A lineage whose units grow heavier, or join
  into clumps that sink faster, is held in less and less of the roll and then in none. So
  the flow sets a greatest sinking speed for staying in the light, and with it a greatest
  size for bodies that have no other way to stay up.
- *A unit keeps its round.* Near the middle of a roll the water stays at mid depth; the
  outer rounds go from the surface to the bottom of the roll. Sisters start on the same
  round. Different rounds see different light for many generations: a round takes about 50
  doubling times.
- *Rolls are nearly separate places.* Units cross from one roll to the next only at the
  shared edges, by being pushed or by dividing across the edge.
- *For dissolved matter the flow adds little inside a roll:* spreading alone evens a depth
  of 256 rows in about 260,000 steps, and the water takes 165,000 to go round. The flow's
  work is on the pieces, which do not spread.
- *What sinks to the bottom of a roll is not lifted from there.* The flow dies away toward
  the bottom of the roll, so matter that has gone back into solution there comes up by
  spreading first.

**Our hand, stated, and where it departs.**

- **The flow is given and never changes.** It stands for the wind, which is given like the
  light. It is not made by heat, by cooling at the surface, or by anything living (choice 3
  already says the living make no flow). Because it never changes, what it holds it holds
  for ever; real water holds a cell for a time. A flow that changes in time is the first
  thing to add if the first living world shows units held too easily.
- **It is slow.** Law L2 lets no piece move more than an eighth of its radius in a step, so
  the water moves at most 15 times as fast as the typical piece sinks, and rises at most 9
  times as fast. In nature the ratio is 100 to 10,000.
- **Pieces are not in the way of the carried water,** though law L4 puts them in the way of
  spreading. A piece travels with its water, so the flow passes nothing through it that its
  own sinking does not already pass. A body held still against the flow, or sheared by it,
  would have water carried through it; nothing in this law prevents that.
- **A piece is carried and not turned.** In nature it would turn once in about one round.
  Here a unit that points its front to the light keeps it there.
- **Heat is not carried.** Law L8 spreads heat 64 times as fast as the fastest dissolved
  matter: over the depth of a roll heat is even in about 4,000 steps, while the water takes
  165,000 to go round.
- **The water is carried every 16th step and the pieces every step.** The difference is
  under a hundredth of a cell.
- **A piece takes the flow of the cell of its centre** (its row held inside the world). From
  one cell to the next the trial flow changes by at most a sixty-fourth of its greatest value.
- **The rolls are products of whole numbers,** not of sines, since the core uses no sine.
  The first shape tried had the water at full speed along the bottom of a roll, one cell
  from water that does not move; it was changed before anything was built.

**A form a graphics card can compute.** Part (a) is one pass over the cells every 16 steps:
each cell reads its four neighbours and its four flows, which are a few multiplications of
its own column and row. It has the shape of law L1. Part (b) is one look-up and two
additions for each piece.

**Does not yet include.** A flow that changes in time. A flow driven by heat. The turning of
a piece by the water. Heat carried by the water. A second, slower flow for the deep water.
Matter in the way of the flow.

**What would show it wrong.** The total of any species changes in an act; any cell goes
negative; an even field drifts; a piece alone does not move as the lead's program says; any
figure above differs.

### L11, part (c). The turning of a free piece by the water

**Status: written 5 Dec 2026 at plan check 11 and worked by the lead in integer arithmetic
(`docs/spec/worked/L11turn.py`, which includes L1 and L4 to L11 unchanged), after research
note 91 and its two readings by the lead, and after E029 was read. Test: E030, not yet run.
Not final. A world has this part or has it not; every world made before it is unchanged.**

**What it is for, from what is to be seen.** A free cell in water keeps no direction of its
own from one division to the next. Whatever a line of units gains, it does not gain by
which way its first ancestor was set down.

**In reality** (research note 91; read by the lead: Nayak et al. 2018, the parts on shear
and orientation; Karp-Boss and Jumars 1998, the first two pages; Jeffery 1922 was not
opened).

- A cell smaller than the smallest eddies of turbulent water feels a laminar shear, which
  carries it and rotates it (established; Karp-Boss and Jumars, citing Lazier and Mann 1989).
- A rigid spheroid of axis ratio `r` in a shear `G` rotates with the period
  `(2 pi / G)(r + 1/r)`; a sphere is the fastest, `4 pi / G`; spheres agree with it by
  experiment (established; Karp-Boss and Jumars' equation 1, given as Jeffery's).
- The shear measured in the upper sea is 0.03 to 0.1 a second where particles were watched
  (demonstrated at one place; Nayak et al. 2018). A round cell then turns once in 126 to 419
  seconds: 6 to 700 times in a generation of 40 minutes to a day (the lead's arithmetic).
- Our water holds no shear at that scale. World C's rolls have a greatest shear of 0.0000148
  a step, which would turn a round piece once in about 850,000 steps, some 570 generations
  (the lead's arithmetic, note 91).

So the turning itself is far below what our water resolves, and what is left of it at our
scale is one fact: the direction of a free piece at a division is unrelated to its direction
at the division before.

**The law.** In a world that has this part, at a division (law L10, part (b)), when the
piece that divides has no bond, its axis is first drawn anew: one of 64 directions evenly
spaced round the circle, each with the same chance, as

`k = rnd(seed, step, n, 0x5455524E) & 63`

with `n` the number of the piece that divides. Both daughters take that axis and are set
along it as law L10 says. A piece that has a bond keeps its axis, which law L3 turns. A
division that is refused draws nothing.

The 64 directions are held as a quarter of the circle, 17 whole numbers (`2^30` times the
cosine, rounded once and written out in the worked program); the rest follow by symmetry.

**Worked figures** (`L11turn.py`).

- The 64 directions are all different and add up to `(0, 0)` exactly; 31 point up, 31 down,
  2 level. Each is within half a unit of the axis's scale (`2^-30`) of length one.
- 64,000 draws (seed 1; steps 1 to 100; pieces 0 to 639): 919 to 1,084 for each direction
  against 1,000 expected.
- One piece dividing 6,400 steps in a row draws the same direction as the last time 99.7
  times on average over 40 pieces and seeds (74 to 127), against 100 expected by chance.
- Law L10's case of equal halves, seed 1: direction 58, axis `(892783698, -596538995)`; the
  daughters at `(818352, 765104)` and `(754512, 807760)`, each 38,391 from the parent's
  centre as in law L10, radius 92,681. Seed 2: direction 57; `(816108, 762078)` and
  `(756756, 810786)`. Every account is unchanged by the act.
- Without this part the same case gives law L10's figures exactly.

**For a world** (carried to E030's predictions): at any division the front daughter is the
upper one in 31 cases of 64 and the lower in 31, so no piece keeps the upper place by being
the piece that keeps its number.

**Limits, stated.**

- **The turning is not followed step by step.** Between divisions a free piece's axis does
  nothing in the laws so far, so only its value at a division is drawn. When something
  else comes to read a free piece's axis (a piece that meets another and adheres, a unit
  that senses a direction), this is looked at again.
- **Joined pieces are not turned as a body.** A clump in a shear rotates as one, more
  slowly than a sphere. Here a piece with a bond keeps its axis.
- **64 directions, not a continuum.** Neighbouring directions are 5.6 degrees apart.
- **The chance is the world's own** (the seed, the step, the number), so a world is still
  the same world each time it is run.

**A form a graphics card can compute.** One draw and one look-up in a table of 17 numbers
for each division, inside the kernel that divides; the card's kernels already hold the same
chance function (`rnd4`). How that kernel learns whether a piece has a bond is not yet
read by the lead and is settled in the card's stage for this part.

**Does not yet include.** The turning of joined pieces. A shape other than round. A unit
that holds its own direction against the water (step 3).

**What would show it wrong.** Any figure above differs; a world without this part changes
by a byte; the directions of the daughters over a long run are not even round the circle
within chance; a piece with a bond changes its axis at a division.

---

## L12. The genome and its network: from genes to what a unit does

**Status: a draft, version 2 of 5 Dec 2026, written from the lead's worked program
(`docs/spec/worked/L12.py`, which includes L1 and L4 to L11 with part (c) unchanged; its
print is `L12-figures.txt`), after choices 4, 5 and 8, research notes 86, 87, 89 and 90
with the lead's additions, and Stoebel, Dean and Dykhuizen 2008 read in full by the lead.
Version 1 of the same morning held a product as an amount beside the unit's matter, paid
for in usable energy; the lead's notes of 4 Dec (last section) say why it was left.
Copying a genome and changing it are law L13's; here a daughter's genome is its
parent's.**

**Status, 5 Dec 2026 evening: built (build B024) and final for one machine, by plan check
13.** The engine equals the worked program on every figure of E032's part 1 (15 tests).
The tick was corrected once after a world run stopped (a unit that cannot pay; below).
E032's part 2: worlds of units made by the starting genome persist as the hand-made
worlds do, in two seeds; two of its five checks failed by bands the lead drew from seed
1's worked cases alone. `L12seeds.py` and its print `L12-seeds.txt` give the growing unit
at seeds 1 to 4: the size at its first division is 318, 311 and 309 thousand millions
(dim, bright, four times bright) at seeds 1 and 4, 307, 304 and 305 at seed 2, and 309,
306 and 305 at seed 3, and the daughters hold 8 to 11 parts in 1,024 of the dividing
product until their next tick. The smaller sizes are in the seeds where a reading or a
working product lies within 5 bits of the dividing gene's site. Not reproduced in the
worked program: the 12 to 15 parts seen in some daughters in the worlds. The
second-machine check is owed.

**What it is for, from what is to be seen.** Units that differ in what they do, where the
difference is carried by something copied at division. A unit that does more of one thing
and less of another when its own state changes. And, later, cells of one body that differ
though they hold the same genome.

**In reality** (research note 86, read by the lead with its two additions; one source
opened by the lead).

- A gene is expressed according to what is bound at its regulatory sites, and has a level
  of expression of its own when nothing is bound (established).
- A regulator binds a site more weakly for each mismatch, by about 1 to 3 kT a mismatch,
  that is by 3 to 20 times (demonstrated for several factors).
- A gene held down by its own product is common: over 40% of the known transcription
  factors of *E. coli* by one summary, and it shortens the time to reach a level to about a
  fifth of a cell cycle (reported: search summaries in note 86, not read at their source).
- A lasting product is diluted only by growth, so its level follows growth with a delay of
  about a generation; a short-lived one follows its gene at once (established).
- **Expression costs, and the cost is in the making.** A strain of *E. coli* that expresses
  the lactose operon in full with no lactose loses 10.28% a generation on glucose and 9.69%
  on succinate. The cost of each gene follows the amount made. A protein tagged so that it
  is broken down and its parts returned costs the same; with the ribosome-binding site
  removed the cost is gone (demonstrated; Stoebel, Dean and Dykhuizen 2008, read in full).

**What is fixed for a world.**

- **A pattern** is 16 bits. **The strength** between two patterns is 1,024 shifted down two
  places for each bit in which they differ: 1,024, 256, 64, 16, 4, 1, and nothing from six
  bits on. (Four times a bit is inside the measured range. Two places and not three, so
  that a connection can be found weak, five bits away, and improved a step at a time.)
- **What a unit reads**, each with a pattern and a level from 0 to 1,024. So far 13, which
  is choice 4's list as far as the laws give it:
  - the built matter of each element, and the volume, as whole-number logarithms: 64 to a
    doubling, counted from `2^24`, so 1,024 at `2^40`;
  - each of the seven internal pools as the logarithm of its ratio to the built matter: 64
    to a doubling, 1,024 at equal amounts;
  - the usable energy as a share of the store's limit;
  - the warmth of its place (law L8's factor, halved).
- **What the network can change at step 2**, each with a pattern: for each element the
  drive to reduce, to build and to break down (law L5); the drive to divide; and how uneven
  the division is (law L10). 11 in all. Oxidising, transport and the levels of law L9 come
  with their steps.
- **The 24 patterns are placed from the world's seed**, in order, as
  `rnd(seed, PLACE, i, t) & 0xFFFF`, drawing again (`t` + 1) while a pattern is within 3
  bits of an earlier one. So no two of them have a strength of 16 or more between them, and
  what lies a small change away differs from world to world (choice 5).

**What a gene holds.**

- **A basal level** `th`: its expression when nothing matches its sites. Below zero it is
  a threshold.
- **Up to 4 sites**, each a pattern and a weight from -1,024 to 1,024 (64 is a gain of one).
- **A product**: a pattern, a strength of making `mk` (0 to 65,535) and a rate of decay
  `dk` (of 1,024 a tick).

A genome is an ordered list of genes. **A product is part of the unit's machinery**: a
unit holds, for each gene, the part `P` of its built B that is that gene's product. The
parts add up to its built B, or a little less.

**The law.** Every 32 steps (a tick), at the start of the step and before every other
law, for each unit, from what it holds at that moment (`B`: its built B):

1. The share of each product: `c = (P x 1024 + B / 2) // B`, at most 1,024.
2. For each site, what it meets:
   `u = (sum of strength(site, reading) x level + sum of strength(site, product) x c) >> 10`,
   over all 13 readings and all the unit's products.
3. The expression of each gene: `x = th + ((sum over its sites of weight x u) >> 6)`, held
   between 0 and 1,024.
4. Of each product `(P x dk) >> 10` is taken apart.
5. **What no product then holds is divided among the genes in proportion to `x x mk`**:
   what was taken apart, what the unit has built since the last tick, and any remainder.
   Gene `g` receives `(free x x[g] x mk[g]) // (sum of x x mk)`. If no gene is expressed,
   nothing is made. If the unit's built B has fallen below what its products hold, each
   product is first cut to `(P x B) // (sum of P)`.
6. **The cost: 2 units of usable energy for each unit of product made again in place of
   what was taken apart** (`2 x min(taken apart, made)`), which becomes heat in the
   unit's cell. What growth adds costs nothing here: law L5 was paid when it was built.
   If the unit holds less than the cost, what is taken apart is scaled down
   (`(lost x f) >> 10` with `f = (E x 1024) // cost`) and steps 5 and 6 are done with that.
   **If the unit still holds less than the cost, nothing is taken apart and nothing is
   made at this tick**: its parts stay as they are, each cut to `(P x B) // (sum of P)`
   where they add up to more than the built B, and the cost is 0. (Corrected 5 Dec 2026.
   Where the built B has fallen below what the products hold, what is made is the few
   units the cutting leaves by rounding, and scaling down what is taken apart does not
   shrink it. The first world runs, E032, stopped on it: a remnant with 9 units of energy
   was charged 12, and its store went below zero.)
7. The drive of each act: `(sum over products of strength(product, act) x c) >> 10`, at
   most 1,024, with `c` from the new parts. The drives to reduce, build and break down
   are handed to law L5 as they are. **The drive to divide is on when its drive is 8 or
   more.** The front daughter's share is `512 + (the drive of "uneven" >> 1)`.

The drives hold until the next tick. **At a division** each part is shared like every
other amount (law L10: the front daughter takes `(P x sh) >> 10`), and division is off in
both daughters until the next tick.

**Why these, each the lead's choice.**

- **The basal level is new.** Choice 5 gave a gene sites and a product only. Choice 4's
  list of what a unit reads is closed and holds nothing that is always present, so a gene
  with no regulator could not be expressed at all; and a real promoter has a strength of
  its own. Choice 5's change log records it.
- **Amounts as logarithms** is our hand. It lets one gene answer to a size or a pool at any
  scale, and one step of a weight then means the same share everywhere.
- **A product is machinery, and a drive is a share of it.** Law L9 makes built B the
  machinery of a unit; law L5 sets its capacity in proportion to built B and treats the
  drives as shares of that capacity. So the part of the machinery that serves an act is
  the drive of that act, and the drives add up to the capacity by construction. Nothing
  new is conserved: the products are in the accounts of matter already.
- **The cost of a gene is the share it takes** (the first point version 1 left open).
  Stoebel puts the cost in the making, in the use of the cell's machinery. Here a gene
  expressed for nothing takes its share from the genes that work: a tenth gene at the
  strength of a working gene takes each working drive from 128 to 114, that is 11%, of
  the order of Stoebel's 10% for one operon expressed in full. Making again what was
  taken apart costs 2, which is what breaking down and building a unit of matter cost
  together in law L5. **What a share is worth depends on what limits the unit** (the
  worked cases below): where light is short the capacity is not all used and a gene
  that drives nothing costs nothing over 2,000 steps; where light is plenty it costs.
- **Making follows growth and time both** (the second open point). What a unit builds is
  divided by expression, so a growing unit changes what it does as it grows. Each product
  is also taken apart at its own rate, so a unit that does not grow can change too, as
  fast as it takes its machinery apart and at a price in energy. A cell that does not
  grow makes new protein from the parts of old.
- **The drive to divide is on from 8 of 1,024.** A signal that follows the volume at once
  is made anew each tick from what is free in that tick, which is a small part of the
  machinery, so the signal is small. On from 1 would be reached by chance: in 49 worlds
  of 4,000 the six working products of the starting genome leak a drive of 1 into
  "divide" through patterns 4 and 5 bits apart, and such a unit would divide at every
  tick. At 8 a working product must come within 2 bits of "divide" to do that, and the
  placed patterns are 4 bits apart.

**The starting genome, version 2** (choice 8; every version is counted: this is the
fifth, after 0a, 0b, 0c and 1). Written in readings and acts and translated into each
world's patterns. It is the hand-made unit and nothing more.

- **Six working genes**, one for each of reduce and build for each element: a basal
  level of 1,024 and no site (always expressed in full), a strength of making of 128 and
  a decay of 4. Each holds an eighth of the machinery, which is the hand-made unit's
  drive of 128.
- **Three genes whose products drive nothing and meet nothing**, with strengths of 86, 85
  and 85 and a decay of 4: they hold the quarter of its capacity that the hand-made unit
  leaves unused. Their patterns are `rnd(seed, SPARE, i, t) & 0xFFFF`, drawn again while
  one has any strength with any of the 24 placed patterns.
- **One dividing gene**: a basal level of -14,411 and one site on the volume with the
  weight 1,024, so its expression is 69 at a volume reading of 905 (built matter of
  315 thousand millions, the hand-made unit's size) and rises by 16 for each 1.1% of
  volume. Its strength of making is 16,384, so that a small expression takes a share of
  what is free in a tick; its product is taken apart in full every tick, so the signal
  follows the volume and is gone in the daughters.
- A placed unit begins with its machinery divided as these strengths divide it.
- **The decay of 4** was chosen by three lines written before the scan was read: the
  unit by its genome ends law L10's dim case within 1% of the hand-made unit's matter;
  it divides within 2% of 315 dim and bright; and it is the greatest decay that does
  both, so that a unit that does not grow can change half of what it does in about 5,700
  steps, a third of a mean life in world C. A decay of 8 ends 1.2% short; 32 spends nine
  tenths of the dim unit's building energy on upkeep.

**Worked figures** (`L12.py`; the whole print is `L12-figures.txt`).

- Of two patterns drawn at random, 0.1051 have some strength and 0.0106 have 16 or more.
  The 24 placed patterns: seeds 1, 2, 3 drew again 3, 2 and 1 times; the least distance is
  4 bits; 24, 28 and 25 of the 276 pairs have some strength (4 at most).
- The logarithm of 315 thousand millions is 2,441, a reading of 905; of half that, 841.
- **The shares the starting genome settles at**, growing or not: 128 for each working
  gene and 86, 85, 85 for the three others.
- **One change to it** (the six working drives after the shares have settled):
  - one bit of the first gene's product: 32 for that act, the others as before but one
    at 129 by a chance match (the share is unchanged; the product now matches its act a
    quarter as well);
  - the first gene's basal level halved: 68, and 137 for the other five;
  - its strength of making from 128 to 129: 129, the others 128;
  - its strength of making doubled: 228, and 114 for the others;
  - its decay doubled: 108, and 131 for the others;
  - one gene that drives nothing silenced: 140 for all six; all three silenced: 171;
  - a tenth gene that drives nothing, at a strength of 128: 114 for all six.
  **One bit of the dividing gene's site** (16 cases): its gain falls from 16 to 4, its
  expression stays 0 at any volume and the unit never divides. **One bit of its
  product**: the drive is a quarter of the share, and the unit divides larger: in the bright case at 354 thousand millions against 311, that is 14%.
- **Law L10's growing case** (one unit in a dim world of 24 by 24 cells, 2,000 steps). By
  hand: divides at step 1,052 at 315, holds 342 at the end. By its genome: divides at
  step 1,216 at 318, holds 340; the six working drives are 128 at the end;
  remaking took 0.103 of the energy of building what was built. In a bright world
  (four times the light) by hand: step 308 at 315, 464 at the end; by its genome: step
  256 at 311, 464 at the end, and 0.022 for remaking. Every account holds at every step.
- **A gene more, and genes fewer**, in the dim case. With a tenth gene that drives
  nothing: the six drives are 114; it divides at step 1,344 at 318 and holds 341 at the end, against 340 without it (slower at first, and no worse over 2,000 steps in dim light). With the three that drive nothing silenced: drives of 171; it divides at step 608 at 313 and holds 327 at the end, and at 9 ticks it could not pay for all its remaking.
- **Leaks.** Over the worlds of seeds 1 to 4,000, the six working products leak a drive
  of 1 (never more) into "divide" in 49 worlds and into each other act in 27 to 55.

**For a world** (carried to the experiment's predictions): the working drives stand at
128, as by hand; a unit divides at a tick, at a size that depends a little on how fast
it grows (318 in the dim worked case and 311 in the bright one), against 315 at any step by hand; remaking takes a tenth (dim) to a fiftieth (bright) of what
building costs in a unit that has energy, and nothing in a unit that has none.

**Limits, stated.**

- **A gene that drives nothing is free where light limits.** Stoebel found the cost on
  a rich and on a poor medium alike (10.28% and 9.69%). Here it is the share of the
  capacity, and law L5's capacity limits a unit only where it has energy to spare: by
  hand, drives of 140 against 128 end the bright worked case at 484 against 464 and the
  dim one at 341 against 342. What that does in the world is experiment E031's reading.
- **A product taken apart at once costs little here.** Stoebel found that a protein
  tagged to be broken down costs the same as one that lasts: the cost is the time of the
  machinery of making. Law L5 holds the amount of the machinery and not its time, so here
  such a product holds a small share and pays only the energy of remaking.
- **A unit that does not grow and has no energy changes nothing it does**: it cannot pay
  to take its machinery apart.
- **A unit whose built matter passes `2^40`** reads the top of the scale.
- **At most 64 genes in a genome and 4 sites on a gene.** A run stops if a genome would
  pass 64; nothing is dropped.
- **The hand-made unit uses three quarters of its capacity** (six drives of 128), and the
  starting genome carries that as three genes that drive nothing. Losing one is a gain
  open to the first change (140 against 128). That is a property of the unit placed, not
  of this law; the experiment's predictions say so, and experiment E031 measures by hand
  what such a gain does in the world.
- **One sterile class.** Sixteen single changes stop division for good.
- **In about one world in a hundred** a working product leaks a drive of 1 into an act it
  is not written for. The unit placed there is the hand-made unit to within 1 of 1,024.

**A form a graphics card can compute.** Which product meets which site, reading and act
depends only on the genome, so the strengths are worked once when a genome is made and
held once for all the units that carry it; a unit holds a number that names its genome.
The tick is then, for each unit, a few sums over at most 64 genes, once in 32 steps.

**Does not yet include.** Copying and change (L13). Two genomes in one unit (L15). The
network reaching oxidising, transport, water, permeability or adhesion.

**What would show it wrong.** Any figure above differs; an account changes at a tick; with
change switched off, the starting genome's unit does not give world C the figures of the
hand-made unit within the bands the experiment states; most single changes to the starting
genome either do nothing or stop the unit (choice 5's own test).

---

## L13. Copying a genome, with errors

**Status: a first draft, written 5 Dec 2026 from the lead's worked program
(`docs/spec/worked/L13.py`; its print is `L13-figures.txt`), after choices 5 and 6,
research note 87 with the lead's addition, and two sources read by the lead at the
source: Meselson and Stahl 1958 in full, and Lee, Popodi, Tang and Foster 2012 (its rates
and its check on selection). Worked in a small world at a raised chance of error; not
built. Two things the choices ask for are left out of this draft and named below.**

**What it is for, from what is to be seen.** Descendants that differ from their ancestor
in what they do, where the difference is inherited. A gene that is copied twice and whose
copies then come to differ. Lines that lose what they do not use.

**In reality.**

- When a cell's DNA is copied each daughter molecule holds one strand of the parent's and
  one new strand (demonstrated; Meselson and Stahl 1958, read in full). So an error of
  copying is made in the new strand of either daughter, and neither daughter is "the
  original".
- Wild-type *E. coli* carries about 1.0 new change in a thousand genomes a generation
  (0.87 and 1.14 in two sets of lines); without mismatch repair, 150 times more: 0.15 a
  genome a generation. Strains without that repair are found in nature (demonstrated;
  Lee and others 2012, read at the source).
- Changes of one base are the most common; insertions and deletions of a few bases are a
  tenth of them (the same paper). Copies of whole genes arise at one in a million to one
  in a hundred cells a generation and are often lost again (reported: summaries in note
  87, not read at their source).
- Of single changes to a real organism most do little: in *E. coli* about 1% kill and the
  mean cost is about 0.3%; in an RNA virus a quarter kill (reported: note 87, from
  summaries and one page).

**The law.** At a division (law L10) of a unit that has a genome, each daughter receives
a copy of the parent's genome, made separately for each. For each gene of the parent, in
order (`i`: its place, from 0), and for each daughter (`side` 0: the front daughter, 1:
the back), with `d(j) = rnd(seed, step, n, 0x43000000 | side << 20 | i << 8 | j)` and
`n` the number of the piece that divides:

1. **An error happens when `d(0) & 0xFFFF < err`**, with `err` the world's chance of an
   error in a gene, of 65,536: **1,024, one gene in 64**, in a world of step 2. With no
   error the gene is copied as it is.
2. **Its kind**, from `d(1) & 15`:
   - **0 to 9: one number or one pattern of the gene changes.** Which one is
     `d(2) mod (4 + 2 x its sites)`, over, in order, its basal level, its strength of
     making, its decay, its product's pattern, and each site's pattern and weight.
     A pattern has one bit turned (bit `d(3) & 15`). A number moves by a power of two,
     `2^(d(3) mod K)`, down if `d(4) & 1` and up if not, and is held to its range: the
     basal level by 1 to 16,384 (`K` 15) within -32,768 to 32,767; a weight by 1 to 1,024
     (`K` 11) within -1,024 to 1,024; the strength of making by 1 to 32,768 (`K` 16)
     within 0 to 65,535; the decay by 1 to 1,024 (`K` 11) within 0 to 1,024.
   - **10, 11: a site is gained**, if the gene has fewer than 4: its pattern is
     `d(2) & 0xFFFF` and its weight a power of two, `2^(d(3) mod 11)`, below zero if
     `d(4) & 1`.
   - **12, 13: a site is lost**, if the gene has any: the site `d(2) mod (its sites)`.
   - **14: the gene is copied twice**, the second copy next after the first, if the
     daughter's genome would not pass 64 genes.
   - **15: the gene is not copied**, unless it is the last gene and no gene before it was
     kept.
3. An error that cannot happen (no site to lose, a fifth site, a number already at the
   end of its range, a 65th gene) changes nothing.

**The daughter's machinery** (law L12). Each gene that is copied keeps its share of the
parent's part, whatever changed in it. A second copy starts with nothing. The part of a
gene that is not copied is held by no product, and is divided again among the daughter's
genes at its next tick, at no cost.

**The chance is a number of the world.** At 0 every copy is exact, which is law L12
alone (choice 6: mutation can be turned off). The worked case below and the engine's
tests use 16,384, one gene in four, so that a short run shows every kind of error.

**Why these, each the lead's choice.**

- **Both daughters, separately.** From Meselson and Stahl. If the front daughter kept the
  parent's genome unchanged, the piece that keeps its number would be a line that never
  changes; in a world of units pointing up that was the line holding each place in the
  light (E029).
- **One gene in 64.** Choice 6 fixed beforehand that at the starting genome's length
  between one in ten and one in three daughters carry a change: at ten genes this gives
  0.146. It is also the rate of *E. coli* without mismatch repair (0.15), so it is a rate
  a living cell has, at the high end. A genome here has about ten genes and some seventy
  numbers, not millions of bases, so the rate for each gene is not a real one; only the
  share of daughters that differ is carried over.
- **A number moves by a power of two**, small steps and large ones equally often. Our
  hand. It lets a number be tuned finely and also moved across its range in few changes,
  and it favours no scale.
- **Ten parts in sixteen to one number or pattern, four to a site, one to a second copy
  and one to a loss.** Our hand, with the order of real cells (single changes commonest,
  whole genes rarest). Second copies and losses are equally likely: no source read gives
  their ratio for genes.
- **The order of genes means nothing yet**, so moving a stretch of genes (choice 5) is
  left to the law that recombines two genomes.

**Worked figures** (`L13.py`, the starting genome of law L12 in the world of seed 1).

- Of 100,000 copies, 14,759 carry at least one error (0.1476; the formula gives
  0.1457). Errors by kind: a number or pattern 9,664; a site gained 2,003; a gene not copied 1,002; a gene copied twice 905; a site lost 212; and 2,048 that could not happen (mostly a site to lose where there is none). The copies hold 10 genes in 98,121, 9 in 983, 11 in 886, and 8 or 12 in 5 each genes.
- **What one change does**, for 1,500 copies with exactly one error that changes the
  genome. Each changed genome is put through law L12's tick in a unit growing at world
  C's rate until its shares settle, and read in mid cycle and over a ladder of sizes.

  | Where the change fell | Copies | Nothing changes | Only the size at division | A drive moves a little | A working drive up by over a tenth | Down by over a tenth | Under half | Never divides | Divides at every tick |
  |---|---|---|---|---|---|---|---|---|---|
  | A working gene | 918 | 207 | 0 | 85 | 92 | 158 | 376 | 0 | 0 |
  | The dividing gene | 148 | 42 | 42 | 0 | 0 | 0 | 0 | 59 | 5 |
  | A gene that drives nothing | 434 | 212 | 0 | 196 | 0 | 14 | 12 | 0 | 0 |
  | All | 1,500 | 461 | 42 | 281 | 92 | 172 | 388 | 59 | 5 |
  | As a share | | 0.307 | 0.028 | 0.187 | 0.061 | 0.115 | 0.259 | 0.039 | 0.003 |


- So a third of single changes do nothing or only move the size at division (0.335),
  a third move a drive by a graded amount in either direction (0.363), a quarter take a
  working drive under half (0.259), and one in 23 stops division or runs away with it
  (0.043). **The format passes choice 5's own test
  on paper**: single changes neither mostly do nothing nor mostly kill. What they do to a
  unit's descendants in a world is not worked here.
- **In a world** (`python L13.py world`; the print is `L13-world.txt`): law L10's growing
  case in bright light, the unit made by its genome, an error in one gene in four, 6,000
  steps. Three divisions, at steps 256, 3,168 and 4,832; all six daughters differ from
  their parent, with 2 to 6 errors each (at step 256 the front daughter: a change to the
  strength of making of gene 2; the back daughter: a bit of gene 4's product, gene 5's
  basal level, and gene 8 not copied). The four pieces at the end hold 10, 10, 9 and 9
  genes and 270, 186, 289 and 182 thousand millions of matter; one has lost its gene for
  building A (that drive is 0), and one drives building C at 253 after a change to that
  gene's strength of making, and building B at 30 after a bit of that gene's product.
  Law L12's checks hold at every tick (the energy, and the parts within the built B).

**Limits, stated.**

- **Buying a more exact copy is not in this draft.** Choice 6 chose a lowest fidelity set
  by us with higher fidelity bought with energy. Here every unit copies at the lowest
  fidelity and none can do better. Why it is left out for now: the placed unit does not
  spend on fidelity (choice 8), a product that drives fidelity would have to arise from
  a pattern many changes away, and the cost of fidelity is the one number of choice 6 for
  which no measurement was found. It is added as its own law before any run long enough
  for it to matter, and the plan check says so to Om.
- **The genome is not yet matter.** Choices 4 and 5 make a genome element C in proportion
  to its length, so that a longer one costs more to carry and to copy. Here a gene that
  is not expressed costs nothing, and only the limit of 64 genes bounds a genome. The
  length of every genome is read in every run until this is in a law.
- **An error shows in the daughter it was made in.** In a cell a miscopied base sits
  opposite a correct one until the next copying, so it shows a generation later, in one
  of two granddaughters. Not carried.
- **Second copies and losses are of one gene**, never of a stretch.
- **At most 64 genes.** A second copy that would pass it is not made; such refusals are
  counted, and one refusal in a run means the limit is in the way.

**A form a graphics card can compute.** Copying is done on the processor at a division,
as divisions are now: a new genome is entered in the table when a copy differs from
every genome in it, and a genome no unit carries is dropped. The card holds the table
and a number on each unit, as for law L12.

**Does not yet include.** Buying fidelity. The genome as matter. Two genomes in one unit
and their recombination (L15). Damage to a genome from light or heat.

**What would show it wrong.** Any figure above differs. With this law on, the share of
divisions whose daughter differs from its parent is outside 0.13 to 0.16 for genomes of
ten genes. The starting genome's lines do not persist with it on (the first run of step
2). Most genomes in a run reach 64 genes.

*(Added 6 Dec 2026, 08:38, before any world run, while E038 was being written. The
band of 0.13 to 0.16 above was written around the share of copies that carry at least
one error, 0.1476 in the worked print. Of those, some carry only errors that could not
happen, so the share of copies that differ from their parent is lower: worked today on
the same 100,000 copies, 12,984, which is 0.1298, a hair under the band as worded. The
line is therefore read in two parts: the share of copies of a ten-gene genome with at
least one error is outside 0.13 to 0.16; or the share that differ from their parent is
outside 0.115 to 0.145.)*

---

## Change log

- 6 Dec 2026: L13's line "what would show it wrong" on the share of daughters that
  differ is read in two parts (copies with at least one error; copies that differ from
  their parent, worked at 0.1298), found on paper before any world run. Nothing in the
  law's arithmetic changes.
- 5 Dec 2026: L13 (copying a genome, with errors) drafted: the copying itself and what
  single changes do to the starting genome are worked in `L13.py`; not yet worked in a
  world. Buying fidelity and the genome as matter are left out of the draft and named.
- 5 Dec 2026: L12 corrected after its first world runs (E032) stopped: a unit that still
  cannot pay after the cut takes nothing apart and makes nothing at that tick. Before, a
  remnant whose built B had shrunk was charged for a remainder of rounding and its store
  went below zero. The law's arithmetic was at fault, not the build: `L12.py` gave the
  same. Every earlier worked figure stands; the case is worked (`python L12.py short`).
- 5 Dec 2026: L12 (the genome and its network) drafted and worked, version 2: a gene's
  product is a part of the unit's built B, a drive is the share of the machinery that
  matches an act, and what a unit builds or takes apart is divided among its genes by
  their expression. Version 1 (a product as an amount paid for in energy) was left the
  same morning. Not built.
- 5 Dec 2026: L11 gains part (c), the turning of a free piece by the water (a direction
  drawn anew at each division of a piece with no bond), written at plan check 11 and worked
  in `L11turn.py`; not yet built. The line of L11's limits "a piece is carried and not
  turned" holds only for a world without part (c), and its "in nature it would turn once in
  about one round" is replaced by note 91's figures (6 to 700 turns in a generation).

- 4 Dec 2026: L10 and L11 final for one machine (E018 and E019 passed in the engine,
  bb758ea). Eleven laws are now final for one machine; every constant is still a trial value.
- 4 Dec 2026: L11 (the circulation of the water) written and worked by hand, after part B of
  research note 84 and research note 85 were read. It uses the place law L2 left for the
  water's speed; nothing else in an earlier law changes. Heat is not carried.
- 4 Dec 2026: L10 (division, and the end of a piece) written and worked by hand, after part A
  of research note 84 was read. Its test is not yet written.
- 4 Dec 2026: L9 (from make-up to properties) written and worked by hand, after research note
  83 was read. Its test is not yet written.
- 4 Dec 2026: L8 (heat) written and worked by hand, after research note 82 was read. Heat is no
  longer a dissolved species when this law is on; choice 2's line that matter slows heat is
  withdrawn.
- 3 Dec 2026: L4 revised from research note 78 before anything was built: the way through a
  piece is set by a number of its own (the passage it leaves), not by the permeability of its
  surface; each species gains an ease of passing a surface. Every earlier worked figure stands.
- 2 Dec 2026: L4 written and worked by hand, before research note 78 was read.
- 3 Dec 2026: L7 (self-digestion) written and worked by hand; it replaces the rate of decay
  that L5 took by hand. L5 passed E011.
- 3 Dec 2026: L6 (light) written and worked by hand, after research note 80 was read.
- 3 Dec 2026: L5: a fourth check added to the lead's program and the experiment (with no energy
  from outside, usable energy plus 4 times all reduced and built matter never rises); two test
  worlds added (`cycle`, `sinking`); the test is E011, written, not yet run.
- 3 Dec 2026: L5 written and worked by hand, after research note 79 was read. The note gave
  oxidation by itself a rate for each element; no other arithmetic changed from the draft.
- 3 Dec 2026: L4 passed E009 on one machine.
- 3 Dec 2026: L3 passed E007 on one machine.
- 2 Dec 2026: created with L1.
- 2 Dec 2026: L3 written and worked by hand, in its second form (a joint with width).
- 2 Dec 2026: L2 written and worked by hand. Its first form made a shielded piece easier to push
  as well as faster to sink; worked by hand, a heap eight deep squeezed its lowest pieces by a
  fifth of a radius. The form above replaces it before anything was built.
- 2 Dec 2026: L2 passed E004 on one machine.
