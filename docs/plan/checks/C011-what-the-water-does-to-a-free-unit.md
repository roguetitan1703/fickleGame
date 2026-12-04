# Check 11 against the plan: what the water does to a free unit, before step 2

**5 Dec 2026. Plan check 10's addition set this one for after E029 and research note 91:
whether law L11 gains a flow that changes in time, or the turning of a piece by the
water, before step 2, and with that the world step 2 starts in. Counts first, readings
after.**

## Where the plan says we are

Step 1 of seven. World C is the candidate for the world step 2 starts in, and was put
back to candidate when its second span showed the belt over long spans (E027). Om asked
on 5 Dec how the limit is mended when the water keeps control and the units have no way
to change their outcome; the lead answered that control comes from the genome at step 2
and from sensing and moving at step 3, and that inherited luck is mended first. Om, the
same day: "I actually agree with your point to keep it like planktons before giving them
the ability to choose if they can actually even survive based on their own structure
without their hand in what happens to them."

## Counts

**Laws written as arithmetic: 11 of about 17. Built: 11. Final for one machine: 11.** One
part added to law L11 at this check (below), worked, not built.

**Experiments: 29 written, 29 run.** E030 is written at this check.

**E027's second span: 2 of 2 checks pass. E029: 5 of 5 checks pass in four runs.**

**The lead's predictions since check 10: 22 right, 9 wrong, of 31.** E027's second span:
9 right, 2 wrong (the chance that two living share a founder over 126,000 steps: 0.0323
against 0.011 to 0.022; half the living from 11 founders against 18 to 34). E029: 13
right, 7 wrong. The wrong ones that matter: that lines dividing sideways take a mixed
world (they held 0.50 and 0.25); that without lines holding places over three quarters
of the living would come from the places where the water parts (0.60, the same as with
them); that up and down end within a factor of two in a mixed world (down 2.5 and 2.8
times up).

**The engine:** build B022 (the direction of the first units; the axis in `fe units`)
accepted on the lead's own run and merged locally with the card's stage R: 207 tests
pass and the one known failure of E017.

**The card:** stage R (the recorder for a world run on the card) is merged locally. On
the GTX 1650 the lead's runs pass R2, R3 (twice each), R6, R7, the life check (33 of 33)
and the bond check (25 of 25), R4 twice (a world with bonds: every file of the record and
the end file equal the engine's; `8a1b33a41a103519`, 496 pieces) and R5 (with 4 places for
events the run stops at step 390 with the error and writes no end file). `fg all-checks`
on the merge: **1 failure**, on the AMD part, while an E029 run used the machine. Its
rerun on a quiet machine started at 05:01. Not pushed until that is read.

**Research:** note 91 (how real surface water moves and turns a cell) merged. Read by
the lead at their source since check 10: Waples 2016 and Engen, Lande and Saether 2005
(effective size), Nayak and others 2018 (shear and orientation), Karp-Boss and Jumars
1998 (the first two pages: rotation in shear). Not opened: Jeffery 1922, Thorpe 2004,
Weller and Price 1988.

## Did we do what check 10 decided?

| Decided | Done |
|---|---|
| World C for step 2, revised if the second span fails | The size held; the breeding did not. Revised to candidate, as written |
| Adhesion not at step 2; no law of self-movement before step 2 | Stands. Om's word of 5 Dec agrees with the second |
| The card's checks on B021 once, on the merge of stage R | Run; one failure on the AMD part, to be rerun |
| The remaining sources | Two read; three still not opened |

## What was found that the plan did not expect

1. **A mistake of the lead's in a measure, found by E029's run D.** "Pieces living
   through as the same piece" (added to E029 and used in the report to Om on world C's
   second span) is 130 pointing up and 2 pointing down in worlds that are otherwise
   mirror images. It counts which daughter keeps the number. What it was reaching for is
   real and is said by the founders and the chance: where daughters are set one above
   the other a place in the top rows is handed down one line (137, 126 and 140 founders
   over 63,000 steps); where they are set side by side it is contested (96).
2. **Two causes that are separate.** How daughters are set decides whether a place is
   contested. The fixed flow decides which places feed the rest: about 0.60 of the
   living descend from founders in a third of the surface, in every one of six runs,
   whatever the direction.
3. **Our water cannot turn a unit.** World C's greatest shear is 0.0000148 a step: a
   round piece would turn once in about 570 generations. Real water turns a round cell
   6 to 700 times in one generation (shear 0.03 to 0.1 a second; a sphere turns once in
   4 pi over the shear). The mismatch is three to five powers of ten, and it is the
   same mismatch as check 4's (a generation very short for the speeds of our water).
