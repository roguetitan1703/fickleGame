# 10. Constraints

This document answers three questions:

1. Where did each standing constraint on the work come from?
2. Which constraints have already been bent?
3. What are the three hardest calls made on what counts as hand-written behaviour?

## Words used here

- **The owner**: the person whose project this is. The record calls him Om. Every quote marked
  "owner" is his.
- **The lead**: the strongest model, which designs, judges and writes the documents. **Workers**
  build and run things. **The two builders** (Agent A and Agent B) are the two worker sessions
  given the brain as an exam on 29 Nov 2026. **Outside reviewers** are separate sessions asked to
  attack the work; their reports are `docs/research/20` to `25`.
- **The pen**: the small simulated world (`pen/`) in which a handful of animals live minute by
  minute. **World A** is the pen with the settings used for the exam (a 160-day year, decay, food
  that regrows at a rate, and so on).
- **A brain**: the code that chooses an animal's acts. It sees only what **the contract**
  (`docs/CONTRACT.md`) hands it: the body's readings, a list of nearby things as rows of numbers,
  and the acts on offer.
- **Inborn numbers** (the **inborn list**): up to 64 numbers a brain is born with, handed to it by
  the program that runs the exam (**the judge**). The **physics-only list** is a list of the same
  kind built only from the body's own figures (`docs/BODY-NUMBERS.md`), so that every result can be
  shown twice: once with the builder's list, once with a list that knows nothing of the world.
- **Scripted animals** (also called **tools**): hand-written animals used only as a measuring
  scale. The **finder** and **knower** are told the world's rules and read its truth; the
  **told finder** is the finder given the truth about each thing's worth. A brain is never
  allowed what they are given.
- **The exam** (also **the sheet**, `docs/ML-TASK.md`): the task as handed to the builders, with
  its pass line. **Item 2** is its learning test (a food is poisoned; does the animal stop eating
  it?). **Item 5** is the lead's reading of a brain's code for behaviour written in by hand.
- **Held-back worlds**: world seeds (41 to 60) that builders may not tune on.
- **A stop line**: a result, written before a run, that if reached ends a claim or an approach.
- **Machine-hours**: hours of computer time a builder may spend. **A heavy job**: a build, a
  browser test run, a render or a long simulation run.

---

## The record

### 1. Where each standing constraint came from

Each row gives the words as written, who said them, the date, the file, and the reason given at
the time. "Not found" means the record was searched and gave no reason.

#### 1a. On the simulation

| Constraint | Exact words | Who | Date | File | Reason given |
|---|---|---|---|---|---|
| No dependencies | "The core has no dependencies and must stay repeatable" | Written by the lead into the project's notes file; the owner's agreement is not recorded separately | 23 Nov 2026 (commit e1cfa5a) | `CLAUDE.md`, "Working rules"; repeated in `docs/PROBLEM.md` section 7 ("Core has no dependencies") | Repeatability (the same sentence). For brains: "No outside libraries" (`CONTRACT.md` section 4) |
| Repeatable | "the same world code and the same inputs give the same world" | As above | 23 Nov 2026 | `CLAUDE.md`; `docs/DESIGN.md` "Rules of thumb": "The same world code and the same inputs replay to the same world. Fork and sharing depend on it." | "Fork and sharing depend on it" (`DESIGN.md`). For brains: "Repeatable: the same world and seed give the same life" (`CONTRACT.md` section 4); the world's fingerprint holds every brain's saved state "so that a brain that is not repeatable shows" (same section; asked for by review four, item B7) |
| No platform randomness | "Use `World::rng`, never platform randomness" | Lead's notes | 23 Nov 2026 | `CLAUDE.md` | Repeatability. For brains: "All chance comes from them" (the seeded draws; `CONTRACT.md` section 4) |
| No `sin`, `exp` and the like | "avoid `sin`, `exp` and similar in the simulation" | Lead's notes | 23 Nov 2026 (commit e1cfa5a) | `CLAUDE.md`. For brains: "A brain, like the world, may use only + - x / sqrt min max abs; x / (1 + \|x\|) is the squashing function to use" (`CONTRACT.md` section 4; the list of operations was on the page before review six, the named squashing function was added after it, 29 Nov) | `docs/research/13-deep-learning-brain.md` section 8.2: "exp, tanh, powf and the like have precision the documentation calls non-deterministic, varying by platform". `docs/BODY.md`: "Powers are taken with square roots only ... so every platform gives the same number." Review six (B8) asked for `exp` and `tanh` to be allowed; the lead kept the ban and named the squashing function instead (`LOG.md`, "Review six, and what is done about it") |
| Quantities, not types; rules read properties, never names | "Quantities, not types. A brush adds heat; it never paints 'desert'." / "Rules read properties, never names." | The idea is the owner's; the wording the lead's | Owner's words 23 Nov 2026 (`docs/STORY.md` section 8); written into `DESIGN.md` 23 Nov (commit b19bec1) | `DESIGN.md` "Rules of thumb"; `CLAUDE.md` "Quantities, not types. Rules read properties, never names." | Owner: "We label them as war, peace, kingdom, tribe, village, family, but it's our name." `STORY.md`: "This is the origin of the laws in `DESIGN.md`" |
| Every trait has a cost | "Every trait has a cost, or everything maxes out." | `DESIGN.md` calls itself "the standing design, agreed in conversation"; who first said it is not recorded | 23 Nov 2026 (commit b19bec1) | `DESIGN.md`; `CLAUDE.md`; `PROBLEM.md` section 3: "A limit comes from a cost that grows, never from a cap." | "or everything maxes out". Applied to the body as law 3 of `docs/WORLD-AND-MEASURES.md` (28 Nov): "The body reports only what it pays for." |
| No hard caps | "No hard caps and no single thresholds that gate behaviour. Pressures build instead." | As above | 23 Nov 2026 | `DESIGN.md`; `docs/WANTS.md` "Not wanted" 23: "Caps. A limit must come from a cost that grows." | Not found beyond the sentence |

#### 1b. On what a brain may be born with

