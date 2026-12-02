# Choice 1. The tests the engine must pass

**Status: written 2 Dec 2026; waits for Om.**

## What is asked of Om

To agree seven tests that the engine's code must pass. They turn "no types", "no rule of who
consumes whom" and "no score" from statements of intent into things a person outside the project
can check by reading the code. Every later choice is judged against them.

## Why this comes first

The outside review of the plan put it this way: a unit with one response number for each
propagating quantity is a list of sensor types written as numbers (Q30). Without a test of
structure, we could keep every promise in the vision in words and break it in the code.

## The alternatives

| | What it is | Who has done it |
|---|---|---|
| **A. Listed senses and actions** | Each unit, or each kind of unit, has named inputs (light here, touch here) and named outputs (move, grip, eat). Evolution tunes how they are used | Every simulation read (52, 67) |
| **B. One physics, and a unit that only knows itself** | No unit has an input from the world. Physics changes a unit's matter; the unit's network reads its own state and changes its own matter; everything else follows from physics | Argued (67). Not shown in any simulation |
| **C. Real matter** | Evolve in physical hardware, where properties nobody listed are present | Done twice in hardware (67). Not available to a simulation |

## What each is known to bias

- **A** produces only what the list allows. In the systems read, no new kind of sense or part arose
  by mutation; evolution adjusted how the listed ones were used (52). The best-argued account of
  why: the designer has to state how each stimulus changes each sensor, so the interactions are
  fixed in advance (K5).
- **B** is still closed. Our physics is a finite list of quantities and laws. What stays open is
  which combinations and arrangements of them come to serve a function (K6). It also carries a
  risk A does not: it may be too hard for evolution to use, so that nothing appears at all.
- **C** is where the two cases usually cited of a sense nobody specified come from: a circuit
  evolved to oscillate that came to pick up radio signals from nearby computers through the tracks
  of its own circuit board; and an electrochemical device of the 1950s said to have grown a
  sensitivity to sound, which is poorly documented and was never replicated. Its lesson for us is
  the three conditions the authors of the first give: the device is in a physical world; its parts have no
  fixed role; its parts are sensitive to many kinds of stimulus (67).

## The choice

**B, held to these seven tests.**

| # | Test | What would fail it |
|---|---|---|
| **1** | **The network in a unit reads only that unit's own state.** No input is a measurement of anything outside the unit | An input "light intensity at my position" or "distance to nearest unit" |
| **2** | **Every output of the network is a change to the unit's own matter or state, paid for from its budget.** It affects anything else only through the laws of the world | An output "move left", "attack", "eat" |
| **3** | **Every law applies to all matter according to its properties.** No law asks whether matter is alive, which organism it belongs to, or what it is for | A law that applies only to living units, or only to "food" |
| **4** | **No term exists only for contact between two living units.** A unit takes matter from another unit by the same law by which it takes matter from the non-living world | Any rule of consumption, however it is written |
| **5** | **Every property of matter appears in at least two laws.** None exists only to give the network a reading, or only to be compared with another unit's property | A "receptor sensitivity" whose only effect is a number handed to the network |
| **6** | **No law reads an identity.** Organism, lineage and kind exist only in the recorder, and nothing the recorder computes is read by any law | Units of "the same organism" treated differently by a law because of a shared label |
| **7** | **Nothing computes a score.** Whether a unit divides or dies follows only from its own matter, energy and state | Any ranking, selection step or reward |

**How they are applied.**

- By the structure of the program where that is possible. The code of the physical laws is not
  able to see identities or genomes. The code of the network is not able to see the world. Then tests 1, 3 and
  6 cannot be broken by accident.
- By the reviewer reading every change to the world's or the unit's code against the seven.
- Test 5 by a table kept with the code: each property, and the laws it appears in.

**What tests 1 and 5 mean in practice.** A unit does not sense light. Light that falls on a unit
is absorbed according to a property of its matter and warms it, or drives a reaction in it. The
network sees only that the unit is warmer or that a substance in it has changed. The same warming
could have come from a warm neighbour. Telling the two apart is something a lineage has to achieve,
by arrangement, by timing or by using several units. That achievement is what we would call a
sense, after the fact.

## The second half of Q30: what could a listed engine not produce?

An honest answer: nothing that we could prove. Given our physics, someone could afterwards write a
listed engine that reproduces any one thing we observe. What the tests buy is that we did not
enumerate the pathways beforehand. So the observation that counts toward Q1 is defined this way:

- Before any run for findings, choice 11 lists the functions we expect and the pathway we expect
  each to use.
- An observation counts if a lineage does something useful by a pathway not on the list, and
  blocking that pathway in a control removes it.

This is novelty relative to our own model (K6). It is the only kind a simulation can have.

## The evidence

| Claim | Grade | Read by |
|---|---|---|
| In simulations read, no new kind of sense or part arose by mutation | Not shown, across many systems | Readers (52, 67) |
| The designer's statement of how stimuli change sensors fixes the interactions in advance | Argued (Bird and Layzell 2002; Cariani 2009) | A reader, in the papers' own text (67). The lead has not opened them |
| An evolved circuit came to use radio signals through parts nobody listed as a sensor | Demonstrated, once, found by inspection afterwards; no task depended on it | A reader, in the paper's own text (67). The lead has not opened it |
| Parts with several physical properties allow a structure serving one function to be taken up for another | Argued (Taylor 2019) | A reader (67) |
| Alternative B is enough for evolution to produce senses | **Not shown by anyone** | |

## How we would learn it was wrong

- **At step 0 itself.** If a later choice cannot be written without breaking a test, either that
  choice or the test is wrong. Movement is the first hard case: a unit with no inner structure has
  to be able to push on its surroundings under test 2. Choice 4 must show how.
- **At step 1.** If the calibrations show that arrangement changes nothing a unit's own state can
  register, tests 1 and 5 leave evolution nothing to work with.
- **At step 3.** If a hand-made variant that moves along a gradient spreads (the positive control)
  but no lineage evolves to do so within the horizon, B is too hard for evolution in our format.
  That is a no, and goes to Om.

## What it leaves open

- Which quantities, which properties and which laws (choices 3 and 4).
- What the network is (choice 5).
- Whether seven tests are enough. A reviewer reads them at the end of step 0.

## Change log

- 2 Dec 2026: written.
