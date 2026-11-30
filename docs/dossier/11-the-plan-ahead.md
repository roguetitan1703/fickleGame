# 11. The plan ahead

This document answers two questions:

1. What are the milestones, and what is the test for each?
2. Which steps from animals to humans are assumed to "just work"?

## Words used here

- **The owner**: the person whose project this is (called Om in the record). **The lead**: the
  model that designs and judges. **The builders** (Agent A, Agent B): the two worker sessions
  building brains since 29 Nov 2026.
- **The pen**: the small simulated world (`pen/`, a separate program) where a few animals live
  minute by minute on ground about a hundred metres across. **The world map** (or "big world"):
  the older simulation in `core/` with 4 km cells, day steps, plants, weather and scripted
  "scaffolding" animals. The two are not joined.
- **A brain**: the code that chooses an animal's acts. **Told** and **untold**: a scripted
  measuring animal (the **finder**, the **knower**) is told the world's rules and reads its truth;
  a brain is untold and knows only what its senses give it.
- **Held-back worlds**: world seeds 41 to 60, which builders may not tune on.
- **The exam** (or **the sheet**, `docs/ML-TASK.md`): the task as given to the builders, with a
  written pass line. **Item 2** is its learning test (one of the animals' main foods is poisoned;
  does the animal leave it and go on eating the rest?). **Item 5** is the lead's reading of the code
  for behaviour written in by hand.
- **The watching block**: the part of what a brain is given that shows what another animal is
  doing. It exists in the code and is switched off in the exam.
- **A milestone's test**: the check written in the record that says the milestone is reached.
  **Pass mark**: the number in that test. "No test written" means none was found.
- **Overtaken**: a plan that a later document says it replaces, or whose order of work a later
  document drops.

---

## The record

### 1. The milestones as the record stands now (30 Nov 2026), nearest first

