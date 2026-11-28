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

- **Agent A, a learned predictor.** A network that learns from the rows what an act will do to
  each need, used by a fixed chooser. Stage 1 is offline, on the recorded lives, and is reported
  like any supervised task (error on held-out worlds, overall and for rare rows). Stage 2 puts
  it in the pen, learning as it lives.
- **Agent B, a learned policy with state.** A network that carries a small state from one
  decision to the next and picks the act itself, trained by reward (relief of need) within and
  across lives.

Within its approach the agent chooses sizes, inputs' scaling, the learning rule, how rare events
are kept, and the training schedule.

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
