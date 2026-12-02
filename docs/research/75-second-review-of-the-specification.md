# 75. Second outside review of the specification, draft 2 (2 Dec 2026)

An isolated session read `docs/vision/`, `docs/plan/README.md`, `docs/spec/` (draft 2), note 74
and parts of notes 54, 61 and 71. The first wording of the tests was read from the file's history.
No code was read; nothing was run. "Mine" marks the reviewer's own arithmetic or knowledge,
unchecked. "The whole" is `00-the-whole.md`. Bracketed numbers refer to findings.

## Findings, most serious first

### 1. The stated invariant of the chemistry has the wrong sign

- **Evidence.** Choice 3: "Reducing an amount of an element releases the same amount of oxidant
  ... So the total of oxidant plus reduced matter never changes." Repeated in the whole, section
  5, and as a step 1 check.
- **Working (mine).** Reduction of x raises reduced matter by x and oxidant by x. The sum rises by
  2x. What is constant is oxidant minus reduced matter (equally, oxidant plus oxidised matter),
  with built matter, secondary compounds and genomes counted as reduced.
- **Why it matters.** Conservation "is a test that stops the run". A builder who makes the stated
  sum hold must make reduction consume oxidant. Then energy in the dark has no route.
- **Would not matter if** the invariant is restated as a difference and says which pools count.

### 2. The energy account does not close, and some work is free

- **Evidence.** Choice 7: cost is "the work ... of changing volume against pressure". The only
  pressures defined are contact and sound. Choice 3: sound is made by "any piece that changes
  volume quickly" and acts by "compressing". Choice 4 does not say what water taken in or
  expelled carries. The genome is "matter (element C)"; choice 7's table gives its copy an energy
  cost and no source of matter.
- **Mine.** A free-floating unit changes volume against no defined pressure: cost zero. So sound
  is emitted unpaid. Swelling dilutes the internal pools and expelling pure water concentrates
  them: transport without the price of transport. Drag turns gravitational potential energy into
  heat; the prescribed circulation lifts dense matter. Neither is in the account. A gene
  duplicated at copying adds element C from no stated pool.
- **Why it matters.** "What entered minus what left equals what is held, exactly" cannot be
  evaluated. Selection finds unpaid work (D10).
- **Would not matter if** the account names what it covers, volume change has an osmotic or
  elastic term, and the genome's matter has a source and a fate.

### 3. "Cost is physical work divided by one efficiency" hides a price list

- **Evidence.** Choice 7: "No action has a price set by itself." Choice 5: expression costs "in
  proportion to the product made"; choice 1: gene products "are not matter". Choice 6: "the cost
  of fidelity, as a number"; competence to fuse "costs energy".
- **Why it matters.** No physical work is defined for expression, fidelity, competence, raising
  permeability or adhesion, turning, division or shedding. Potential needs a capacitance that is
  not given. Each is free or priced by hand. The work of transport is a logarithm of a
  concentration ratio (mine); choice 9 bans logarithms. Finding 8 of note 74 is answered in
  wording.
- **Would not matter if** the specification lists these as prices, with a criterion for each.

### 4. Tests 3 and 4 were changed to admit what they failed

- **Evidence.** Test 4 as first agreed: "No term exists only for contact between two living
  units." Draft 2: "gains matter or energy from another only by laws that act the same on
  non-living matter." Test 3 still fails "a law for living units only", yet choice 1 says the
  tests "permit" fusion. A law may read "how many genomes a unit holds"; choice 7: "Death is the
  loss of the genome." Choice 4: a usable-energy store is "what only a unit holds".
- **Why it matters.** Genome count zero is the definition of dead, so any law may now ask
  whether matter is alive. Light raising usable energy is a second law for living matter only,
  undeclared. Choice 1's own signal ("another choice cannot be written without breaking a test")
  fired for fusion and the test was reworded. The new test 4 passes any capture rule that also
  acts on dead matter.
- **Would not matter if** fusion is recorded as a failure Om accepts, the permission is limited to
  mass, and every unit-only law is listed.

### 5. Engulfment is a rule of who consumes whom, and "confers nothing by itself" is false

- **Evidence.** Choice 4: a piece "small enough relative to the other piece, is taken inside";
  it "exchanges with the other's internal pools, not with the water". Choice 3: built matter
  "still breaks down slowly" and the product "leaks out through its surface".
- **Mine.** Everything an engulfed piece loses by decay passes to its host with no act by the
  host. The law is passive (composition and ratio, no output of the network), cannot be undone,
  and is on from step 1. A newly divided unit and one about to divide differ in volume by two. The ratio
  threshold therefore decides whether the starting population engulfs itself at step 2.