| # | Milestone | Where written | Test as written | Pass mark | Measured so far |
|---|---|---|---|---|---|
| 1 | **An untold animal alive at day 160 on held-back worlds** | `LOG.md` "Owner's direction: the two builders decide their own designs" (30 Nov) | A hand-back point: "They hand back when animals not told the rules are alive at day 160 on held-back worlds, when the learning item passes or clearly fails, when they judge the approach dead, or after 8 more machine-hours." | **No number written.** How many animals, in how many worlds, is not said | Not reached. `research/28` "What nobody has shown": "An animal not told the world's rules alive at day 160." Agent A, 110-day selection: "of 720 animal-lives ... 2 reached day 110" (builder's numbers, not rerun by the lead). Agent B, physics-only list: "0 of 96 alive at day 160" (`LOG.md` 29 Nov) |
| 2 | **The learning item passes or clearly fails** | Same entry; item 2 in `ML-TASK.md` section 5 | Per world: the poisoned food's share of take-ins in the changed world "is at most a tenth of its share in the unchanged world, it still takes in at least half as much of other foods ... and its animal-days over those 50 days are at least nine tenths" | "The item passes if at least 8 of the 12 worlds count and it passes five sixths of those that count." A world counts if the poisoned food was taken in at least 10 times per animal in the unchanged world | Never run on either builder's brain (both logs). Scripted animals: three that learn pass 35 or 36 of 36 world-runs; three that do not learn pass none (`LOG.md` E38, E40) |
| 3 | **The exam's pass line** | `ML-TASK.md` section 5, "The pass line" | On twelve admitted held-back worlds, eight animals each, with the brain's own inborn list: (a) alive at day 320, summed over the twelve worlds, "is more than the restless finder's and at least half the patient finder's"; (b) item 2 passes by its own rule; (c) "item 5 finds no behaviour written in by hand and no table of kinds. This clause is the lead's reading, not a measure" | (a) is relative to two scripted animals on the same worlds. Agent B read it as "about 12 and 48 of 96" (`26-agent-b-plan.md`). (c) has no number | Not attempted. Items 3 ("Uses its body") and 4 ("Spends its day") are "Described, not a bar" and "Reported, not a bar" |
| 4 | What the exam leaves "Later" | `LOG.md` "Agent A's two pages and the rulings"; "The second re-check"; E31 | Judging a food never met by its amounts: "Not added as a bar in this round ... It goes to Later". A separate code package for what a brain may see: "the sound mend and goes to Later". Changed worlds other than poisoning ("looks", "move", "root"): "Other kinds come back only when a tool that learns has been shown to pass on them" | **No test written** for any of the three | Agent A's part that judges a thing by its amounts "does not yet beat a plain mean" (error 1.10 times the mean's, `research/28` item 9) |
| 5 | The watching block shown to carry what copying needs | `CONTRACT.md` section 1e and header | "What fills it may still change until a scripted animal that copies what it sees has shown, with watching on against off, that the block carries what copying needs." | **No pass mark written** | No scripted copier exists in the code (the eleven tools are listed in `pen/src/boundary.rs`; none copies). Never run |
| 6 | **Stage D**: what opens what decided by amounts with no list of answers; a family of worlds; measure 5 (copying) | `WORLD-AND-MEASURES.md` section 8 | "Twenty admitted worlds of three kinds; review, fix, review." Measure 5: "Pairs of runs from the same start, identical but for one switch: animals can or cannot perceive what others do. A way ... that is rare with the switch off and spreads with it on is copying." | Twenty worlds; "three kinds" not defined. For copying, **no number** for "rare" or "spreads" | Not started. Also sent here: law 6 "made true from one sum worked on paper ... in the world family" (`LOG.md` "Review five"); the fat limit "goes to the world family (stage D)" (`LOG.md` E22) |
| 7 | **Stage E**: minds across the family of worlds | `WORLD-AND-MEASURES.md` section 8 | "Set after D" | **No test written** | Not started |
| 8 | **Stage F**: birth, inheritance of body and mind, death, inside the world | `WORLD-AND-MEASURES.md` sections 6 and 8 | "An inherited trait shifts in the direction predicted before the run." Before building: "the sum is done on paper: how many generations fit in the hours a person will wait." | No size of shift; no number of generations | Not started; the paper sum was not found. `CONTRACT.md` already says the number of parts "may differ between animals (and between an animal and its young)" and a brain must give its inborn list back "so that inheritance inside the world can later vary it" |
| 9 | **"later"**: making things, inventions under imperfect copying, the big world | `WORLD-AND-MEASURES.md` sections 2 and 8 | "Planned after F". Section 2: "After stage F the order is: the pen's world and animals moved into the big world; the recorder telling what led to what; then the questions only the big world can ask (does a rare invention survive imperfect copying, do inventions arise twice, kinds changing over long ages, camps and beyond). None of those is attempted in the pen." | **No test written** | Not started |
| 10 | **The far end the owner wants** | `STORY.md` sections 4, 5, 6, 11; `HANDOVER.md` section 1 item 5 | Owner: "What if we want to add from first humans to modern technology?"; "Do you think this could become a high-tech city with gadgets? ... can you see it going towards there?"; "Watch them hunt, camp, sleep, form towns, cities, make inventions." For a first pass: "Till villages and farming is okay. Even before it." And: "they should be able to rise up and at least reach farming. And hunting." | **No test written.** The nearest thing is the check for every stage in `DESIGN.md`: "Can they get anywhere at all (0% means broken, 100% at the same time everywhere means dictated)? Do worlds end up the same?" No threshold between 0% and 100% is given | Nothing |

Standing documents that hold further tests, not tied to the stages above and not withdrawn:

