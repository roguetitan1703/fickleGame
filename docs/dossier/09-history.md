# 9. History: what the project believed, and what changed its mind (23 to 30 Nov 2026)

This document answers three questions, and nothing else:

1. In order, what did the project believe at each point, and what changed its mind?
2. Which results came out well (or badly) where the record says the cause is unknown, gives no
   cause, or gives a cause that was never tested?
3. Which results does the record itself flag as not to be trusted?

Part one, **The record**, holds only dated beliefs, quoted words, figures and their sources.
Part two, **Reading**, is the writer's judgement. A list headed **Not known** ends the document.

## Words used here (defined once)

- **The owner**: the person whose project this is (called "Om" in the files).
- **The lead**: the strongest AI model, which designs, writes predictions and judges; it wrote
  nearly every file quoted here. **Workers** or **builders** are smaller or separate AI sessions
  that build code and run it.
- **The world map** (or "the engine", folder `core/`): the first simulation, a large generated
  world with water, heat, soil and plants in real units, shown as pixel art in a browser page.
- **The dish**: a small separate program (branch `dish`) meant to prove a single design for
  life (chemistry, bodies, heredity, minds) before putting it in the world map.
- **The pen**: a small fenced world measured in metres and minutes (folder `pen/`), with a few
  animals that have bodies of parts and a mind. "The big pen" is its 96 m version with seasons.
  "World A" is a second, rebuilt pen (from 28 Nov) beside the old one.
- **The table mind** (also "the old mind", `pen/src/mind.rs`): the pen's first mind. It keeps a
  table of what each act on each kind of thing did to each need.
- **Needs**: numbers read off the body (energy, water, damage, tiredness, cold, fullness and,
  early on, loneliness), each a distance from comfort.
- **Candidates C1 to C7, N1, N2**: the brains specified and built on 27 Nov (`CANDIDATES.md`).
  C1 "need columns"; C2 "judges and a doer"; C3 "instinct tree" with later versions C3b, C3c,
  C3d; C7 "reckons each option by how much better off it leaves the body"; N1 and N2 small
  networks. C4 to C6 were listed and never built.
- **Test situations T1 to T14**: fourteen small one-animal set-ups, each made to show one
  ability (`PROGRAMME.md` 6.4, `TESTS.md`). Eleven were built with pass marks. "Met" means a
  situation's pass mark was reached.
- **Tuning seeds / passes**: worlds 1 to 10, on which a builder could change marked constants
  in a counted number of full runs ("passes"), at most 20 per candidate.
- **Breeding** (also "evolve", "earlier lives", "training"): a search outside the world that
  copies and varies a brain's settings over generations and keeps those with the best score.
- **The judge**: the program that runs a brain in the pen and counts animals alive, days lived
  and fat kept.
- **Worlds by number**: each world is made from a seed number. The files split them into
  debugging, building, checking and sealed ranges; the split changed over time and is quoted
  where it matters.
- **Scripted animals** (measuring tools, never brains): the **random** one; the **idler** (stays
  near its birthplace); the **grazer** (walks to the nearest harmless food, never handles
  anything); the **thrifty grazer** (grazes until its gut is half full, then rests); the
  **sleeper** (a thrifty grazer that lies still through the hard season); the **knower** (told
  the whole world); the **finder** (told the world's rules, but knows only things it has itself
  perceived). A **patient** finder limits its looking about to 120 minutes a day; a **restless**
  finder does not. A **told finder** is a finder told a rule the world changed (for example that
  a food has become harmful); an **untold** finder is left with the old rule.
- **Table animal**: a scripted animal built on 29 Nov from the brain's interface alone, with
  at most 64 numbers set mechanically, to test whether a plain table could pass the exam.
- **The contract** (`CONTRACT.md`): the fixed list of what a brain is given at each decision,
  what it may do and what it never sees. Frozen at version 2 on 29 Nov.
- **The exam**, **the sheet** (`ML-TASK.md`): the task handed to the two brain builders: build a
  way of learning with at most 64 inborn numbers, judged on worlds it was not built in.
  **Item 2** (the "learning item") is the exam's test of learning in life: a food is made
  harmful partway through, and the brain must stop eating it.
- **Inborn numbers** (the "inborn list"): up to 64 numbers a brain starts life with. The
  **physics-only list** is a list set from the body's own numbers (`BODY-NUMBERS.md`) alone.
- **Held-back worlds**: worlds kept out of building and selection, used once for checking.
- **Outside review**: a separate AI session, not the lead, asked to attack the work. Six were
  filed (`research/20` to `25`); review six had five follow-ups, called **re-checks**.
- **Builder A** (branch `brain-a`) and **Builder B** (branch `brain-b`): the two brain builders
  started on 29 Nov.
- **Selection**: from 29 Nov, a search over inborn lists ranked only by animal-days lived.
- **Frozen from birth**: a run in which the brain's learning is switched off from the first
  minute. **Shuffled list**: the inborn numbers put in random places.

---

# The record

## Sources

The spine is the commit history: `git log --reverse --format='%ad %h %s' --date=short` on
branch `pen-a2` (335 commits, 23 to 30 Nov 2026), and the commits that branches `brain-a` (12
commits) and `brain-b` (13 commits) add to it after their common point (`9c5c1c8` for A,
`a28af65` for B). Branch `pen-a2-open` adds two commits (E41, no numbers). Dates below are
commit dates unless a file gives its own date. The other sources are named at each line:
`docs/HANDOVER.md`, `STORY.md`, `PROBLEM.md`, `PLAN.md`, `PROGRAMME.md`, `CANDIDATES.md`,
`BODY.md`, `BRAIN.md`, `WORLD-AND-MEASURES.md`, `ML-TASK.md`, `LOG.md` (2,197 lines),
`docs/research/20` to `25` (outside reviews) and `28`, the builders' logs
(`27-agent-a-log.md` on `brain-a`, `27-agent-b-log.md` on `brain-b`), and the owner's words as
typed in the lead's session transcript (`82089714-....jsonl`), quoted exactly with their typing
errors. The transcript stamps messages in UTC; dates here are local (UTC+5:30): "are our results
skewed" 27 Nov, "what are the root assumptions" 27 Nov, "drop them, the labs" 28 Nov, "go with it"
29 Nov, "even if at random" 29 Nov, "I don't want to you to hold them" 30 Nov.

## 1. The chronology

Each turn gives: the belief as written at the time; what overturned it; what was done next.

### Turn 1. 23 to 24 Nov: a world built from quantities, then the owner's doubt