- **Why it matters.** Vision 3.5 and Q2. Step 3's question is partly settled by a constant.
- **Would not matter if** engulfing needs an act of the host and step 1 shows an inert engulfed
  piece gives no net gain.

### 6. Nothing sets turnover, and the budget on paper cannot show it

- **Evidence.** Choice 7 lists "Turnover" under "Number"; it is not one. Deaths in a world of
  single units: decay outrunning rebuilding, sinking, oxidant.
- **Mine.** In one well-mixed volume, identical units at the steady size all have zero net
  growth. Decay products stay inside and are rebuilt cheaply. None falls below the least matter
  for a genome. Mean life is unbounded. In the spatial world deaths come from sinking out of the
  light, set by the starting unit's density and the prescribed circulation. Neither is in the
  table of numbers. Self-shading, the stabiliser cited, needs depth.
- **Why it matters.** The plan ends step 0 by showing "growth, persistence and turnover" in that
  volume.
- **Would not matter if** the paper budget has depth and a stated cause of death.

### 7. Crawling fails for one unit, and four chapters share chapter 8's weakness

- **Evidence.** Choice 4: "adhere at the front, take in water, adhere at the back, expel it."
  Choice 2: "a soft disc"; nothing else of shape is resolved.
- **Working (mine).** A disc on a flat surface has one contact, with its normal through the
  centre. Both halves meet at that contact. A change of radius moves the centre along the normal
  only. Friction has no tangential force to oppose. Travel per cycle: zero. On loose sediment
  with two contacts, or with two attached units, travel is possible; neither is derived. Step 1
  has no test of crawling.