| Document | Its tests | Pass marks |
|---|---|---|
| `DESIGN.md` "Stages and their bars" (world map) | Stage 2, animals: "Hunters and hunted last 100 years without collapse in most worlds. Separated groups measurably diverge. You can follow one creature and see why it did each thing." Stage 3, minds: "a creature uses a found thing as it is, then changes it, then joins two things, then makes a thing to make another, then keeps and carries tools. Knowledge lives in individuals, is taught imperfectly, and can be lost." "Planting is the far edge of this stage" | Stage 2: 100 years, "most worlds". Stage 3: none. Measured for stage 2 on the world map: "Hunters die out in years 1-3 in every world" (`LIFE.md`, creatures-check of 24 Nov) |
| `WANTS.md` part 5, "Twelve tests chosen from the list" (24 Nov) | For example: "a duplicated part is used differently from its original within 50 generations"; "two groups of one kind on like ground differ in a habit, and the habit follows who raised whom"; "a habit is lost when its last users die"; "an object is carried to where it will be used"; "a joined object is used and outperforms its parts" | One has a number (50 generations); the rest are yes or no. `HANDOVER.md`: "The owner has not yet marked it up" |
| `VERTICALS.md` (24 Nov) | Each part of the game has a "whale": "one striking thing that must be able to happen by itself ... It is the test of whether the base is deep enough" (a river stealing a river; the handle; a war nobody chose; a village where three paths cross) | None |
| `KERNEL.md` section 4 | The ages clock (running a region faster from a sample of individuals) "is accepted only if the same century run both ways agrees" | "agrees" has no tolerance |

### 2. Older plans that were overtaken

These are listed apart and not merged into section 1.

| Plan | Written | Overtaken by | Date | Its milestones and tests, as they stood |
|---|---|---|---|---|
| The dish (`KERNEL.md` section 7): one small program with every loop present at once | 24 Nov | `HANDOVER.md` section 6: "Keep the dish code as a parts bin ... Do not keep its order of work." Section 4: "Six builds in two days. None reached the ten proofs." | 25 Nov | Ten proofs, for example "4. One lesson lasts: one poisonous meal changes that creature's choices for life"; "6. Custom: a useful sequence of acts known to one individual spreads through those who watch it within one generation"; "8. Things: ... some lineages come to use an object to open it. Not forced: reported as how often." Measured: minds had "room for 7 to 16 remembered lessons and fill 0 or 1"; custom and tools "never reached". Note: `CLAUDE.md` still tells a reader that `KERNEL.md` and `KERNEL-SPEC.md` "win where files disagree" |
| The suggested restart (`HANDOVER.md` section 6) | 25 Nov | Its own words: "the next lead should judge this, not obey it" | 25 Nov | "Consider proving the mind first: a handful of hand-made creatures ... in a small pen with provided food"; "Whatever is built next should put something new in front of the owner within a day." No pass marks |
| "The road", ten milestones (`PROBLEM.md` section 10, from a Work OS note) | 27 Nov | Not formally withdrawn; no later document uses it. `PROGRAMME.md` keeps `PROBLEM.md` as "the statement of the problem" | 27 Nov | "1. The pen on screen. **Done.** 2. A whole life: cold and shelter, a hunter, breeding with young, seasons, speed. **Here.** 3. Making things: join, shape, stack, fill; fire, drying, cooking as rows in a table. 4. Bodies that drift apart over hundreds of generations ... 5. Into the big world ... 6. Each other, deeper: signals that get meaning from use, bonds, kin, teaching. 7. Staying put: stores, built shelters, tended plants and animals. 8. Knowledge that outlives its finder ... 9. The game around it ... 10. The parked wonders". No tests |
| `PLAN.md`, builds 1 to 6 | 27 Nov | `PROGRAMME.md`: "It replaces the build table in `PLAN.md`." | 27 Nov | Build 1: "More than half of 12 founders see spring on 5 seeds, with no hand correction to the mind." Build 4: "Hunter and prey both last 20 years on 5 seeds; young of fed parents survive more." Build 5: "A habit seeded in one animal outlives it in at least 1 band of 3; changing a signal changes the listener's act." Build 6 (making): "Written when build 5 has passed" |
| `PROGRAMME.md`, the ladder of rungs 0 to 9, and its order of work | 27 Nov | `PROGRAMME.md` section 0, the owner's ruling of 28 Nov ("One test: the pen. The small one-animal situations are dropped as a score"); `WORLD-AND-MEASURES.md` (28 Nov): "Where this page and `PROGRAMME.md` section 0 ... disagree, this page wins" | 28 Nov | "A rung is not started until the one below has passed." Rung 2: "Hunter and prey both persist; ... young stay near the mother; rank forms from wins and losses". Rung 3: "Bodies drift under pressure within 10 to 400 generations; what was learned becomes inborn where the world is steady". Rung 5: "A seeded habit persists in at least one band of three; habits differ between bands". Rung 6: "An animal solves a problem on first meeting that needs two steps (the crow and the pot); food hidden for later". Rung 7: "Changing a signal changes the listener's act". Rung 8: "Made things that last and are reused by others". Rung 9: "What they do changes when the easy needs are met" |
| `PROGRAMME.md` test situations T1 to T14 | 27 Nov | Owner's ruling of 28 Nov: "The small one-animal situations are dropped as a score and are no longer reported." | 28 Nov | Fourteen one-animal set-ups (food and water far apart; a food that sickens hours later; the world's rules change in mid-life; and so on) |
| `WORLD-AND-MEASURES.md` as a statement of the present | 28 Nov | Its own note of 29 Nov: "Read this as the design's reasons, not as the state of things." Where it differs from `CONTRACT.md`, `ML-TASK.md` or `LOG.md`, "they win" | 29 Nov | Its stage table (A to F, "later") is not withdrawn and is the only staged plan beyond the exam; it is used as such in section 1. Stage A was "done when ... **Om has watched all four**"; no record of that was found in `LOG.md` |
| The exam sheet, drafts 1 and 2 | 28 to 29 Nov | Draft 3: "Draft 1 fixed the old pen and its judge and gave recorded lives of the old brain as data. Both are withdrawn" | 29 Nov | Superseded |
| The builders' own plans (`26-agent-a-plan.md`, `26-agent-b-plan.md`) and the lead's rulings on what they build next | 29 Nov | `LOG.md`, 30 Nov: "The lead's earlier rulings on what to build next ... are advice." | 30 Nov | Agent B's drop line, the lead's stop line for B's second design (10 of 48 alive at day 40), the order of A's work |

