# 73. Outside review of the plan of building (2 Dec 2026)

An isolated session read `docs/vision/` (all ten files), `docs/plan/README.md` draft 1, audit 45,
note 58 and parts of notes 65 to 68. No code was read and nothing was run. Line numbers are the
plan's unless a file is named. "Mine" marks the reviewer's own arithmetic or knowledge, unchecked.

## Findings, most serious first

### 1. Step 3 cannot return a no on Q1

- **Evidence.** Lines 20-22: Q1 and Q2 "are both met at step 3". The test of sensing is "Do lineages
  evolve movement along a gradient? Control: the same world with the gradient removed" (147). Q1's
  own text: "In every study of sensor evolution read, the quantity sensed could not vary."
- **Why it matters.** Taxis on one gradient has evolved many times with listed sensors. A unit with
  one response coefficient per propagating quantity is a list of sensor types written as numbers.
  The plan names no structural test the property list must pass and no observation that an engine
  with listed sensors could not produce. A yes is then true by wording.
- **Would not matter if** step 0 states such a test, applicable by an outsider, and step 3 names
  such an observation, both before any build.

### 2. The Q2 calibration describes a rule the vision forbids

- **Evidence.** Line 141: "can one unit take matter from another only when their properties stand
  in a certain relation". 3-rules 3.8: "No rule for who can consume whom." 3.5 counts "a size-ratio
  formula" as a written rule; a size ratio is a relation between two properties. 3.5 says an
  organism acts on another "exactly as it acts on any matter", yet step 3 builds "transfer of
  matter between units in contact" as a separate thing (137).
- **Why it matters.** Nothing separates a consumption rule written in properties from consumption
  that follows from physics. The word-list check (230) tests vocabulary, not structure.
- **Would not matter if** transfer between units is the same law by which a unit takes matter from
  the non-living world at step 2, with no term that exists only for contact between units.

### 3. The revision rule contradicts 6.1 and leaves the bets unfalsifiable

- **Evidence.** 6-progress 6.1: "A no changes the vision. It is not patched." Plan 172-173: a wrong
  choice is revised and rerun; a no is reported only "after two revisions". Line 279 repeats "It is
  not patched".
- **Why it matters.** Q1, Q2 and Q15 claim that some physics and format exist. A no under one
  specification does not refute that; a yes after revisions is a search over specifications by the
  designers. Only a disappointing result triggers revision. That is the earlier failure with a
  limit of two.
- **Would not matter if** each verdict reads "specification version n, within G generations", a
  revision requires evidence independent of the hoped-for outcome (a failed calibration, a source),
  and a yes is reported with the nos before it.

### 4. The limit of two and the "never" list cannot be enforced as written

- **Evidence.** Line 171: code corrections are "Not counted". Line 180: parameters are "set by
  criteria written in advance". Line 193: the lead writes the specification and the pass lines and
  reads the results. Audit 45: stop lines "were reached and work went on"; "clock back-written".
- **Why it matters.** Three routes are uncounted: a prose specification is ambiguous, so a change of
  behaviour can be filed as a code correction; a search over parameters until a criterion is met is
  unlimited tuning; a choice the specification never made is neither. One party classifies each
  change and also wants the result. "Two revisions" has no unit (per question, step or choice).
  Nothing ties a report to a pass line committed before the run.
- **Would not matter if** the run tool refuses to run without a committed experiment file and prints
  its hash in the report; every change to world or unit code after a no is listed with its class;
  the reviewer confirms each class; parameter searches are counted.

### 5. The evolutionary questions have no horizon and no positive control, and the two-hour rule cannot hold

- **Evidence.** Line 29: "under two hours of machine time". Lines 145-149 give replicates and
  controls but no number of generations. Line 155: "thousands of developing organisms ... for
  hundreds of generations".
- **Why it matters.** Absence after T generations is a no only if T was fixed first and the world is
  shown able to support the thing. The plan has no invasion test (a hand-made mover or consumer
  placed in a test world, to show that the way of living pays and that the recorder detects it).
  Mine, with assumed figures: 3,000 organisms of 30 units, 300 generations, 1,000 steps a
  generation, 40 worlds is about 10^12 unit-steps; at 10^6 per core-second on 6 cores, about 50
  hours. From step 4 either the rule is dropped or populations fall below C6. Audit 45's first
  cause: "every question is asked through the slowest and noisiest instrument".
- **Would not matter if** every such question states its horizon and passes an invasion test first,
  and the rule says whether two hours is per world or per experiment.

### 6. The cheapest test of the central bet is placed after four steps

- **Evidence.** Line 23: "The physics is tested before evolution is asked to use it." Line 161:
  step 5 "begins with calibration: the same units in a hollow, flat, and scrambled". Line 63
  chooses two or three dimensions at step 0. Line 41 builds the geometry of light at step 5.
- **Why it matters.** That calibration needs propagating light and matter placed by hand, not
  heredity or development, so it can run at the end of step 1. As ordered, the choice of dimensions
  and of light is made at step 0 and first tested at step 5; a wrong choice then forces a rerun of
  steps 1 to 4, which will also have run under different physics from step 5.
- **Would not matter if** light and mechanics are at final fidelity from step 1.

### 7. The calibrations in step 2 are loose, and two are wrong