**Belief.** The first commit (23 Nov, `b19bec1`) is "Stage 1: land and plants from quantities,
with brushes, lenses, dials and fork". The log has 84 commits dated 23 and 24 Nov (worked out here:
entries 1 to 84 of the `pen-a2` log), most of them building the world map: water, ice,
groundwater, terrain, heat, a settings table, a recorder of "discoveries", pixel art.
The goal as the owner first stated it (`STORY.md` 4): "I don't want to dictate the future. I just
want to make the ingredients and things so that right things would get discovered".

**What overturned it.** The owner, 24 Nov (`STORY.md` 11): "I don't see much purpose here right
now. Even if we pass 1,000 years, the tree's height won't keep growing, the tree's shape would not
grow. It's still very much basic and underwhelming." And: "I'm feeling it to become boring,
slowly. I'm not able to see how I could make it interesting for me." The recorder "finds about
527 things per world; 8 of the top 25 are statistical artefacts and the rest read as alarms"
(`HANDOVER.md` 3). Measured weak spots in the live world: "hunters die out within three years in
all ten worlds tried; herds pile into one square" (`HANDOVER.md` 3).

**What was done next.** The owner asked for one design "in one go" (`STORY.md` 13). Commit
`cb0bccc` (24 Nov): "Design: the kernel. One grammar (substance, field, thing, recipe, mind,
meeting), four loops of try-keep-copy-vary, proved small in a dish before built large".

### Turn 2. 24 to 25 Nov: the dish

**Belief.** One design, proved in a small program (the dish) "with ten proofs to pass before any
of it enters the big world" (`HANDOVER.md` 4).

**What overturned it.** "Six builds in two days. None reached the ten proofs." (`HANDOVER.md` 4.)
Build 2 had "Life in 0 of 30 worlds"; build 4 "Life in 97 of 100; 9 of 31 dishes passed 50,000
living"; build 6 "2 of 9 expectations passed". "**Nothing in two days of this work produced
anything the owner could watch.**" The owner's instruction for the next session: it "needs to
tear apart the approach and see the problems and fix them instead of working under the same bad
assumptions" (`HANDOVER.md`, top). The lead listed eleven of its own untested assumptions
(`HANDOVER.md` 5), among them: "'Built in one go' was read as 'one program holding everything
from the first day'"; "The dish drifted into evolving life from nothing"; "No budget was worked by
hand".

**What was done next.** `HANDOVER.md` 6: "Consider proving the mind first: a handful of
hand-made creatures with real bodies and the section 4 mind, in a small pen with provided food".
The world map was left as it was; the work moved to the pen.

### Turn 3. 26 Nov: the pen and its table mind

**Belief.** Commit `4b0fcff` (26 Nov): "The pen: six hand-made creatures with bodies of parts and
a learning mind, in a small world of materials that react". `PROBLEM.md` 8: "Milestone 1
passed."