### 3. The steps from a foraging animal to a people

What the documents call the far end: `PROGRAMME.md` section 1 speaks of "people whose way of life
changes with their era; a kingdom, then a city; what people do once their basic needs are met",
and rung 9 is "People and eras". `PROBLEM.md` item 15: "**People later must not mean a rebuild.**
What drives a life changes with the era". The same documents also say: "People are not the goal;
thinkers may never arrive or may be something else" (`PROBLEM.md` section 3) and, among things not
wanted, "People as the goal" and "Everything ending up looking like Earth, or like people"
(`WANTS.md` part 2, items 16 and 17). `KERNEL.md` section 3 gives one mind "the same from beetle to
builder".

For each step: is there a **design** (a written mechanism), **code**, a **test** (a written check),
anything **measured**, or is the step only **named**? "Pen" and "world map" say which program.

| Step | Design | Code | Test | Measured | Where |
|---|---|---|---|---|---|
| 0. A foraging animal that lives a year, untold | Yes: the contract and the exam's "circuit" (`ML-TASK.md` 4.0) | Yes, in the pen (two builders' brains on branches `brain-a`, `brain-b`) | Yes (milestones 1 to 3) | Yes, and not reached (section 1, row 1) | `ML-TASK.md`; `LOG.md`; `research/28` |
| A hunter, and being hunted | World map: hunters with scripted weights. Pen: none. `CONTRACT.md` section 5: rests and walks "cannot be broken off ... to be mended before a hunting animal" | World map only (`core/src/animals.rs`) | `PLAN.md` build 4 and `DESIGN.md` stage 2 (overtaken or world map only) | World map: "Hunters die out in years 1-3 in every world" (`LIFE.md`) | `WORLD-AND-MEASURES.md` section 3: "A hunting animal needs a brain of its own and waits until a mind is living in the world" |
| Two sexes and breeding | Yes for the world map (`LIFE.md` section 2: "Two parents; a child takes each gene from one or the other") and for the dish (`KERNEL-SPEC.md` 2.4). Pen: stage F only, no mechanism written. `BODY.md`: "**Part B, specified later, not built now:** growth from birth, breeding and milk, ageing" | World map: sex, mother, father, pregnancy (`core/src/animals.rs`, scripted). Dish: `kernel/` on branch `dish`. Pen: none | Stage F: "An inherited trait shifts in the direction predicted before the run" | World map and dish only. Pen: none | `LIFE.md`; `KERNEL-SPEC.md`; `WORLD-AND-MEASURES.md` stage F |
| Young and a childhood | Named in rung 2 ("young stay near the mother") and `WANTS.md` items 36, 56. `KERNEL.md` section 3: "The young try everything." No mechanism for care or learning from a parent written for the pen | World map: young born and weaned (scripted). Pen: none | Rung 2 (overtaken); `PLAN.md` build 4 "young of fed parents survive more" (overtaken) | No | `PROGRAMME.md` rung 2; `BODY.md` Part B |
| Other animals sensed | Yes: another animal is a row in what a brain sees (`CONTRACT.md` 1d); the watching block (1e) holds what it is doing | Yes, pen (`--watch on`, off in the exam) | For watching: "until a scripted animal that copies what it sees has shown ..." (no pass mark) | That others matter for food: "six do far better than twelve" (`LOG.md` E12). Watching: never measured | `CONTRACT.md` 1d, 1e |
| Copying what another does (custom) | Yes in outline: `KERNEL.md` section 3 item 7 ("seeing another act and what visibly followed adds to my picture, weaker than my own experience"); `PLAN.md` section 1E gives conditions from reading (several others to copy, favouring the better-off, partial contact between groups) | Watching block only; the old table mind of the pen had a "watch_trust" setting (`pen/src/mind.rs`); no brain inside the contract copies | Measure 5 (stage D, no number); dish proof 6 (overtaken); `WANTS.md` tests 7 and 8 | No. The dish "never reached" custom (`HANDOVER.md` section 4) | `KERNEL.md`; `WORLD-AND-MEASURES.md` measure 5 |
| Signals | Yes in outline: "a signal is a number the body gives off through an inborn link from its state, and for the listener it is one more sense" (`PLAN.md` 1F); `KERNEL.md` meeting rule 7 ("an emitter puts a pattern into a channel") | No. The pen's ten acts have no signal (`CONTRACT.md` 1f); acts 10 to 15 "may appear" | Rung 7 and build 5: "changing a signal changes the listener's act" (both overtaken) | No | `PLAN.md`; `PROBLEM.md` hard part F: "Unsolved at low cost by anyone we found ... Nearly everything" |
| Teaching | **Only named.** "Skills whose result hides the motion (striking a flake) need teaching" (`PLAN.md` 1E); "Knowledge lives in individuals, is taught imperfectly" (`DESIGN.md` stage 3); road item 6 "teaching" | No | No | No | As quoted |
| Thinking ahead (two steps planned before acting) | Named with a form: "A learned picture of what follows what, run forward before acting" (rung 6). `KERNEL.md` 3.6: "run the picture forward a few steps first" | No working form. Both builders: "A learned estimate of the far future ... gives credit to the wrong act" (`research/28` item 4); selection "bred the future out" of B's brain | Rung 6 (overtaken) | Yes, as a failure: "Credit carried across two or more acts (lift, strike, eat) learned inside one life" is in "What nobody has shown" (`research/28`) | `PROGRAMME.md`; `research/28` |
| Tools used (a held thing on another thing) | Yes: the pen's meeting rules work out from amounts what a blow or push does; a held stone extends reach and strike (`BODY-NUMBERS.md`) | Yes, pen | Exam item 3 ("Described, not a bar"); E41 asks whether the world requires it | Told animals use held stones and sticks (`LOG.md` E17: "strikes with part 1 on a middling soft thing with something under it"). No untold brain has been paid for a strike (`27-agent-a-log.md`: "never paid for a strike") | `LOG.md` E17, E41 |
| Tools made and kept (joining, shaping, carrying for later) | Named, with a mechanism sketch: `KERNEL.md` meeting rule 6 ("Joining: two things held together ... become one thing"); `VERTICALS.md` part 9 ("the handle") | No. The pen has no joining act. `CONTRACT.md` section 5: two limits "to be mended ... before made things" | `DESIGN.md` stage 3 ladder (no number); rung 8 (overtaken); `WANTS.md` tests 9 and 10 | No | As quoted; `WORLD-AND-MEASURES.md` section 2: "An animal changes a thing, the change lasts, and it or another animal uses the changed thing (stage D ...)" |
| Fire | World map: fire as heat on fuel, with rules (`DESIGN.md` "Fire"); animals flee it (`core/src/animals.rs`, "fire is danger to every body"). Fire used by animals: **only named** ("Fire is carried, kept, lost for a generation, and stolen back", `WANTS.md` item 68; "fire kept for generations before anyone can make it", `VERTICALS.md` part 9; "fire, drying, cooking as rows in a table", road item 3) | World map fire only. Pen: no fire | No | No | As quoted |
| Stored food (outside the body) | **Only named.** "food hidden for later" (rung 6); "stores" (road item 7); "someone stores food because they will be back" (`VERTICALS.md` part 12). Fat inside the body is built and measured | No | Rung 6 (overtaken) | No | As quoted |
| Groups (bands, kin, rank) | Named with outline: "a group is whoever moves and shares together. Family, band, tribe, feud, alliance are the observer's names" (`VERTICALS.md` part 10); "several bands with some movement between them" (`PLAN.md` 1E) | World map: scripted weights "near others like itself, near kin" (`LIFE.md`). Pen: eight animals in one pen, no groups | Rung 5 and build 5: "A habit seeded in one animal outlives it in at least 1 band of 3" (overtaken) | World map: "herds pile into one square" (`HANDOVER.md` section 3) | As quoted |
| Custom that outlives its finder | As for copying, plus `KERNEL.md`'s loop "Custom ... copied by watching, with errors" | No | Dish proof 7 (overtaken); `WANTS.md` test 8 | No | The owner's open question, unanswered: "how will a civilization keep a rare invention where it was 0% chance of surviving, teaching and replication?" (`STORY.md` section 9) |
| Language | **Not designed and only negatively named**: "Words put in their mouths. No language of ours in their heads" (`WANTS.md` not wanted 20). `VERTICALS.md` part 8 assumes "answers spread by telling" without saying how telling works | No | No | No | As quoted |
| Explanations and beliefs | Outline: "surprise opens a question; candidate answers ... are scored against what was witnessed; answers spread by telling" (`VERTICALS.md` part 8) | No | No | No | As quoted |
| Settling, places, farming | Outline: "A place is what repeated use leaves behind" (`VERTICALS.md` part 12); taming and planting: "Base: nothing new" (part 11); "Planting is the far edge of this stage, reached through a slow partnership between a thinker and a plant, not as an invention" (`DESIGN.md` stage 3) | No | No | No | As quoted |
| Needs beyond the body (eras) | Named: "An open list of needs, some never met by a full stomach" (rung 9); reading listed (`PROGRAMME.md` section 10 item 3) | No. The contract gives six body readings and two spare places | Rung 9: "What they do changes when the easy needs are met" (overtaken; no number) | No | `PROGRAMME.md`; `CONTRACT.md` 1b |
| Bodies that change over generations; new kinds | Yes for the world map and the dish (`LIFE.md` sections 2 and 4; `KERNEL-SPEC.md`) | World map (twenty genes, scripted behaviour weights); dish | Rung 3 "within 10 to 400 generations" (overtaken); `WANTS.md` test 2 "within 50 generations" | World map: "Radiation ... at radiation 2.0 ... the number of kinds rises (1963 against 68)" is for plants (`DESIGN.md`); animals: coat rose "0.50 to 0.57" in one world (`LIFE.md`) | `HANDOVER.md` section 5 item 9: "Whether enough trials fit in the time a person will wait is a calculation to do, not a hope." Not found done |
| The join between the pen and the world map | **Not designed, on purpose.** "The join itself is left undesigned on purpose; it is milestone 5's problem and ours to invent" (`PLAN.md` 1H). "Until solved, everything that learns runs as an individual" (`PROGRAMME.md` section 9). `PROBLEM.md` 13.6: "Not designed. Hard part H." `KERNEL.md` section 4 sketches an "ages clock" for the kernel design | No. The pen is a separate program; its "big" setting is a 96 m pen, not the map | `KERNEL.md`: "accepted only if the same century run both ways agrees" (no tolerance) | No | As quoted; `WORLD-AND-MEASURES.md` section 2 puts the move after stage F |