- **Evidence.** Lines 118-121.
  - "Becomes fixed in about `2s` of trials": note 58 1.5 gives 2s as the chance that one new copy
    survives, for small s and Poisson offspring; "the general form 2s divided by the variance in
    offspring number". With overlapping generations and random death the value is near s (mine).
    Note 58 marks the figure [snippet]; 9-sources grades 58 as not resting on primary sources.
  - "a known small advantage `s`": 3.8 allows no fitness function. A variant that differs in a
    physical property has an s that must itself be measured. The plan does not say how.
  - Drift row: 58 gives a loss of 1/(2Ne) per generation, the diploid form. For one genome per
    unit it is 1/Ne (mine). The row measures Ne and predicts nothing. Theory assumes constant size
    and random mixing; D9 forbids holding populations steady, and the world is spatial.
  - "Reproduction randomised ... No directional change in any property": wrong with mutation on.
    Mutation bias moves the mean (58 1.8), and differential survival still acts. How reproduction
    is randomised without breaking conservation is not stated.
  - "Mutation off ... No heritable change at all": 3-rules 3.2 passes starting state to offspring.
    Inherited state can vary and be selected.
  - Estimating a probability of 2% needs about a thousand introductions, not twenty worlds (mine).
- **Would not matter if** the calibration is a consistency check among three measurements (s from
  the slope of log odds, Ne from the marker, establishment frequency from many introductions).

### 8. The plan does not say how one step's world relates to the next, and plans no complete run

- **Evidence.** Line 27: "The engine grows". 1-purpose: "No change to the code between the first
  generation and the last". D4: "what persists is what we keep". The step 2 unit has no state or
  network (38-39). Line 127: step 2 "gives the numbers every later step is sized by".
- **Why it matters.** Restarting each step from the seed makes every later run repeat all earlier
  evolution. Continuing populations changes the code under living lineages. No step is one run from
  one unit in the finished engine, which the test of success and D4 require. Cost per unit is
  measured at step 2 on a unit without network, force or contact, and the decision on sizes at the
  end of step 2 rests on it.
- **Would not matter if** the specification settles this, and a cost benchmark with a placeholder
  network and contact at body size runs at step 1.

### 9. The seed and the harshness are tuned by hand and not counted

- **Evidence.** Lines 83-85. Q13: "Setting it is tuning by us." C2: "no criterion exists". Note 66
  6.2: a single autotroph "might persist if it can also digest its own waste or dead cells".
- **Why it matters.** The seed's genome is written and adjusted until a population persists. Those
  iterations are not revisions, yet they are the designers' hand (T1). The rate of physical
  breakdown of dead matter sets what a lineage gains by living on the dead, a hoped-for result of
  step 3.
- **Would not matter if** seed and harshness iterations are reported, and the breakdown rate is
  fixed before step 3 and varied as a reported factor.

### 10. The instrument for D10 does not measure what it claims

- **Evidence.** Lines 130-132: a lineage "whose advantage disappears" at half the time step "is
  recorded as living on an error".
- **Why it matters.** A different step gives a different history, and most single lineages are lost
  by chance (58: about 98% at a 1% advantage). Disappearance is expected with no error present. The
  test sees only time-step error, not contact handling, update order or rounding (65, part 5).
- **Would not matter if** advantage is measured as s in repeated competition against the ancestor
  at both step sizes.

### 11. Open questions the plan depends on without naming them

- Q20: what kills a unit sets generations per hour at step 2. It is not in step 0's list.
- Q6 is left open (line 68), yet line 155 counts organisms and generations.
- D7 and Q12: steps 2 to 5 are clonal. "Recombination measurably changes what evolution fixes"
  (Q12). A no at step 5 is confounded with the mode of reproduction.
- Chapter 6 needs "a pressure that favours size". No source for it is given if step 3 yields no
  consumers.
- Q11 is fixed at step 0 for capabilities through step 6; its evidence arrives at step 4.
- 6.1 requires a finding "traced to a cause". The experiment format (200-205) has no such item.
- Step 3 has two questions and no verdict for one yes and one no.

### 12. Asserted without evidence

- "Twenty replicate worlds": note 65 5.3 takes twenty from reinforcement learning and says of
  evolutionary simulations "none was found". With twenty against twenty, an origin in fewer than
  five worlds cannot be told from none at 5% (Fisher's exact test, mine).
- "exactly" (104) holds only if conserved quantities are integers.
- Step 0 "in two working days" for eight choices including Q1, Q10 and Q11.
- No pass line is given, even in form, for any evolutionary question.

## Checked and found sound

- No contradiction found with D2, D3, D5, D6, D9, D11 or D13. D8 is deferred openly.
- Steps 2 to 6 match stages A to E and their chapters.
- Calibration before each evolutionary question; hand-set units kept out of worlds run for findings.
- Scaling establishment probability by effective over actual size is correct in form.
- Processor first for exact repeatability (65).

## Could not assess

- The specification does not exist; findings 1 and 2 can be settled only against it.
- Cost: no measured figure exists; finding 5's arithmetic rests on assumed figures.
- Notes 46-57, 59-64 and 69 were not read; 65-68 in part. Note 70 is unwritten.
- No primary source in population genetics was opened.
