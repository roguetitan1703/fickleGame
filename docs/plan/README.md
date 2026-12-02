# The plan of building, and how we work

**Agreed by Om on 2 Dec 2026 (draft 2). It is reviewed when a mistake is found or the work is
stuck.**

**Where we are:** step 0. The choices and their status are listed in
[`docs/spec/README.md`](../spec/README.md).

This plan says in what order things are built, what question each step answers, what would count as
a yes or a no, and how the work is run. It does not restate the vision. It refers to
[`docs/vision/`](../vision/README.md) by section, by chapter and by question identifier (Q1 ...).

Draft 1 was read by an independent reviewer (`docs/research/73`). All twelve of its findings hold, at
least in part. Section 8 lists what each changed.

---

## 1. What decides the order

1. **Known ground first, to build the instruments.** The first living world is one where population
   genetics says how the measurements must relate to each other. The instruments are trusted only
   after they agree.
2. **The physics is tested first, by hand, before anything alive is built.** Whether a hollow lined
   with light-responsive matter receives light differently from a flat patch needs only light and
   matter set by hand. It is tested at step 1. The physics does not change after step 1.
3. **One engine, one complete run.** The steps build the engine in parts so that each part is
   checked when it lands. What counts in the end is one run from one unit in the finished engine,
   with no change of code (step 7). Every finding before that is tied to the version of the engine
   and of the specification it was made in, and is rerun in the finished engine.
4. **The engine grows only by physics and by capabilities of the unit**, each already named in
   [3-rules.md](../vision/3-rules.md). It never grows by a rule that produces an outcome.
5. **Only an evolutionary question may use a long run.** Calibrations and tests of instruments take
   under two hours of machine time each. An evolutionary question states its horizon in generations
   and its budget of machine time before it runs.

## 2. The steps

| Step | What is built | Chapters | What it answers |
|---|---|---|---|
| **0** | Nothing. The specification of the small world, on paper | | Which choices that are ours do we make, and by what tests could an outsider check them? |
| **1** | The run tools; a world with nothing alive, with light and mechanics at their final fidelity | 1 | Do budgets close? Is a run exactly repeatable? **Does arrangement change what matter receives and does?** What does a body-sized load cost? |
| **2** | The unit: genome and network, transport, reduction, synthesis, division, mutation, fusion | 2-3 | Do our instruments agree with each other? Does selection act? |
| **3** | Regulating volume; turning; oxidising reduced matter; making secondary compounds; modulating permeability | 4-5 | Do units with no sensing term come to move along gradients? Do lineages come to live on other units? |
| **4** | Modulating adhesion; raising and lowering electrical potential; shedding | 6-7 | Do bodies of several units arise and differentiate? |
| **5** | Nothing new | 8 | Does arrangement come to be used: does selection produce bodies whose function depends on their form? |
| **6** | Nothing new | 9-11 | Do fast signalling, acquired behaviour and a staged life arise? |
| **7** | Nothing new. **The complete run** | 2-11 | From one unit, in the finished engine, with no change of code: what arises, and in what order? |
| 8 | The crossing to the large world | | Planned at that point |
| 9+ | The large world | 12-29 | Planned at that point |

Steps 2 to 6 are stages A to E of [6-progress.md](../vision/6-progress.md). The organisms we keep
(D4) are those of step 7, not of the steps before it. What is built and switched on at each step
is set out in [choice 10 of the specification](../spec/10-engine-versions.md).

### Step 0: the specification of the small world

No engine code. One folder, `docs/spec/`, written by the lead. The choices are worked out together
and brought to Om as a whole, because each constrains the others (Om, 2 Dec).

**The choices:**