### 4. Places where a step is said to follow from the one before

Quoted as written. Each is a claim that one mechanism will be enough for the next step.

| Claim | Where |
|---|---|
| "**Watching:** seeing another act and what visibly followed adds to my picture ... Custom is this, repeated." | `KERNEL.md` section 3 item 7 |
| "With more nerve, run the picture forward a few steps first ..., which is all that planning, carrying a stone to a nut, or making a thing to make a thing require." | `KERNEL.md` section 3 item 6 |
| "**Other minds as evidence:** seeing another act and seeing what followed adds to my picture, at a discount. This one line is what makes habits, traditions and tools spread." | `WANTS.md` part 4 item 7 |
| "Later still: an animal whose inborn links happen to lean toward what its parents had to learn does better, so what is learned every generation slowly becomes inborn. Nobody codes this; it follows from 2." | `BRAIN.md` "Instincts: fed now, bred later" |
| "the learned links take the properties of two things at once from the first build, so the maker is the same brain grown larger, not a second design." | `PLAN.md` section 1D |
| "Machines and cities are possible in this design because nothing in it is a list of ages." | `VERTICALS.md` part 12 |
| Taming and planting: "**Base:** nothing new. A thinker and another living kind change each other over generations, by the rules of parts 4, 5 and 6." | `VERTICALS.md` part 11 |
| "**Copy with errors, keep what works.** Genes now; later skills and the designs of made things. This replaces any tech tree." | `DESIGN.md` "Three engines" |
| "Whatever passes here is carried into the game by its code, not rewritten" | `WORLD-AND-MEASURES.md` section 2 |
| The lead's own warning against this, 27 Nov: "The stages were written for animals. The makers of milestone 3 onward need the picture of what follows what, relations between two things, and copying of a way of doing, and those must be designed in, not left as 'later regions'." | `PROBLEM.md` section 13 item 4 |

