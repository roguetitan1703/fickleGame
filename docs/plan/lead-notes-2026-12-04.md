# The lead's notes at hand-over, 4 Dec 2026

Written because the session ran out of room. This holds what was only in the lead's head: the
thinking not yet in a law, the working habits, and what Om has agreed. Facts recorded elsewhere
(laws, experiments, checks) are pointed to, not repeated.

## Where things stand (pointers)

- Laws: `docs/spec/laws.md`, L1 to L10. L1 to L6 final for one machine. L7 written, in build.
  L8, L9, L10 written and worked by hand today; tests E015, E016, E017; build plans B012, B013.
- Plan check 4: `docs/plan/checks/C004-after-ten-laws.md`. Read it first.
- Engine build queue: B010 (L7, running, branch `engine-1b-digest`), then B012 (heat), B013
  (make-up with division), B014 (recorder and viewer).
- Card: E014 stage A done and merged. Stage B part 1 (law L5 on the card, and timing the parts
  of exchange) was ordered from the same builder; branch `gpu-whole-step-b` when it reports.
- Everything is pushed to `pen-a2`. `main` is behind; only Om pushes it.

## Running when the session ended

Two builders, both Sonnet, each in its own worktree. Their reports come to the session that
started them, so a new session will not receive them: look at the branches instead.

- `origin/engine-1b-digest`: build B010. To accept: run the engine's tests; compare
  `fe case NAME --steps N` with `python docs/spec/worked/L7.py dump NAME N` for the 9 cases at
  1, 30 and 700 steps; run `fg all-checks` from `gpu/`; record the result in E013; merge.
  Note: `L5.py` gained a hook (`warm_cell`) after the builder branched. It changes no figure.
- `origin/gpu-whole-step-b`: accept by `fg all-checks` (it will include `chem-check`); record
  in E014.