| Choice | Question |
|---|---|
| Which quantities propagate and which substances exist; a fixed list or a generative chemistry | Q10 |
| What a unit is made of: its physical properties, and how its state sets them | Q1 |
| The format of the genome and of the network in each unit | Q11 |
| How genetic material can pass between units, so that one-parent and two-parent reproduction are both possible from step 2 on | Q12 |
| What sets the mutation rate | Q8 |
| What kills a unit | Q20 |
| What is placed at the start | Q7 |
| How harsh the world is, the rate at which dead matter breaks down, and the criterion each is set by | Q13 |
| Two dimensions or three; the fidelity of light and of mechanics | Q15 |
| How exact repeatability is guaranteed; conserved quantities held as whole numbers | Q3 |
| How engine versions relate from step to step | |

**Left open, with the reason, and not made impossible:** the amount of plasticity (Q14) and how few
units a body can have (Q4). What delimits an organism (Q6) is decided before step 4.

**Each choice is written the same way:** the alternatives; what each is known to bias (K2); the one
taken; the evidence; how we would learn it was wrong.

**The specification must also state tests that someone outside the project can apply to the
engine's code.** Without them, "no types" and "no rule of who consumes whom" are true only by
wording (Q30). There are seven, in [choice 1 of the specification](../spec/01-tests.md).

**It also holds a written list of the functions we expect to see.** An observation counts toward Q1
only if it is a function outside that list, absent in the controls.

**Reading owed before it can be written:** note 70 (modes of reproduction), note 71 (artificial
chemistries) and note 72 (speed and repeatability). All three are in. A primary review in
population genetics for the relations used at step 2 has been read by the lead (Patwa and Wahl
2008); note 58, which they first came from, does not rest on primary sources.

**Ends with:** the budget of one unit worked on paper (one unit in one well-mixed volume of water:
uptake, capture of light, reduction, synthesis, decay, division, death), to show whether any
numbers give growth, persistence and turnover before anything is built; one independent review of
the whole; then Om's yes or no to the whole.

**Working assumption until Om says otherwise (Q7):** one kind of self-reproducing unit that captures
light is the only living thing placed.

### Step 1: the run tools, and a world with nothing alive

**Changed on 2 Dec, on Om's word to move on.** Two drafts of the specification written whole on
paper each drew fourteen findings from an independent reviewer. Step 0 is therefore not closed by a
single yes to a finished document. The specification stays a working document
(`docs/spec/00-the-whole.md` keeps the whole in view), and **a law becomes final when it is
written as arithmetic in `docs/spec/laws.md` and has passed its test in the engine** on matter set
by hand. Step 1 is built in parts, each with its own experiment:

| Part | Built | Experiment |
|---|---|---|
| **1a** | Integer arithmetic; the grid; dissolved matter spreading; saving and branching; turning a process off; the gate on uncommitted experiment files; a picture; a measure of speed | E001 (yes on one machine), E002 (yes) |
| **1a, graphics card** | The same law on this PC's graphics card: the same fingerprints as the processor, the identical result twice running, and its speed. This is the first of the two graphics-card checks in the table below, done with the one law that exists. The body-sized one waits for pieces of matter | E003 (yes, on both graphics parts of this PC); E008 (one world on two cards: identical, and slower than the faster card alone) |
| 1b onward | Pieces of matter and contact; matter in the way of what spreads; light; heat; the chemistry; the rest of the checks below | One experiment each, written before it is built. So far: E004 (pieces of matter in water, yes on one machine), E007 (bonds, yes on one machine), E009 (pieces and the water, yes on one machine), E010 (pieces on the graphics card, yes on both parts), E011 (the chemistry, yes on one machine), E012 (light, yes on one machine; cost far above prediction), E013 (self-digestion, written). Where the work stands against this plan: the newest file in `checks/` |

When step 1 was split into parts on 2 Dec, the two graphics-card checks were left in the table
below without being given to any part, and so were not done with 1a. Om asked about it the same
day; the row above places the first one.

Only 1a rests entirely on parts of the specification that both reviews found sound.

**Built:**

