# 5. The shape of the engine

What [3-rules.md](3-rules.md) and [4-observations.md](4-observations.md) together imply for the
engine. This is not a design and not a plan. It records the constraints and the ideas under
consideration, each marked as tested or untested.

## 5.1 The hierarchy

| Level | What exists there | Time | Is anything built at this level? |
|---|---|---|---|
| **World** | Matter, energy, propagating quantities, terrain, climate | seconds to millions of years | **Yes.** All of the physics |
| **Unit** | A piece of matter with a state, a genome and a network; contact with neighbours | milliseconds to hours | **Yes.** Everything a living thing can do |
| **Organism** | Attached units from one origin; a life cycle | minutes to a lifetime | **Only bookkeeping**, and the coarser body used in the large world |
| **Population, lineage, kind** | Many organisms; descent; variation, selection, divergence | generations | **No.** Recorded and named by us |
| **Community, ecosystem** | Kinds acting on each other and on the world | generations to millennia | **No** |
| **Group, tradition, society** | Organisms acting together and passing things on | lifetimes onward | **No** |

The hierarchy of what we want to see has six levels. The hierarchy of what is simulated has two.

## 5.2 Two simulators and one recorder

- A simulator of the world. A simulator of units. A **recorder** that builds organisms, lineages, kinds
  and communities out of what happened.
- **The recorder carries most of what we want to see.** Eighteen of the twenty-nine chapters in 4
  depend on nothing being built and everything being seen. Each chapter's "how we would know" is
  something the recorder must be able to produce: what changed at each birth; change in a trait per
  generation; who died and of what; who took matter from whom; groupings nobody defined in advance; the
  genealogy of everything. (Q23)
- **Controls are part of the engine.** Almost every "how we would know" is a second run from the same
  saved state with one process off or one thing removed.

## 5.3 How it is run

- **One world, one state.** Each process can be on or off (D9). A process that is off stops changing;
  its state remains in the world.
- **Save, repeat, branch.** A branch with one process changed, compared with the unchanged branch, is
  a controlled experiment.
- **Standard controls.** Mutation off: nothing can evolve. Reproduction randomised: only drift acts.
  Plasticity off: only what is built in remains.
- **Replicates.** One history is one sample. At least twenty are advised (65). (Q25)
- **Caution.** Switching a process off asserts that it does not matter over that interval. Evolution
  and ecology can affect each other within a few generations (68).

## 5.4 Several clocks

Fast signalling, physiology, development, populations, climate and terrain run at rates many orders of
magnitude apart ([2-world.md](2-world.md)). The slow ones must be switchable.

## 5.5 The main tension, and the two scales

**Interaction cannot be computed at the level of units, of organisms and of the planet all at once.**
(Om, 2 Dec.) The work is therefore staged by scale (D11).

- **The small world**, at the scale of units: chapters 1 to 11.
- **The large world**, at the scale of organisms: chapters 12 to 29.
- **One physics at two resolutions.** If the two worlds followed different rules, what was shaped in
  one would mean nothing in the other. Measured elsewhere: a gait that covered 1,294 mm in simulation
  covered 411 mm in reality (69).
- **The unit scale never switches off.** Every birth in the large world is a new genome developed into
  a body at the unit scale.
- **The crossing** between the two is the hardest piece of engineering. (Q16)
- **Nothing new is built after chapter 11**, except slow change of the planet. Once a unit can live,
  attach, signal, change with use and reproduce in a physical world, the engine is complete in kind.

## 5.6 Ideas for joining the scales

All untested in the form stated. Note 69 examined them against the literature.

**The information part and the physical part are separate problems.**

| | Information: signalling, regulation | Physical: contact, force, flow of matter, propagation |
|---|---|---|
| What it is | One network with parameters shared by every unit of an organism | Physics acting on where the units are |
| How it can be made cheap | **Exactly**: identical units computed once; unchanging units skipped; all units computed together | Only by approximation |
| Risk | None from the optimisation itself | Error that selection can exploit |

**For the physical part, three ideas.**

1. **Cache the outcome of an interaction, and replay it in full with a small probability** (Om). The
   nearest established practice consulted the full computation about 5% of the time for a speed-up of
   1.8 to 2; never consulting it was four times worse (69). So the replay is required, not optional.
2. **Coarsen matter, not function** (lead). Because a unit is quantities and not a type, a group of
   units can be replaced by a larger one whose physical responses are measured from the group.
   Supported only where the response varies slowly across the body (69).
3. **Key the cache on measured responses, not on kinds of organism**, so that small heritable
   differences survive and a body unlike any seen is always played out in full (lead; untested).

**What the literature adds (69).**

- **Coarsening has a floor.** Function that depends on arrangement at the body's own scale does not
  survive reduction to one object. A body can be reduced to a few regions, not to one.
- **Error concentrates where selection pushes.** A controller trained in a learned model scored 2,086
  there and 193 in reality.
- **A cache must hold a distribution.** A store of 1,000 samples misses a one-in-a-thousand event more
  than a third of the time.
- **Switching resolution has its own error.** One well-studied scheme leaves about 5% error in density
  at the boundary.
- **No general rate of replay is known that prevents exploitation.** (Q17)

**Exploitation as an observation** (D10). Every replay records what the coarse description predicted
and what happened. A lineage whose advantage disappears when replayed in full is living on an error.

**Not solved by any of this.** Many regions over deep time; producers across a whole planet (Q18); the
cost of behaviour; the number of generations (Q3).

## 5.7 A possible consequence for hardware

One small rule applied to very many units that interact only with neighbours suits a graphics
processor. The largest published world of neural agents held about 60,000 on one data-centre graphics
processor, and its authors report that the same starting state did not reproduce the same run (65).
Whether the small world can hold a real population at full unit detail is unmeasured. (Q3)

## Change log

- 2 Dec 2026: written from `docs/LADDER.md` draft 2 (hierarchy, engine), `docs/VISION.md` draft 2
  section 8, and the discussion of caching, coarsening and the shared network.
