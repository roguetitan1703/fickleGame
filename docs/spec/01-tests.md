# Choice 1. The tests the engine must pass

**Status: part of the one proposal (draft 2, 2 Dec 2026). Om agreed an earlier wording on 2 Dec;
by his word of the same day all eleven choices are judged together, so this one is put to him
again with the rest. Test 4 is reworded.**

## What it decides

Seven tests that the engine's code must pass. They turn "no types", "no rule of who consumes whom"
and "no score" (vision 3.8, D1, D5) into things a person outside the project can check by reading
the code (Q30). Every other choice is judged against them.

## The alternatives

| | What it is | Who has done it |
|---|---|---|
| **A. Listed senses and actions on the world** | Each unit has named inputs from the world (light here, a neighbour there) and named actions on it (move, eat) | Every simulation read (52, 67) |
| **B. One physics, and a unit that reads and changes only itself** | Physics changes a unit's matter. The unit's network reads its own state and changes its own matter. Everything else follows from physics | Argued (67). Not shown in any simulation |
| **C. Real matter** | Evolution in physical hardware, where unlisted properties are present | Reported twice in hardware (67). Not available to a simulation |

**What each biases.**

- **A** yields only what is listed. In the systems read, no new kind of sense or part arose by
  mutation (52). The argued reason: the designer states how each stimulus changes each sensor, so
  the interactions are fixed in advance (K5).
- **B** is still closed: our physics is a finite list of quantities and laws. What is open is which
  combinations and arrangements come to serve a function (K6). Its own risk is that it may be too
  hard for evolution to use.
- **C** gives the conditions to copy: the device is in a physical world; its parts have no fixed
  role; its parts respond to many kinds of stimulus (67).

## The choice: B, held to seven tests

| # | Test | What would fail it |
|---|---|---|
| **1** | **The network in a unit reads only that unit's own state.** No input is a measurement of anything outside the unit, and none is expressed in the world's frame of reference | "Light intensity here"; "distance to the nearest unit"; "which way is up" |
| **2** | **Every output of the network is a change to the unit's own matter or state, paid for from its own energy.** It affects anything else only through the laws of the world | "Move left"; "attack"; "eat" |
| **3** | **Every law applies to all matter according to its properties.** No law asks whether matter is alive, which organism it belongs to, or what it is for | A law for living units only, or for "food" only |
| **4** | **No term exists only for contact between two living units.** A unit takes matter from another unit by the same law by which it takes matter from the non-living world | Any rule of consumption, however written |
| **5** | **Every property and every state variable of matter appears in at least two laws.** None exists only to hand the network a reading or only to be compared with another unit's value | A "receptor sensitivity" whose one effect is a number given to the network |
| **6** | **No law reads an identity.** Organism, lineage and kind exist only in the recorder, and nothing the recorder computes is read by any law | Units of one organism treated alike because of a shared label |
| **7** | **Nothing computes a score.** Whether a unit divides or dies follows only from its own matter, energy and state | Any ranking, selection step or reward |

**Test 4 is in the wording Om agreed on 2 Dec.** Draft 2 reworded it so that fusion would pass;
the second review called that out, and it is restored (`00-the-whole.md`, section 14).

**Two laws fail test 4, and are kept as stated exceptions:**

- **Fusion of two units** (choice 6) happens only between two living units, because only units hold
  genomes. Reproduction from two parents (D7) is not possible without it.
- **Engulfment** (choice 4) is an act of one unit upon another piece and is limited by a ratio of
  sizes. It acts on non-living matter too, but it is in effect a rule of who can take in whom.

**One further point, stated so that it is not hidden:**
- **Each piece of matter has a number of its own**, used to give it its own random values and to
  settle ties (choice 9). The number of a daughter is not derived from its parent's, and no law
  treats two pieces differently because of their numbers.

**What a physical law may read of a genome:** its mass and how many genomes a unit holds. Never its
content.

**Gene products are not matter.** They are the network's own variables (choice 5). Nothing but the
network reads them, and test 5 does not apply to them.

**How the tests are applied.**

- By the structure of the program where possible: the code of the physical laws cannot reach
  identities or the content of genomes; the code of the network cannot reach the world.
- By the reviewer, reading every change to the world's or the unit's code against the seven.
- Test 5 by a table kept with the code: each property and state variable, and the laws it is in.

**What tests 1 and 5 mean in practice.** A unit does not sense light. Light absorbed by a unit
warms it and, where its composition allows, raises its store of usable energy. The network reads
only that the unit is warmer or better supplied. The same warming could have come from a warm
neighbour. Telling the two apart is something a lineage has to achieve, by arrangement, by timing
or by several units together. That achievement is what we would afterwards call a sense.

## What could a listed engine not produce? (second half of Q30)

Nothing that can be proved. Given our physics, a listed engine could be written afterwards to
reproduce any one observation. What the tests secure is that we did not enumerate the pathways
beforehand. Choice 11 therefore fixes, before any living world runs, the functions and pathways we
expect; only a function or pathway outside that list, absent when the pathway is blocked, counts
toward Q1. This is novelty relative to our own model (K6), the only kind a simulation can have.

## The evidence

| Claim | Grade | Read by |
|---|---|---|
| In the simulations read, no new kind of sense or part arose by mutation | Not shown, across many systems | Readers (52, 67) |
| The designer's statement of how stimuli change sensors fixes the interactions in advance | Argued (Bird and Layzell 2002; Cariani 2009) | A reader, in the papers' own text (67). **Not opened by the lead** |
| An evolved circuit came to respond to radio signals through parts nobody listed as a sensor | Reported once, found by inspection afterwards; no task depended on it | A reader (67). **Not opened by the lead** |
| An electrochemical device of the 1950s grew a sensitivity to sound | Reported; poorly documented; never replicated | A reader (67), from secondary accounts |
| Alternative B is enough for evolution to produce senses | **Not shown by anyone** | |

## How we would learn it was wrong

- **Step 0:** another choice cannot be written without breaking a test. This happened once in
  draft 1: a unit was said to read the direction of its own axis, which is a direction in the
  world's frame (found by the outside review, note 74). It is removed in draft 2.
- **Step 1:** the tests on matter set by hand show that arrangement changes nothing that a unit's
  own state can register.
- **Step 3:** a hand-made variant that moves along a gradient spreads (the positive control), but
  no lineage evolves to do so within the horizon. Then B is too hard for evolution in our format.
  That is a no, and goes to Om.

## Change log

- 2 Dec 2026: written; agreed by Om in its first wording.
- 2 Dec 2026, draft 2: put back into the one proposal on Om's word. Test 1 excludes readings in the
  world's frame. Test 4 reworded so that it states what it protects; fusion named as outside it.
  Test 5 extended to state variables. What a law may read of a genome is stated.