Where an argument is given rather than assumed: `PLAN.md` section 1E states, from reading, the
conditions under which a find survives copying ("when a learner has several others to copy and
favours the better ones; when fewer than about half of passings-on lose it; ... when groups are
partly, not fully, in touch; and when made things last"); section 1C works out that "1,000
generations is about 8 hours" and that "a truly rare invention by heredity alone does not [fit],
and should not be waited for". Neither has been tested in either program.

---

## Reading

What the writer makes of the record above. None of this is in the record.

**The plan is short and then stops.** The record has tests with numbers for the first three
milestones only, and all three sit inside one pen, one kind of body and one exam. After them the
only staged plan is the table in `WORLD-AND-MEASURES.md`, a page that calls itself "the design's
reasons, not ... the state of things". Its stages D and F have one test each, neither with a
number that could fail cleanly ("twenty admitted worlds of three kinds"; "an inherited trait
shifts in the direction predicted"); stage E and everything after F have none. The owner's far end
(humans, villages, farming, cities) has no test at all, and the one general check offered
(between 0% and 100%) gives no line in between.

**The nearest milestone has no pass mark either.** "Alive at day 160 on held-back worlds" does not
say how many animals. It is a hand-back point for the builders, not a bar, but it is also the
point at which the lead next sees a result.

**Old plans had more tests than the present one.** `PLAN.md` and `PROGRAMME.md` (both overtaken)
wrote numbered tests for hunters, young, bands, habits and signals ("at least 1 band of 3", "20
years on 5 seeds"). Those tests were dropped with their plans; none was carried into the present
stage table. The present record therefore holds fewer checks on the road to a people than the
record of 27 Nov did.

**Which steps are assumed.** Of the twenty-one steps listed (counted here: the rows of the table in section 3), the pen has code for four (the untold
forager, others as rows, watching as an unused block, using a held thing) and measurements for
two (the forager, not yet alive at day 160; others mattering for food). Breeding, young, hunting
and groups exist only in the world map's scripted animals, which `HANDOVER.md` calls scaffolding
and which the pen's rules forbid. Teaching, stored food, fire use and language are only named.
The join between pen and map, which every later step needs, is "left undesigned on purpose".

The documents lean on one mechanism for most of the way: a learned picture of what acts do,
weighted for what others are seen to do, run forward a few steps. `KERNEL.md` and `WANTS.md` say
custom, planning, tool making and the spread of tools all follow from it. No argument is given for
that beyond the sentence, and the record now holds evidence against its first link: both builders
found that the learned forward part gives credit to the wrong act, and selection removed it.
`BRAIN.md`'s claim that learned habits "slowly become inborn" with "nobody codes this" is stated
as following from heredity alone; no calculation of the generations it would need was found.
`VERTICALS.md` reasons that cities are possible because nothing forbids them, which is an argument
for possibility, not for arrival. The lead noticed the gap on 27 Nov (`PROBLEM.md` 13.4) and said
those parts "must be designed in"; the record after that date does not design them.

**A tension the record does not settle.** The owner asks for humans and civilisation; the lead's
own lists say people are "not the goal" and that "thinkers may never arrive". Both stand in the
current documents. Which one a milestone should be judged against is not written.

---

## Not known

| Question | Where looked | What would answer it |
|---|---|---|
| How many animals, in how many held-back worlds, count as "alive at day 160" for the hand-back | `LOG.md` 30 Nov; `ML-TASK.md` | The lead writing the figure down |
| Whether the exam's twelve worlds will be drawn from 47 to 60 (seven held-back seeds are already used) | `ML-TASK.md` sections 3, 4.4, 5; builders' logs | A written decision before hand-in |
| What "three kinds" of world in stage D means | `WORLD-AND-MEASURES.md` section 3 law 10, section 8 | The lead's specification of the world family |
| What size of shift, over how many generations, passes stage F | `WORLD-AND-MEASURES.md` sections 6, 8 | The paper sum the page promises (generations per hour of waiting), then a written threshold |
| Whether the paper sum of generations against waiting time was ever done | `WORLD-AND-MEASURES.md`; `PLAN.md` 1C (gives "1,000 generations is about 8 hours" for the old pen only); `HANDOVER.md` 5.9 | A search of the session transcripts; or the sum done for world A's 320-day lives |
| Whether a scripted copier will be built, and what result proves the watching block | `CONTRACT.md` 1e; `LOG.md` | A written spec and pass mark for the copier |
| Whether the old table mind's copying ("watch_trust") was ever measured | `PROBLEM.md` section 8 says the table mind "learns and copies"; `LOG.md` has no measure of it | The old pen's run files, or a run with watching set to zero against its default |
| Which current document governs the long plan: `KERNEL.md` (named in `CLAUDE.md` as winning), `WORLD-AND-MEASURES.md` (stage table), or the road in `PROBLEM.md` | All three | The owner or lead naming one |
| What the Work OS "road" note and project State now say about milestones | Not read (outside the repository) | Reading them |
| Whether the owner's far end is a people (humans) or any thinker | `STORY.md`; `PROBLEM.md` section 3; `WANTS.md` part 2 | The owner asked |
| Whether any step in section 3 can be tested in the pen as it stands, without breeding or the map | `WORLD-AND-MEASURES.md` section 2 (watching, making a lasting change) | A design note listing which steps the pen's rules allow |