| Constraint | Exact words | Who | Date | File | Reason given |
|---|---|---|---|---|---|
| At most 64 inborn numbers | First text: "the inborn numbers may be set by any means the agent states, but there are at most 64 of them, none keyed to a kind of thing". Now: "**At most 64**, handed to the brain as the contract's inborn list; the judge refuses a longer one, rounds each number to a multiple of 1/256 and holds it within -8 and 8." | The lead, answering review four, which asked for a cap without naming a figure ("cap how many inborn numbers there may be", `research/23` B2) | 28 Nov 2026 (commit 47d88b0); enforcement by the judge after review five (B5), 29 Nov; rounding after review six (B4), 29 Nov | `ML-TASK.md` section 4.4; `CONTRACT.md` section 4 | "a start fitted in the building worlds can pass with a table of kinds" (commit 47d88b0). **No reason for the figure 64 itself was found.** The sheet says what the cap does not do: "64 such numbers still hold about 770 bits, enough to pack a small table, so the cap narrows a cheat and does not rule it out" |
| A brain's code holds only sizes | "A brain's code holds sizes and nothing else (how many units, how many places). Every other number comes from the inborn list or from the seeded draws ... Numbers drawn (a fixed random piece, starting weights) do not count toward the 64." | Lead, from review five B5's proposed fix | 29 Nov 2026 | `ML-TASK.md` 4.4 | Review five B5: "constants written in its code are inborn numbers by another road" |
| The physics-only list | "It may use the body's own lengths, strengths, costs a minute, gut size and death lines, and nothing about any thing in the world, its ground or its calendar." | Proposed by review four B2 ("a blank start set from the body's physics alone"); defined by the lead | 28 to 29 Nov 2026 | `ML-TASK.md` 4.4; `docs/BODY-NUMBERS.md` (29 Nov, commit 43f0c7e) | "Every figure is given twice", so that a fitted start can be told from a learner. Review six B4: "State who builds the physics-only list: the lead derives it once from the body and hands it over." Lead's decision, `LOG.md` "The re-check of review six": "the lead hands every agent the same list of the body's own numbers" |
| Nothing told about what things are | "No name, kind or label of anything; no material, no prototype, no number of a thing in the world. The sort of a part reads 0. Colour and smell numbers are dealt afresh in every world." | Lead, from review four (A1 to A8) | 28 to 29 Nov 2026 | `CONTRACT.md` section 3 | Law 7 of `WORLD-AND-MEASURES.md` (28 Nov): "Nothing is born knowing a label. The four inborn beliefs keyed on 'smell number 2' go." The second outside review had called those beliefs "a name by another door" (`research/21`) |
| Inborn numbers are numbers, not rules | "Starting beliefs over amounts, drive weights, learning speeds. Numbers, never rules of behaviour, and never keyed to one thing's code" | Lead | 29 Nov 2026 | `ML-TASK.md` 4.0 item 7 | Not stated in that line; the root is the owner's 27 Nov words below |
| Instincts are data, never rules | Owner: "I agree that the instincts that we need to add are like we need to add data. We will not be adding rules." | Owner | 27 Nov 2026, 02:32 India time (lead session transcript) | Written as "**Instincts are data, never rules**: hand-fed and held constant now, bred later" in `PROBLEM.md` section 2, item 12; `docs/BRAIN.md` "an instinct is data, never code" | `BRAIN.md`: "Starting from nothing and letting instincts evolve is not possible yet: it needs very many generations of very many animals" |
| No hand-written behaviour | Owner: "what are you fixing, because you're not trying to handwrite rules, right? That will not work that much". Written: "**No hand-written behaviour.** The lead does not write rules for what an animal should do." | Owner; written by the lead as the owner's ruling | 28 Nov 2026, 06:16 India time (transcript); `docs/PROGRAMME.md` section 0 ("Ruling of 28 Nov 2026") | `PROGRAMME.md` section 0 item 2 | Owner: "That will not work that much." Before it, on 27 Nov: "And what are the rules that you're putting down? I hope you're not hard coding something." |
| How hand-written behaviour is judged | "The agent lists every place its animal's behaviour is fixed by its author. The lead switches each off in turn, shuffles the inborn list, looks for tables of the known keys". Pass line: "item 5 finds no behaviour written in by hand and no table of kinds. This clause is the lead's reading, not a measure" | Lead | 28 to 29 Nov 2026 | `ML-TASK.md` section 5, item 5 and the pass line; `WORLD-AND-MEASURES.md` section 7 | Review six B6 asked for a measurable rule ("a place counts as written in by hand if switching it off lowers alive at day 320 or intake by more than the item 2 margin; it fails the pass line unless it is a stated inborn number"). That rule was not adopted; the sheet instead says the clause is the lead's reading |
| What the lead will look for | "Some keys to a thing's kind are the same in every world and can be read off its row: hardness is exact per material; weight and end area over length squared are exact per kind; the heights kinds hang at do not overlap ... The lead will look for a brain that holds a table of these" | Lead, after review six B5 | 29 Nov 2026 | `ML-TASK.md` section 3 | Review six B5: "an agent cannot know what is forbidden" unless the keys are named |
| Not wanted in heredity | "Knowledge passed in the genes that could only be learned." / "A creature that knows its own body's uses at birth without ever trying them." | Lead's list; the owner "has not yet marked it up" (`HANDOVER.md` section 1) | 24 Nov 2026 | `WANTS.md` "Not wanted" 7 and 9 | Not stated |

#### 1c. On the exam

