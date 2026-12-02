# Outside review of the dossier (30 Nov 2026)

Written for the lead, at the owner's request, by an outside reader with no part in the project.
It follows the dossier's own rules: figures first with their source, opinion after and marked,
predictions before runs, and a list of what is not known.

## What was read, and what was not

- Repository `roguetitan1703/fickleGame`, branch `pen-a2`, commit 52d675c.
- Read closely: dossier documents 00, 01, 03, 07, 08, 13, and the last section of `docs/LOG.md`
  (checks K1 to K10).
- Read in part (the reading sections and main tables): documents 02, 04, 05, 06, 10, 11, 12.
- Read in code: `pen/src/boundary.rs` (`readings2`, `plain_readings`), `pen/src/body.rs`
  (`water_need_raw`), and on branch `brain-b` the trace print in `pen/src/brains/agentb.rs`.
- Not read: document 09's record, most of the code, the builders' logs, Work OS (state,
  decisions, activity: not reachable from the reviewer's side).
- Nothing was run. Every figure below is the dossier's; sums marked "worked out here" are mine.

## Summary

1. The lead's doubts (document 13) are sound and checks K1 to K10 are the right ones. This
   review adds to them; it does not replace them.
2. At eight animals to a world the told finders eat nearly everything that grows. An animal
   that has to learn has almost no slack. The brains should also be measured at two and four
   to a world.
3. "Selection breeds resting" is partly a misreading. The yardstick animal rests as much. The
   gap is energy eaten per day, which is food behind an act.
4. First-week thirst is a cold start. The task sheet allows starting beliefs over amounts;
   neither brain is born with any. Selection bought drinking with random trying and paid in
   strike deaths.
5. The water reading of 0.0000 reaches the brain and moves its own measure. It should be
   traced before any figure is rerun.
6. The one untold animal alive at day 160 had enough fat at day 120. It failed by not
   stopping.

---

## F1. At eight to a world there is almost no room to learn

### The record

| figure | source |
|---|---|
| Six told finders, world 11, two years: grown 1,239,981 + 1,502,086 + 1,806,720 + 142,331 kJ; eaten 1,220,671 + 1,388,986 + 1,710,407 + 202,004 kJ | document 3, section 2.3 (E24 books, shape not dealt) |
| Worked out here: grown 4,691,118; eaten 4,522,068; 96.4% | the row above |
| Six told finders: fat at day 110, 137,007 to 163,164 kJ (cap 163,775) | document 3, section 3.3 |
| Eight: fat at day 110, 88,082 to 108,037; at day 160, 30,662 to 50,614; 96 of 96 alive | document 3, section 3.2 |
| Twelve: fat at day 110, 23,991 to 38,358; 9 of 144 alive at day 160 | document 3, section 3.4 |
| Eight, world 11: 308,400 kJ eaten per animal in year one | document 3, section 2.3 |
| Builder B's animals that reached day 110: "one animal per world by then"; they ate 2,346 to 3,242 kJ a day in days 81 to 120; world 4 of `r1-pay` held 73,197 kJ at day 120 | document 7, section 2.2 |
| Builder A's selected animals in a full world: 911 to 1,218 kJ a day | document 7, section 2.3 |

Worked out here: the fat left at day 160 at eight to a world (30,662 to 50,614 kJ) took 42,000
to 69,000 kJ of food to lay down at 0.73. Against 308,400 kJ eaten in the year that is 14% to
22%.

### Reading (opinion)

- Total fat on the ground is roughly fixed and is shared out: about 150,000 each at six,
  100,000 at eight, 30,000 at twelve. Eight is close to the most this world carries, for
  animals that know everything.
- So "eight untold animals alive at day 160" asks each learner to forage within about a fifth
  of a told animal, in its first year. That is a much harder bar than "can it learn to live".
- B's long-lived animals support this. Once the others in their world were dead, an unselected
  list ate at the told finder's rate and one banked more than the season costs.
- Two consequences for measures already in use:
  - Every "alive of 48" figure mixes skill with how many competitors died early.
  - A list is scored on animal-days of eight animals sharing it. A list whose early deaths feed
    the rest may score well. A's selected list raised damage deaths from 0 to 8 of 48 while
    alive at day 40 rose from 21 to 30. This is a hypothesis, not a finding.
- Caveat: the 96% is one run, at six, without shape dealt, and some foods regrow only after
  they are taken, so growth depends on eating. It bounds that run only.
- K1 raises the density (9, 10, 11). For the brains the informative direction is down.

### Checks proposed, predictions first

**D1. The brains at two and four to a world.** Each builder's selected list and physics-only
list, worlds 41 to 46, 160 days, at 2, 4 and 8 animals.
Prediction: at two to a world, alive at day 40 is above 75%; fat at day 110 is at least five
times the figure at eight (A at eight: 2,344 to 3,649 kJ).
A miss means: if survival and fat do not move with density, F1 is wrong and the gap is skill
alone.

**D2. Intake against company.** With K6's per-animal output: kJ eaten per animal-day against
the number alive in that world that day, after day 20.
Prediction: intake rises as the number alive falls, in both brains.

---

## F2. Moving less is not the fault

### The record

| animal | minutes a day resting / moving | kJ eaten a day | source |
|---|---|---|---|
| Told finder, growing seasons | 1,237 to 1,255 / 125 to 160 | 2,238 to 3,506 | document 3, section 2.3 |
| Restless told finder (no look limit) | not given | 10 of 96 alive at day 160 | document 3, section 4.3 |
| A, own list, alive at day 40 | 800 to 833 / 482 to 497 | not printed | document 7, section 2.2 |
| A, selected list, alive at day 40 | 1,021 / 307 | 911 to 1,218 (generation 14, world 4) | document 7, sections 2.2 and 2.3 |
| A, generation 14 lists | moving 99 to 261 | | document 8, section 8.5 |

### Reading (opinion)

- Selection moved A's animals to the told finder's level of movement. The told animal that
  moves more dies.
- Document 13, worry 2, says moving less is "the opposite of what laying up fat needs". The
  record does not support that sentence. What the selected lists lack is intake: under half
  the told figure for the same rest.
- A's own log names the cause: nothing links a strike to the fruit it brings down. That, and
  F1, are the two things between these animals and fat.
- Suggested measure beside survival: kJ eaten per minute not resting, and the share of intake
  from food that needed an act first.

---

## F3. Newborns are born believing nothing, and the rules do not require that

### The record

| figure | source |
|---|---|
| "Inborn part. Starting beliefs over amounts, drive weights, learning speeds." | `docs/ML-TASK.md`, line 97 |
| A's slow part: 132,864 weights, "all 0 at birth"; fast memory empty at birth | document 5, section 22 |
| B's movable slots: scales, times, a set-point, 16 act leanings | document 8, section 8.2 |
| A body with no water dies in 4.55 days | document 3, section 1.7 |
| Thirst deaths: median day 4 to 5; physics-only lists lose 31 of 48 (A) and 21 of 48 (B) to thirst | document 7, sections 1.5 and 1.6 |
| Frozen from birth or shuffled: every animal dead of thirst by day 2 to 3 | document 7 |
| A's selected list: optimism 0.031 to 0.039, random choice 0.125 to 0.148; 7 of 8 damage deaths on days 2 to 3 after 104 to 199 bare strikes | document 8, section 8.5 |
| Each thing's row carries "wet or not" | document 2, R8 |

### Reading (opinion)

- A newborn has four and a half days to find, by trial among 20 to 50 options a decision, that
  taking in the wet thing lowers the water reading. Nothing in either list tells it where to
  look.
- Selection cannot write that belief, because no slot holds it. It raised trying instead, and
  trying includes striking things bare-limbed.
- A slot for it is within the written rules. Proposal: K starting beliefs, each four numbers:
  which amount, which act, which reading, how much. Selection sets all four. Eight beliefs use
  32 of the 64 numbers.
- Each belief is only the starting value of the brain's own guess, with the weight of a few
  trials, so experience overrides a wrong one quickly.
- Nothing is chosen by the author: the indices are selected. A shuffled list would show it.
- This does move knowledge from "learned in life" to "born with". For water I think that is
  right: it is true in every world of this family. The owner should rule on it knowingly.
- It also changes what "frozen from birth" shows. A frozen animal may then drink. The test
  that still separates a learner is a change inside the life (K4 with a reshuffle of looks).

### Check proposed

**D3. Starting beliefs under selection.** One brain, eight belief slots added, selection as
before, three repeats.
Prediction: thirst deaths in days 1 to 7 fall to under 10 of 48; damage deaths by day 3 are at
most 1 of 48; at least two of three repeats select a belief joining wet, take-in and water.
A miss means: if selection does not find it, the slot's form is wrong, not the idea.

---

## F4. The water reading of 0.0000 reaches the brain

### The record

| figure | source |
|---|---|
| Three lines in one trace read water 0.0000 between readings near 1.45; 19 such lines in 4 of 8 animals | document 4, section 4.4 |
| The trace prints `s.needs[1]`, the reading the brain was handed | `agentb.rs` on `brain-b`, line 909 |
| On that line the brain's measure moves from -1.566 to -0.631 and its value from -0.276 to +0.075 | document 4, section 4.4 |
| On that line the reserve reading is 0.63321, the same as the line before, though four minutes passed | the same |
| The reading is `dw / (0.10 x m_ref)`; it is 0 only when the deficit is 0 | `body.rs` line 291; `boundary.rs` line 1136 |
| No water was taken in at those acts | document 4, section 4.4 |
| A full drink lowered the reading by 0.295 | document 4, trace A2 |

### Reading (opinion)

- This is not a print fault. The brain's own measure moved, so the brain used the value.
- A repeated reserve beside a zero water suggests senses that are stale or half built on some
  path. I have not found the path.
- Each such line tells the brain its thirst has gone, a signal about five times a full drink
  (worked out here: 1.45 / 0.295), credited to whatever it just did, and takes it back at the
  next decision.
- In the trace shown the act was a walk (act 9), and a walk away from water is what that animal
  chose with water one cell off. One trace proves nothing. It is enough to look.
- The reading comes from the shared contract. Whether Builder A's brain receives the same is
  not known.

### Check proposed

**D4. An assertion, then a count.** In the judge, at every decision, compare the water reading
handed to the brain with `water_need_raw()` of that body at that minute. Count mismatches by
brain, world and the kind of act just ended. Mend, then rerun B's remedy 1 on worlds 1 to 12
for 40 days.
Prediction: the mismatches sit on one path (my guess: a decision taken straight after an act
cut short, or a second call in the same minute). After the mend, thirst deaths by day 7 fall by
a third or more. I hold the size loosely.
Do this before K2 and K3. Rerunning a faulty figure shows it repeats, not that it is right.

---

## F5. The animal that had enough fat did not stop

### The record

| figure | source |
|---|---|
| B `r1-pay`, world 4: fat 73,197 kJ at day 120 | document 7, section 2.2 |
| The hard season costs a told finder 56,324 to 59,697 kJ | document 3, section 3.2 |
| The same animal, days 141 to 160: resting 20 minutes a day, handling 1,344, moving 76; eating 401 kJ a day; fat 13,712 at day 160, falling about 1,930 a day | document 7, sections 2.2 and 3.1 |
| Told finder in the hard season: resting about 1,295 minutes, eating about 200 kJ a day | document 3, section 2.3 |
| Resting costs 0.856 kJ a minute; any other act that is not moving, 1.712 | document 3, section 1.6 |
| One B animal's life: take in chosen 3,578 times, rest 423 | document 4, section 4.4 |
| The table mind struck seven nuts bare-jawed in its last ten minutes | document 4, trace B3 |

### Reading (opinion)

- This animal solved fattening and failed the fast. Handling all day for 401 kJ costs about
  1,230 kJ more than lying still (worked out here: 1,344 x 0.856).
- It is the same fault as the take-ins that pay nothing and the bare strikes: no brain prices
  an act against doing nothing.
- Remedy to test: value an act as its predicted gain less its extra cost over rest for the
  minutes it takes. Let failures lower the guess for similar things, not only for the same
  look. A's optimism is per key, and the key holds the look, so each new look starts hopeful.

### Check proposed

**D5.** From K6's output: minutes spent on acts whose gain was below their extra cost over
rest, by season.
Prediction: more than half of all handling minutes, for every untold animal alive in the hard
season.

---

## F6. Smaller points

1. **Four gates, one score.** The world asks, in order: water within 4.5 days; open food by
   about day 16; handled food at near the told rate by day 110 (F1); then stopping (F5). Each
   has its own remedy. Report four figures beside survival so a builder sees which gate fails:
   share drinking by day 3; kJ a day in days 20 to 40; share of intake from handled food;
   rest minutes in the hard season.
2. **Selection (agreeing with document 13, worries 1 to 3).** Before a list is kept, re-score
   the best six on twelve fresh worlds. Do not spend mutations on slots that cannot act (B's
   leanings for acts that do not exist; A's horizon while `A_F` is 0). K8, the 160-day
   selection, is worth running only once some list banks fat; before that it selects for dying
   later.
3. **The body already holds a winter schedule.** `body.rs` raises a fat target by the
   day-length clock, and the old hunger reading used it. Plain readings hide it, while the day
   length itself is still handed over. Those two rulings pull opposite ways. An appetite that
   rises in autumn is a body reading, and it is how real animals do it. The owner should
   choose one way on purpose. K5 then tests it.
4. **Arithmetic of time, roughly.** Worked out here from A's "one world's 30-day run 22.7 s":
   a 160-day year is about 121 s on one thread, so about 120 world-years an hour on four
   threads, or near 3,800 animal-years in a four-hour evening at eight to a world. That is
   enough to watch selection. Whether it is enough to watch a habit pass between generations
   depends on how many lives one learned two-act food costs, which is K9.
5. **Watching.** Eight animals each relearn drinking alone. The pen has watching "as an unused
   block". It is on the owner's road anyway, and it may be the cheapest cure for the cold
   start. I would test it before adding more structure to either brain.

---

## What this reviewer got wrong earlier

These were written from a one-page summary, before the dossier.

- I proposed a keyed memory, a one-step look through what an act makes takeable, optimism and
  valuing per minute. Builder A already has all four and its animals still starve. They were
  not the bottleneck.
- I proposed a fat schedule as inborn numbers and worried about writing the year's length in.
  The body already senses day length. The question is K5's, not mine.
- I said the world might be the problem. For a told animal at eight it is not. For a learner
  at eight it may be (F1).

## From the first analysis: what still stands

The first analysis was written from the one-page problem statement alone. Read against the
dossier, these points from it still hold and are not covered above.

1. **A number that biases an act becomes a habit.** Builder B's list has 16 act leanings, and
   selection set rest +0.78, take in +0.72, approach +0.52, move on -1.15 (document 8, section
   8.5). B's own log calls this "a packed habit". A leaning for an act that does not exist
   reached +1.078. I would take act leanings out of the list, or cap them so a few real trials
   outweigh them. Starting beliefs (F3) are the safer slot: they state what an act does, and
   experience corrects them.
2. **Credit should follow what happened to things, not time.** Both builders found that a
   learned future credits the wrong act, and selection bred it out. A's record of what an act
   made takeable is the right shape, but it reaches one step. A nut needs grip, strike, then
   take in, and nothing pays the grip. Extending the same record to two steps is the smallest
   change that addresses the intake gap in F2.
3. **Explore when rich and when desperate, not in between.** When known options cannot cover
   need, a gamble is right (the energy budget rule). When reserves are ample, information is
   cheap. Two selected thresholds. F5 is the hard-season half of this.
4. **Selection needs a score that can see the trait.** Already in the lead's doubts. The first
   analysis added: hold the worlds the same for every list within a generation (both harnesses
   do), and keep a control arm with the new slot frozen whenever a slot is added.
5. **Preparation for a season never met cannot be learned in the life.** It comes by
   inheritance or by a cue. The pen has the cue. See F6, point 3.

Sources the first analysis drew on, for the builders' reading records:

| source | what it was read for |
|---|---|
| Keramati and Gutkin, 2014, eLife | reward as the fall in a drive measured from set points |
| Lengyel and Dayan, 2007, NeurIPS | a memory of whole events beats other control when experience is scarce |
| Garcia and Koelling, 1966 | animals link taste to illness, and not sights or sounds; learned in one trial across hours |
| Ackley and Littman, 1991 | evolution hands down goals that guide learning, not behaviour |
| Singh, Lewis and Barto, 2009 and 2010 | the best inborn reward is not the same as fitness |
| Mrosovsky, 1970; Pengelley and Asmundson, 1969 | fattening before winter runs on an inborn yearly schedule (a sliding set point) |
| Momennejad and others, 2017 | predictive maps adapt to changed rewards, poorly to changed transitions |
| Niv and others, 2002 | a learning rule with a handful of evolved settings is enough (bees) |
| Hinton and Nowlan, 1987 | learning smooths the search for selection; in a steady world instinct replaces it |

Superseded by the dossier: the proposals already built into Builder A (keyed memory, optimism,
valuing per minute), the fat schedule as inborn numbers, and the advice on life length, which
the lead had reached independently.

## Order I would work in

1. D4: trace the zero water reading.
2. K6: the per-animal judge and a print of options with their numbers.
3. K2: the builders' figures, rerun by someone else.
4. D1: both brains at two and four to a world.
5. K4: freezing only learning, with a mid-life change.
6. K3: selection repeated, at the density D1 favours.
7. D3: starting beliefs.
8. K7, then K5.
9. K8 last.

## Not known

- The cause of the zero water reading, and whether Builder A's brain receives it.
- Whether growth in the food books depends on how much is eaten, and so what the world carries
  at eight with shape dealt. A food book at eight would answer it.
- Whether early deaths raise a list's score in shared worlds. D2 and a selection at one animal
  per world would answer it.
- Whether starting beliefs pass the lead's item 5. It has no measure yet (document 10).
- Anything in Work OS, the builders' logs or document 09's record. Not read.
