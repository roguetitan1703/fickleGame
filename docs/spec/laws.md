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

## Change log

- 3 Dec 2026: L4 revised from research note 78 before anything was built: the way through a
  piece is set by a number of its own (the passage it leaves), not by the permeability of its
  surface; each species gains an ease of passing a surface. Every earlier worked figure stands.
- 2 Dec 2026: L4 written and worked by hand, before research note 78 was read.
- 3 Dec 2026: L4 passed E009 on one machine.
- 3 Dec 2026: L3 passed E007 on one machine.
- 2 Dec 2026: created with L1.
- 2 Dec 2026: L3 written and worked by hand, in its second form (a joint with width).
- 2 Dec 2026: L2 written and worked by hand. Its first form made a shielded piece easier to push
  as well as faster to sink; worked by hand, a heap eight deep squeezed its lowest pieces by a
  fifth of a radius. The form above replaces it before anything was built.
- 2 Dec 2026: L2 passed E004 on one machine.