| Constraint | Exact words | Who | Date | File | Reason given |
|---|---|---|---|---|---|
| Held-back worlds 41 to 60 | "Sweeping a stated few inborn numbers one at a time on worlds 1 to 40 and checking on 41 to 60 is allowed". Then: "ranked by animal-days lived and nothing else, with worlds 41 to 60 held back." | Lead. Agent B had asked (its question 5c) whether such a sweep was allowed; Agent A had proposed keeping 25 to 60 back (`26-agent-a-plan.md` section 3) | 29 Nov 2026 (commit b43ceef, 20:30; commit 2561b36, 22:05) | `LOG.md` "Agent B's two pages and the lead's rulings", point 5; `ML-TASK.md` 4.4 | "How the list got its values is stated, and is not a search against the exam's measures on exam worlds." The same sheet still says in section 3: "**Worlds to build in:** any seed from 1 to 60" |
| Who picks the exam's worlds | "Twelve seeds and two changed worlds, chosen after hand-in by the outside reviewer." | Lead, after review four B6 | 28 Nov 2026 | `ML-TASK.md` sections 3 and 5 | Review four: a brain could be tuned on known seeds. The sheet does not say the twelve will be drawn from 41 to 60 |
| Sealed worlds 101 to 130 | "Seeds 101 to 130 stay unused until a final comparison." | Owner's ruling, written by the lead | 28 Nov 2026 | `PROGRAMME.md` section 0 item 5 | Not stated. Each builder's plan lists them as forbidden (`26-agent-a-plan.md` section 1; `26-agent-b-plan.md` section 1). Every outside review says it did not run them |
| The older seed split | "Training worlds 11 to 60. Checking worlds 61 to 100, used to compare brains; they have now been looked at, so they are no longer blind. Sealed worlds 101 to 130 ... Worlds 1 to 10 are for debugging and prove nothing." | Lead, under the owner's "approach this as serious research" | 28 Nov 2026 | `PROGRAMME.md` section 0a rule 2 | Not stated beyond the sentence |
| The contract is frozen | "**Frozen on the owner's word, 29 Nov 2026** ... From here on what crosses between a body and its brain (sections 1 and 2 ...) does not change." Owner: "I recommend freezing now. go with it" | Owner | 29 Nov 2026 (commit 7489576, 15:13) | `CONTRACT.md` header; `LOG.md` "The contract is frozen (29 Nov)" | `WORLD-AND-MEASURES.md` section 6a (owner, 28 Nov): "Building a pen, training in it, adding to the pen and training again throws away the training at every turn ... What is fixed is the contract, not the content." Left open on purpose: "what fills the watching block (1e, below), and the rules for handing a brain in (section 4)" |
| Predictions before runs | "write expectations down before running, so a mismatch is visible" / "**A question, a prediction and a stop line are written before a run** ... Misses stay in the log." | First the owner's wish to see what happened ("able to see the events and metrics to infer loops, problems", `STORY.md` section 10); the rule as written is the lead's, after the owner's "approach this as serious research" | 23 Nov 2026 (`CLAUDE.md`); 28 Nov 2026 (`PROGRAMME.md` 0a) | `CLAUDE.md` "Seeing what happened"; `HANDOVER.md` section 2; `PROGRAMME.md` 0a rule 1 | `PROGRAMME.md` 0a lists what was "not research" before it: one training run each, no spread, no floor or ceiling, "the measure was changed after seeing results". "A result that breaks one of them is reported as 'not yet a result'." Kept for the builders on 30 Nov as one of four fixed things |
| Stop lines | As above (rule 1). For a brain: "A failure is accepted only with its cause shown: which part failed, the measurement that shows it, at least three distinct remedies tried one at a time, and what would have to be true for the approach to work." | Lead | 28 to 29 Nov 2026 | `PROGRAMME.md` 0a rule 1; `ML-TASK.md` 4.5 | "'It does not work' is not an answer, and neither is a number that went up." |
| One change at a time | "**One change at a time.** When a brain improves, the changed settings are put back one group at a time". After E13: "One change at a time from here on, with no exception." | Lead | 28 Nov 2026 | `PROGRAMME.md` 0a rule 7; `LOG.md` E14 | E14: "E13 changed two things at once against PROGRAMME 0a rule 7" |
| Every result repeated | "At least five trainings from different starting draws. A claim is made about the spread of the five, never about the best one." Hand-in: "Its figures on the building worlds ... with spread over at least five independent makings." | Lead | 28 to 29 Nov 2026 | `PROGRAMME.md` 0a rule 3; `ML-TASK.md` section 7 item 2 | E1: one good training was reported as a win; two of four repeats then failed |

#### 1d. On machines and budgets

