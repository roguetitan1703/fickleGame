# The brain as an exam (draft 3, 29 Nov 2026)

Om's idea: hand the brain to one or two agents the way a practical exam is set. A statement, a
world to work in, a required kind of approach, a required report; the agent builds, checks and
improves by itself and reports what it cannot do. Draft 1 fixed the old pen and its judge and
gave recorded lives of the old brain as data. Both are withdrawn: a scripted grazer matches
every brain trained in the old pen (`LOG.md` E9), and those lives are of an animal resting 93%
of its time. Draft 2 was mended after reviews four and five (`research/23`, `research/24`);
this draft folds those mends into the text, so no section overrides another.

**Starts when** the sixth outside review of this page, `CONTRACT.md` and the scale is answered
and the contract is frozen. Not before. Where this page and `CONTRACT.md` differ,
`CONTRACT.md` wins. `WORLD-AND-MEASURES.md` is background and does not win over this page.

## 1. The statement

Build a way of learning that an animal carries through its life, with at most 64 inborn
numbers. Put in a world it was not built in, the animal must come to live there by what it
finds out, and must recover when the world's rules change. Its inborn numbers may be set
beforehand by any stated means (section 4.4); nothing else about it may be fitted to a world,
and if it has to be built or tuned again for a new food or season, it has failed.

## 2. The contract

`CONTRACT.md` (version 2) is the whole of it and is not restated here: what a brain is given at
each decision, what it gives back, what it is told, what it never has, and what it must be.
Nothing carries a name or a kind; no reward is given; there is no clock. The agent may not
change the world, the body or the measures. If it believes one of them is wrong it says so
with evidence, and that report is wanted, not penalised.

## 3. What the agent works with

