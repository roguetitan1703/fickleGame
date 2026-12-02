# The plan of building, and how we work

**Draft 1, 2 Dec 2026, for Om's marks. Nothing in it is started until he agrees.**

**Where we are:** before step 0.

This plan says in what order things are built, what question each step answers, what would count as
a yes or a no, and how the work is run. It does not restate the vision. It refers to
[`docs/vision/`](../vision/README.md) by section, by chapter and by question identifier (Q1 ...).

It is detailed for steps 0 to 3, outlined for steps 4 to 6, and silent after that on purpose: the
later steps are planned at the decision point before them, with numbers measured by then.

---

## 1. What decides the order

1. **Known ground first, to build the instruments.** The first living world is one whose results
   population genetics predicts. The instruments are trusted only after they return those results.
2. **The two hardest unknowns as early as they can be reached.** Whether a unit's function can come
   from physical properties with no list of types (Q1), and whether consumption can follow from
   properties of tissue (Q2), are both met at step 3, not left to the end.
3. **The physics is tested before evolution is asked to use it.** If a hollow lined with
   light-responsive units does not receive light differently from a flat patch in our physics, no
   amount of selection will find an eye. That is checked directly, with arrangements set by hand and
   then discarded.
4. **The engine grows only by physics and by capabilities of the unit**, each one already named in
   [3-rules.md](../vision/3-rules.md). It never grows by a rule that produces an outcome.
5. **Small experiments.** A question that cannot be answered in under two hours of machine time is
   cut into smaller questions before anything is run.

## 2. The steps

| Step | What is built | Chapters | The question | Hardest unknown met |
|---|---|---|---|---|
| **0** | Nothing. The specification of the small world, on paper | | Which choices that are ours do we make, and why? | Q7, Q10, Q11 |
| **1** | The run tools, and a world with nothing alive | 1 | Do the budgets close, and is a run exactly repeatable? | Q3 (first cost figure) |
| **2** | The unit as self-reproducing matter with a genome | 2-3 | Does selection act in our world, and do our instruments measure it correctly? | Q23, Q25 |
| **3** | The unit's state and network; response to quantities; force; transfer of matter on contact | 4-5 | Do units come to sense, move and live on each other from properties alone? | **Q1, Q2** |
| **4** | Attachment; passage of matter and signals between units; development from one unit | 6-7 | Do bodies of several units arise and differentiate? | Q4, Q5, Q6, Q22 |
| **5** | Mechanics and the geometry of light at the fidelity the calibration shows is needed | 8 | Does arrangement produce function? | **Q15; the vision turns on it** |
| **6** | Fast signalling; plasticity held as state; both modes of reproduction | 9-11 | Do fast signalling, acquired behaviour and a staged life arise? | Q12, Q14 |
| 7 | The crossing to the large world | | Planned at that point | Q16, Q17 |
| 8+ | The large world | 12-29 | Planned at that point | |

Steps 2 to 6 are stages A to E of [6-progress.md](../vision/6-progress.md). Nothing new is built
after step 6 except the crossing and the slow change of the planet.

### Step 0: the specification of the small world

No engine code. One document, `docs/spec/`, written by the lead.

**It makes these choices**, because steps 1 to 3 cannot start without them:

| Choice | Question |
|---|---|
| Which quantities propagate and which substances exist; a fixed list or a generative chemistry | Q10 |
| What a unit is made of: its physical properties, and how its state sets them | Q1 |
| The format of the genome and of the network in each unit | Q11 |
| What sets the mutation rate | Q8 |
| What is placed at the start | Q7 |
| How harsh the world is, and by what criterion that is set | Q13 |
| Two dimensions or three; how matter and space are represented | Q15 |
| How exact repeatability is guaranteed | Q3 |

**It leaves these open, with the reason,** and must not make any of them impossible: the two modes
of reproduction (Q12, needed at step 6; the genome format must already allow recombination), the
amount of plasticity (Q14), what delimits an organism (Q6), and how few units a body can have (Q4).

**Each choice is written the same way:** the alternatives considered; what each is known to bias
(concept K2); the one taken; the evidence; how we would learn it was wrong.

**Reading owed before it can be written:**

- How modes of reproduction arise and persist (note 70, being written).
- Artificial chemistries: what has been built, what arose, what it cost (for Q10).
- How existing unit-based simulations reach their speed, and their measured throughput (for Q3).
- The lead reads the primary source of every claim graded Established or Demonstrated that a choice
  rests on ([9-sources.md](../vision/9-sources.md), rule 9.2).