**What overturned it.** `PROBLEM.md` 8: "In milestone 2 nearly all die in the first winter."
`BODY.md` 1: "Winter failed on those numbers (measured 26 Nov: lying still cost 1,750 kJ a day
against a store of 12,500)." Through 26 Nov a run of commits corrects the mind or the world by
hand after tracing single creatures (for example `fc3e571`: "rules corrected after tracing single
creatures"; and `3da3808`: "an act is blamed only for the harm it
did itself (a creature struck while resting no longer learns that resting wounds)"). The lead's
summary, `BRAIN.md`: "Five passes of hand corrections in one week were all this one fault", the
fault being that the table "senses in classes, matches exactly, learns one average with no
surrounding conditions, blames whatever act was under way" (`PROBLEM.md` 9). `RESEARCH.md` 1
(27 Nov) found the same fault in the 1990s game *Creatures*.

**What was done next.** 27 Nov: a proposal for a new brain "of cells and links in the image of a
real animal brain" (commit `21670c4`, "not yet accepted"); four rounds of reading
(`research/00` to `17`); a statement of the whole problem (`PROBLEM.md`); a new body.

### Turn 4. 27 Nov: the rebuilt body

**Belief.** `BODY.md` 10, written before the run: "3. Mean fat at the end of autumn is above the
end of summer in at least 4 of 5 seeds, because hunger now follows the day-length target." "4.
Guess, held loosely ...: at least 8 of 12 alive at winter's end."

**What overturned it.** `BODY.md` 10a: "All eleven bench rows were in band at the first run with
no constant tuned"; but "3 and 4 failed (fat fell from summer to autumn on 5 of 5 seeds; 13 of 60
alive at winter's end)". After one change to how hunger is read (`21eb808`), `BODY.md` 12: "47 of
60 alive at winter's end (the first build had 13, the old body 2)" and "Failed: fat is lower at
the end of autumn than at the end of summer on 5 of 5 seeds (0.094 to 0.076 of mass)."

**What was done next.** "Not known: why autumn loses fat. ... The body is not changed again for
this. The hand-written forager of the test set answers it: if that one fattens in autumn, the
fault is the old mind's." (`BODY.md` 12.) No result of that forager test appears in the record
(searched `LOG.md`, `CANDIDATES.md`, `BODY.md`, `TESTS.md` for "fattens", "autumn loses", "fat
fell").

### Turn 5. 27 Nov: the programme of candidates and fourteen test situations

**Belief.** `PROGRAMME.md` 6.2 (27 Nov) lists six candidates, C1 to C6, and fourteen test
situations "fixed before any candidate is built" (6.4). "**The lead's guess, recorded so it can
be wrong:** C1 wins rung 1". `CANDIDATES.md` 8, before any build: "Count: C1 seven, C2 seven, C3
six or seven" situations met of eleven.

**What overturned it.** `CANDIDATES.md` 14: "Tuning seeds, situations met of eleven: old mind 4,
forager 3, `c1` 0, `c1-replay` 3 ..., `c1-one` 1, C3 2". "C1 is set down as failed on our animal,
by the line written in section 11". "C2 is not built this round. Its judges were C1 whole." After
round one: C3 met 5 (`CANDIDATES.md` 16), and "What was written before the builds was wrong in
rules ten times in one day". Round two: C7 "set down as failed by the line written before its
first run: under five after two rewrites (1, 2, 2)" (21); C3b 6, then 7 (21, 25); C3c 7 (26).
`PROGRAMME.md` 6.2a: "The lead's guess above ('C1 wins') was wrong."

**What was done next.** Each failure produced a written rule change for the next build (sections
10 to 26). C7's lesson as written: "**A reckoning mind needs born values good enough to live on
from the first hour**" (21).

### Turn 6. 27 Nov: the tuning passes

**Belief.** A builder "may tune only constants marked **[tune]**, within the counted allowance of
20 passes over the tuning seeds" (`CANDIDATES.md`, top). Tuning was to be stopped when "the
misses left are rules, not numbers" (16).

**What happened.** C3: nine passes used; "tuning is stopped because the misses left are rules,
not numbers" (16). C3b: passes 4 and 5 moved the trust in a place only seen from 0.3 to 0.7 to
0.9; at 0.9 situation T10 was met "on the mark exactly (20 of 30), so it is the weakest of the
seven and the one most likely to fall on the test seeds" (25). The test seeds (101 to 130) were
never run: "That is not yet a result: the test seeds (101 to 130) have not been run" (16);
`PROGRAMME.md` 0 item 5 kept them unused.

### Turn 7. 27 Nov: networks N1 and N2, and breeding

**Belief.** `CANDIDATES.md` 23 ("Om asked for it now"): the first network should have "weights
fixed in life and bred across earlier lives". Expected for N1: 2 to 4 situations, score rising
fast by generation 20 (27).

**What happened.** N1 "stopped at 0.60 from about generation 30; 140 more generations added
0.02"; it met 2 of 11 (27). Three breedings: scores 0.44 to 0.63, "So 0.6 is the method's
ceiling here, not one run's luck" (28). N2, copied from the instinct tree: "chooses as the tree
did in **93.3%** of decisions" but "take-in 24%"; met 1; bred from the copy, score 0.91 and 5 met
(30). "So the weights were never the trouble; the start was." The tree (C3c) bred: score "0.75
by hand, 0.95 bred", same seven situations, T10 fell from 18 to 11 pairs: "the score rose while a
situation fell, so the score does not pay for what T10 tests" (29). With three curiosity numbers
put back by hand, 8 met; bred again on a score that pays for curiosity ("set v2"), "**Eight met,
no number set by hand.**" (33).

### Turn 8. 27 Nov: "are our results skewed": the brains that met small situations died in the pen

**Belief.** By section 33 the best brain was the bred tree with 8 of 11 situations met, against
the old table mind's 4 (`CANDIDATES.md` 29, 33).

**What overturned it.** The owner, 27 Nov (transcript): "And is our results, like, are our
results skewed, you know, like based on what we're evaluating? I see that we're only checking for
a couple of things." The leaders were then run in the big pen for a year, 12 animals
(`CANDIDATES.md` 32):

| | Alive of 12 at winter's end, starts a / b / c | Small situations met |
|---|---|---|
| Old mind | 8.0 / 4.2 / 10.3 | 4 |
| C3c, hand numbers | 0.1 / 0.0 / 0.1 | 7 |
| C3c bred, curiosity kept | 0.0 / 0.0 / 0.0 | 8 |

"**The brain that passes eight small situations cannot live a week in the pen; the one that passes
four keeps most of its animals to spring.**" The bred tree's twelve "were all dead by day 4, of
damage": "It ate them anyway: 290 of its 426 meals" (bitter berries), because breeding raised the
pull of hunger ninefold and nothing raised the brake (34).

**What was done next.** "Every brain is reported with two numbers from now on"; "Breeding lives
must include the pen itself" (32). C3d with a pen life in breeding: "2.6 (1-4) / 3.5 (1-6) / 3.9
(1-6)" alive, against the old mind's 8.0 / 4.2 / 10.3 (34). Bred again on a whole pen year: "The
score did not rise", median alive 3.5 / 4.0 / 2.0; "A year of winter in its breeding bought
nothing: the tree's seventeen numbers are at their ceiling, and what it lacks is not a number"
(35). This reading was later rejected by review one (see Turn 10).

The owner again (transcript, same period): "I feel the lab tests are like inaccurate. They just
show completely different picture of what happens in the real world. I told you, our testing is
too skewed."

### Turn 9. 27 to 28 Nov: the step back on the approach

**Belief.** Up to 27 Nov the method was: hand-written candidate brains, small situations as the
judge, the old mind as "a floor to beat".

**What overturned it.** The owner (transcript): "DONT YOU THINK ITS time to come to the design and
pproacha nd what are we doing wronmg\nthis is a lot of rounds of passes and fixes\nwhat are the
root assumptions that are wrong". `CANDIDATES.md` 35 lists four, "the lead's own: the small
situations were made the judge where the pen should be; behaviour was written by hand where
breeding in the pen should shape it; the old mind was treated as a floor to beat and never
studied; the form of the brain was taken for the main question when the start and the shaping
world mattered more." Read from the code, the old mind "is a general learner, not a set of
instincts"; it does ten acts and the tree five; in six days it made "19,417" handling acts
against the tree's 0.

**What was done next.** The owner: "You should drop them, the labs. I think the pen judges,
basically there should be one test where it records and sees." `PROGRAMME.md` 0, "Ruling of 28
Nov": "**One test: the pen.**"; "**No hand-written behaviour.**"; "Kept, main line: the old mind";
"Retired: the instinct tree (C3 to C3d ...), the reckoning brain (C7), the first learner (C1), and
the network copied from the instinct tree (N2)". The old mind's 33 settings were bred in the pen:
"11.68 / 11.82 / 11.45" alive on fresh worlds 61 to 100; "The expectation was wrong in size:
most of the starving was numbers." (`CANDIDATES.md` 36.)

### Turn 10. 28 Nov: "approach this as serious research": repeats, a floor, and the first two outside reviews

**Belief.** `CANDIDATES.md` 36 as first written: pen breeding fixes the old mind.

**What overturned it.** `PROGRAMME.md` 0a, written the same day: "What was not research in the
work up to section 36 of `CANDIDATES.md`, stated plainly: results rested on one training run
each; no spread was reported; there were no floor or ceiling runs in the pen". LOG E1 repeated
the training four times: draws 4311 "0.35 / 0.20 / 0.30" and 4314 "1.88 / 1.20 / 4.33" against
4301's "11.68 / 11.82 / 11.45"; "'Pen training fixes the old mind' is withdrawn." Review one
(`research/20`, "3 critical, 5 high, 8 medium, 6 low") found "the first exact repeat of it failed
completely" (C1), that "The training score cannot be expected to select for living the year"
(C2), and that "'Alive at winter's end' is three different tests" (counted at run day 45, 60 or
38 by start) (C3). Under a new judge counting every start to day 60, the old mind as written fell
to "4.78 / 5.60 / 4.80" (E8). Then E9, a floor: a grazer that "walks to the nearest food and never
handles anything keeps 10.7 to 11.5 of 12 alive"; "Read plainly: the old pen never required
handling, tools or learning, and nothing reported in E1 to E8 as 'trained' is evidence of more than
grazing." Review two (`research/21`, the frame): "of thirteen wants, zero are measured well, one
(W4) is measured through authored puzzles, and one (W7) is measured with the sign inverted"; it
endorsed the owner's words "we will teach it bullshit, it will learn bullshit" as "correct as a
description of the frame".

**What was done next.** `WORLD-AND-MEASURES.md` (28 Nov): one world first ("stage A"), four
scripted animals, measures as code. Section 6: "Breeding settings outside the world on a score the
lead wrote is ended, for every purpose." Section 7: "There is no candidate today. The old table
brain is retired as candidate and as reference." (This contradicts `PROGRAMME.md` 0 of the same
day, which keeps the old mind as the main line; both texts stand in the files.) Section 6a, "No
build-train-widen-train loop (Om, 28 Nov)": "What is fixed is the contract, not the content";
"A brain is never trained on a pen."

### Turn 11. 28 Nov: world A, the knower, and the finder

**Belief.** E10, before the build: the grazer "still lives, 8 or more of 12 at day 160"
in a 160-day year. E12: the knower keeps "10 or more of 12 alive at day 160". E13, after giving
bodies reach: "So world A passes its own test as written".

**What overturned it.** E10: grazer "12 / 12 / 12 / **0**"; "Every grazer starves about 22 days
into the hard season", because "it eats about 2,800 kJ a day and walks about 570 minutes a day
looking for more". E11: the thrifty grazer, built to fix that, also died ("The lead's model of
these scripts has now been wrong twice in the same way"). E12: twelve knowers "0.4" of 12 at day
160, because "a body can act only on the eight nearest things it senses". E13's pass was withdrawn
after review three (`research/22`): "The reported numbers are true. The reason they pass is not the
one given": the knower's rule of yielding to a nearer animal "read the place of every animal in
the pen"; without it "twelve knowers fall to 0.5 alive". E14: "E13 claimed a pass from a tool that
used knowledge no animal can have. E13 changed two things at once ... The number of animals was
never derived; twelve was carried over from the old pen."

**What was done next.** The finder (knows rules, only what it perceives): "lives at four, barely at
six, and not at eight" (E14). E15 to E17 added plain body readings, looks dealt per world, a full
energy ledger (closes "to within" 6e-12) and measures as code.

### Turn 12. 28 to 29 Nov: the contract and the scale, reviews four and five

**Belief.** `HAND-DAY.md` section 0, "time is scarce" (quoted as withdrawn in LOG, review four).
E22 rule: the fat limit of 0.2 "is adopted for the exam world only if at least 5 of 6 patient
finders live two years".

**What overturned it.** Review four (`research/23`): "**Do not freeze now.**" The lead's reading:
"Every missed prediction since E9 erred the same way: I expected an animal to bank energy and it
walked it away"; "`HAND-DAY.md` section 0 ('time is scarce') is wrong as built: energy for moving
is what is scarce." E21: the scale moved because of one fault, the order of a list cut at 24
things: "Switching back only the order of the list ... reproduces contract 1 to the byte"; "Every
finder figure since E14 was depressed by that." E22: the fat limit was not adopted by its rule.
Review five (`research/24`): "**Freeze the contract now: no.**" "**Hand out the exam sheet now:
no.**" LOG withdrew four E22 statements; on the fat limit: "The reviewer ran 0.25: six finders live
in every world. One step turns nobody into everybody. E22 shows only that 0.2 is on the wrong side
of a cliff." E23: "The sleeper as built tests nothing"; "E23 and the sleeper half of E24 are
neither right nor wrong; they are void."

**What was done next.** Contract version 2 built as a setting; the scale restated "under
contract 2 only"; the sleeper mended (E26: "none alive at day 160 in any of the 12 worlds").
Review six (`research/25`): "Freeze the contract: yes ... Hand out the sheet: no". 29 Nov, the
owner: "I recommend freezing now.\ngo with it". LOG: "Contract version 2 is frozen as it stands at
this commit" (`7489576`).

### Turn 13. 29 Nov: the told finder and the exam's learning item, through five re-checks

**Belief, at each step** (all `LOG.md`):
- After review five: item 2's "margin twice what the same procedure gives the scripted finder",
  with "a freeze the brain's author does not write" (the "hold": the brain put back each morning
  to its state on the change day).
- E28 prediction: told against untold finder, energy intake "above zero in at least 10 of 12 for
  `harm` and for `looks`".
- E31 prediction: a finder that learns in life, under `harm`, "Figure above zero in at least 10 of
  12 worlds ...: passes."
- After E35: "Why nothing that does not learn can pass: both runs are the same brain, the same
  world and the same sights until the change."

**What overturned each.**
- Review six: "**The learning item's margin was twice a number that is zero.**"
- E28: "`harm`: the quantity I chose is wrong. The untold finders all die of damage within four
  days of the change"; "`looks` and `move`: the finder cannot show anything."
- E31: "BELOW zero in all 12 worlds: -37 to -128, mean -92 kJ per animal a day. ... Wrong, and
  wrong in sign"; "Energy taken in cannot see the avoiding of a harm."
- Second re-check: "**A brain that learns nothing passes the learning item.**" (a brain that
  notices it was loaded: "+18, +4, +35, +22 against the floor of 5.6").
- Third re-check: "A 30-line brain keeps the date in its saved state ... mean +9.1 against 5.6.
  It learns nothing." The lead: "Mending tells one by one is the loop the owner asked me not to
  run. ... the root is my choice of control". The hold was dropped (version 3).
- Fourth re-check: "**A brain with no memory passes item 2.**" ("Rest while the body is hurt").
  The lead: "My sentence 'nothing that does not learn can pass' was false." Version 3.1 reads the
  poisoned food's share of all food eaten.
- Fifth re-check: reviewer "**hand out the sheet: yes**"; "The lead does not" agree, because a
  three-bite learner failed; "The sheet is held for E38".
- E38: "untidy learners pass, and the sheet is clear by the lead's reading". E39: a bite at 0.15
  "kills a slow learner"; "So 0.15 is the lead's mistake in the other direction". E40: at 0.05
  "Every prediction holds."

**What was done next.** The sheet now reads: change day drawn between day 40 and 50; one bite of
the poisoned food costs 0.05 of the damage that kills; item 2 passes at five sixths of the worlds
that count (`ML-TASK.md` 5). The sheet says what item 2 does not show: "A hand-written rule that
remembers which thing hurt would show the same".

### Turn 14. 29 Nov: two independent builders; the body's numbers alone are not enough

**Belief.** `ML-TASK.md` 4.4 and `BODY-NUMBERS.md` (`43f0c7e`): "the physics-only list handed to
every brain agent alike". Builder A's plan (research 26) predicted "7 of 8 alive at day 30";
Builder B's revised prediction for its first year: "Mean alive at day 30: 2 to 4 of 8".

**What overturned it.** The owner: "Start two agents". First results (LOG, 29 Nov): "Agent B, one
year, 12 worlds, physics-only list: 0 of 96 alive at day 160; 6 at day 40." "Agent A, 30 days, 12
worlds: 36 of 96 alive with its own list ..., 6 of 96 with the physics-only list." "Read together:
the body's numbers alone do not get a newborn through its first week in either design."

### Turn 15. 29 to 30 Nov: selection of inborn numbers, on the owner's word

**Belief.** `WORLD-AND-MEASURES.md` 6 (28 Nov): "Breeding settings outside the world on a score the
lead wrote is ended, for every purpose."

**What overturned it.** The owner (transcript): "even if at random, okay, like some animal would
live, right? Like they would get instincts when they reproduce and stuff, okay. If we have only
less number of animals alive, maybe we could increase the number of animals we do". LOG
decision: "Adopted. The inborn list is set by selection on survival ... This is not the breeding
the sheet ended (thousands of weights on a score we wrote, E3): it is at most 64 numbers, ranked by
living, with learning in life left on."

**Results** (both reported by the builders; for B, LOG says "the lead has not rerun them"):

| | Builder A (`brain-a` 769a56f, 422a678) | Builder B (`brain-b` 142c518) |
|---|---|---|
| Alive at day 40 of 48, held-back worlds 41 to 46, selected list | 30 | 29 |
| Own or physics-only list | own 21; physics-only 3 | physics-only 3 |
| Selected, learning frozen from birth | 0 ("all by day 2") | 0 ("all of thirst, about day 3") |
| Selected, list shuffled | 0 | 0 |
| What selection moved | "toward moving less (129 to 372 minutes a day against 484)"; damage deaths "from none to 8" | "look ahead from 6 hours to 42 minutes and the fading trace from 10 minutes to 1: it bred the future out" |

Builder A's 110-day stage: "no list keeps animals to day 110: of 720 animal-lives ... 2 reached
day 110" (`27-agent-a-log.md`).

### Turn 16. 29 to 30 Nov: two approaches kept apart; B's design fails three remedies

**Belief.** Owner's direction (LOG, 29 Nov): "the two builders are there to be two good approaches
we can trust, not the same thing twice". What the lead found: "Both builders had drifted to one
shape: a store keyed by look, a prediction of each body reading, valued by present need." B was
sent back to "no model of outcomes; a bounded single measure of how the body is doing, a critic,
and preferences over acts moved by whether things went better or worse than expected". B's
prediction: "2 to 10 of 96 alive at day 40, the drink chosen 15 to 40% of the time when thirsty
with water in reach."

**What overturned it.** LOG (30 Nov): "0 of 96 alive at day 40 (predicted 2 to 10); the drink
chosen 2% of the time when thirsty with water in reach (predicted 15 to 40%) ... Every prediction
wrong." B's log: "This is the third failed remedy." The lead set a stop line: "fewer than 10 of 48
alive at day 40 on worlds 41 to 46 with the selected list, and the design is dropped".

**What was done next.** B began selecting the failed design and coded a fourth design
("episodic worth", `agentb-ep`), "coded but **not yet built or run**" (B's log, 30 Nov 01:55).

### Turn 17. 30 Nov: the owner ends the lead's gating of the builders

**Belief.** `CLAUDE.md` (the owner, 24 Nov): "Design choices are never a worker's". The lead had
asked for "a hand-back and a ruling after every experiment".

**What overturned it.** The owner (transcript): "I don't want to you to hold them because they are
both Opus builders, right? They can efficiently figure out this machine learning problem." LOG:
"This changes the rule that design choices are never a worker's, for these two builders only, on
the owner's word." "The lead's own fault, noted: asking for a hand-back and a ruling after every
experiment put a wait into each step." The same day: builders keep their own reading records; a
second machine was added ("fingerprints identical there"); E41 was predicted (can an animal live on
food that needs one act only?). E41 has no numbers: "Running at the time of writing; results
pending" (`research/30-e41-open-food.md`, branch `pen-a2-open`).

### Chronology at a glance

| Date | Belief as written | What overturned it |
|---|---|---|
| 23-24 Nov | A world of quantities and laws will produce surprise | Owner: "underwhelming", "boring"; recorder output reads as alarms |
| 24-25 Nov | One design, proved small in the dish | Six builds, none passed; "nothing ... the owner could watch" |
| 26 Nov | Hand-made creatures with a table mind in a pen | Milestone 2: "nearly all die in the first winter"; five passes of hand fixes |
| 27 Nov | Rebuilt body: fat rises in autumn; 8 of 12 live | Bench 11/11 in band; fat fell 5 of 5; 13, then 47, of 60 alive |
| 27 Nov | C1 wins; candidates meet 6 or 7 of 11 situations | C1 met 0; C7 failed; C3 line to 7 or 8 |
| 27 Nov | Breeding networks will reach the tree | N1 stops at 0.60; N2 copy 93% agreement, 1 met; bred 5 |
| 27 Nov | Most situations met = best brain | Owner: "are our results skewed"; best brain 0/0/0 alive in the pen |
| 27-28 Nov | Hand-written candidates, small tests as judge | Owner: "what are the root assumptions that are wrong"; ruling: one test, the pen |
| 28 Nov | Pen breeding fixes the old mind | Two of five repeats die; a grazer matches every trained brain |
| 28 Nov | World A passes its own test | The knower used an oracle; without it 0.5 of 12 live |
| 28-29 Nov | Time is scarce; the scale stands | Energy for moving is scarce; a list-order fault depressed the scale |
| 29 Nov | The learning item tests learning | Five re-checks: three cheats passed versions; rebuilt twice |
| 29 Nov | Body numbers alone start a newborn | 6 of 96 (A, day 30) and 6 of 96 (B, day 40) |
| 29 Nov | Breeding outside the world is ended | Owner: "even if at random ... some animal would live"; selection adopted |
| 29-30 Nov | B's critic-and-doer will learn in one life | 0 of 96 at day 40; third failed remedy |
| 30 Nov | Design choices stay with the lead | Owner: "I don't want to you to hold them" |

## 2. Predictions against results

The project keeps its wrong predictions in `LOG.md` and the builders' logs. The last ten numbered
experiments in `LOG.md`, in order:

| Exp. | Prediction (quoted or close) | Result | Held? |
|---|---|---|---|
| E32 / E32b | Plain finder's figure "above zero in at most 8 of 12"; floor "under 20" against the learner's 59; reason given: it "dies of damage within four days" | 4 of 12, floor 0.34; then untold finder 7 of 12, floor 5.6. "**My reason was wrong.**" (the told finder takes no bite) | Numbers yes; reason no |
| E33 | Learner above zero in at least 10 of 12 on three drawn foods; finders at most 8 | 12, 12, 10 of 12; finders 2 to 5. "The size of the figure is mostly how often the poisoned food is met" | Yes |
| E34 | Learner above 5 in 10 of 12 on each draw, mean above 25 | "All three draws landed on the same food ... E35 tests one poisoning, not three" | Only "in that empty sense" |
| E35 | Learner passes 10 of 12; untold at most 2; told as the learner | 12, 0, 12 of 12 (sweet pulp only) | Yes |
| E36 | Same on the second and third foods; learner H at most 2 | 12 and 12; untold 0 and 0; H = 0 | Yes |
| E37 | Learner and told 12; untold 0; resting animal at most 2, and its share above half the unchanged share in at least 10 of 12 | Pass/fail lines held; share clause "wrong for sweet pulp: 8 of 12" | Mostly |
| E38 | Slow learner passes at least 11; wide learner "8 to 11 of 12 per seed, so it may FAIL" | Slow 12, 12, 12; wide 12, 11, 12 ("better than predicted") | Wrong on the low side for the wide learner |
| E39 | All learners pass at bite 0.15; slow learner "takes three bites (0.45) and lives" | Slow learner "8, 9, 9 of 12, FAIL. Predicted PASS; wrong." | No |
| E40 | Slow learner passes at least 11; untold fails everywhere | All held; untold dead "quicker than the two and a half weeks I worked out" | Yes (timing off) |
| E41 | finder-open: fat at day 110 40,000 to 70,000 kJ; alive at day 160 30 to 60 of 96 | No numbers: "results pending" | Unknown |

The builders' experiments in the same days (all reported by the builders, not rerun by the lead):

| Builder, run | Prediction | Result |
|---|---|---|
| A, exp. 1 (30 days) | Revised: about 4 of 8 alive per world; thirst at most 15% | 3.0 per world; thirst 21% ("wrong") |
| A, ablation | Each rule off hurts; listed directions | All directions held except "walks to unmet blocks": "off changes nothing measurable (37 against 39)" |
| A, remedy 1 | Alive at day 30 50 to 60; day 40 40 to 50 | 47; 38 ("wrong, short") |
| A, selection 40 days | Held-back: selected about 60%, own 45%, physics under 10% | 62%, 44%, 6% ("all three right") |
| A, run 2.1, off half | 0 to 2 alive at day 110; 2 to 10 makes a day | 0; 10 to 52 a day (wrong) |
| B, run 0 | At least 7 of 8 alive at day 10 | 5 ("wrong") |
| B, E-B1 | Half the animals dead of thirst by day 6 in 9 of 12 worlds; 2 to 4 of 8 alive at day 30 | Thirst deaths of that size in 2 worlds; 0.5 a world at day 40 (both "wrong") |
| B, remedy 1 | Alive at day 40 10 to 25; drink when thirsty over 40% | 6; 5% ("wrong") |
| B, remedy 2 | Drink over 40%; alive at day 40 10 to 30 | 7%; 3 ("Remedy 2 is worse"; taken out) |
| B, selection 40 days | Selected 19 to 38% alive | 60% ("wrong, better") |
| B, remedy 3 | 2 to 10 of 96 at day 40; drink 15 to 40% | 0; 2.0% ("third failed remedy") |

## 3. Results whose cause the record does not give, or gives without a test

Each line: the result, and what the record says about its cause.

1. **Fat falls in autumn under the rebuilt body.** "Failed: fat is lower at the end of autumn
   than at the end of summer on 5 of 5 seeds (0.094 to 0.076 of mass)." Cause: "Not known: why
   autumn loses fat." The forager test proposed to settle it was never reported (`BODY.md` 12).
2. **47 of 60 alive after one change to how hunger is read** (from 13; `BODY.md` 12). The change
   was named; no run separated it from the earlier body corrections made the same day.
3. **Which pen trainings of the old mind winter and which die.** "This training finds one about
   three times in five and cannot tell which it has found" (E1). Review one traced one difference
   ("the 4301 genome happens to carry a damage weight four times the 4311 one", `research/20` C2);
   no run swapped that weight to test it.
4. **The bred old mind's gain.** "Largest moves" were read from the genome file
   (`CANDIDATES.md` 36), but "A genome file is not the genome in effect" (`research/20` M2). No
   put-back of groups of settings (method rule 7, `PROGRAMME.md` 0a) is recorded.
5. **The training run "on whole years"** was "the only one that is even across starts and the
   only one whose animals end the year with their fat (0.83 to 0.92 ...). One training only, so it
   is a pointer, not a claim." (E8.) No cause given; never repeated in the record.
6. **Why the learning network `net` fails.** The first reading (interest tied to error) was
   disproved by E4b ("unfading interest is not what kills it"); "the faster it learns the worse it
   lives". Suspects "both needing code" were named and never run (E4b).
7. **N1's ceiling at 0.6, and N2's rise to 0.91.** "So the weights were never the trouble; the
   start was" (`CANDIDATES.md` 30). N2 changed two things at once (a wider row of 37 inputs that
   "sees the other options", and a start copied from the tree); no run separated them.
8. **C3b's T4 deaths stopping.** "Between pass 2 ... and pass 3 no rule of C3b changed; only the
   kit under its curiosity did ... So the earlier deaths in T4 were curiosity walking it at the
   edge of the ground" (`CANDIDATES.md` 21): inferred from what changed, not traced.
9. **C3c's deaths in T4c**: "The deaths in T4c are a real cost of the rule and are traced before
   anything else is changed" (`CANDIDATES.md` 26). No trace is recorded.
10. **C7's failure.** "I do not chase the cause; the line is there to stop a fourth patch"
    (`CANDIDATES.md` 21).
11. **Thrifty grazers' fat still ordered by fruit size after supply was held** (E24): "Likely
    cause, not yet checked". Review six later stated the cause in words ("a larger helping pays a
    walker better"); no run tested it.
12. **Thirst deaths on day 115 at six animals** (table animal two, worlds 11 and 14): "Not
    explained ... Not chased; it is the table's behaviour, not a brain's." (E30.)
13. **The mended sleeper's rich-world deaths came about six days later than the sum said** (E26;
    days 139 to 156 against 140 to 150 predicted). No cause given.
14. **The untold finder died faster than worked out** at bite 0.05 ("quicker than the two and a
    half weeks I worked out", E40). No cause given.
15. **The reviewer's three-bite learner's other eating collapsed.** "Why its other eating
    collapses is not known" (fifth re-check). After E38 the lead wrote it "failed for its own
    colour rule and poor foraging, not for being slow", an inference from E38's own learners, not
    a run of that brain.
16. **Builder A: the groups of inborn numbers "do not add up"** ("28 + 17 - 9 is far from 47, so
    they work together"). Not tested further; left to selection (`27-agent-a-log.md`).
17. **Builder A: what selection changed that lifted held-back survival from 21 to 30 of 48.** The
    list "differs from my own list in 45 numbers, most by under 20%". No put-back by group.
    Frozen and shuffled runs show learning is needed, not which numbers did the work.
18. **Builder B: selected list 60% alive against a prediction of 19 to 38%.** No cause given
    beyond the moves read off the list (`27-agent-b-log.md`).
19. **Builder B: per-act place records** made the memory correct ("0.27 against 0.009") yet "fewer
    live to day 40 (1 against 6)". No cause given; kept "since it is the design as written".
20. **Builder B: remedy 3's failure.** Its three causes are marked "Reading (not a measurement)".
21. **Builder A's last-bit noise.** Turning switches into numbers "changed the arithmetic in its
    last bits ... the same worlds then gave 39 alive at day 30 instead of 36." Accepted as noise;
    no cause beyond that.

## 4. Results the record flags as not to be trusted

| Figure or claim | Flag, quoted | Source |
|---|---|---|
| Old mind bred in the pen, 11.68 / 11.82 / 11.45 | "Withdrawn in part ... The figures below are one training" | `CANDIDATES.md` 36; E1 |
| Every "alive at winter's end" figure before E8 (old mind 8.0 / 4.2 / 10.3 and 9.25 / 5.60 / 10.30; C3d 2.6 / 3.5 / 3.9; the year table of section 32) | "'Alive at winter's end' is three different tests, and only start b is a whole year" | `research/20` C3; E8 |
| "The tree's seventeen numbers are at their ceiling" | "That reading is not supported: the score was at its own ceiling." | `research/20` C2 |
| Training scores as progress (all breeding curves) | "The training score does not separate them"; "the training score ... does not measure what the judge measures" | E2, E3 |
| E3 prediction | "written at generation 34, with its score then 0.26 and visible to me: that is a weakness of this entry" | E3 |
| E3 generation 450 and E8 part 2 (five v4 trainings) | "still running"; "Not yet in". No later result in the record | E3, E8 |
| E4 and E4b guessing-error figures; `net` life-reports | "not sound"; "void" (the act log changes the network's life) | E7, E8 |
| E4b | "ten worlds each, a pointer and not a claim" | E4b |
| E5 "comparisons ... stay valid, since all brains meet the same faults" | "not supported" (litter fills the eight sensed things) | `research/20` H4 |
| E7 fault | "withdrawn. The fault is not there, and the error was mine." | E7 |
| Old pen winter budget, and any claim about winter food before 28 Nov | "Invalidates: the ledger's winter budget ... any claim about what winter offers" (a pushed tuft grew a second one) | `research/20` H1; fixed `990e4cc` |
| "Unchanged" fingerprints for the old mind before review one | "the hash ... reads no mind state"; "`saveload --minds table` saves 0 minds" | `research/20` M1 |
| Per-animal means (fat, kJ a day) before E8 | "Per-animal figures are over the living only" | `research/20` M5 |
| E9 floor | "Ten worlds, not forty, and worlds 11 to 20, not 61 to 100" | E9 |
| E13 "world A passes its own test" | "Withdrawn ... the knower used an oracle" | E13, E14 |
| Scales of E14 to E17 | "Earlier scales (E14 to E17) are withdrawn as depressed by the list order" | E22 |
| E15 patient finder row | "run before tiredness had a cost" | E15 |
| E17 stricter count | "chosen after seeing both numbers, which is the weak way round" | E17 |
| E18 to E20 | "Built on the branch before contract version 2 (so with the old list order)" | E18-E20 |
| E22: fat limit not adopted; "280 against 560 is real room for a brain"; world 21 "harsh by chance"; "every finder figure since E14 was depressed" | "Withdrawn"; the last "True at eight; at six the difference is 4%" | Review five in LOG |
| E22 range of finder fat 18,000 to 64,000 kJ | "already broken by the reviewer's world 2" | Review six in LOG |
| "Every world has the same energy a day" | "false in effect"; "the sentence about equal energy is withdrawn" | Review six in LOG |
| E23 and the sleeper half of E24 | "void" | E23-E25 reading |
| E26 comb supply | "off by up to 21% in 10 of 12 worlds" | E26 |
| E28 intake under `harm` | "the quantity I chose is wrong"; recomputed with the dead counted | E28, E29-E30 |
| E31 intake figure | "Wrong, and wrong in sign"; quantity replaced | E31 |
| E33 floor 15.1 on draw 1 | "the untold finder's noise is one world (31, -25.8)" | E33 |
| E34 | "All three draws landed on the same food" | E34-E35 |
| Item 2 "tested both ways" | "true for finders only" | Second re-check |
| Fifth re-check, learner that generalises by size | "the runs are void (no food was drawn; all lines zero)" | Fifth re-check |
| Hand-in check | "this check helps the lead's reading; it is not a wall" | Fourth re-check |
| Small-situation results of C1 to C3d, N1, N2 | measured on tuning seeds 1 to 10, the worlds used for tuning; "the test seeds (101 to 130) have not been run" | `CANDIDATES.md` 16; `PROGRAMME.md` 0 |
| Small-situation counts as a measure of a brain | "nothing above this section should be read as 'the tree is the better brain'" | `CANDIDATES.md` 32 |
| T4 mark (1,700 kJ a day) | "The mark is at fault" | `CANDIDATES.md` 16 |
| T2 measure "fat on winter's first day" | "filled with the autumn's-end value" | `CANDIDATES.md` 32 |
| Checking worlds 61 to 100 | "they have now been looked at, so they are no longer blind" | `PROGRAMME.md` 0a |
| Retirements of C1 and N1 | "made before today on lab evidence ... are marked weak" | `PROGRAMME.md` 0a rule 8 |
| Body: gut fill; fat at end of summer | "gut fill is not in any report, so that half is unread"; "Held, by estimate" | `BODY.md` 12 |
| Builder B's figures of 30 Nov | "Numbers as reported; the lead has not rerun them." | LOG, 30 Nov |
| Builder A's selection gain | "It is 9 animals of 48 in six worlds, so it is a direction, not yet a size." | LOG, 30 Nov |
| Builder B's selection ranking | "Four worlds a generation is too few: on four other worlds the order of two lists by animals alive flipped." | LOG; `research/28` 16 |
| Builder A's experiment 1 internal counts | read from a private modified copy of the judge: "wrong of me" (copy deleted) | `27-agent-a-log.md` |
| Builder A's own list | set on worlds 1 to 4, reported on 1 to 12 ("worlds 5 to 12 are reported apart") | `27-agent-a-log.md` |
| Builder A's held worlds 41 to 46 | "have now been seen; 47 to 60 stay untouched" | `27-agent-a-log.md` |
| Differences under 5 animals in 96 (Builder A) | "I read differences smaller than 5 as none" | `27-agent-a-log.md` |
| E41 run on worlds 1 to 12 | `PROGRAMME.md` 0a rule 2 (28 Nov): "Worlds 1 to 10 are for debugging and prove nothing". E41 has no numbers yet | LOG E41 |

Statements that contradict each other in the files, both versions standing:

- `WORLD-AND-MEASURES.md` 6 (28 Nov): "Breeding settings outside the world on a score the lead
  wrote is ended, for every purpose." LOG, 29 Nov: "The inborn list is set by selection on
  survival", with the lead's note that it "is not the breeding the sheet ended".
- `WORLD-AND-MEASURES.md` 7 (28 Nov): "The old table brain is retired as candidate and as
  reference." `PROGRAMME.md` 0 (28 Nov): "Kept, main line: the old mind".
- `CLAUDE.md` (owner, 24 Nov): "Design choices are never a worker's". LOG, 30 Nov: changed "for
  these two builders only, on the owner's word". `CLAUDE.md` was not changed.
- `research/28` 13 says B's first brain "is not a packed habit" (frozen from birth, none lives);
  B's own log calls its selected act priors "A packed habit: take in and rest are favoured before
  anything is learned".

---

# Reading

This part is the writer's judgement, not the record.

**The pattern of turns.** Seventeen turns in eight days. Almost every one came from the same two
sources: an outside check (the owner's question, an outside review, a floor animal), or a run
that the lead had predicted wrongly. Very few turns came from a planned experiment working as
designed. The owner's questions ("are our results skewed", "what are the root assumptions that
are wrong", "even if at random ... some animal would live") moved the project further than any
single run did.

**Beliefs that look weakest now.**

1. **That selection plus learning is what keeps the animals alive.** It rests on 30 and 29 of 48
   animals at day 40, on six held-back worlds that both builders have now seen, reported by the
   builders, with no group put-back. The frozen-from-birth runs (0 alive) show that switching off
   learning kills newborns of thirst by day 3. They do not show that learning does much past day
   3; a frozen-from-day-10 run is absent. And no list keeps an animal to day 110.
2. **That item 2 tests learning in a brain.** Every pass and fail so far is by scripted finders
   that read the world's truth. No real brain has taken it. It covers one kind of change. The
   record itself says a hand-written rule passes it.
3. **That the world is now fit to judge brains.** The hard season is described in the files as
   "a fifty-day fast" in which "nothing an animal does ... is examined"; law 6 is "still not
   true in the exam world"; and every animal that has lived through the hard season used the
   told finder's full set of acts (E41's question, unanswered).
4. **The old mind's place in the story.** It was a floor (27 Nov), then the main line, then
   retired (both on 28 Nov), and it was never rerun on world A or under the contract. What it
   showed in the old pen is withdrawn as "grazing".
5. **Cause statements made from what changed rather than from a trace** (Section 3, items 7 and
   8; the lead's own E7 rule, "a fault read from code is shown in a trace before it is called a
   fault", was written after one such miss).

**Something the record did well.** It kept every wrong prediction, withdrew claims in words, and
named its own errors. Most of the doubts listed above are the project's own flags.

---

## Not known

| Question in the brief | Why the record cannot answer it | What would answer it |
|---|---|---|
| Why fat falls in autumn under the rebuilt body | "Not known" (`BODY.md` 12); the forager test was never reported | Run the hand-written forager on the big pen, seeds 1 to 5, and read fat at summer's and autumn's end |
| Whether N2's gain came from its wider row or from its copied start | Both were changed at once (`CANDIDATES.md` 30) | N1's row with the tree-copied start, and N2's row from nothing, each bred |
| Which settings made the bred old mind winter | File values are not values in effect (M2); no put-back run | Put back groups of the 33 settings one at a time on worlds 61 to 100 |
| Results of E3 at generation 450 and of the five E8 v4 trainings | "still running" / "Not yet in"; nothing later in `LOG.md` | Read `pen/out/evo/v4-1` to `v4-5` and the E3 history, if they still exist |
| Whether the three-bite colour learner fails item 2 for its rule or its foraging | The lead's reading only | Rerun that learner with the reviewer's code under version 3.1 at the early change day |
| Which inborn numbers did the work in A's and B's selected lists | No group put-back | Put back groups of numbers one at a time on held worlds 47 to 60 |
| Whether learning matters after the first days for the selected lists | Only frozen-from-birth was run | Freeze at day 10 and day 30 on the same held worlds |
| E41: can an animal live on food that needs one act only | Run cut off, "results pending" | Read `pen/out/e41/` on branch `pen-a2-open`, or rerun it |
| Builder B's fourth design (`agentb-ep`) | "coded but not yet built or run" | The E-B1 rerun written in B's log |
| Builder A's run 2.1 "on" half | "running" at the last commit | Read A's next log entry |
| Whether any brain not told the rules lives to day 160 | "What nobody has shown" (`research/28`) | Builders' hand-back at that milestone |
| Thirst deaths on day 115 (E30), the sleeper's six extra days (E26), the untold finder's early death (E40) | "Not explained", or no cause given | A trace of one animal in each case |
| The lead's numbers for B's selection | "the lead has not rerun them" | A rerun of worlds 41 to 46 with B's `sel40-best.txt` |
| The owner's exact words on 23 to 26 Nov beyond those in `STORY.md` and `HANDOVER.md` | The transcript searched (`82089714-....jsonl`) begins on 26 Nov (first entry 26 Nov, 18:53 local time); no earlier session file is in the transcript folder | Earlier session transcripts, if kept elsewhere |
