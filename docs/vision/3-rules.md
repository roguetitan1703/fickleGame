# 3. What is built

**Only two things are simulated: the world ([2-world.md](2-world.md)) and the unit.** This file states
what a unit is and how units act on the world and on each other. Everything we hope to see as a result
is in [4-observations.md](4-observations.md) and never here.

None of this is a design. It is the least that has to exist. The undecided parts carry a question
identifier from [7-open-questions.md](7-open-questions.md).

## 3.1 The unit

The smallest living component.

- **Matter.** A unit is a piece of matter with several physical properties: mass, size, stiffness,
  what it lets through, what it is made of.
- **No type.** There is no sensor unit, muscle unit or nerve unit. A unit's properties, set by its
  state, determine how it responds to each quantity that reaches it, what force, substance or signal
  it produces, and how quickly its state changes: fixed, fast, or slow and persistent. (Q1)
- **State.** A set of internal quantities that act on one another at different speeds.
- **Genome.** Every unit carries its organism's genome.
- **Network.** Every unit of an organism runs the same heritable network, which reads the unit's state
  and what reaches it, and sets its state and what it emits. (Q11)
- **Budget.** A unit takes in energy and matter, spends them, and dies when it cannot. A dead unit
  remains as matter.
- **Division.** A unit can grow and divide.

Grade: bodies in nature are built from units that share a genome and differ by state, Established
(55, 56). A unit with no list of types, Not shown (67).

## 3.2 Heredity

- A genome distinct from the body, copied at reproduction with mutation.
- Recombination between two genomes and duplication of segments are possible. Whether a given lineage
  reproduces from one parent or from two is not decided by us (D7; Q12).
- What else passes to an offspring besides the genome: its starting state, and what the parent
  provides. (Q7)
- Grade: that a separate, copyable genome is required for heredity without limit is Argued, not
  established (68).

## 3.3 Development

- An organism begins as one unit, or a few, and becomes a body by division, change of state and death
  of units.
- A unit's state responds to its neighbours, to its position and to the surroundings.
- Nothing about the resulting body is specified. (Q5, Q21)

## 3.4 Signalling and plasticity

- Units pass state to neighbours. Some signals travel fast along chains of units; others spread
  slowly through the body.
- Plasticity is a property of a unit: its response can change with use and outcome. What is acquired is
  held as the unit's **state**; the network stays the same in every unit of the organism. How plastic a
  unit is, is set by the genome. (Q14)

## 3.5 One kind of interaction

**An organism acts on another organism exactly as it acts on any matter.** There is no category of
food, of prey or of enemy.

| Channel | Between organism and world | Between organisms |
|---|---|---|
| Mechanical contact | Moving, digging, being blocked | Pushing, gripping, damaging |
| Transfer of matter | Taking in, depositing, building | Consuming living or dead tissue; provisioning offspring |
| Transfer of energy | Absorbing light, losing heat | Sharing warmth |
| Emitted and received quantities | Sensing the surroundings | Signals, cues, concealment |
| Inheritance | none | Genome and starting state passed to offspring |

- **Feeding** is taking in matter that the organism's own tissue can break down. **Harm** is damage
  to units. **Defence** is any property that makes either harder.
- Grade: Not shown. Every simulation read fixed a class of food, a kill rule or a size-ratio formula
  (68). (Q2)

## 3.6 The organism

- An organism is a set of attached units descended from one. It is a **life cycle**, not a body: it
  begins, develops, reproduces and dies.
- At the level of the organism nothing is simulated. It is bookkeeping: which units belong together.
  What delimits one organism, and what counts as its reproduction, is undecided. (Q6)
- In the large world an organism is carried as a body of a few regions
  ([5-engine-shape.md](5-engine-shape.md)).

## 3.7 Organisms and the simulation itself

- Organisms can affect and be affected only through the physics of the world.
- Selection will find and use errors in a simulator (65, 69). Behaviour that depends on a numerical
  error and not on the intended physics is an artefact. Closed budgets are the first test, and such
  exploitation is to be recorded as its own kind of event (D10; Q24).
- We act on the world only through recorded interventions: changing a parameter, switching a process,
  placing or removing organisms.

## 3.8 What is never built

Stated so that it can be checked against any future design.

- No fitness function and no score.
- No kind of organism, no species, no body part, no organ, no sense, no behaviour.
- No rule for who can consume whom.
- No rule at the level of populations, communities, groups or traditions.

## Change log

- 2 Dec 2026: written from `docs/VISION.md` draft 2 sections 5 and 6.3-6.6, and from the discussion of
  the network in every unit.