**Ends with:** one independent review, then Om's yes or no to each choice.

**Working assumption until Om says otherwise (Q7):** one kind of self-reproducing unit that captures
light is the only living thing placed, and dead matter returns to circulation by slow physical
breakdown, so that no decomposer has to be placed.

### Step 1: the run tools, and a world with nothing alive

**Built:**

- The world of the specification, with no units in it.
- Save, load and branch from any saved state.
- Each process individually on or off (D9).
- A runner for replicate worlds.
- The recorder: a stream of events and series over time, written by the engine, never interpreted
  by it.
- A viewer that turns any saved state into a picture.
- A meter of cost: steps per second, by number of cells and units.

**Checks, each with a pass line written before the run:**

| Check | Pass |
|---|---|
| Energy and each element | Over a long run, what entered minus what left equals what is held, exactly |
| Repeatability | The same start gives the identical state on this PC and on the laptop |
| Branch | A branch with nothing changed equals the unbranched run |
| Process off | The state that process owns does not change |

### Step 2: one self-reproducing unit, and units that differ

**Built:** the unit as matter with a budget, a genome, division and mutation. Recording of every
birth, every death and all descent.

**First the instruments are calibrated, in worlds made for that purpose** whose answer theory gives:

| Calibration | Expected from theory (58) |
|---|---|
| Mutation off, one lineage | No heritable change at all |
| A heritable marker with no effect | Frequency drifts; the rate of loss of variation gives the effective population size of our world |
| A variant with a known small advantage `s` | Becomes fixed in about `2s` of trials, scaled by effective over actual population size |
| Reproduction randomised | No directional change in any property |

**Then the question** (chapter 3): with mutation on, do lineages come to differ by condition, and
does the population shift back when the condition reverses? Twenty replicate worlds, against the
two controls above.

**It also gives the numbers every later step is sized by:** cost per unit per step, the ratio of
effective to actual population, and generations per hour.

**From this step on, exploitation of numerical error is looked for** (D10): a sample of lineages
from every run is replayed at half the time step. A lineage whose advantage disappears is recorded
as living on an error.

### Step 3: units that sense, move and act on each other

**Built:** the unit's state and network; a unit's response to every quantity that reaches it, set by
its properties; production of force; transfer of matter between units in contact, decided by the
properties of both.

**Calibration of the physics first.** With units set by hand: does a unit with a given property
respond to a gradient; can one unit take matter from another only when their properties stand in a
certain relation, with no rule naming either? These units are test objects. They never enter a
world that is run for findings.

**Then two questions,** each in twenty replicate worlds with controls:

- Do lineages evolve movement along a gradient? Control: the same world with the gradient removed.
- Do lineages arise that live on other units: on what they release, on the dead, on the living?
  Control: the fate of each lineage with the other removed.

**A no at this step is a finding about the vision** (conditions C7 and C8). It goes to Om as that.

### Steps 4 to 6, in outline

- **Before step 4:** the measured cost must show that thousands of developing organisms can be run
  for hundreds of generations. If it does not, Om decides between smaller bodies, a coarser step in
  time, and the graphics processor. This PC has 6 processor cores and a graphics card with 4 GB;
  exact repeatability is reported to fail on graphics processors (65).
- **Step 4** measures properly what was only judged by eye elsewhere: the share of mutations that
  leave a body able to live (Q5).
- **Step 5** begins with calibration: the same units in a hollow, flat, and scrambled. Only if
  arrangement changes what the arrangement receives or does is the evolutionary question run.
- **Before step 6:** Om decides in advance what we do if an organism could have moral standing (Q27).

## 3. What may change after a result, and what may not

The earlier approach failed by adding a rule each time a run disappointed. These rules replace that.

| The result shows | What happens |
|---|---|
| The code does not do what the specification says | The code is corrected and the experiment rerun. Not counted |
| A choice in the specification was wrong | A **revision** of the specification: written down with its reason, counted, and every earlier experiment rerun |
| The question's answer is no after two revisions | It is reported to Om as a no, with what it means for the vision. No third revision without his word |

**Never:**

- A rule that names an outcome, an organism, a part or a behaviour.
- A change by hand to the genome or state of anything alive in a world run for findings.
- A pass line changed after the result is seen.
- A parameter set by whether the hoped-for thing appeared. Parameters are set by criteria written in
  advance that do not mention it.

**The number of revisions per step is reported.** It is our measure of how much our own hand was
needed (tension T1).

## 4. How we work

### Who does what