- The world of the specification, with light and mechanics as they will stay.
- Save, load and branch. Each process individually on or off (D9). A runner for replicate worlds.
- The recorder: events and series over time, written by the engine and never interpreted by it.
- A viewer that turns any saved state into a picture.
- **The run tool refuses to run an experiment whose file is not committed, and prints that file's
  hash in the report.** A pass line cannot be written after the result.

**Checks, each with a pass line written before the run:**

| Check | Pass |
|---|---|
| Energy and each element | What entered minus what left equals what is held, exactly |
| Repeatability | The same start gives the identical state on this PC and on the laptop |
| Branch | A branch with nothing changed equals the unbranched run |
| Process off | The state that process owns does not change |
| **Arrangement and light** | The same pieces of matter set by hand as a hollow, flat, and scrambled receive measurably different light by direction |
| **Arrangement and force** | The same pieces set as a lever and as a block transmit measurably different force |
| **Arrangement and dissolved matter** | A ring of impermeable pieces holds dissolved matter measurably better than the same pieces laid flat |
| **Scattered light** | A piece near lit matter receives measurably more light on the side that faces it; a piece under another receives less |
| **Movement** | Two attached pieces made to change volume out of step travel; one piece alone does not. A piece of light composition rises and one of dense composition sinks; taking in water changes only the speed. A larger clump settles faster than a smaller one of the same composition |
| **Degradation** | A dissolved substance degrades matter of the composition it is matched to, and other matter far less |
| **Engulfment** | A soft, adhesive piece takes in a smaller piece pressed against it, and not a larger one |
| **Sound and potential** | A piece that changes volume quickly compresses a piece some distance away; a change of potential in one piece reaches a piece attached to it within the step |
| **The lifeless world** | It is reported whether the world with nothing alive settles to a state that differs from place to place |
| **Cost at body size** | A synthetic load of units in contact, each running a placeholder network, gives steps per second for the sizes steps 4 to 7 need. Measured on this PC's processor, on its graphics card, and on the laptop's graphics card when it can be reached |
| **Graphics card, repeatability** | The card gives the identical state twice from the same start; and it is recorded whether the card's state is identical to the processor's |

If arrangement makes no difference in our physics, no selection will ever use it. That is then known
in the first step, and the specification is revised on that evidence before anything alive exists.

### Step 2: one self-reproducing unit, and units that differ

**Built:** the unit as matter with a budget; its genome and network; transport; reduction with
energy from light; synthesis and breakdown; division; mutation; fusion and reductive division.
Recording of every birth, every death, every fusion and all descent.

**The instruments are checked against each other, in worlds made for that purpose.** Our world is
spatial and its populations are not held steady, so textbook values are not expected to hold
exactly. What must hold is agreement among three measurements of the same variant:

| Measurement | How |
|---|---|
| Its advantage `s` | The slope of the log odds of its frequency over time, in repeated competition against its ancestor |
| The effective population size | The rate at which a marker with no effect loses variation |
| Its chance of becoming established from one copy | The share of about a thousand separate introductions that succeed |

Theory relates the three, but not by one formula. The classic value of about `2s` holds for
discrete generations with a Poisson-distributed number of offspring. More generally it is about
`2s` divided by the variance in number of offspring, scaled by effective over actual population
size; it is lower when population size fluctuates; and it depends on how the variant gains its
advantage: by dividing sooner, by surviving longer or by leaving more offspring (Patwa and Wahl
2008, read by the lead). So the relation to be checked is derived for our unit's own life history,
from the variant's measured rates of division and death, and is written in the experiment's file
with its source before the run. If measurement and derivation disagree, an instrument or the
derivation is wrong, and nothing is concluded until it is known which.

**Two controls are defined here and used ever after:**

- **Mutation off:** genomes do not change. Any change in what is inherited besides the genome is
  reported.
- **Reproduction randomised:** no association remains between any heritable property and success in
  reproducing. How this is done without breaking conservation is part of the experiment's file.

**Then the question** (chapter 3): do lineages come to differ by condition, and does the population
shift back when the condition reverses?

