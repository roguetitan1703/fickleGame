# Fickle: the vision, written to expose its gaps

**Status: draft 1, 2 Dec 2026, for discussion between Om and the lead.** It changes no other document
and orders no work. It is written so that a reader can see what is claimed, on what basis, and what is
not yet answered. Research notes are cited by number (`docs/research/NN-*.md`).

## How to read this

Every level below is described under the same seven headings, so that a missing answer shows as an
empty or weak entry:

1. **State**: what exists at this level.
2. **Change**: what changes, by which process, on what timescale.
3. **Coupling**: what this level takes from other levels and what it gives back.
4. **Switch**: whether the process can be switched off for a run, and what "off" means.
5. **Observe**: what we expect to be able to see and measure.
6. **Basis**: what supports the belief that this can work, with its strength.
7. **Open**: questions that are not answered.

Strength of basis is marked: **[A]** established science or already running in our code; **[B]**
demonstrated in at least one published simulation or experiment; **[C]** argued or partly shown;
**[D]** shown by nobody that we could find.

---

## 1. Purpose

A planet that runs forward by itself, on which life is generated, not placed.

- The physical environment changes on its own timescales.
- Every organism's body, physiology and behaviour is produced by development from a heritable genome.
- There is no fitness function. Organisms that survive and reproduce leave descendants.
- Environment and organisms act on each other.
- We observe phylogeny, adaptation and ecological structure that were never specified, and we run
  controlled experiments on the world's history.

**Test of success.** No change to the code between the first generation and the last, and something
present at the end that no line of code refers to, confirmed against a control run in which it could
not have arisen.

**Not the purpose.** An organism that scores well on a task. A brain trained toward a target.

## 2. Principles

| Principle | Meaning | Status |
|---|---|---|
| Quantities, not types | Rules read physical quantities, never names. Applies to things, bodies, senses and behaviour alike. | Applied to things in our code; not yet to bodies or senses |
| Every capacity has a cost | Sensing, tissue, movement, plasticity and reproduction all draw on the organism's budget. | Measured in real organisms (61); partly in our code |
| Closed budgets | Energy and each tracked element are conserved; dead matter returns to the cycle. | Water and one nutrient conserved in `core`; energy not (64) |
| Separate, copyable genome | The description of the organism is distinct from the organism. | Argued necessary for unlimited heredity (66) |
| Exact repeatability | The same starting state and inputs give the same world. | Holds in our engine on CPU; reported to fail on GPU elsewhere (65) |
| No rule written toward an outcome | We do not add a rule because of a behaviour we want to see. | Violated for two weeks in the pen; restated here |

## 3. The levels

### 3.1 Physical planet

- **State.** Terrain, water, air, temperature, light; propagating signals (light, sound, chemical
  concentration, heat, possibly electric fields).
- **Change.** Daily and seasonal cycles; weather; climate variation over years to millennia; erosion,
  uplift, plate motion and sea level over thousands to millions of years.
- **Coupling.** Gives organisms their conditions, resources, barriers and everything they can sense.
  Takes back what organisms consume, deposit, shade, move and build.
- **Switch.** Geological change and long-term climate variation can be off (terrain fixed; the year
  repeats). Daily and seasonal cycles stay on.
- **Observe.** Climate zones, barriers forming and disappearing, the response of the planet to life.
- **Basis.** [A] terrain generation, latitude climate, seasons, water and groundwater exist in `core`.
  [A] the minimal set of processes for distinct climates is known (59). [D] no simulator found in which
  evolving organisms alter a landscape while it also changes geologically (59).
- **Open.** Which signals propagate, and by what law of attenuation? How are geological and biological
  timescales joined without known coupling errors (65)? Land in `core` never changes during a run.

### 3.2 Matter and energy

- **State.** Stocks of energy and of each tracked element in air, water, soil, living tissue and dead
  matter.
- **Change.** Primary production, consumption, respiration, excretion, death, decomposition.
- **Coupling.** Every organism draws from and returns to these stocks. Limits all growth.
- **Switch.** Cannot be off.
- **Observe.** Budgets that close; which element limits growth where; how life shifts the stocks.
- **Basis.** [A] trophic transfer, stoichiometry and metabolic scaling are measured (60). [A] water and
  one nutrient are conserved in `core`.