| Who | Does |
|---|---|
| **Om** | Decides at each decision point. Alone changes the purpose. Reads reports, not logs |
| **Lead** | Writes the specification, each experiment's question, prediction, control and pass line, and each build plan. Reads the numbers and the pictures. Designs what is seen |
| **Builders** (Sonnet) | Build from a written plan and run experiments. Return numbers, not readings. Make no design choice |
| **Readers** (Sonnet) | Write research notes, every statement marked as read, seen in a snippet, or recalled |
| **Reviewer** (a separate Fable, given the documents and not the lead's thinking) | One review at each decision point, and not more often |

### An experiment

**Written before it runs:** identifier; the question and the vision sections it serves; the
prediction, with a number; the control; the number of replicates; the measure; the pass line; what
a no would mean; the expected machine time.

**Written after:** the result beside the prediction; the control beside the treatment; one row per
replicate; a picture; the verdict; anything that departed from what was written before.

**The report is produced by the run tools.** If the lead has to investigate to understand a result,
the recorder is extended before any other work.

### Where things live

| What | Where |
|---|---|
| What Fickle is | `docs/vision/` |
| This plan | `docs/plan/` |
| The choices that are ours | `docs/spec/` |
| Each experiment, and the table of all of them with their verdicts | `docs/experiments/` |
| A build plan handed to a builder | A Work OS note |
| Status: the current step and its question | Work OS State |

The table of experiments is the measure of progress: which questions are answered, yes or no,
against which controls. `docs/LOG.md` is closed with the earlier approach.

### The code

- A new program in its own folder. It uses nothing from the existing `core` or `pen` (D3).
- Written in Rust, on the processor first. The toolchain is installed, exact repeatability is
  easiest there, and the same code can later run in a browser.
- Exactly repeatable. Conservation is a test that stops the run.
- **The engine names no outcome.** A check run on every change fails if the code of the world or of
  the unit contains a word from a written list (food, prey, eat, eye, limb, mouth, species and the
  like), and a reviewer reads each new rule to confirm it reads only quantities.
- Every constant sits in one file with a mark saying what it is (physics, capability of the unit,
  or starting condition) and why it has its value.
- **What a unit looks like is computed from its properties.** Nothing is drawn by kind, so a new
  kind of thing looks new without our having named it.

### Pace

- Limits the lead sets for itself, not measurements: step 0 in two working days after the reading
  lands; step 1 in three; step 2 in three. If a limit is passed, the report says why. Later steps
  get limits when step 2 has measured the cost.
- No new step starts while a verdict is unread by Om.
- Heavy jobs stay within this PC's limit; builders also use the laptop.

## 5. Decision points for Om

| When | What is decided |
|---|---|
| End of step 0 | Each choice in the specification, including what is placed at the start |
| End of step 2 | The sizes of worlds and populations, from measured cost |
| End of step 3 | Whether function without types and consumption from properties hold in our world |
| Before step 4 | Hardware, if the cost requires it |
| End of step 5 | Whether arrangement produces function. The central one |
| Before step 6 | Moral standing |
| At the crossing | The plan for the large world |

## 6. What you can watch, and when

| After step | On screen |
|---|---|
| 1 | A lit world with day and season, and substances spreading |
| 2 | Populations of units growing to what the world supplies; lineages shown by descent, shifting when conditions reverse |
| 3 | Units moving toward what they need; units living on other units |
| 4 | Clumps; bodies whose inner and outer units differ |
| 5 | Bodies with form |

Variation, selection and lineages replacing one another are visible from step 2, at the scale of
units. Kinds of many-celled organism shaping each other across a landscape (chapters 12 to 29) come
only after the crossing. That is the cost of beginning at the scale of units (D11).

## 7. What this plan does not cover, and what could go wrong

**Not covered:** the crossing and the large world; the planet's slow processes (D8), which come
with the large world; what a visitor sees and does (Q26); any limit of time beyond step 2.

| Risk | What we do about it |
|---|---|
| Step 3 or step 5 says no | It is reported as a finding and the vision changes. It is not patched |
| The cost is too high for thousands of organisms | Measured at step 2, decided before step 4 |
| Tuning returns under another name | Section 3: revisions are counted, limited to two, and criteria never mention the outcome |
| Bodies stop at clumps, as they mostly did elsewhere (Q22) | Known in advance; step 4's report states it plainly if so |
| The small world is too poor for anything to keep arising (K26) | The specification states what makes the non-living world varied, and step 2 reports whether lineages keep changing or stop |
| The lead concludes before knowing | Predictions are written before runs; one independent review per decision point |

## Change log

- 2 Dec 2026: draft 1.