- **Why it matters.** No body can steer in open water. Chapter 4 ("drift toward what they
  need"), chapter 9 (reflexes need an effector that pays) and chapter 10 ("returns to where it
  fed") depend on directed movement as chapter 8 does. The whole rates 9 "sound in principle".
  Its statement on chapter 8 is honest; it is not the only point that weak.
- **Would not matter if** a hand-made body at step 1 moves toward a source faster than it
  settles.

### 8. Scattered light, potential and sound are named, not specified

- **Light.** A unit has one temperature and one energy store. "On the side that faces the
  source" changes nothing it can read. Direction exists only as a difference between units.
  Finding 5 of note 74 asked what is "worth responding to"; draft 2 names what varies. No
  algorithm is given. A diffusing scalar has no direction and passes round obstacles (mine).
- **Settling.** "Potential and scattered light settle within the step" is a solve over the whole
  network. Choice 9, rule 3, allows only old state to new.
- **Potential.** Not conserved; no energy. Passive spread with leak attenuates with distance
  (mine); relay runs at the network's rate. Its effect on permeability has no stated sign and is
  its only second law. Test 5 is met by a nominal effect, as in draft 1.
- **Sound.** No law of the wave, of source strength, or of what compression does. If it adds to
  rupture, it is an unpaid weapon (2). If not, pressure fails test 5.
- **Would not matter if** each has a written law before step 1.

### 9. Four controls do not isolate what their chapters ask

- **Differential reproduction.** "Matter is untouched": a genome is matter and lengths differ
  (mine). Drawing from "all living units" favours genomes whose units last: viability selection
  remains. The daughters keep products of genes they no longer hold. In a body every division
  installs a foreign genome.
- **Parental effects.** Resetting gene products at each division also erases the state that
  carries differentiation. The engine cannot tell growth from reproduction (Q6).
- **Chapter 7.** Averaging gene products leaves composition, which is the physical difference.
- **Transplant of state.** The result is the naive organism. It compares experienced with
  naive, including depletion and size. It needs bodies matched unit for unit. It cannot run as a
  process off over generations (vision 5.3; chapters 16, 18). It is not a sound replacement.
- **Chapter 6.** "The law responsible" is chosen after the result.

### 10. The budget cannot be set up from draft 2

- **Evidence.** The whole, section 11: done "after Om agrees the shape of the laws". Choice 4:
  which way each law curves "is stated with its numbers".
- **Missing, apart from numbers.** The form of every law from composition to property. The
  capture of light. The work and rate of transport, and whether it needs permeability. The
  genome's matter (2). The rate of slow oxidation, the only return of leaked reduced matter to
  a unit that takes up oxidised forms. Degradation by oxidant (11). The least matter for a
  genome. A cause of death (6). Attenuation without an exponential.
- **Why it matters.** Om is asked to agree shapes that are not written.

### 11. The degradation law is undecided where it decides outcomes

- **Evidence.** The whole: "not decided anywhere: the function relating a dissolved substance
  to the matter it degrades." Choice 3: decay yields "the secondary compound nearest to it in
  composition"; each compound degrades matter "it is matched to".
- **Why it matters.** The oxidant has no composition, so "one function" has a case by name. If
  "matched" means "nearest", dead matter releases what degrades its own kind, most of all
  inside a clump (mine). Not stated: whether the degrader is consumed; whether compounds decay
  or oxidise outside units; whether dissolved elements degrade matter.
- **Would not matter if** the function is written before the step 1 test that depends on it.

### 12. Section 5 marks "Met" where a part is named, and section 12 omits departures

- **Evidence.** "D5 ... Met. A unit has a front and a back half." Choice 11 expects "a front and
  a back" by "the axis of the first unit, kept through divisions".
- **Why it matters.** Chapter 8's first observation is built (K3). Not among the four
  departures: polarity; death redefined; two genomes at most; the laws for units only (4); the
  unread sources (D12). The table does not check vision 5.2 (what the recorder must produce).

### 13. Evidence graded above its source

- Choice 4: "Engulfment was what favoured bodies in the one simulation where they arose."
  Note 54: engulfing explained the count of phagocytosis nodes; groups arose "between rocks",
  by the author's guess to block food; "not clear that these are cases of adaptive evolution".
- The swimmer's "third of a radius" was derived in note 74 for resistance per piece, linear in
  speed. Draft 2 changed that law and kept the figure.
- "About forty" things a unit can change: 54 by my count from choice 4's tables.
- Stores "less dense than water" give rising in the light. The carbohydrate ballast of
  phytoplankton is denser (mine, recalled).

### 14. Still missing for step 1, apart from numbers

- The circulation's form. Blocked by covered cells, a prescribed flow accumulates dissolved
  matter upstream of every body (mine).
- How "exposed surface" is computed; whether pieces have inertia.
- The rule when several processes draw on one internal pool that holds too little.
- Thresholds of engulfment; the host's volume and weight; division inside a host.
- The events the recorder writes.
- Whether sediment decays. If it does, criterion 3 of choice 7 removes it within a few lives (mine).

## Question 1: the fourteen findings of note 74

| # | Verdict | Where in draft 2 |
|---|---|---|
| 1 | Answered, with a new error | Choices 3, 4, 7 (1, 2) |
| 2 | Answered | Choice 4, "How a unit moves" |
| 3 | Answered | Choice 2; circulation open (14) |
| 4 | Answered in law | Choices 3, 4; compact clumps only |
| 5 | Partly | Scattered light (8); no pathway, admitted |
| 6 | Partly | One law in name (11) |
| 7 | Partly | Axis reading removed; halves still set by the network (12) |
| 8 | Partly | Criteria can now fail; no lever (6); prices (3) |
| 9 | Partly | Tracer and coupling defined; transplant unsound (9) |
| 10 | Answered | Choice 10 |
| 11 | Answered by changing test 4 | Choices 1, 6 (4) |
| 12 | Partly | Two corrected; one new (13); primary sources still owed |
| 13 | Answered | The whole, section 9 |
| 14 | Partly | Choices 2, 9 (8, 14) |

## Chapters

| Chapter | The whole | Reviewer |
|---|---|---|
| 1, 3, 11 | Sound | Agree; 11 lacks decline (Q20) |
| 2 | Sound if | Agree; turnover unshown (6) |
| 4 | Thin | Thinner: no crawling for one unit (7) |
| 5 | Sound | Sound, by a size rule (5) |
| 6 | Sound | Sound only once engulfers exist |
| 7 | Sound in principle | Agree; control undefined (9) |
| 8 | No pathway | Agree; honest |
| 9 | Sound in principle | Thin (7, 8) |
| 10 | Thin | Agree; no control (9) |

## Checked and found sound

- **Density.** Net weight is the sum over built matter of (density minus water's density) times
  volume. Water taken in adds zero (mine). Composition fixes the sign.
- **Settling.** A compact clump of N discs: weight as N, exposed perimeter as √N. Speed as √N
  with linear resistance, N^¼ with squared (mine). A single-file chain gains nothing.
- **Swimmer.** In the linear part note 74's balance keeps its form. With the squared part the
  split of speeds between unequal pieces goes from r2/r1 to √(r2/r1), so a stroke fast one way
  and slow the other travels (mine). One unit: zero.
- **Elements** are conserved through every transformation listed, the genome apart (2).
- **No cycle yields usable energy.** Reduce then oxidise loses; synthesise then break down loses.
- **The second unit in the dark.** Uptake of reduced matter and oxidant, oxidation, synthesis,
  release of oxidised matter: no law is missing.
- Criteria 3 and 5 of choice 7 do not conflict (mine: dead share is about decay time over
  mean life).
- Tests 1, 6 and 7. Mutation off, fusion off, the tracer, coupling off.

## Could not assess

- Any number; cost; three dimensions.
- Whether curved laws give division of labour, or the gene network evolves.
- The primary sources. Notes other than 54, 61 and 71 were not opened.