- **Open.** How many elements must be tracked for limitation to be real? `core` has no pool of dead
  matter and no decomposers. Heat is tracked as temperature, not as conserved energy.

### 3.3 Genome and inheritance

- **State.** Each organism's genome.
- **Change.** Mutation, recombination, duplication, at reproduction.
- **Coupling.** Read by development (3.4). Changed only at reproduction.
- **Switch.** Mutation off: offspring inherit unchanged. Recombination off: single-parent copying.
- **Observe.** Genealogy of every lineage; allele and trait change per generation.
- **Basis.** [A] population-genetic laws (58). [B] recombination measurably changes what evolution
  fixes (63). [C] duplication as the source of new parts (51, 55).
- **Open.** What is the genome made of in our world? What sets the mutation rate, and what stops it
  evolving to zero or past the error threshold (64)? Is recombination present from the start?

### 3.4 Development and body

- **State.** The body as a set of units that share one genome and have differentiated. A unit's
  function is given by quantities: what it responds to, what it does, and its timescale (fixed, fast,
  or slow and persistent).
- **Change.** Growth, differentiation, maturation, ageing, over a lifetime.
- **Coupling.** Reads the genome and signals from neighbouring units and from the environment.
  Produces the structures that sense, act and metabolise.
- **Switch.** Cannot be off. Environmental influence on development could be.
- **Observe.** Body plans; unit types; how a change in the genome changes the body.
- **Basis.** [A] this is how real bodies are built (55, 56). [B] a regulatory network that both builds
  and controls a simulated organism (54). [D] unit function built from quantities with no closed list:
  no example found in four separate reports (52, 54, 60, 61).
- **Open.** The three central unknowns: (a) can unit function be made of quantities with no list of
  types; (b) how few units per organism still allow differentiation and new structures; (c) what makes
  differentiated unit types arise and persist. Also: our choice of developmental mapping biases which
  variants can appear (64). What does development cost per organism (65)?

### 3.5 Physiology

- **State.** Energy reserve, water, temperature, damage, per organism.
- **Change.** Continuous, minutes to days. Death when limits are exceeded.
- **Coupling.** Draws on 3.2. Sets the internal state that modulates sensing and behaviour (3.6).
- **Switch.** Cannot be off.
- **Observe.** Budgets per organism; causes of death.
- **Basis.** [A] allometric body budgets from mass and a few parameters (12, 14). [A] a working version
  exists in the pen.
- **Open.** Ageing and disease are absent; without them, what turns generations over?

### 3.6 Nervous system and behaviour

- **State.** The units specialised for fast signalling, their connectivity, and slow modulatory state.
- **Change.** Activity in seconds; modulatory state in minutes to hours; plasticity over a lifetime.
- **Coupling.** Driven by sensory units and physiological state. Drives effector units. Built by 3.4.
- **Switch.** Plasticity off: the organism behaves only as built.
- **Observe.** What an organism does as built; what changes with experience; which is which.
- **Basis.** [A] parallel behavioural systems released by disinhibition; physiological state modulating
  sensory gain (47). [B] innate and learned pathways converging on shared outputs (53). [C] a nervous
  system matching a body it was not specified for, by trophic matching and activity (62).
- **Open.** How much plasticity must the first organisms have? Reports conflict: learning arose late in
  nature, yet bodies cannot evolve unless the nervous system can re-adapt to them within a life (48).
  What decides which behavioural state prevails when two compete is listed as unknown (47).

### 3.7 Reproduction and life history

- **State.** Maturity, reproductive investment, offspring.
- **Change.** Once or repeatedly per lifetime.
- **Coupling.** Costs the parent (3.5). Passes on the genome (3.3). May pass on provisioning.
- **Switch.** Not off. Mate choice and parental investment are outcomes, not switches.
- **Observe.** Age and size at maturity, number and size of offspring, lifespan.
- **Basis.** [A] life-history trade-offs (63). [D] reproductive mode arising unscripted in a simulated
  world with bodies (52, 63).
- **Open.** What counts as an individual and as reproduction when units can adhere, split or merge
  (64)? Is reproductive mode fixed by us or evolvable?

### 3.8 Populations and communities

