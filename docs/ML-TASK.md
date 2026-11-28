# The brain as a machine-learning task (draft, 28 Nov 2026)

Om's idea: hand the brain to one or two agents the way a practical exam is set. A statement, the
data, a required kind of approach, and a required report; the agent builds, trains, checks and
improves by itself, and reports what it cannot do. The lead owns the statement, the judge and the
final exam; the agent owns everything inside the model and its training.

**Not to be started before** the independent review reports (`pen/out/review/REVIEW.md`) and the
judge and world are mended on its findings. Sections marked (after review) are filled in then.

## 1. The statement

An animal in the pen decides about 570 times a day. At each decision it is given what it senses
(its seven needs, nine inner senses, up to nine things nearby, and the acts its body can do now)
and must pick one act. The world then says what happened. Build a brain that picks acts so that
animals live the year in good condition, among eleven others, in worlds it has not met.

## 2. What is fixed (the agent may not change it)

- The world, the body, and the boundary between them and the brain (`Senses`, `Choice`,
  `Outcome` in `pen/src/boundary.rs`). The brain gets nothing else.
- The judge and its worlds (after review).
- The core's rules: repeatable (seeded draws only), no outside libraries, only + − × ÷ sqrt min
  max abs, state saved and loaded, no reading of names.
- If the agent believes the world or the judge is wrong, it stops and reports. It does not work
  around it.

## 3. The data

- **Recorded lives.** Rows from lives already lived by the old mind: what was sensed, what was
  chosen, what happened. About 410,000 rows per pen-year. Meals are about 4% of rows and drinks
  about 0.06%, so the rare rows are the ones that matter. Split by world: training worlds 11 to
  60, checking worlds 61 to 100. (The export command is to be built, after review.)
- **Live worlds.** The agent may run its brain in the pen on training and checking worlds as
  often as its budget allows.
- **Sealed worlds** 101 to 130 are refused by the program for the agent's runs (guard to be
  built). Only the lead runs them, once, at the end.

## 4. The required approach (one per agent: the "class" the exam belongs to)