| Constraint | Exact words | Who | Date | File | Reason given |
|---|---|---|---|---|---|
| Each builder's budget | "Each agent: its own copy of the project on its own branch; one heavy job at a time, four threads at most; 30 hours of machine time in all, counted and reported. ... a brain that takes more than ten times that says so in its first two pages." | Lead | 28 to 29 Nov 2026 (commit 1e7143c gave the sheet "its worlds, scale and budget") | `ML-TASK.md` section 6 | Not stated. Behind it, the owner on 25 Nov: "**Usage matters.** On 25 Nov the owner asked why so much was being used" (`HANDOVER.md` section 2) |
| The second machine | "Owner's rule: each builder has one folder there and touches nothing else. Agent A: `D:\Work\fickle-lab\agent-a`. Agent B: `D:\Work\fickle-lab\agent-b`. They build here, copy the program and lists over, run at most 4 threads each at low priority, copy results back, install nothing, and empty the folder when done. Machine-hours on both machines count together; each builder's total rises from 30 to 45." | Owner (the folders rule and the offer of a teammate's laptop); the lead measured the machine | 30 Nov 2026 | `LOG.md` "A second machine for the builders' runs (30 Nov)" | The lead checked that the pen gives "the same three fingerprints as here ... so a run there is the same run" |
| Heavy jobs on the main PC | At most two heavy jobs (builds, browser test runs, renders, dev servers) at once across all sessions | Owner's standing instruction to every session on that PC; kept outside the repository | Not dated in what was read | The owner's own machine instructions (not a project file) | Not stated there |
| Still fixed for the builders after 30 Nov | "one heavy job, 4 threads, 30 machine-hours" (written before the 45-hour change the same day) | Owner's direction, written by the lead | 30 Nov 2026 | `LOG.md` "Owner's direction: the two builders decide their own designs" | One of four things that "stays fixed" |

#### 1e. On how the work is split between lead and workers

| Constraint | Exact words | Who | Date | File | Reason given |
|---|---|---|---|---|---|
| The lead thinks, workers build | "Keep thinking, planning, design and anything with stakes for yourself. Do not hand those to a smaller model." | Owner | 23 Nov 2026 | `CLAUDE.md` "How the owner wants work split" | "The cost the owner cares about is the lead's output volume." |
| Delegate the execution | "DELEGATE so you command the creative and the logic and the direction, not working like a labourer. Think yourself, execute with others." Written: "hand the building and running to a smaller model (Sonnet)" | Owner | 24 Nov 2026 | `STORY.md` section 10; `CLAUDE.md` | As above |
| Design choices are never a worker's | Owner: "you do the thinking work, don't ask an agent to do the thinking work". Written: "Rules, formulas' shapes, what a body or mind is made of: the lead writes them down first. A worker may pick data layouts and tune marked constants." | Owner | 24 Nov 2026 (commit fe34bd8) | `CLAUDE.md`; `HANDOVER.md` section 2 | Not stated beyond the quote |
| The creative side is the lead's | "I want the creative side of Fable, not any worker" | Owner | 23 Nov 2026 | `CLAUDE.md` | Not stated |
| Who does what in research | "The lead reads, designs, writes specifications and expectations, and judges. Workers build and run and report numbers." | Lead | 27 Nov 2026 | `PROGRAMME.md` section 2 item 7 | Not stated |
| The builders' first hand-in | "Its first hand-in, before any code, is two pages: what it understood, what it thinks we still have wrong, and its plan. The lead answers before it builds." | Lead, from the owner's idea of the exam | 29 Nov 2026 | `ML-TASK.md` section 4 | `ML-TASK.md` opening: "Om's idea: hand the brain to one or two agents the way a practical exam is set" |
| Builders are asked to design | "**where the agent sees a better design than the circuit above, it proposes it** in its two pages, with the reason and the evidence it would need. We want the research used and something of our own added, not the circuit copied." | Lead | 29 Nov 2026 | `ML-TASK.md` 4.3 | As quoted |
| Builders do their own reading | "A method that changes what a brain is made of still comes to the lead first; one that changes how an existing part learns may be tried as a remedy with a prediction." | Owner's direction, written by the lead | 30 Nov 2026 | `LOG.md` "Owner's direction: the builders do their own research" | Owner: "If they find something, they can connect it back because they can instantly apply it" |
| Builders decide their own designs | "This changes the rule that design choices are never a worker's, for these two builders only, on the owner's word. From now on neither brings a design change, remedy or plan to the lead" | Owner | 30 Nov 2026 | `LOG.md` "Owner's direction: the two builders decide their own designs; the lead stops gating" | Owner: "I don't want you to hold them because they are both Opus builders ... I feel like they're still working too slow." Lead: "asking for a hand-back and a ruling after every experiment put a wait into each step" |
| Reviewers stay apart | "Reviewers get a folder of their own, and the branch name is checked before each commit." | Lead | 29 Nov 2026 | `LOG.md` E34 and E35, "Housekeeping fault" | A reviewer had checked out its own branch inside the lead's folder, so four of the lead's commits went to the wrong branch |

### 2. Constraints already bent

Every case found in `LOG.md`, the builders' logs and the reviews where a constraint was relaxed,
excepted or broken, with its date and the reason written at the time. Grouped by the constraint.

#### 2a. On how work is split

| # | What happened | Date | Reason written at the time | Source |
|---|---|---|---|---|
| 1 | The exam asks the builders to propose designs ("asked for, not merely allowed"), with the lead ruling on each | 29 Nov | "We want the research used and something of our own added, not the circuit copied." | `ML-TASK.md` 4.3 |
| 2 | "Design choices are never a worker's" lifted for the two builders | 30 Nov | Owner: "they are both Opus builders ... they're still working too slow" | `LOG.md`, 30 Nov |
| 3 | Earlier the same day, the rule "A method that changes what a brain is made of still comes to the lead first" was written; the later direction supersedes it | 30 Nov | As in row 2 | `LOG.md`, two 30 Nov entries |
| 4 | `CLAUDE.md` says building is handed "to a smaller model (Sonnet)"; the builders are Opus sessions | 29 Nov | `WORLD-AND-MEASURES.md` section 7: "The first minds come from Om's own idea: one or two Opus agents" | `CLAUDE.md`; `WORLD-AND-MEASURES.md` |
| 5 | The lead's stop line for Agent B's second design ("fewer than 10 of 48 alive at day 40 ... and the design is dropped with no further remedy") became advice | 30 Nov, same day it was set | "The lead's earlier rulings on what to build next (the stop line on B's second design, the named fallback, the order of A's work) are advice." | `LOG.md`, 30 Nov |
| 6 | A builder used a private copy of the judge with prints added. Agent A: "Adding a print to `pen/src/judge.rs` in the worktree was refused by the permission system ... So I copied `pen/` to a private lab folder outside the repository ... added the print there only" | 29 Nov | Lead's ruling: "When the permission system refuses an action, you report it and stop on that point; you do not reach the same end another way. A modified copy of the judge outside the repo is that." Deleted on 29 Nov; prints from inside the brain's own file allowed until hand-in | `27-agent-a-log.md` (branch `brain-a`); lead's message in the session transcript |
| 7 | A reviewer worked inside the lead's folder; four commits went to the reviewer's branch and "reports said 'pushed' when it was not" | 29 Nov | Housekeeping fault, mended by separate folders | `LOG.md` E34/E35 |

#### 2b. On the inborn list and the physics-only list

| # | What happened | Date | Reason written at the time | Source |
|---|---|---|---|---|
| 8 | "Products, squares and reciprocals of inborn numbers are allowed." | 29 Nov | Agent A: "The 1/256 grid cannot hold small rates (a discount of 0.998 a minute does not exist)." | `LOG.md` "Agent A's two pages and the rulings" |
| 9 | Constants allowed in a brain's code beyond sizes: "plain arithmetic constants (0, 1, 2, a half, the 1 of the squashing function) and one division guard of 1/256 are allowed in code; minutes in a day and cells in a block are facts of the world and come from the inborn list" | 29 Nov | Agent B asked (its question 5a) | `LOG.md` "Agent B's two pages", point 5 |
| 10 | Numbers drawn at random do not count toward the 64, so a brain may carry thousands of drawn numbers (Agent B's fixed random layer of 128 units, its 64-unit reservoir) | 29 Nov | Review five B5 asked whether a fixed random piece is inborn; the lead ruled drawn numbers do not count | `ML-TASK.md` 4.4; `26-agent-b-plan.md` |
| 11 | Rules a builder added were turned into switch numbers on the inborn list. Agent A: "The six rules I added are now numbers on the inborn list, each with an 'off' (list lines 56 to 61)"; "the rest are switches at on" | 29 Nov | Following the lead's ruling that the rules go "on the item-5 list with what 'off' means" | `27-agent-a-log.md` "The lead's rulings on experiment 1" |
| 12 | The cap does not stop a table: "64 such numbers still hold about 770 bits, enough to pack a small table, so the cap narrows a cheat and does not rule it out" | 29 Nov | Review six B4 and its re-check | `ML-TASK.md` 4.4 |
| 13 | Physics-only list: first "the lead hands every agent the same list of the body's own numbers"; then "each agent derives its own list from that page alone and states how" | 29 Nov (both) | Agent A: "The physics-only list cannot be one list for two layouts" | `LOG.md` re-check decisions; "Agent A's two pages and the rulings" |
| 14 | The builders' physics-only lists hold numbers with no body meaning. Agent B: "Ten numbers have no body meaning ... They are set to 0, 1, 2 or a half." Agent A marks many of its entries "no body number" (among them the slow part's step, the chance of a random choice and the weight of the learned future). Both derive the length of a day, 1,440 minutes, from the body's resting rate ("basal 293 x 6.79^0.75 = 1,232 kJ a day over 0.856 kJ a minute = 1,440"), though the list may hold "nothing about ... its calendar" | 29 Nov | Ruling 9 above (minutes in a day come from the list) | `27-agent-b-log.md` "The physics-only list"; `27-agent-a-log.md` "The two inborn lists" |
| 15 | Breeding numbers outside the world was "ended, for every purpose" (`WORLD-AND-MEASURES.md` section 6) and "breeding on a score we write is ended" (`ML-TASK.md` 4.2). On 29 Nov inborn lists are set by selection: "a population of lists, each run on rotating building worlds (1 to 40), ranked by animal-days lived and nothing else" | 29 Nov | Owner: "even if at random ... some animal would live, right? Like they would get instincts when they reproduce". Lead: "This is not the breeding the sheet ended (thousands of weights on a score we wrote, E3): it is at most 64 numbers, ranked by living, with learning in life left on." | `LOG.md` "First results from both brains, and the owner's direction on instinct" |
| 16 | The owner's own ruling of 28 Nov: "**The judge must not count survival alone.** Counting only who is alive bred an animal that lies still all summer." Selection on 29 Nov counts animal-days "and nothing else" | 29 Nov | No reconciliation written | `PROGRAMME.md` section 0 item 3; `LOG.md`, 29 Nov |
| 17 | Agent B's memory keyed by an exact look (colour and smell) "is close to the 'rule that remembers which thing hurt' the sheet warns of. It is allowed as memory because it records every act and every reading alike and only feeds a read-out that is learned" | 29 Nov | As quoted | `LOG.md` "The lead's reading of B's design" |

#### 2c. On the exam

| # | What happened | Date | Reason written at the time | Source |
|---|---|---|---|---|
| 18 | Poisoned bite: harm per gram, then "one ordinary bite of F ... costs 0.15 of the damage that kills" | 29 Nov | Agent A: "If a bite costs less than its energy is worth, eating on is the right choice and the item marks it wrong." Lead: "**Right, and a fault of the item.**" | `LOG.md` "Agent A's two pages and the rulings" |
| 19 | Then "A poisoned bite costs 0.05" (after the builders had started) | 29 Nov | E39: the slow scripted learner failed ("24 animals dead of damage on day 46"). "So 0.15 is the lead's mistake in the other direction: it turns a test of learning into a test of learning at the first bite." | `LOG.md` E39, E40 |
| 20 | Change day of item 2: day 200, then "between day 180 and day 220", then "between day 40 and day 50" | 29 Nov | Agent B: a brain that cannot bank fat never reaches the change. Lead: "it ties the one test of learning to the one test that is mostly inborn." Builders built with the change at day 45 until E39/E40 | `LOG.md` third re-check; "Agent B's two pages", point 3; E40 |
| 21 | Pass line changed from "10 of the 12 worlds" to item 2's own rule ("at least 8 worlds count; five sixths of those are passed") | 29 Nov | Agent B: "Pass line and item 2 disagree." Lead: "Right; the pass line was not updated." | `LOG.md` "Agent B's two pages", point 1 |
| 22 | Item 2 rebuilt five times in one day (energy intake; then harmful take-ins; then version 3 with no reset; then version 3.1 reading the poisoned food's share), each after a reviewer or a run showed a brain that learns nothing could pass, or a learner could fail | 29 Nov | E31: "Energy taken in cannot see the avoiding of a harm." Third re-check: "Any control that puts a brain back in time while the world goes on can be noticed by the brain." Fourth re-check: "My sentence 'nothing that does not learn can pass' was false." | `LOG.md` E31 to E38 |
| 23 | The contract was "frozen" at 15:13 on 29 Nov. Afterwards: the hand-in rules of its section 4 changed in a merge (allowed by the freeze's own exception); the code file that holds the contract, `pen/src/boundary.rs`, changed so that the reasons check reloads a brain "under the name it was made under" (Agent A's point, "A fault in the hand-in machinery, not in what a brain is given"); its list of tools grew from 7 names to 11 (12 on the E41 branch, `research/30-e41-open-food.md`) while the frozen page still lists seven ("knower, finder, finder-learns, grazer, thrifty grazer, idler, sleeper; `TOOLS`"). The page says: "Where this page and the code differ, that is a fault." | 29 to 30 Nov | Tools were added as standing wrong answers and learners for item 2 (fourth and fifth re-checks) | `git diff 7489576 HEAD -- docs/CONTRACT.md pen/src/boundary.rs`; `CONTRACT.md` section 3 |
| 24 | The lead used the freeze to refuse a change: "No tallies print will be added to the judge or to the contract's trait: the contract is frozen." | 29 Nov | As quoted | Lead's message to Agent A (session transcript) |
| 25 | Held-back worlds already used. Review six ran on "worlds 2, 9, 19, 58 and 41 to 44" (before the hold-back existed). On 30 Nov both builders ran 41 to 46 at the lead's request ("Asked of A before the 160-day stage: the selected list with learning frozen from birth and with the list shuffled, on the same six worlds"). Agent A now writes: "Held worlds 41 to 46 have been used; 47 to 60 are untouched for the final report." Agent A's plan had said: "Seeds 41 to 60 untouched until the final list is reported on them." Agent B's prediction was "written for worlds 41 to 60 at day 40" and scored on 41 to 46 | 29 to 30 Nov | The lead wanted the selected lists checked for a packed habit | `research/25-review-six.md` header; `LOG.md` 30 Nov; `27-agent-a-log.md` "Where I am"; `27-agent-b-log.md` |
| 26 | The sheet still says "Worlds to build in: any seed from 1 to 60" (written 29 Nov, 00:56, commit 4a50497), beside "with worlds 41 to 60 held back" (22:05) | 29 Nov | None written | `ML-TASK.md` sections 3 and 4.4 |
| 27 | The earlier seed split was broken on the day it was written: "Checking worlds 61 to 100 ... have now been looked at, so they are no longer blind." | 28 Nov | As quoted | `PROGRAMME.md` 0a rule 2 |
| 28 | Selection results come from one making each (Agent A one run, Agent B one run), against "spread over at least five independent makings" | 30 Nov | "It is 9 animals of 48 in six worlds, so it is a direction, not yet a size." | `LOG.md` 30 Nov; `ML-TASK.md` section 7 |
| 29 | `research/28` (kept by the lead) still says Agent A's frozen-from-birth run was "not yet run". Agent A's log reports it run: "Frozen from birth the selected list does no better than mine frozen: everyone dies of thirst by day 2." | 30 Nov | Not a bend of a rule; the shared fact page is behind the builder's log. Builder's numbers, not rerun by the lead | `research/28` "What nobody has shown"; `27-agent-a-log.md` |

#### 2d. On predictions, stop lines and one change at a time

| # | What happened | Date | Reason written at the time | Source |
|---|---|---|---|---|
| 30 | E3's prediction was "written at generation 34, with its score then 0.26 and visible to me: that is a weakness of this entry" | 28 Nov | Started before the log existed | `LOG.md` E3 |
| 31 | E17's prediction was "written after the worker was started but before any result"; the stricter count "was chosen after seeing both numbers, which is the weak way round" | 28 Nov | "it changes no figure but the random one's, and the outside reviewer is asked to attack it" | `LOG.md` E17 |
| 32 | E13 changed two things at once (reach and the knower's yielding rule), which hid an oracle | 28 Nov | Admitted in E14: "E13 changed two things at once against PROGRAMME 0a rule 7" | `LOG.md` E14 |
| 33 | E18's stop line said a failed fat limit "goes back to paper, not to a second trial"; E22 ran the same value (0.2) again on the merged program ("I am not allowed a second value: 0.2 came from paper"). Review five: "a number (0.2) that nobody derived, and held to that number as if it came from paper" | 29 Nov | E18 ran on the old list order, which "starves a finder of fresh food" | `LOG.md` E18 to E20, E22, "Review five" |
| 34 | E22's adoption rule was written "beside my own prediction that it would fail" (review five) | 29 Nov | Withdrawn by the lead | `LOG.md` "Review five, and what is done about it" |
| 35 | The admission rule "the restless finder loses at least two" was kept at eight animals and dropped at six after it could never hold at six. Review six C3: "It is the shape of a test changed where it failed." | 29 Nov | "The exam's bar is read at eight animals, where the scale tells the tools apart. Six is run and reported and carries no bar." | `LOG.md` E23 to E25 decisions; `research/25` C3 |
| 36 | E10's stop line was reached (grazer 0 alive, not 4 or more); its stated consequence was that the food changes "are reconsidered before they are built". The lead's reading in the same entry: "The paper's food change stands and is built next" | 28 Nov | "the long hard season does kill the grazer, but for a poor reason, the script's own restlessness" | `LOG.md` E10 |
| 37 | Agent B wrote "the rule of three failed remedies makes this a failure report; I stop here", then built a fourth design after the owner's direction | 30 Nov | "The owner's direction (30 Nov): decide, build, measure, move on" | `27-agent-b-log.md` |

#### 2e. On the world's own laws and the simulation rules

| # | What happened | Date | Reason written at the time | Source |
|---|---|---|---|---|
| 38 | Law 6 ("The hard season outlasts the body's reserve, so lying still cannot carry an animal through it") is false in the exam world, and the exam world was kept. "A body may hold 163,775 kJ of fat: 133 days of rest against a 50-day hard season." | 28 to 29 Nov | "Law 6 will be made true from one sum worked on paper ... in the world family. It is a world setting and does not touch the contract." The sheet says the hard season "is not a test" | `LOG.md` "Review four", E22, "Review five"; `ML-TASK.md` section 3 |
| 39 | Law 8 says "The program must match the paper within a tenth before any run is read". In E11 the paper said the ground carries about 8 grazers and the program about 4; walking 210 minutes on paper, 550 to 690 in the program. "`HAND-DAY.md` is corrected on this." | 28 Nov | "Finding costs three times what gathering does." | `LOG.md` E11 |
| 40 | "Every trait has a cost": tiredness and loneliness "change nothing in the body" (law 3). Mended: tiredness given a cost, loneliness removed | 28 Nov | Law 3 | `WORLD-AND-MEASURES.md` law 3; `LOG.md` E15 step 2 |
| 41 | "No hard caps": the contract caps what a body attends to ("When more than 24 things lie within reach the list is cut ... the number 24 is a choice"), tiredness is held at 1, inborn numbers are held within -8 and 8 and capped at 64 | 28 to 29 Nov | Listed under "Known limits of version 2, kept on purpose" | `CONTRACT.md` sections 1b, 1d, 4, 5 |
| 42 | "Rules read properties, never names": the old mind's inborn entries keyed on smell number 2 (review 21: "a name by another door"); the knower's yielding rule read "the place of every animal in the pen" (E13, withdrawn); the scripted sleeper read a world constant directly (`crate::world::CAL_A`, review six A1) | 28 to 29 Nov | Removed (law 7), withdrawn (E14), and the tools moved behind a named list | `research/21`; `LOG.md` E13, E14; `research/25` A1 |
| 43 | "Repeatable": in the old pen, "with the act log on, the network mind lives a different life (water hardness reaches it only while the log is open)" | 28 Nov | Found by a builder; "E4 and E4b's life-reports are void" | `LOG.md` E8 |
| 44 | `WORLD-AND-MEASURES.md` stage A is "done when ... **Om has watched all four**"; section 5 item 7: "No stage begins before the replay of the stage before has been watched." The same page, section 6a: "Om does not need to watch runs." `LOG.md` has no entry saying the owner watched a replay; E9: "Not verified at the time of writing: the replay page in a browser." | 28 Nov | None written | `WORLD-AND-MEASURES.md` sections 5, 6a, 8; `LOG.md` E9 |

#### 2f. On budgets

| # | What happened | Date | Reason written at the time | Source |
|---|---|---|---|---|
| 45 | Machine-hours per builder rose from 30 to 45 | 30 Nov | A second machine: "Machine-hours on both machines count together" | `LOG.md`, 30 Nov |
| 46 | Agent A's brain runs "about fifteen times a scripted animal" against the sheet's ten | 29 Nov | Allowed if said: "noted as said" (lead's message) | `ML-TASK.md` section 6; lead's message to Agent A |

Builders' own use as reported, not checked by the lead: Agent A "about 5.8 of 45 hours"
(`27-agent-a-log.md`, "Where I am"); Agent B "about 4.8 of 45 hours" (`27-agent-b-log.md`,
updated 30 Nov 01:55).

### 3. Rulings on what counts as hand-written behaviour

#### 3a. Call one: a drive that always wants more reserve (and the "inborn autumn appetite" before it)

The question: may a newborn be born wanting to fatten far past comfort, when no first-year
experience could teach it that a fifty-day hard season is coming?

**The first form, 27 Nov.** `PROGRAMME.md` section 4: "Day length drives targets for fat and coat.
This is the inborn autumn appetite." `PLAN.md` build 1 also lists "an inborn autumn appetite".
`LOG.md` E7 (28 Nov), on the fat target climbing about 3,000 kJ a day in autumn: "Real animals do
eat hard before winter, so this may be right; it is a second question and is not changed here."

**Against it, 28 Nov.** The second outside review (`research/21`), listing "Where behaviour is
still hand-written": "The body's own targets: fat target rising 3,003 kJ a day in autumn ... the
inborn 'autumn appetite'. This is behaviour pressure written into the body, and it is what pins
hunger at 1." Law 4 of `WORLD-AND-MEASURES.md`: "Hunger stuck at its top for weeks, from a fat
target that climbs by itself, goes." E15 step 2: "the climbing autumn target is out of them".

**The cheat it opens.** Review five (`research/24`): "Plain food, water, and lying still when the
days shorten ... the third is one inborn number on the inner day length." Review six's table of
cheats: "A hand-written habit (rest in the hard season by day length). Item 5 by reading". The
contract itself says the day-length sense "is a date in all but name" (`CONTRACT.md` section 5).

**The builders ask, 29 Nov.** Agent A: "No animal can learn of the 50-day fast before it comes ...
The only way to prepare in a first life is a drive that values reserve with no ceiling. I count
that as an inborn drive weight, not a written behaviour; please confirm." Agent B: "whatever lives
to day 160 was born wanting to fatten far past comfort ... **Ruling wanted now:** is that drive
shape 'written in by hand' under item 5? If so, no learner meets the survival clause."

**The ruling** (`LOG.md` "Agent B's two pages", point 2): "a drive that always values more
reserve, less each time, with no calendar and no thing of the world in it, is an inborn number's
shape and is allowed. It goes on the item-5 list, the lead switches it off and reports what it was
doing. Fattening keyed to the calendar or to a thing is not allowed."

**What followed.** Agent A's item-5 list: "the drive shape 1/(distance to the line) with reserve's
line at 0 and no ceiling (ruling 5)". Agent B's physics-only list, place 0: "0: the reserve always
pays, less each time (ruling 2)". Selection then moved Agent B's reserve set-point "0 -> 0.23
(wandered 0.08 to 0.34)" (`27-agent-b-log.md`). Almost no untold animal has reached day 110 with
either drive: Agent A, over its 110-day selection stage, "of 720 animal-lives ... 2 reached day
110" (`27-agent-a-log.md`; builder's numbers).

#### 3b. Call two: inborn leanings set by selection

The question: when the inborn list is bred on survival, is what it ends up holding a starting
point for learning, or a habit packed in by breeding?

**Before.** The owner, 27 Nov (`BRAIN.md`): "Now: the lead writes the inborn links by hand ...
Later, when breeding is sound: the same inborn links are numbers in the genes ... what is learned
every generation slowly becomes inborn. Nobody codes this". `WORLD-AND-MEASURES.md` section 6 (28
Nov): "Breeding settings outside the world on a score the lead wrote is ended, for every purpose."
`ML-TASK.md` 4.2: "Breeding alone, with a few dozen animals, does not search thousands of weights;
and breeding on a score we write is ended." `PROGRAMME.md` section 0 item 3 (owner, 28 Nov):
"Counting only who is alive bred an animal that lies still all summer." `WANTS.md` not wanted 7:
"Knowledge passed in the genes that could only be learned."

**What forced the question, 29 Nov.** "Agent B, one year, 12 worlds, physics-only list: 0 of 96
alive at day 160 ... Agent A, 30 days ... 36 of 96 alive with its own list ... 6 of 96 with the
physics-only list ... What a newborn needs is inborn leaning, and both agents were setting it by
hand or a small sweep." (`LOG.md`)

**The owner** (session transcript, 29 Nov, 22:04 India time): "Because I mean, even if at random,
okay, like some animal would live, right? Like they would get instincts when they reproduce and
stuff, okay. If we have only less number of animals alive, maybe we could increase the number of
animals we do, or increase the scale so the probability favors us if we can't improve the
mechanism."

**The ruling** (`LOG.md`): "Adopted. ... This is not the breeding the sheet ended (thousands of
weights on a score we wrote, E3): it is at most 64 numbers, ranked by living, with learning in life
left on. It does not mend a mechanism, and both agents still owe their measured causes first."
"What the lead will look for after selection: a list that keeps animals alive by making learning do
nothing (run with learning frozen from birth), and what each group of numbers moved to."

**The results, and the disagreement over what they mean** (builders' numbers, not rerun by the
lead):

| | Agent A (`LOG.md` 30 Nov) | Agent B (`LOG.md` 30 Nov) |
|---|---|---|
| Alive at day 40 of 48, held-back worlds 41 to 46, selected list | 30 | 29 |
| Body numbers only | 3 | 3 |
| Selected, learning frozen from birth | "everyone dies of thirst by day 2" (`27-agent-a-log.md`) | 0 |
| What selection moved | "toward moving less (129 to 372 minutes a day against 484)"; "Damage deaths rose from none to 8 of 48" | "shortened the look ahead from 6 hours to 42 minutes and the fading trace from 10 minutes to 1"; act priors "rest +0.78, take in +0.72, approach +0.52 ... move on -1.15" |

Agent B on its own selected list: "A packed habit: take in and rest are favoured before anything
is learned, roaming is held down." The lead on the same list: "For B's brain it is not a packed
habit: frozen from birth, none lives. Selection and learning in life are both needed." Agent A on
its list: "So selection tuned a learner and packed no habit". The lead adds: "Where a brain's way of
looking ahead is faulty, selection removes the looking ahead. So a selected list can hide the fault
the exam's later items will find." And: "What it does not show is whether selection tuned a learner
or packed a habit, and 40-day lives reward not dying, not laying up fat."

#### 3c. Call three: hand-fed instincts keyed on a look (the old mind's inborn entries and the instinct tree's "born links")

The question: is "approach and eat what smells like this" a piece of physics a body could be born
with, or knowledge of the world written in by hand?

**For, 27 Nov.** The owner (session transcript, 27 Nov, 00:47 India time): "when we initiate a new
agent which has at least the few links of that, so that it could actually learn something new. And
this is how basic instincts are born ... Right now we could model them and feed the basic instincts
and see how it works, like keep that constant and let it flow." `BRAIN.md`'s first hand-fed list:
"sweet smell: approach, take in. Bitter taste: spit out. Pain on contact: let go, withdraw." The
lead drew the line in `PROBLEM.md` section 13.2: "an instinct may say 'sweet smell: approach, take
in', but never 'this limb is for digging'. Inborn links attach senses to the primitive acts, not
parts to purposes." `CANDIDATES.md` 3.4, inborn link 1: "What was eaten is blamed for sickness that
comes later ... This is the long-delay food aversion real animals are born ready for; without
something like it no learner links a meal to an illness hours on." `CANDIDATES.md` section 21, on
why the reckoning brain C7 failed and the instinct tree C3 did not: "**A reckoning mind needs born
values good enough to live on from the first hour**, which is the instinct tree's content."

**Two outside reviewers disagree, 28 Nov.** The first (`research/20`): "The old mind's four inborn
entries are keyed on sensed properties, not names. Boundary minds get no names or ids." The second
(`research/21`): "Inborn entry: take in anything smelling 2 eases energy (mind.rs:411-414). In the
pen smell 2 is 'sweet pulp' only (materials.rs:121). The inborn knowledge is a name by another
door: a world-side number 2 chosen by the lead stands for 'this one fruit'." And: "These are four
named behaviours, keyed by numbers instead of names."

**The ruling, 28 Nov.** The owner: "you're not trying to handwrite rules, right? That will not work
that much". `PROGRAMME.md` section 0: the instinct tree "(C3 to C3d; kept in the code only as a
yardstick)" is retired. Law 7: "The four inborn beliefs keyed on 'smell number 2' go." Since then
looks are dealt afresh per world, so a look-keyed instinct cannot carry between worlds (`LOG.md`
E15 step 3).

**The same question in its later form.** The capability inborn link 1 gave by hand (tie a harm to
what was eaten) is what item 2 now tests. Review six: "a hand-written reflex 'after one damaging
bite refuse that thing' (state saved) passes with 59 exactly like the scripted learner. That is a
genuine learner of one material; item 5 cannot call it hand-written because it is what the learner
does." The lead (`LOG.md`, third re-check): "A reflex written by hand ('leave a thing after one
harmful bite') does pass; that was true of every version, and is what the lead's reading of the
code (item 5) is for." The sheet: "A hand-written rule that remembers which thing hurt would show
the same, and item 5 reads for it."

#### 3d. Other rulings of the same kind, briefly

| Case | Ruling as recorded | Source |
|---|---|---|
| Agent A's six added rules (water counts nothing under one drink of debt; a bonus for unmet places that grows with need; walks two blocks out; a place valued by what it promises; value per minute; an approach valued with the take-in it allows) | Lead: "The rules you added are behaviour fixed by the author, and several are close to a script ... All go on the item-5 list with what 'off' means." Not forbidden. Agent A's ablation: without value per minute, or without the approach-with-take-in rule, "1 animal in 96 lives to day 30" (39 with all on). `research/28` item 7: "Both are structure written by the author." | Lead's message (transcript); `27-agent-a-log.md`; `research/28` |
| Agent B's memory keyed by exact look | Allowed as memory (section 2b, row 17). The lead asked for a run with the read-out's learning stopped at the change "to show which of the two carries the avoiding" | `LOG.md` "The lead's reading of B's design" |
| The told finder and the other tools | They read the world's truth and minute; "they are a scale, and their code may not be copied into a brain. A brain inside the contract knows less than the finder, not more." E14's "knower that lives inside the contract" was withdrawn in E21: "They are tools on a named list; they are not 'inside the contract' and the pages no longer say so." The learning finder used to set item 2's standard "carries its own copy of what each material does when taken in, made at birth" (E31). E41 (cut off, no numbers) tests a told finder limited to one-act foods | `ML-TASK.md` section 3; `LOG.md` E14, E21, E31, E41 |
| Act priors per act number (Agent B) | "a prior per act number (up to 10, zero in the physics-only list). None keyed to a look or amount band". No ruling on them is recorded; selection set them (section 3b) | `26-agent-b-plan.md` |
| Constants in a brain's code; minutes in a day | Allowed (section 2b, row 9) | `LOG.md` "Agent B's two pages", point 5 |
| A drive whose straight-line parts are new inborn numbers (Agent B, 30 Nov: "a straight-line part of the thirst and reserve drives, zero in the body-numbers list") | Decided by the lead as part of B's selection | `LOG.md` 30 Nov |
| Judging a food never met by its amounts | "Not added as a bar in this round: no scripted animal exists to show such an item works ... It goes to Later" | `LOG.md` "Agent A's two pages and the rulings" |

---

## Reading

What the writer makes of the record above. None of this is in the record.

**Where the constraints come from.** The simulation rules (no dependencies, repeatable, no
platform randomness, no `sin` or `exp`) were written by the lead on the first day, 23 Nov, as
engineering rules; only "quantities, not types" traces to the owner's own words. The rules on what
a brain may be born with were all written between 28 and 29 Nov, in answer to outside reviews, and
the figure 64 has no recorded reason. The rules on the exam were rebuilt many times inside one day
(29 Nov). The owner's own contributions are fewer and broader: "instincts are data, never rules",
"you're not trying to handwrite rules", freeze the contract, select on survival, builders decide
their own designs. Most of the precise lines are the lead's, set under review pressure.

**How much has bent.** Forty-six cases are listed. Many are honest mends of the lead's own errors,
recorded with their reasons, which is what the method asks for. The pattern that matters more is
that three rules close to the owner's central worry (no breeding on a score we write; no counting
survival alone; design choices never a worker's) were each relaxed within days of being written,
all three on the owner's own word. Seven of the twenty held-back seeds (41 to 46, and 58) have
already been run by a reviewer or a builder before any hand-in, and the sheet still contradicts
itself on which seeds may be built in. The frozen contract's page and its code now differ on the list of tools, which the page itself
calls a fault.

**Why these three calls.** The writer picked the three where the record shows people who should
know disagreeing, or the same person ruling both ways:

1. The reserve drive. The builders said without it no learner can pass; the reviewers named its
   calendar form as a cheat; the lead allowed the uncalendared form while handing every brain a
   sense the contract itself calls "a date in all but name". Nothing in the rule stops selection
   from setting a weight on that sense; the item-5 reading is the only guard, and it has not
   happened yet.
2. Selection. The owner asked for it; it contradicts two earlier written rules (one the owner's
   own); the builder and the lead describe the same selected list in opposite words ("a packed
   habit" against "not a packed habit"); and the test the lead chose (freeze learning from birth)
   shows that learning is needed, not that the list holds no knowledge of this world.
3. Look-keyed instincts. Two outside reviewers read the same code and disagreed. The owner first
   asked for hand-fed instincts, then ruled against hand-written rules. The lead's own record says
   a reckoning mind "needs born values good enough to live on from the first hour", and two days
   later both builders found exactly that. Its modern form, the one-bite reflex, splits the lead
   and the last reviewer: the reviewer says item 5 cannot call it hand-written, the lead says item
   5 is there for it.

Agent A's six rules came close to the three: the lead called several "close to a script" yet let
them stand, and two of them carry nearly all of that brain's survival. They were not picked
because nobody argued the other side in the record; the lead allowed them without dissent and
deferred the question to item 5.

**What the writer cannot tell from the record.** Whether item 5, as "the lead's reading", can
settle any of these calls. Every hard call above is pushed to it, and it has no measure, no
threshold and no worked example.

---

## Not known

| Question | Where looked | What would answer it |
|---|---|---|
| Why the cap is 64 and not some other number | `ML-TASK.md` history (commit 47d88b0), `LOG.md` "Review four", `research/23` B2, `research/24` B5 | The lead's reason, asked directly; or a run of the same selected list cut to 32 and 16 numbers |
| Who first said "every trait has a cost" and "no hard caps" | `DESIGN.md` history (commit b19bec1), `STORY.md` | The 23 Nov session transcript, searched for those phrases |
| Whether the exam's twelve worlds will come from 47 to 60, from 41 to 60, or from any seed | `ML-TASK.md` sections 3, 4.4, 5 | A written decision by the lead before hand-in |
| Whether the owner has watched any replay, as stage A requires | `LOG.md` (searched "watched", "replay") | The owner, or the session transcripts searched for a replay link sent to him |
| Whether the frozen page or the code is right about the list of tools | `CONTRACT.md` section 3; `pen/src/boundary.rs` | A mend to one of them, logged |
| Whether a selected list holds knowledge of the building worlds (a table) rather than leanings | `LOG.md` 30 Nov; both builders' logs | The shuffled, all-zeros and halved-list runs the sheet names, and the table search of item 5, on worlds 47 to 60 |
| Whether any selected list puts weight on the day-length sense | Builders' logs list moved numbers only for their own brains | The item-5 switch-off of the reserve drive and of any number reading day length |
| Whether "one heavy job at a time" was kept while Agent B ran selection and built a new brain at once (30 Nov) | `27-agent-b-log.md` "The owner's direction (30 Nov)" | The machine's process records for that time, or the builder asked |
| How item 5 will be scored for Agent A's six rules and the reserve drive | `ML-TASK.md` section 5 | The lead's written reading at hand-in |
| The owner's view on review six's measurable rule for item 5 | `LOG.md` review six decisions (B6 not mentioned) | The owner asked |