4. **The mixed worlds answered less than was asked of them.** Four first units each way
   cannot tell a direction from where its units happened to sit.

## Readings

- The direction a unit points is ours (it is in the placing), is inherited without a
  genome, has a measured effect (E029), and is something no real free cell has. Of the
  two things law L11 lists as missing, the turning is the one that reality settles
  beyond doubt and that costs least to state.
- The turning cannot be had from our own flow: the law that follows the equation
  (half the vorticity of the water we resolve) would change nothing. What real turning
  leaves at the scale we resolve is one fact: a free cell's direction at a division is
  unrelated to its direction at the one before. That is a statement about the world,
  made in the world's own random numbers, not a rule about any kind of unit.
- The favoured places are a different matter and are not decided by reading. Real
  rolls re-form many times in a generation (from abstracts; not read at its source), so
  a real place is not inherited either. But a flow that changes in time is a larger
  thing to derive, its sources are not yet read by the lead, and whether fixed places
  stop selection from acting is a question a measurement can answer: put a hand-made
  better unit beside a place where the water parts, and far from one, and see whether
  it takes the world from each.

## Decided (the lead; Om can overrule)

1. **Law L11 gains part (c), the turning of a free piece by the water, before step 2.**
   When a piece with no bond divides, its axis is first drawn anew, one of 64 evenly
   spaced directions with equal chance, from the world's random numbers. A piece with a
   bond keeps its axis. A world has the part or has it not, so every world and
   fingerprint so far stands. Written in `docs/spec/laws.md`, worked in
   `docs/spec/worked/L11turn.py`, tested by E030, built by B023 (engine). This is not a
   new mechanism to answer a finding: it is the part law L11 named as missing, in the
   only form our scale leaves of it, and Om's word of 5 Dec is for it.
2. **A flow that changes in time is not derived now.** It is decided by measurement,
   after E030: experiment E031, a hand-made better unit set against the hand-made unit
   in world C with part (c), once beside a place where the water parts and once far
   from one. If the better unit cannot take the world from where it starts, a flow that
   changes in time is derived before step 2, and Thorpe 2004 and Weller and Price 1988
   are read first. If it can, the fixed flow stays and its cost (how much longer a
   takeover takes from a poor place) is stated in choice 4.
3. **E031 is also the test promised to Om**: before any run in which units change by
   themselves, a hand-made slightly better unit must be shown to take over. Its design
   (which hand-made difference, how much better, how many repeats, what counts as
   taking over) is written after E030 is read, from E026's and E028's figures.
4. **The world step 2 starts in is world C with part (c), still a candidate** until E030
   and E031 are read.
5. **The length of a generation stays closed** (Om, 4 Dec).
6. **The card.** The card program refuses a world with part (c) until a stage of its own
   (stage T), which is written after E030 passes in the engine. Stage R is accepted or
   not when the rerun of the card's checks on a quiet machine is read.
7. **Choice 8 gains a line**: the direction the first unit points is a choice of ours
   with a measured effect (E029); with part (c) it lasts until the unit's first division.
8. **The law of heredity's worked program is started beside this**, not after it: with
   part (c) neither daughter has the better place on average, which answers note 90's
   first question (which daughter carries a changed copy matters less) and leaves its
   other two as they were.

## Against the vision

Only the world and the unit are built: part (c) is a law of the world, the same for every
piece, reading no name. No fitness function: nothing here scores a unit. The world runs
forward by itself: the draw is the world's own, so the same world and the same inputs
give the same world. The scale of observation: the turning is far below what we resolve,
and only its consequence at our scale is carried, which is how the vision asks an engine
to be derived.

## What Om should know

- The rule he agreed with is now a written part of a law with its arithmetic checked by
  hand. It is not built and not tested yet.
- The lead described world C's long run to him as "the same pieces breed for ever". The
  count behind those words was a poor measure (finding 1). The thing itself stands in
  other figures: places in the top rows handed down one line.
- The favoured places remain after this rule. Whether they matter is measured next,
  with the hand-made better unit, before anything about the flow is changed.
- One of the card's checks failed once more on the laptop's built-in AMD graphics, the
  part no result is taken from. Nothing is pushed until the rerun is read.

## Next plan check

After E030 and E031 are read: the world step 2 starts in, and whether a flow that
changes in time is derived first.