Each agent is handed the whole of our thinking, not a one-line label. It must read, before it
writes anything: this file; `docs/research/18-brain-as-circuit.md` in full (section numbers below
are that file's); `docs/research/09`, `11`, `13`, `15`, `16` for what 18 points back to;
`docs/CANDIDATES.md` 35 to 37; `docs/LOG.md` in full, the withdrawn and failed entries most of
all; `pen/src/mind.rs` (the old mind, the mark to beat) and `pen/src/net.rs` (our failed first
network); the independent review. Its first hand-in, before any code, is two pages: what it
understood, what it thinks we have wrong, and its plan. The lead answers that before it builds.

### 4.0 The design both agents work inside: the brain as a circuit

The brain is a circuit of parts with one job each (`research/18` ending (i) gives the evidence
for each option):

1. **Body sense.** The seven needs and nine inner senses arrive as input on every decision. They
   are not learned. A learner with state also needs its own last act and a few steps of body
   history; body readings alone failed in the one study that tried (18 §1.4).
2. **Drive.** One discomfort figure from the needs, with inherited weights (need as the source of
   reward: 18 §1.1 to 1.3; note that the source paper assumes the body is known exactly and never
   has more than one need, so seven needs are our own ground).
3. **Predictor.** For an act on offer: what will it do to each need. Learned in life from the
   world's own answer.
4. **Short state.** What I was doing and what just happened. A fixed random recurrent piece with
   a trained read-out costs about a fifth of a GRU at the same size, and its memory is bounded by
   its unit count (18 §4.1, 4.6); memory held in changing links survived a changed world where
   memory held in activity did not (18 §4.5).
5. **Long memory.** Places and striking events, written once on surprise, beside the slow
   learner (18 §3.3, 3.4), with the warning that such a store can run away with the animal and
   by design chases risk.
6. **Chooser.** Picks the act; a few inborn reflexes may bypass it.
7. **Inborn part.** Starting beliefs, drive weights, learning speeds: set by inheritance, not by
   the agent's hand in the form of behaviour rules (18 §5).
8. **Learning signal.** Surprise (I guessed wrong) and relief (a need fell), sent to the parts.

Each agent replaces one part with something learned and keeps the rest as given, so that its
result can be read. An agent that wants to change a second part asks first.

### 4.1 Agent A: the predictor (part 3), learned from data

**The task.** Given the row for one option (needs, inner senses, the act, the part that does it,
what it holds, the target's properties), predict what the mind's own learning takes as the act's
effect on each need. Exactly what that target is must be taken from the code (`act_effects` in
`mind.rs`: the change in the unheld energy and water need with the resting cost taken off, and
the rest as written there), not from this sentence.

**What we already know, so it is not rediscovered:**
- Our first attempt (`net.rs`, CANDIDATES 37, LOG E4) kept almost no animal alive where the table
  keeps 5 to 10. Why is not known: the error figure we used to judge it was unsound (LOG E7).
  The diagnosis runs (E4b) will be in its hands.
- Suspects, each to be tested alone: it learned toward the change plus the look-ahead and not the
  bare change; its store was replayed evenly; its wish to try things was tied to an error that
  never fell; inputs for colour and smell enter as bare numbers though they are kinds.
- The data is skewed: meals are about 4% of rows, drinks about 0.06%. An even learner will fit
  resting and walking and lose the rows that decide life (18 §3.1, 3.2: replaying half rewarding
  and half ordinary moments learned ten times faster; prioritised replay halved learning time).
- A learned predictor misses the small, rare and sudden, and a chooser trained on it exploits its
  mistakes: one agent scored 2,086 inside its model and 193 in the real task, below random
  (18 §2.1, 2.3). Short look-aheads restarted from real remembered states, and several predictors
  whose disagreement marks where not to trust them (18 §2.5), are the known remedies.
- The table is not a weak baseline. It keeps five grains of detail, starts from four inborn
  entries, and forgets nothing rare. A network has to earn its place by generalising to things
  the animal has not met, which the table cannot do. That is the property to demonstrate.

**Stage 1, offline, must pass before stage 2.** On the recorded lives, split by world:
- error on held-out worlds for every need, reported for all rows and separately for meals,
  drinks, harmful acts and handling acts;
- against three marks: always guessing no change; the table's own belief on the same rows; the
  four inborn entries alone;
- a generalisation test the table cannot pass: hold out one food kind entirely in training and
  report the error on it.
Stage 2 is not begun until the network at least matches the table's belief on the rare rows.

**Stage 2, in the pen**, learning as it lives, with the chooser as given.

### 4.2 Agent B: a policy with state (parts 4 and 6), learned by reward

**The task.** A network that carries a small state between decisions and scores the options on
offer itself. Reward is the fall in discomfort (the old mind's own measure, with the inherited
weights), so no behaviour is rewarded by name.

**What we already know:**
- A small stateless network bred from nothing on a score of our making reached 0.6 to 0.77 on
  that score and kept no animal alive (LOG E3). It could also not handle food: it chose among
  five simple options. Agent B's network must choose among all the acts the body offers.
- Breeding alone searches thousands of weights with a few dozen animals. Learning within a life
  is required here, and inheritance sets where it starts (18 §5.1, 5.2: learning in life mostly
  cushions mutation, and animals bred with learning did poorly when it was switched off; both
  are to be measured, not assumed).
- Training a recurrent piece online without unrolling time is its own problem (18 §4.4); the
  cheap route is a fixed random recurrent piece with a trained read-out, trained by recursive
  least squares since plain steps are too slow (18 §4.1).
- Reward is sparse and late: a walk to food pays minutes later, getting wet costs an hour later.
  Traces that carry credit back are part of the task, not an extra.

**Stage 1** is a learning curve in a small pen with food in reach, to show that reward moves the
choice at all, before any year-long run.

### 4.3 What the agent is free to choose

Sizes, how inputs are scaled and coded, the learning rule, how rare events are kept, the
training schedule, and any diagnostic it needs. It writes down each choice and what it tried
instead.

### 4.4 What counts as an answer

"It does not work" is not an answer, and neither is a number that went up.
- A weak first version is expected and is not the hand-in. The hand-in is the best version after
  the budget is spent, with the path that led to it.
- A failure is accepted only with its cause shown: which stage failed, the measurement that
  shows it, what was tried against it (at least three distinct remedies from section 4.1 or 4.2,
  each alone), and what would have to be true for the approach to work.
- Every stage has its marks to beat written above. A stage that does not beat them is reported
  as that, with the gap in numbers.
- A success is accepted only with the checks of section 7 and a run by the lead on the sealed
  worlds.

## 5. The target (after review)

More than "alive at winter's end". To be set with the floor (trivial brains) and the ceiling
(an all-knowing scripted animal used only as a measure), and the old mind as the mark to beat.

## 6. The budget

A stated number of hours and of training runs per agent; at most one heavy job per agent at a
time. Each agent works in its own copy of the project on its own branch.

## 7. What is handed in

1. The model and the exact commands that train it from nothing.
2. A comparison table on the checking worlds: floor, old mind as written, old mind bred, its own
   model; each with spread over at least five trainings.
3. Learning curves, and for Agent A the offline error table.
4. Cost: time per pen-year against the old mind, and total compute used.
5. A log of every attempt, the failed ones included, and what each change did.
6. What it changed in the design between its first and last version, and why.
7. Anything it found wrong or could not do.

The lead then runs the sealed worlds, reads the code, and reports to Om.