**Exploitation of numerical error (D10)** is measured from this step on: the advantage `s` of a
lineage over its ancestor is measured at the normal time step and at half of it. An advantage that
exists at one and not the other rests on an error. This sees only error from the time step. The
specification lists the other sources (order of update, handling of contact, rounding) and a test
for each.

### Step 3: units that sense, move and act on each other

**Built:** the unit's ability to regulate its volume, to turn, to oxidise reduced matter, to make
secondary compounds and to modulate its permeability. Nothing is built for one unit taking matter
from another: the laws between pieces of matter, tested at step 1, already apply.

**Before each question, a positive control in a test world:** a variant made by hand that moves
along the gradient, or that takes matter from other units, is introduced. It must spread, and the
recorder must detect it. That shows the way of living pays in our world and that we would see it.
These variants never enter a world run for findings.

**Two separate experiments, each with its own verdict:**

- **Movement along a gradient**, with no sensing term in the engine. Control: the gradient removed.
  A yes shows that units with no sensor type can do what units with listed sensors do. **It does
  not answer Q1.** Q1 is answered only by a function outside the written list.
- **Living on other units**: on what they release, on the dead, on the living. Control: the fate of
  each lineage with the other removed. The rate at which dead matter breaks down by itself is fixed
  before this step and varied as a reported factor, because it sets what living on the dead is
  worth.

### Steps 4 to 7, in outline

- **Before step 4:** what delimits an organism is decided (Q6). The cost measured at step 1 and
  step 2 must show that thousands of developing organisms can be run for the stated horizon; if
  not, Om decides between smaller bodies, a coarser step in time, and the graphics processor.
- **Step 4** needs something that favours size. If step 3 produced no consumers, that is named
  before step 4 begins and the question goes to Om. It also measures the share of mutations that
  leave a body able to live (Q5), which is the first evidence on the genome format chosen at step 0.
- **Step 5** builds nothing. The physics was tested at step 1; the question is whether selection
  comes to use it.
- **Before step 6:** Om decides what we do if an organism could have moral standing (Q27).
- **Step 7, the complete run.** One unit, the finished engine, no change of code. Its horizon and
  budget are set from everything measured by then. It may be long.

## 3. What happens after a result

**A verdict always reads:** yes or no, under specification version *n*, engine version *m*, within
*G* generations, in *k* of *n* worlds against *j* of *n* controls.

| Situation | What happens |
|---|---|
| A no | It is recorded as a no and goes to Om at once, as [6-progress.md](../vision/6-progress.md) 6.1 requires. The lead does not revise and retry by itself |
| A revision of the specification | Allowed only on evidence that does not depend on the hoped-for outcome: a failed calibration, a budget that does not close, a source. "It did not appear" is not such evidence. Om decides whether a revised specification is tried |
| A yes after earlier nos | Reported with every no before it |
| A change to the code of the world or the unit after a no | Listed with its class (correction of code to match the specification; revision; a choice the specification had not made). The reviewer confirms each class |

**Counted and reported at every decision point**, as the measure of how much our hand was needed
(T1): revisions of the specification; versions of the starting unit tried before one persisted;
searches over a parameter to meet a criterion; code changes after a no, by class.

**Never:**

- A rule that names an outcome, an organism, a part or a behaviour.
- A change by hand to the genome or state of anything alive in a world run for findings.
- A pass line, horizon or control changed after the result is seen.
- A parameter set by whether the hoped-for thing appeared.

## 4. How we work

### Who does what