If a branch is absent or stale, the builder did not finish: give the same order again (B010,
or the stage B order, which is in the transcript and summarised in E014's stage table).

**Later the same day:** `gpu-whole-step-b` reported (law L5 on the card equal to the engine,
11 of 11 on both devices; 56 steps a second) and was merged locally while the lead reran
`fg all-checks`; if `pen-a2` does not hold that merge, the check had not finished: merge and
check again. The exchange cost was found (10 of 14 ms is atomic adds into 16 separate arrays)
and the builder was ordered to lay the step's changes out by cell and then species; branch
`gpu-whole-step-b2` when it reports.

**Later still:** B010 (L7) is accepted and merged (E013 has the result). The same builder is
building B012 (heat) on `engine-1b-heat`; the card builder is on `gpu-whole-step-b2` (exchange
laid out by cell, skipping species that cannot move, warm-up before timing, figures at 8 and
16 species). 8 species run at about 104 steps a second on the card against 60 at 16 (E014).

**Later again:** B012 (heat) is accepted and merged; laws L1 to L8 are built and tested. The
engine builder is on B013 (`engine-1b-makeup`), without timings. The card builder is on
`gpu-whole-step-b3` (L7 on the card; a bench world with size and pieces set apart). Owed by
the lead: clean timings of `--digest` and `--heat` in the engine, taken when no builder is
benching. Speed finding of the day: the 100,000-piece bench held 25 times the pieces light can
feed; exchange costs about 0.06 ms per thousand pieces on the card (E014).

**State at the latest update (this paragraph replaces the "later" ones above where they differ):**
laws L1 to L9 are built and tested, final for one machine. L10 (division) is built; E017 is 13
of 14 and the failing clause ("no move was cut short") is for plan check 5 to settle: start the
daughters less overlapped, or accept a cut move. The recorder and first viewer are merged
(result at the end of B014). On the card: L1, L4, L5, L7, pieces still; full world with 4,000
pieces at 163 steps a second (E014). Running: card builder on `gpu-whole-step-c1` (heat and
direct light on the card); engine builder on `engine-1c-timing` (clean timings on the full-size
world, law by law). Accept each by the engine's tests and `fg all-checks`, record, merge.
Owed by the lead next: plan check 5; the law of circulation; the constants, including how short
a generation the laws allow (a doubling is about 3,100 steps with the trial constants, and that
is the largest lever on run time left). The lead has not yet looked at a picture from
`fe picture`. Om asked whether the session was still on Fable after its weekly limit showed
100%: the lead could not tell, and said design work done after that point should be re-read.

**Newest of all (read this one first; it replaces what is below where they differ):** check 5
is filed (`docs/plan/checks/C005-after-eleven-laws.md`): read it before anything else. Law L11
(the circulation) is written (`laws.md`, `worked/L11.py`, note 85 with the lead's reading):
a fixed flow given by one whole number at each cell corner, not the shifted rings these notes
said would be worked first. E018 (the right expectation for division's first moves) and E019
(the circulation) are written. Running: an engine builder on build plan B015 (branch
`engine-1d-circulation`): accept by the engine's tests, `fe case NAME --law 11` against
`L11.py dump` for the six cases at 1, 30 and 700 steps, three `fe alone` runs against
`L11.py alone`, and `fg all-checks`; record in E018 and E019; mark L10 and L11 final for one
machine if they pass. Card stage C (moving pieces) is merged; its result section in E014 and
stage D (make-up and division on the card, pass lines at the end of E014) are the card's next
work, then bonds, then the circulation. The lead's own next work: the constants, set once,
from runs of the lifeless world read through the recorder (list in C005), with a picture
looked at. Not yet thought through, for the constants: whether the flow should be faster for
large pieces only (it is held to 512 units a step by the smallest piece's limit); whether a
second, slow flow should reach the floor to bring up what sank; whether the flow should
change in time so that nothing is held for ever. Dates: this day's documents say 4 Dec; the
PC's clock said 3 Dec.

**Before that:** the card now runs L1, L4, L5, L6 direct, L7 and L8 with
pieces still, equal to the engine in 58 of 58 cases: 120 steps a second for the full world
with 4,000 pieces (E014 has every table, and the engine timed law by law on a quiet
machine). Running: card builder on `gpu-whole-step-c2` (moving pieces, the last stage; and a
search for buffers read before written, the candidate cause of the old AMD faults); engine
builder on `engine-1c-light-skip` (skip the dead scattered-light work, 12% of the engine's
step; and the recorder's cost). **The C: drive of this PC is full (203 MB free): anything
that writes large files must write to D:.** Two builders spoil each other's timings: only one
may time at once, and the lead's own checks spoil them too.

## Thinking not yet written anywhere

### The law of circulation (the next law; not started)

- Why it matters (check 4): the typical piece sinks one radius in about 4,100 steps
  (`w × M / (1024 × r)` = 25 to 32 units a step) while doubling takes about 3,100. Lit depth is
  about 280 cells of 1,000. So a lineage leaves the light in a few hundred doublings. Real cells
  sink thousands of body lengths in a doubling and are kept up by mixing. The circulation is what
  keeps life in the light and returns what sank.
- It also has to do what law L8 leaves out: carry heat (a column cooled from above overturns;
  our still column is warmest at the floor, which is backwards from a real lake).
- Read part B of note 84 first (lines 144 to 226). Its headline figures: turbulent mixing is
  10^2 to 10^5 times molecular; Langmuir cells have downward speeds of a few cm a second;
  the smallest eddies are 0.5 to 5 mm, so a cell sees smooth shear, not turbulence.
- Constraints the form must meet: whole numbers; exactly conserving for every dissolved
  species, for heat and for pieces; a function of the state at the start of the step; cheap on
  a card (it touches every cell and species); does not flow through pieces (choice 2).
- **Later the same day:** part B of note 84 is read and the lead's reading is added to it; it
  argues for form (a) below and says what is still open. Start from that reading.
- Forms I was weighing, none chosen: (a) a fixed pattern of slow overturning cells that carries
  water, heat and pieces round (a permutation of cells conserves exactly); (b) extra spreading
  in the vertical only, stronger near the surface, plus a random vertical walk for pieces;
  (c) overturning driven by the heat of law L8 (unstable when a block is colder than the one
  below). (c) is the most real and the most costly to get right. Start from what must be seen
  and work each by hand before choosing.
- The specification (choice 3) says no flow is made by organisms. Keep that.

### Things law L9 leaves open, to settle with the constants before step 2

- Swelling is free (the law of change of volume must charge it). A shut surface beats an open
  one. A unit that is mostly C has a full store, is never digested and sinks slowly. All three
  are in C004.
- The store is 4 times all built matter (law L5). I considered making it depend on C only
  ("C is stores") and did not, because L5 and L7 are worked on the present form.
- Capacity is a straight line in B. Evidence also shows a large fixed share of machinery that
  gives nothing (about 55% of a proteome). Not included.
- Crowding inside a tightly packed piece (rates fall when water is lost) would be a real source
  of curvature. Not included.
- A piece smaller than the least radius is drawn at the least radius.
- Light captured jumps as a radius passes a cell centre (law L6 covers whole cells). A unit
  can feel that as a step in income. Not a fault, but it will show in records.

### Things law L8 leaves open

- `ks`, `t0` and the size of a doubling are not set. In the test worlds the temperature settles
  where `(h >> 10) × ks` for a top block equals the light entering above it.
- One multiplier for all chemistry. No upper limit of temperature for living matter.
- In the engine the multiplier is worked for every cell in oxidation by itself; if that costs,
  work it once for a block.

### The card

- Exchange is 12.5 to 14.7 ms of a 17 ms step on the GTX 1650, against 4 ms for spreading. My
  guess, untested: the atomic adds into cells, or a pass over all cells to count places. Do not
  change the law to suit the card; restructure only if results stay identical.
- The prediction of 40 to 100 steps a second for the whole step will land in its lower half or
  below. Treat every cost prediction of mine as a lower bound: four have now been too hopeful.
- A card result counts only if computed twice with one fingerprint (two unexplained wrong
  results on the AMD part under load; cause unknown).

## How the work is done (habits that hold the quality)

- A law is written only after its research note is read in full by the lead, who adds "Added
  by the lead" to the note. Then a separate whole-number program in `docs/spec/worked/`, then the
  law in `laws.md` with every figure from that program, then the experiment file with pass lines
  and predictions, committed before any build.
- Each worked program imports the one before, unchanged, and asserts the accounts every step.
- Never reword an agreed test. A failed prediction is recorded, not explained away.
- A builder gets: every decision made, what it must not change, the exact run, and a report in
  numbers only. The lead reruns the checks after every merge.
- The lead's Python is slow: a 24 by 24 world runs about 1,000 steps in two minutes. Run long
  cases in the background and keep reports short.
- In this shell a heredoc that holds certain text fails to parse with "unexpected EOF"; write
  files with the Write tool.
- At most two heavy jobs on this PC. Push only to `pen-a2`. No co-author lines.

## What Om has agreed, in his words

- Night of 4 to 5 Dec: "the cash will come later, and I've already said this. And yeah, start
  with one self-reproducing unit. And I agree with generation length ... Make the changes and
  just inform me." So Q7 is closed (one self-reproducing unit), the cache is not asked about
  again, and the generation is 3 times the trial rates (a doubling of about 1,100 steps);
  E020 checks that scale. Do not put any of the three to him again.
- The same night: "You can push on main for the whole night." It ends when he is back.
- The same night: "why is C drive full? Empty some of it."

- 4 Dec: "Yes to both" (four laws before step 2, the other six during step 2's instrument
  checks; scattered light off by default).
- 3 Dec: the dead go back to what they are made of ("so there is no dead and no food").
- "Keep it running on my laptop" (this PC, the Victus; nothing on the other machine).
- He asked, did not order, why laws are not written in parallel. Answer given: research notes
  are ordered together; laws are written one at a time because each builds on the last.
- Decisions of mine he has not yet seen and can overrule: everything under "Decisions I made as
  lead" in C004 and in the three new laws' "Our hand" sections.