- **State.** All organisms, where they are, and who affects whom.
- **Change.** Births, deaths, dispersal, and interactions, from minutes to generations.
- **Coupling.** Organisms are each other's environment. Producers are organisms.
- **Switch.** Not off.
- **Observe.** Abundances, ranges, trophic structure, coexistence, collapse and recovery.
- **Basis.** [A] what makes interactions profitable is set by bodies and environment (50). [B] evolving
  food-web models produce several trophic levels with turnover, with the feeding rule given (60).
  [D] an unscripted multi-level food web; cooperative hunting from individual advantage alone (50).
- **Open.** How do feeding, harm and defence arise from unit function without a written feeding rule?
  Parasites and decomposers: placed or arising? What prevents a single lineage excluding the rest?

### 3.9 Evolution (an outcome, not a process we run)

- **State.** The distribution of genomes and traits through time.
- **Change.** By selection and drift, over generations.
- **Switch.** Selection off: reproduction is random with respect to traits (a neutral control).
- **Observe.** Rate of trait change in standard deviations per generation; adaptation; speciation;
  extinction.
- **Basis.** [A] the governing quantities (58). [B] conditions under which novelty continued in
  simulations (49). [D] novelty continuing without a designer-made generator beyond about 100,000
  reproductions (49).
- **Open.** Effective population size must be in the thousands for selection to act on small
  advantages; nobody reports the cost of this for organisms that develop and behave (65).

### 3.10 Transmission between individuals

- **State.** Behaviour acquired from others.
- **Change.** Within and across lifetimes.
- **Switch.** Off: nothing passes between individuals except the genome.
- **Basis.** [A] in real animals (02, 05). [D] arising by selection and persisting in a simulation (49).
- **Open.** Deferred. The only present requirement is not to prevent it.

---

## 4. How the simulation is run

- **One world, one state.** Processes are switched on or off; an off process stops changing and its
  state remains in the world.
- **Save, repeat, branch.** Any state can be saved. A branch with one switch changed, compared with the
  unchanged branch, is a controlled experiment.
- **Switches as controls.** Mutation off is the world in which nothing evolves. Selection off is the
  neutral world. Plasticity off separates innate from learned.
- **Open.** Switching a process off asserts that it does not matter over that interval; this fails for
  processes that respond to each other within a few generations (64). Is a rate better than an on/off
  for slow processes? How often must a reduced-cost mode return to full detail?

## 5. Observation

- **What is recorded.** Genealogy; traits; events with causes; budgets.
- **How a claim is tested.** Replicate worlds (at least 20 advised, 65); the same measure on the
  mutation-off and selection-off worlds; rearing in isolation; reversal when the environment reverses.
- **What the person does.** Follows a small number of individuals and lineages; perturbs; compares
  branches (07).
- **Open.** No measure of novelty that needs no prior list of kinds has been validated (49). How is
  form compared in a space nobody defined in advance (64)?

## 6. Starting conditions

- Organisms are placed, not originated from chemistry.
- **Open.** How capable are they? No source gives a criterion (66). How many lineages? Is a protected
  start used and then removed?

## 7. What exists today

- `core`: a planet engine with climate, water, one nutrient, and plants that have eight heritable
  traits, compete and mutate. No geological change, no decomposers, simple animals.
- `pen`: a separate patch under 100 m across with a hand-written chooser; unconnected to `core`.
- Research notes 01-18 and 46-66.

## 8. Register of open questions, by how much rests on them

1. Unit function without a closed list (3.4).
2. The grain: units per organism (3.4).
3. What makes differentiated unit types arise and persist (3.4).
4. Cost per generation at the population size selection needs (3.9, 4).
5. How feeding, harm and defence arise without a written rule (3.8).
6. What delimits an individual and a reproduction event (3.7).
7. What sets the mutation rate (3.3).
8. How much the developmental mapping biases outcomes (3.4).
9. How capable the starting organisms are (6).
10. How much plasticity is needed from the start (3.6).
11. Joining geological and biological time (3.1, 4).
12. Which signals and which elements the world contains (3.1, 3.2).
13. What turns generations over: ageing, disease, predation (3.5).
14. How our measures behave on a world where nothing evolves (5).

## 9. Reliability of what this rests on

Most of notes 46-66 were written by readers who were blocked from many journals and textbooks, and
relied in part on encyclopaedia pages. The picture is consistent across notes, which is not the same as
verified. Before any entry marked [A] or [B] is used as a design input, its primary source is to be
read directly.