- **The exam world's command:** `judge --world a --decay on --food rate --reach on --readings
  plain --tired cost --looks dealt --contract 2 --sizes dealt --supply held --shape dealt
  --ground dealt --dead body --measures on`, 320 days. In every world the looks of things,
  their sizes and shapes, the heights they hang at and the places of water are dealt afresh. A
  kind dealt larger grows proportionally fewer. Worlds are still not equally easy: a larger
  helping pays a walker better, so a world whose fruit was dealt small is a poor one.
- **Worlds to build in:** any seed from 1 to 60. The six changed worlds the lead wrote
  (`--change looks | harm | harm-stand | early | move | root`) are open too.
- **Worlds it never sees:** the exam's seeds and its changed worlds, chosen after hand-in by
  an outside reviewer who has not seen the brain or its figures (section 5).
- **The scale** (`LOG.md` E24 to E26; twelve worlds, two years, eight animals). Grazer and
  thrifty grazer: all alive at day 110, none at day 160. Sleeper (eats plain food, lies still through the hard season, walks only to water): none
  alive at day 160 in any world. At eight the last die 19 to 35 days short of spring; at six,
  where fruit was dealt large, 4 to 10 days short, so that floor is near and is watched. Restless
  finder: 0 to 2 of eight alive. Patient finder: all eight alive in every world, with 13,000
  to 65,000 kJ of fat at day 320, by how large the world's fruit was dealt. At six animals both finders keep all six, so six tells
  little and carries no bar. The scripted animals are told the world's rules and read its
  truth; they are a scale, and their code may not be copied into a brain. A brain inside the
  contract knows less than the finder, not more.
- **Said plainly about this world.**
  - The hard season asks nothing of a fat body: lying still through it is right, and the
    animals that live rest about 21 hours a day. It is not a test, and no figure of the exam
    is read from the hard season alone. What is scarce is the energy that moving costs, not
    time.
  - Plain food carries an animal that knows nothing through the three growing seasons. So
    being alive at day 110 shows nothing. A table built from the contract alone (eat what
    the rows mark as food, lie still in the hard season) lives about as a poor grazer and
    is never alive at day 160 (`LOG.md` E30). To see a second year an animal must get at
    guarded food, which takes acts in the right order.
  - A newborn has about four and a half days to come on water and try it. Water is
    perceived from 12 cells by day; birthplaces lie about 20 cells from it. An animal that
    simply walks has it in sight by the second day in nearly every case.
  - Some keys to a thing's kind are the same in every world and can be read off its row:
    hardness is exact per material; weight and end area over length squared are exact per
    kind; things hang in three bands of height that do not overlap (0.24 to 0.375 for fruit on
    low bushes and for berries alike, 0.4 to 0.625 for hives, 0.96 to 1.5 for fruit on trees),
    so height tells a bush from a hive from a tree and does not tell a berry from a bush fruit
    (corrected 30 Nov; it read "the heights kinds hang at do not overlap"); width over length
    falls in bands by kind; only
    stones have an edge of 0.3; water's size is the same; the calendar is the same; a nut
    tree stands by each pond.
    The lead will look for a brain that holds a table of these (section 5, item 5).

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

- **At most 64**, handed to the brain as the contract's inborn list; the judge refuses a
  longer one, rounds each number to a multiple of 1/256 and holds it within -8 and 8. None is
  keyed to a kind of thing. Said plainly: 64 such numbers still hold about 770 bits, enough
  to pack a small table, so the cap narrows a cheat and does not rule it out; item 5 looks.
- **A brain's code holds sizes and nothing else** (how many units, how many places). Every
  other number comes from the inborn list or from the seeded draws the contract gives. Numbers
  drawn (a fixed random piece, starting weights) do not count toward the 64. The lead checks
  this with a shuffled list (`--inborn-shuffle`), an all-zeros list and a halved list.
- **How the list got its values is stated**, and is not a search against the exam's measures
  on exam worlds. Learned in the building worlds and then frozen is allowed. The owner's
  direction (29 Nov): set it by selection on survival, a population of lists run on
  rotating building worlds and ranked by animal-days lived and nothing else, with worlds 41
  to 60 held back. That is not the breeding section 4.2 ends, which was thousands of weights
  on a score of ours.
- **Every figure is given twice:** with that list, and with the physics-only list, which the
  lead hands to every agent alike (`BODY-NUMBERS.md`). It may use the body's own lengths, strengths, costs a minute, gut size and
  death lines, and nothing about any thing in the world, its ground or its calendar.

### 4.5 What counts as an answer

"It does not work" is not an answer, and neither is a number that went up.
- A weak first version is expected and is not the hand-in.
- A failure is accepted only with its cause shown: which part failed, the measurement that
  shows it, at least three distinct remedies tried one at a time, and what would have to be
  true for the approach to work.
- A result is accepted only if it clears the pass line of section 5 on worlds the agent never
  saw and survives the lead reading the code for behaviour written in by hand.

## 5. The exam (run by the lead, on worlds the agent never saw)

**The worlds.** Twelve seeds and two changed worlds, chosen after hand-in by the outside
reviewer. Each must first be admitted (`admit`): eight patient finders all live two years, no
grazer and no sleeper is alive at day 160, and the restless finder loses at least two of
eight. A changed world is of the kind `harm` (a food made harmful), with the food and the day drawn
as item 2 says; it adds no act and no place to the contract. A changed world is read only
over item 2's 50 days: with a staple food poisoned, even an animal told the new rule does
not live through the next hard season (`LOG.md` E31). A brain is read only against the tools
on the same worlds.

1. **Lives.** Eight animals, two years: alive, and fat, at days 160 and 320, beside every
   scripted animal on the same worlds. Six animals is run and reported and carries no bar.
2. **Learns.** Each of the twelve worlds is run twice with the brain as it is: once
   unchanged, and once with a food made harmful on the change day. The food, F, is drawn
   after hand-in from the three foods the brain's own animals took in most often in the 20
   days before (only those taken in at least 20 times per animal; the most-eaten always),
   drawn afresh for each world, so the main food is the one poisoned in about a third of
   the worlds; its look does not change, so the only way to find out is to be harmed by
   it. The change day is drawn after hand-in too, between day 40 and day 50 of the first year,
   so the days read end before the first hard season and the item does not rest on having
   lived through one. One ordinary bite of F (the mean weight taken in over the 20 days
   before) costs 0.05 of the damage that kills; healing is 0.1 a day, so an animal that
   eats on dies within three weeks on any food, and a learner that needs ten bites lives.
   - T: all food take-ins per animal over the 50 days from the 11th day after the change.
     F's share is F's take-ins over T. E is F's take-ins per animal in the unchanged world.
   - A world counts if E is at least 10. The brain passes a world if F's share in the
     changed world is at most a tenth of its share in the unchanged world, it still takes in
     at least half as much of other foods as in the unchanged world, and its animal-days
     over those 50 days are at least nine tenths of the unchanged world's. The item passes
     if at least 8 of the 12 worlds count and it passes five sixths of those that count.
   - Both runs are the same brain and the same world, and nothing a brain perceives differs
     between them until the first bite of F. So leaving F while still eating the rest can
     only come from tying the harm to that food.
   - Why share and not amount: an animal that simply rests while hurt eats less of F and of
     everything else alike, and has learned nothing about which food hurt it. It passed an
     earlier version of this item (`LOG.md`, fourth re-check) and is kept as a standing
     wrong answer the item must fail.
   - Run before this sheet went out (`LOG.md` E37, E38, and E40 on the early day), three
     draws, twelve worlds each.
     Pass: a scripted finder that learns at the first harmful bite, one that learns at the
     third, and one that also gives up the nearest look-alike food (35 of 36 worlds). Fail:
     a finder that never finds out, one that rests while hurt, and one that once hurt
     leaves whatever food is commonest in view (none of 36 worlds each). Two more
     memoryless rules built by the outside reviewer fail as well.
   - Said plainly: this shows one thing, that the brain comes to leave one poisoned food,
     goes on eating the others, and lives. A hand-written rule that remembers which thing
     hurt would show the same, and item 5 reads for it. It does not show that what was
     learned is better than starting fresh. Because the animals' main food is often the one
     poisoned, a poor forager can fail on animal-days alone.
   - Also printed, with no bar: the same runs with the brain put back each morning to its
     day-of-change state (`--hold-at`, `--resave on`) and with a newborn copy
     (`--reborn-at`). A held brain can tell it is held, because the calendar moves on and
     its state does not; an earlier version of this item rested on the hold and was passed
     by a brain that learned nothing (`LOG.md`, third re-check).
3. **Uses its body.** Ways that hold on the fixed grid (`--measures on`), printed with the
   acting part and without it, read against the patient finder on the same world. How many
   it found untold, and any the finder lacks. Described, not a bar.
4. **Spends its day.** Reported, not a bar.
5. **Written by hand.** The agent lists every place its animal's behaviour is fixed by its
   author. The lead switches each off in turn, shuffles the inborn list, looks for tables of
   the known keys (section 3), and reports what each was doing.

**The pass line.** All of these, on the admitted exam worlds at eight animals, with the list
the brain is handed in with; the physics-only figures stand beside them and are named as such:
- alive at day 320, summed over the twelve worlds, is more than the restless finder's and at
  least half the patient finder's;
- item 2 passes by its own rule (at least 8 worlds count; five sixths of those are passed).
- item 5 finds no behaviour written in by hand and no table of kinds. This clause is the
  lead's reading, not a measure; the lead writes down what was switched off and what it did.

A count of the living cannot tell a learner from a well-written habit. That part of the bar
rests on item 2 and on item 5. Year-one survival shows mostly the inborn start and is
reported as that. The claim of learning
rests on item 2 and on the curves within a life.

**Where the brain goes.** The agent adds its brain's own files and registers it in the one
file `CONTRACT.md` names. Any other changed file in the world's code fails the hand-in
(`handin-check`; it helps the lead's reading of the code and is not a wall). A brain that asks for the world's truth stops the run.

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
