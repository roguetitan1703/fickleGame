# The brain as an exam (draft 2, 28 Nov 2026)

Om's idea: hand the brain to one or two agents the way a practical exam is set. A statement, a
world to work in, a required kind of approach, a required report; the agent builds, checks and
improves by itself and reports what it cannot do. Draft 1 fixed the old pen and its judge and
gave recorded lives of the old brain as data. Both are withdrawn: a scripted grazer matches
every brain trained in the old pen (`LOG.md` E9), and those lives are of an animal resting 93%
of its time. This draft sets the exam against `WORLD-AND-MEASURES.md`.

**Starts when** the fourth outside review of the world, `CONTRACT.md`, the measures and this
page is answered and the contract is frozen. Not before. Where this page and `CONTRACT.md`
differ, `CONTRACT.md` wins.

**Not yet fit to hand over** (review four, `research/23`): it waits on contract version 2 and
on the world experiments E18 to E20. Sections 2 and 3 are then rewritten from `CONTRACT.md`
and the new scale. What review four changed is in section 8.

## 1. The statement

Build a way of learning, with a small set of inborn numbers, that an animal carries through
its life. Put in a world it was not built in, the animal must come to live there by what it
finds out, and must recover when the world's rules change. It is never trained on a world: if
it has to be built or tuned again for a new food or season, it has failed.

## 2. The contract (frozen at the end of stage A)

- **In, at each decision:** the body's readings as plain amounts (reserve, water, damage, cold,
  fullness, tiredness), a few inner senses (light, own motion, what each part holds), the
  things perceived, each as a row of amounts (size, distance, hardness if touched, colour,
  smell, wetness, motion), and the acts the body offers now.
- **Out:** one act.
- **Back:** what happened in the body and to the thing.
- Nothing carries a name or a kind. No reward is given: what counts as good is the brain's own
  to form from the body's readings, starting from its inborn numbers.
- The brain's state is saved and loaded with the world; all chance comes from the world's
  seeded draws; only + − × ÷ sqrt min max abs; no outside libraries.
- The agent may not change the world, the body or the measures. If it believes one of them is
  wrong it says so with evidence, and that report is wanted, not penalised.

## 3. What the agent works with

- **Worlds to build in:** world A with every setting on (`CONTRACT.md` gives the command), six
  or eight animals, two years (320 days), seeds 1 to 60. The agent may run its animal in them
  as often as its budget allows, and record anything. Seeds 61 to 100 are the lead's for the
  exam; 101 to 130 stay sealed.
- **Changed worlds it may use:** the six the lead wrote (`--change looks | harm | harm-stand |
  early | move | root`), since they are in the code and cannot be hidden.
- **Changed worlds it never sees:** written by an outside reviewer after the brain is handed
  in and frozen, using only settings of the world and nothing that alters `CONTRACT.md`. They
  do not exist while the agent works.
- **The scripted animals** and their figures, as the scale its own figures are read on
  (`LOG.md` E14 to E17). Over two years: a restless finder (knows every rule, only what it has
  perceived) holds 4 animals steadily, 6 with falling reserve, 8 not at all; a patient finder
  holds 6 gaining and 8 falling; the oracle holds 12 for a year. Random, idler and grazer all
  die. They are measuring tools, not marks to imitate, and their code may not be copied into a
  brain: a brain is never told a rule of the world.

## 4. The required approach (one per agent)