| Who | Does |
|---|---|
| **Om** | Decides at each decision point and after every no. Alone changes the purpose. Reads reports, not logs |
| **Lead** | Writes the specification, each experiment's file and each build plan. Reads the numbers and the pictures. Designs what is seen |
| **Builders** (Sonnet) | Build from a written plan and run experiments. Return numbers, not readings. Make no design choice |
| **Readers** (Sonnet) | Write research notes, every statement marked as read, seen in a snippet, or recalled |
| **Reviewer** (a separate Fable, given the documents and not the lead's thinking) | One review at each decision point; confirms the class of every code change after a no |

### An experiment

**Its file, committed before it runs:**

- Identifier; the question; the vision sections it serves.
- The prediction, with a number.
- The control, and for an evolutionary question the positive control that was passed.
- The horizon in generations and the budget of machine time.
- The number of replicate worlds, with the smallest effect that number can detect. Twenty against
  twenty cannot tell an origin in fewer than five worlds from none.
- The pass line, in the form: at least *k* of *n* worlds, at most *j* of *n* controls, within *G*.
- What a no would mean.

**Its report, produced by the run tools:** the result beside the prediction; the control beside the
treatment; one row per replicate; a picture; the cause, traced, or a plain statement that it is not
yet traced; the verdict; anything that departed from the file.

If the lead has to investigate to understand a result, the recorder is extended before other work.

### Where things live

| What | Where |
|---|---|
| What Fickle is | `docs/vision/` |
| This plan | `docs/plan/` |
| The choices that are ours | `docs/spec/` |
| Each experiment's file and report, and the table of all verdicts | `docs/experiments/` |
| A build plan handed to a builder | A Work OS note |
| Status: the current step and its question | Work OS State |

The table of verdicts is the measure of progress. `docs/history/LOG.md` is closed with the earlier approach.

### The code

- A new program in its own folder. It uses nothing from the existing `core` or `pen` (D3).
- Written in Rust, on the processor first. Exact repeatability across machines is demonstrated
  there under known restrictions (72).
- Conservation is a test that stops the run.
- The seven tests of the specification are applied by the reviewer to every change of the world's or the
  unit's code. A check of vocabulary (no "food", "prey", "eye" and the like) runs as well, but it
  tests words, not structure, and is not relied on.
- Every constant sits in one file with a mark saying what it is and why it has its value.
- **What a unit looks like is computed from its properties.** Nothing is drawn by kind.

### The check against the plan

**Added 2 Dec 2026 on Om's word.** After every three laws are written, and before the next is
begun, the lead stops and checks the work against this plan and the vision. The check is a file in
`docs/plan/checks/`, counts first: the laws written and those still owed; the experiments by
subject; each check of the current step as done, in part or not started; where one part has been
expanded; what has been left out; and what the check changes. It is given to Om in plain words.
The reason is his: deep in one part, the work expands that part and stops looking at the others.

### Pace

- No estimate of time is given. Draft 1 gave some; they had no basis. Step 1 measures the cost, and
  limits are set from that.
- No new step starts while a verdict is unread by Om.
- Heavy jobs stay within this PC's limit; builders also use the laptop.
- The two machines run separate worlds. One world is not split across them (Om, 2 Dec).

## 5. Decision points for Om

| When | What is decided |
|---|---|
| During step 0 | Each choice in the specification, as it is written |
| End of step 1 | Whether our physics lets arrangement matter; the cost at body size; processor, graphics card or both; two dimensions or three |
| End of step 2 | The sizes of worlds and populations |
| After every no | Whether the vision changes, or a revised specification is tried and on what evidence |
| Before step 4 | What delimits an organism; hardware, if the cost requires it |
| Before step 6 | Moral standing |
| Before step 7 | The horizon and budget of the complete run |
| At the crossing | The plan for the large world |

## 6. What you can watch, and when

| After step | On screen |
|---|---|
| 1 | A lit world with day and season, substances spreading, and the test arrangements |
| 2 | Populations of units growing to what the world supplies; lineages shown by descent |
| 3 | Units moving toward what they need; units living on other units, if that arises |
| 4 | Clumps; bodies whose inner and outer units differ, if that arises |
| 7 | The whole of it, from one unit, in one run |

Kinds of many-celled organism shaping each other across a landscape (chapters 12 to 29) come only
after the crossing. That is the cost of beginning at the scale of units (D11).

## 7. What this plan does not cover, and what could go wrong

**Not covered:** the crossing and the large world; the planet's slow processes (D8); what a visitor
sees and does (Q26); any estimate of time.

| Risk | What we do about it |
|---|---|
| Our physics does not let arrangement matter | Known at step 1, before anything alive is built |
| The genome format is chosen at step 0 and its first evidence comes at step 4 | The choice records what would show it wrong; a change then means rerunning steps 2 to 4 |
| Evolutionary runs from step 4 on take tens of hours each | Stated in each file before the run; only evolutionary questions may take that long |
| The complete run does not reach bodies within its horizon | It is a no under that specification and goes to Om |
| Tuning returns under another name | Section 3: every route is counted, and a revision needs independent evidence |
| Bodies stop at clumps, as they mostly did elsewhere (Q22) | Known in advance; reported plainly if so |
| The lead concludes before knowing | Files committed before runs; one independent review per decision point |

## 8. What the outside review changed

| Finding in note 73 | Change |
|---|---|
| 1. Step 3 could not return a no on Q1 | Three tests an outsider can apply; a written list of expected functions; step 3 no longer claims to answer Q1 (Q30) |
| 2. The transfer calibration was a consumption rule written in properties | Nothing is built for unit-to-unit transfer; one law for all matter |
| 3. Two allowed revisions contradicted "a no is not patched" | A no goes to Om at once; a revision needs evidence independent of the outcome |
| 4. The limits could not be enforced | The run tool requires a committed file; every change after a no is classed and the class confirmed; searches are counted |
| 5. No horizon, no positive control; the two-hour rule could not hold | Horizon and positive control in every evolutionary file; the two-hour rule now covers only calibrations |
| 6. The cheapest test of the central bet came at step 5 | Moved to step 1; the physics is final from step 1 |
| 7. The step 2 calibrations were loose and two were wrong | Replaced by agreement among three measurements; controls restated |
| 8. No relation between one step's world and the next; no complete run | Findings tied to versions; step 7 added; a cost test at body size at step 1 |
| 9. Seed and harshness tuned by hand, uncounted | Counted and reported; the breakdown rate fixed before step 3 and varied as a factor |
| 10. The test for exploitation measured chance loss | Advantage measured in repeated competition at two time steps; other sources of error named |
| 11. Questions depended on but not named | Q20 and Q12 moved into step 0; Q6 before step 4; the cause added to the report; two verdicts at step 3 |
| 12. Twenty replicates, "exactly" and the time limits had no basis | Replicates justified per experiment; whole numbers for conserved quantities; time estimates removed |

## Change log

- 2 Dec 2026: draft 1.
- 2 Dec 2026: draft 2, after the outside review (`docs/research/73`).
- 2 Dec 2026: step 2's check of the instruments restated after the lead read Patwa and Wahl 2008;
  the reading owed for step 0 is all in.
- 2 Dec 2026: agreed by Om. Added to step 1: the cost test on the graphics cards and two checks of
  repeatability there; the two machines run separate worlds.
- 2 Dec 2026: reviewed after the specification was worked out as a whole (`docs/spec/00-the-whole.md`,
  section 5). Step 0 is brought to Om as a whole. The network and merging are built at step 2;
  step 6 builds nothing; step 1 gains three tests on matter set by hand.
- 2 Dec 2026: brought into line with draft 2 of the specification, written after a full re-read of
  the vision and after review 74. Step 0 now ends with the budget of one unit on paper. Step 1
  gains tests of scattered light, of rising and sinking by composition, of settling by size, of
  engulfment, and of sound and potential. The capabilities named at steps 2 to 4 use the
  specification's terms.
- 2 Dec 2026: reviewed because the work was stuck in step 0 (two reviews, fourteen findings each).
  On Om's word to move on, step 1 is built in parts and a law is final when it has passed its test
  in the engine. Part 1a and experiment E001 written.
- 2 Dec 2026: the check against the plan after every three laws added on Om's word (section 4); the first is `checks/C001-after-three-laws.md`. The parts table of step 1 brought up to date.