Each agent is handed the whole of our thinking. Before it writes anything it reads: this file;
`WORLD-AND-MEASURES.md`; `research/18-brain-as-circuit.md` in full (section numbers below are
that file's) and `research/09`, `11`, `13`, `15`, `16`; `LOG.md` in full, the withdrawn and
failed entries most of all; `research/20` and `21`; `pen/src/net.rs` (our failed first
network). Its first hand-in, before any code, is two pages: what it understood, what it thinks
we still have wrong, and its plan. The lead answers before it builds.

### 4.0 The design both agents work inside: the brain as a circuit

1. **Body sense.** The readings arrive on every decision and are not learned. A learner with
   state also needs its own last act and a few steps of body history; body readings alone
   failed in the one study that tried (18 §1.4).
2. **Drive.** How readings become wanting. Need as the source of reward is the best-supported
   starting point (18 §1.1 to 1.3), with the warning that the source work assumes the body is
   known exactly and never has more than one need at a time. Its weights are inborn numbers.
3. **Predictor.** For an act on offer: what will it do to the body. Learned in life.
4. **Short state.** What I was doing and what just happened. A fixed random recurrent piece
   with a trained read-out costs about a fifth of a GRU at the same size and its memory is
   bounded by its unit count (18 §4.1, 4.6); memory held in changing links survived a changed
   world where memory held in activity did not (18 §4.5).
5. **Long memory.** Places and striking events, written once on surprise, beside the slow
   learner (18 §3.3, 3.4); such a store can run away with the animal and by design chases risk.
6. **Chooser.** Picks the act.
7. **Inborn part.** Starting beliefs over amounts, drive weights, learning speeds. Numbers,
   never rules of behaviour, and never keyed to one thing's code (18 §5).
8. **Learning signal.** Surprise and relief, sent to the parts.

### 4.1 Agent A: learns what acts do, and chooses by it (parts 3 and 6)

A predictor learned in life from the world's own answer, and a chooser that uses it.

What we already know, so it is not rediscovered:
- Our first attempt (`net.rs`, `LOG.md` E4, E4b) kept almost no animal alive, and the faster it
  learned the worse it lived. Suspects never separated: it learned toward the change plus a
  look-ahead and not the bare change; its store was replayed evenly; its urge to try things was
  tied to an error that never fell; colour and smell entered as bare numbers though they are
  kinds.
- What decides a life is rare. In the old pen meals were about 4% of decisions and drinks
  0.06%. An even learner fits resting and walking and loses the rest (18 §3.1, 3.2: replaying
  half rewarding and half ordinary moments learned ten times faster; prioritised replay halved
  learning time).
- A chooser exploits its predictor's mistakes: one agent scored 2,086 inside its model and 193
  in the real task, below random (18 §2.1, 2.3). Short look-aheads restarted from real
  remembered states, and several predictors whose disagreement marks where not to trust them
  (18 §2.5), are the known remedies.
- The property to show is generalising to things not met: a new food judged by its amounts
  before it is tasted. A table cannot do that; it is why a learned predictor earns its place.

### 4.2 Agent B: a policy with state, learned by its own drive (parts 4 and 6)

A network that carries a small state between decisions and scores the acts on offer, taught in
life by the fall and rise of its own drive.

What we already know:
- A small stateless network bred from nothing on a score of ours kept no animal alive
  (`LOG.md` E3) and could not handle things at all. Breeding alone, with a few dozen animals,
  does not search thousands of weights; and breeding on a score we write is ended.
- Learning within a life is required; inheritance only sets where it starts (18 §5.1, 5.2:
  learning in life mostly cushions mutation, and animals bred with learning did poorly when it
  was switched off; both to be measured).
- Training a recurrent piece online without unrolling time is its own problem (18 §4.4); the
  cheap route is a fixed random recurrent piece with a read-out trained by recursive least
  squares (18 §4.1).
- What an act earns arrives late: a walk to food pays minutes later, getting wet costs an hour
  later. Carrying credit back is part of the task.

### 4.3 Free to the agent, and its own ideas

Sizes, how inputs are coded, the learning rule, how rare events are kept, any diagnostic. One
thing more is asked for, not merely allowed: **where the agent sees a better design than the
circuit above, it proposes it** in its two pages, with the reason and the evidence it would
need. We want the research used and something of our own added, not the circuit copied.

### 4.4 The inborn numbers

How the inborn numbers get their starting values must be stated and must not be a search
against the exam's measures. Acceptable: set from the body's own physics; learned in the
building worlds and then frozen; or left to inheritance inside the world once that exists.

### 4.5 What counts as an answer

"It does not work" is not an answer, and neither is a number that went up.
- A weak first version is expected and is not the hand-in.
- A failure is accepted only with its cause shown: which part failed, the measurement that
  shows it, at least three distinct remedies tried one at a time, and what would have to be
  true for the approach to work.
- A result is accepted only if it clears the grazer by a clear margin on every measure it
  claims, holds on the worlds the agent never saw, and survives the lead reading the code for
  behaviour written in by hand.

## 5. The exam (run by the lead, on worlds the agent never saw)

1. **Lives:** six animals, two years: alive and reserve at days 160 and 320. The grazer (none
   alive) is the floor; the finders are the scale. Then eight animals.
2. **Learns:** in each changed world, the animal with learning on loses clearly less than the
   same animal frozen on the day of the change (`--freeze-at`), and the two do not differ in
   the unchanged world.
3. **Uses its body:** ways that hold on the fixed grid (`--measures on`): idler and grazer 2,
   random about 5, finder 21. How many it found untold, and any that the finder lacks.
4. **Spends its day:** reported, not a bar.
5. **Written by hand:** the agent lists every place its animal's behaviour is fixed by its
   author; the lead switches each off in turn and reports what it was doing.

## 6. The budget

Each agent: its own copy of the project on its own branch; one heavy job at a time, four
threads at most; 30 hours of machine time in all, counted and reported. A two-year run of six
animals in four worlds takes about a minute with a scripted animal; a brain that takes more
than ten times that says so in its first two pages. The two pages come before any code.

## 7. What is handed in

1. The brain and the exact commands that make it from nothing.
2. Its figures on the building worlds beside the four scripted animals, with spread over at
   least five independent makings.
3. Learning curves within a life: what the animal could not do on day 1 and could on day N.
4. Cost: time per pen-year, and total compute used.
5. A log of every attempt, the failed ones included, and what each change did.
6. The list of hand-written places (exam item 5).
7. What it found wrong in the world, the body or the measures.

## 8. What review four changed (these win over anything above)

1. **What is examined.** An animal that starts with nothing cannot live its first year, and a
   start fitted in the building worlds can pass with a table of kinds. So: the inborn numbers
   may be set by any means the agent states, but there are at most 64 of them, none keyed to a
   kind of thing, and **every figure is given twice**: with that start, and with a start set
   from the body's physics alone. The claim of learning rests on curves within a life and on
   exam item 2. Year-one survival shows the inborn start and is reported as that.
2. **Exam worlds differ from building worlds** in the sizes of things, their looks, and where
   water lies. The exam's seeds and its changed worlds are chosen after hand-in by an outside
   reviewer who has not seen the brain or its figures; each such world must first pass the
   world's own test (the finder lives, the grazer dies).
3. **Exam item 2 (learns) is one figure:** learning minus frozen in the changed world, minus
   the same in the unchanged world, on paired seeds, with the margin written before the run.
   Beside it, a control the agent does not write: on the change day the brain is swapped for a
   newborn copy (`--reborn-at`). The early hard season is not used for this item.
4. **Exam item 3 (uses its body)** uses the mended count (`LOG.md`, review four, B5).
5. **The bar** is the scripted scale on the same worlds, not the grazer, which is at nothing.
6. **Six animals and eight**, both, with the dead leaving bodies.
7. **The agent adds its brain** in the places `CONTRACT.md` names and nowhere else in the
   world's files. A brain that asks for the whole world is refused by the judge.
