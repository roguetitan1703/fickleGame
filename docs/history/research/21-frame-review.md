# Review of the frame: is the pen the right thing to test, and is the "training" training? (28 Nov 2026)

Reviewer: second outside session. Scope: the frame, not the numbers. I read docs/HANDOVER.md, STORY.md,
PROGRAMME.md (0, 0a, 6), LOG.md, research/19, research/20, ML-TASK.md, PERCEPTION.md, and in pen/src:
judge.rs (whole), world.rs (constants, set-up, creature creation), situations.rs (t2_world), evolve.rs (header),
mind.rs (Tune, disc, born entries), boundary.rs (Senses), materials.rs, hand.rs (header), body.rs (seed_body).
I ran nothing. Everything below is from reading; where I infer, I say so. "Doc" paths are under docs/.

Bottom line: the pen test is a competent measurement of one narrow thing (whether a 33-number controller with
a hand-written objective keeps twelve identical copies of one body alive for 60 days on one fixed plain). That
thing has almost no connection to the owner's goal, the metric is already near its ceiling for the best
trainings, the world is a hand-built puzzle with one solution family, and the training selects the numbers of
a controller the lead designed, using a score the lead wrote. The owner's "we will teach it bullshit, it will
learn bullshit" is correct as a description of the frame, and not only of the specific bugs the first review found.

---

## 1. The goal against the test

### 1.1 What the owner wants, in his words (HANDOVER section 1; STORY sections 1 to 14)

| # | Want | Source quote |
|---|---|---|
| W1 | Results nobody predicted; surprise is the product | "reaps results and situations that you and me can't think of, and would be surprised" (HANDOVER 1.1; STORY 12) |
| W2 | The game notices and records what is new | "New discoveries can self-record" (HANDOVER 1.2) |
| W3 | Self-evolving: new traits and things arise, labelled afterwards | "made such way that it can self-evolve ... the true novelty" (HANDOVER 1.3) |
| W4 | Creatures that are not NPCs: find uses for their own bodies, learn, copy, later make things | "I don't want to build NPCs which follow something ... how they interact their own bodies" (HANDOVER 1.4; STORY 12) |
| W5 | The long arc to hunting, camps, towns, cities, inventions, unscripted | HANDOVER 1.5; STORY 4, 11 |
| W6 | Creatures seeded, evolution continuing after | HANDOVER 1.6 |
| W7 | Interesting to watch | "I'm feeling it to become boring" (HANDOVER 1.7; STORY 11) |
| W8 | Many things tried by chance over thousands of years, a few persist, repeat | HANDOVER 1.8; STORY 13 |
| W9 | Species change over long ages ("like how whales became"); new species | STORY 10; PROGRAMME 1 |
| W10 | "What if" worlds: change the basic conditions | STORY 9 |
| W11 | Open questions: how does a rare invention survive imperfect copying; do inventions converge and how would we check | STORY 9, 14 |
| W12 | Real behaviours emerging unwritten (a crow raising water with stones, migration, habit that outlives its finder) | PROGRAMME 1 and rung table section 3 |
| W13 | "Ingredients and laws, never outcomes. No ceiling written in." | STORY 4, 14 |

### 1.2 What the pen and judge measure

The judge (judge.rs:1-2, 99-107; LOG E8) measures: animals alive at day 60 of 12, share of animal-days lived,
fat at day 60 over fat at day 0 for the living (capped at 1, judge.rs:71), deaths by cause. The training score
is 0.7 x share lived + 0.3 x fat kept (judge.rs:100-107). That is all.

| Want | Measured? | Comment |
|---|---|---|
| W1 surprise | not at all | Nothing in the pen or judge records an event nobody listed. The pen has ten foods, six tool puzzles, all listed in docs/research/19. The one surprise reported, "the best mind lies still" (E2, research/20 H2), is a surprise about the metric, not about life. |
| W2 self-record | not at all | The recorder of the big world (HANDOVER 3) is not connected to the pen; PROGRAMME 5 holds it fixed. Not measured, not even attempted since 25 Nov. |
| W3 self-evolve, new traits | not at all, and structurally impossible | The genome is 33 numbers (mind.rs:56 `N_TUNE = 33`), all weights of a hand-written controller. No trait can appear that is not a weight of a hand-written term. The body is the fixed `seed_body` (body.rs:51-63), identical for all 12; "the body plan until rung 3" is held constant (PROGRAMME 5). |
| W4 non-NPC, uses its own body | partly, and mostly designed | The ten acts are primitives (mind.rs:11-20). Using the body is rewarded only through puzzles the lead built with chosen numbers: a nut needs a held stone (hardness 8, skin 3 mm), a tuft needs a held stone or stick, a hive needs a stick (research/19 1c). So "discovering a tool" has a unique, authored answer per food. That tests whether a learner finds the lead's puzzle, not whether it finds uses for its body. |
| W5 arc to civilisation | not measured; nothing in the pen could produce it | No young, no copying that persists, no stores, no shelters made. |
| W6 seeded, evolution continues | measured wrongly | Evolution is an external GA (evolve.rs: pop 24, keep 6, Gaussian mutation) run between lives, not inside the world. Inside a pen run there is no birth, no death-and-replacement, no heredity: all 12 carry the same genome (judge runs `vec![mind; 12]`, situations.rs:1111). |
| W7 watchable | measured backwards | Survival is best served by lying still: bred mind rests 0.81 to 0.95 of days 1 to 30 (research/20 H2); LOG E3 "the three that lived to day 40 rested 93%"; PROGRAMME 0 item 3 admits "Counting only survival bred an animal that lies still all summer". The lead's fix (fat kept) does not reward activity; it is the same optimum with a thin extra term. |
| W8 many tries, a few persist | not measured | Inside a pen run, nothing is tried by a population over generations. The tries are one animal's table entries (MAX_ENTRIES 1200, mind.rs:185). |
| W9 species change | not possible | No heredity within a run; body fixed. |
| W10 what-if worlds | not done | E6 ("changed-world test", LOG) is "planned, not run". Every number in the log is for the one world generator. |
| W11 invention survival, convergence | not touched | No copying across lives that persists; no population over time. |
| W12 emergent real behaviour | not measured | The ladder of rungs (PROGRAMME 3) has a "must appear unwritten" column; the pen judge reads none of it. PROGRAMME 0 item 1 explicitly drops the small situations that did come near it (T4 food that sickens later, T5 body changes, T11 world rules change). |
| W13 no ceiling written in | violated by design | The score has a hard ceiling (12/12, share 1.0, fat kept capped at the start fat); see 2.4. |

So: of thirteen wants, zero are measured well, one (W4) is measured through authored puzzles, and one (W7) is
measured with the sign inverted.

### 1.3 Is "alive at day 60 of one year with a winter" a fair stand-in for any of them?

No, for three separate reasons.

(a) It is not a proxy for competence in general. A trivial policy approaches the ceiling. The pen has 3 to 7
times the food any animal needs over the year (research/19 section 5: "Over the whole year the regrowth ceiling is
8,553 kJ per animal-day, about 3 to 7 times demand"; take-in-only regrowth 5,500 to 6,250 kJ per animal-day in
spring/summer/autumn against 1,232 resting). A resting founder survives 27.7 days on its own fat with water
(research/19 section 7), and the run is 60 days starting at first day of summer with fruit hanging at 2 to 3 per
bush. "Eat fruit within reach, drink, rest" is nearly sufficient. The review (research/20 H2) says the bred mind
"lives on fruit within reach". The rest-and-eat floor, which PROGRAMME 0a rule 5 says must be run, is still not built:
pen/out/e2 is empty (checked); E2 (LOG) says "still not built"; E8 reports only `forager`, a crude null (0 alive).
So the only floor that exists is one that does not even eat what is in reach: a floor chosen to fail.

(b) It confuses a life with a year. A 60-day run is one whole life: no age, no young, no generation. A mind that
"winters" has done one lap. Selecting on "alive at day 60" selects for getting through one winter with the fat
the body begins with; it never asks whether the animal could do it again, or teach it, or leave a descendant.

(c) The measure is saturated and the extra term is capped. Trained minds score 11.0 to 11.8 of 12, share
0.97 to 1.00 (LOG E8 part 1). `kept` is min(1, fat_end / fat_start) (judge.rs:71) and fat_start is the founder
22,519 kJ, 11% of lean mass (research/19 section 3), while the body's own target rises to 67,557 at midwinter. An
animal that stores three times its starting fat scores the same as one that ends a hair above it. Fat kept
(0.27 to 0.55 for most trainings; 0.83 to 0.92 for the one whole-year training) is the only axis that
discriminates among the trainings that live, and it is a cap, not a scale.

---

## 2. The world as a teacher

### 2.1 What is thin, arbitrary, or hand-shaped

Each item is the world as built; none needs a brain to see.

1. **One map, one pattern.** Flat 96 x 96 plain; two ponds of 60 cells at fixed corners (0,0) and (95,95)
   (world.rs:1021-1064); founders placed within 48 m of the first pond (world.rs:1194-1203). `t2_world` takes
   only a seed (situations.rs:1107-1115). The seed moves positions of the same counts: 24 bushes, 16 trees, 12
   berry bushes, 8 nut trees, 96 root patches, 6 hives, 12 logs, 32 flat stones (world.rs:22-33). Research/20 "Not
   checked" itself says "counts and stock are identical in every world; only positions and draws differ".
2. **One season pattern.** Year of 60 days, seasons of 15 days, fixed means 12/22/10/2 degrees (world.rs:21),
   one pattern of rain chance (world.rs:70-71), coldest air in the year -4.0 degrees. Dry resting animals are
   never cold (research/19 section 8 item 12). Cold appears only from being wet.
3. **A winter that is exactly survivable by one habit.** Winter regrowth for the pen is 13,440 kJ a day, 1,120
   per animal, against 1,232 at rest (research/19 section 5): the world is tuned so that food needing no tool is
   absent in winter and food needing a tool is present. The lead tuned numbers during this work (e.g. world.rs:19:
   winter was -2 and starved all founders; world.rs:58: tubers raised to 96 patches; "Lead, 27 Nov, second
   pass: 48 patches ... gave only 427 kJ per creature a day"). A world tuned until one cheap behaviour passes
   teaches that behaviour.
4. **Fixed menu of ten foods with fixed, human-assigned properties** (research/19 section 1a). Smell and colour are
   numbers the builder assigned ("Builder's choices where the file names no number", materials.rs:80-82, 150-152).
   Two different foods share a smell code (rotten pulp and pale flesh, both 6, materials.rs:121, 125): the lead's
   labelling produced a confusion the review blames for deaths (research/20 H5).
5. **One species, one body, one sex, no age.** `seed_body` returns the same seven parts for every animal
   (body.rs:51-63). `add_creature` calls it for each of the 12. No variation, no sex, no growth, no young, no
   birth, no ageing (grep of world.rs, body.rs, meet.rs for predator, offspring, reproduce, young: no hits;
   `born` in world.rs:347 is the birth cell).
6. **No predator, no disease, no competitor beyond twelve identical copies, no drought, no fire.** Water is
   unlimited (research/19 section 2: "Amount: unlimited"). The only enemy of an animal is its own hand-written
   hunger target, other animals' strikes (meet.rs:293), and the food it chooses.
7. **Twelve animals but no density.** Supply is 3 to 7 times demand (1.3 above). In a world where food is
   not contested, twelve is twelve independent single-animal trials with a shared map. "Among others" in
   PROGRAMME 0 item 1 is nominal; the "alone" need (+1/720 per minute alone, no effect on the body, research/19
   section 3) is a drive the lead gave them that costs nothing and gains nothing physical.
8. **Hand-written drives with no body consequence.** "Tired: it changes nothing in the body; it is only a
   need" and "Alone: no effect on the body" (research/19 section 3). The animal is built to feel quantities that
   the world never uses, then "learns" to manage them.
9. **Artefacts that deceive any learner.** From the project's own review and ledger: tuber duplication
   (research/20 H1: 332 to 413 duplicate tufts per run, 7 to 9% of all energy eaten); litter blinds the eight
   sensed things (H4: 4.8 to 0.0 food-bearing among the eight, day 11 to day 51, because the world never decays
   husks, nut cases, tuft pieces, sticks; 2,115 tuft pieces at day 60); hunger held at 1 for weeks (E7, H5:
   the fat target climbs 3,000 kJ a day, so "very hungry" is permanent); berries and rotten fruit never rot; hoppers
   all deleted at winter's first minute; start b begins in spring with 24 berries placed where they cannot regrow
   (M7). PERCEPTION.md proposes to cure litter by an attention mechanism in the animal. The cause is that
   world litter never decays. Fixing the symptom in the brain's input leaves the world a worse teacher.
10. **Time is compressed in ways that produce odd proportions.** 1 tick = 1 minute, year = 60 days, winter =
    15 days, a founder's fat lasts 27.7 days at rest. So winter is shorter than the fat reserve; real winters
    are much longer than real fat reserves. The compression chosen makes "sit tight" pay.

### 2.2 What a brain learns here that is false or useless elsewhere

- Resting is nearly free and safe: cold never hits a dry resting animal, no predator finds it, damage heals
  0.1 a day. Learned elsewhere, this is fatal.
- Eating food whose smell code equals the fruit's is always good. Inborn entry: take in anything smelling 2 eases
  energy (mind.rs:411-414). In the pen smell 2 is "sweet pulp" only (materials.rs:121). The inborn knowledge is a
  name by another door: a world-side number 2 chosen by the lead stands for "this one fruit".
- Hunger is a permanent maximum in autumn, so harmful food (cap, rotten fruit) is worth eating at hunger 1.0
  (research/20 H5, trace of damage 0.773 animal choosing a cap). That is a lesson from an artefact (the fat
  target), not from nature.
- Food is abundant and not contested; sharing, avoiding, or waiting for others never matters.
- Winter's food needs a held stone on a tuft; the tubers are the same patches always and duplicates arise when
  a tuft is moved (H1): the learner is rewarded for a physics bug.
- Everything happens inside 96 x 96 cells that the animal can in principle memorise (it holds its own x, y in
  8 m blocks from birth, boundary.rs:20-21 inner sense 7): "go to a remembered place" has one map to learn per run
  and no migration is ever needed.

### 2.3 Evidence that an all-knowing animal can live well here (a ceiling)?

There is none. PROGRAMME 0a rule 5 requires a ceiling; the stated definition is "the best figure any brain has
reached" (PROGRAMME 0a item 5), which is a ceiling by definition of the best brain, not an independent reference.
ML-TASK section 5 mentions "an all-knowing scripted animal used only as a measure" and leaves it "(after review)".
It does not exist in the code (grep for oracle, omniscient, best possible in pen/src: no hits; docs: only ML-TASK
and PROGRAMME).

What can be said from the ledger alone (not a run):
- Upper bound on any brain by the metric: 12 of 12, share 1.0, fat kept 1.0. Several trainings are at or near it
  on start b (11.82 of 12, share 1.00).
- Therefore the pen cannot rank brains above "keeps everyone alive". The remaining resolution is how many fail
  on the worst start (start c, 8.5 to 10.5), and fat kept (a capped quantity).
- A better-than-alive notion of ceiling, such as net energy gained per day, is available from research/19
  section 4 (e.g. comb 140 kJ per minute against fruit 20) and is not used in any score.

I do not know whether an omniscient animal does better than the bred mind on "fat kept". I would need: a scripted
animal that is given the full world state and walks the best foraging route, run on worlds 11 to 60 on all three
starts, reporting its fat at day 60 in kJ, uncapped.

---

## 3. The method

### 3.1 Is breeding 33 settings on a lead-written score "training"?

It is parameter search of a controller whose structure the lead wrote. It is not learning of behaviour in the
sense the owner means. Evidence:

- **What is selected.** Vectors of 33 real numbers (evolve.rs header: "breed the settings of a mind"; population
  24, keep 6, 18 children with Gaussian noise, sigma 0.3 decaying to 0.03). What the numbers are: weights of the
  hand-built discomfort function (mind.rs:187-215, w_energy, w_water, w_tired, w_alone, w_cold, w_full, dmg_lin,
  dmg_sq, full onset and scale), learning rates (rate_floor, gamma, goto_gamma), curiosity, effort, search, four
  inborn belief values (born_eat, born_drink, born_near, born_company), watching constants. They are knobs on the
  lead's theory of an animal (homeostatic drive reduction with a table of learned expected changes).
- **By whom.** The fitness is `0.7 x share lived + 0.3 x fat kept` (judge.rs:100-107, "marked: the lead's"), the
  worlds are the lead's, the selection operator is the lead's. Nature's selection is replaced by a lead-chosen
  weighted sum. The previous score (1 minus the mean of the largest of three held needs, evolve.rs:73) did not
  separate lethal from good trainings (research/20 C2; LOG E2: "the two trainings that die scored 0.898 and 0.905, the
  three that winter 0.876 to 0.912"), so the selection did not in fact select for survival. It is not shown that
  the new one does: E8 part 2 is "Not yet in" (five trainings running; history.txt of v4-1 to v4-4 at generation 20
  to 23).
- **What the result is.** Of five like-for-like trainings, two give animals that die (0.20 to 3.8 of 12) and three
  give animals that winter (LOG E1 result). That is a random draw of a basin of the 33-number space, not training.
  Which basin is hit is decided by the starting draw; the score does not tell them apart.
- **Where behaviour is still hand-written** (PROGRAMME 0 item 2 says the lead may not write behaviour rules; the
  items below are behaviour theory in the structure, even where they have numbers):
  1. The objective: a sum of squared need gaps with weights (mind.rs:187-215). Choosing the act that minimises
     expected discomfort is a behaviour theory. It cannot discover a goal the lead did not list (play, hoarding,
     exploring for its own sake, social rank).
  2. The needs themselves: seven, hand-chosen, with hand-written dynamics, including two (tired, alone) that
     do nothing to the body.
  3. The body's own targets: fat target rising 3,003 kJ a day in autumn (research/19 section 3), the inborn "autumn
     appetite". This is behaviour pressure written into the body, and it is what pins hunger at 1.
  4. Sensing: the eight nearest things, bundles of size/feel classes with lead-chosen thresholds (size_class
     1/16, 1/4, 1, 4; feel_class 1, 5; mind.rs:223-243), grains of belief (five), colour and smell as arbitrary
     numbers; a "reachable" signal; hardness only after touching. The learner can only learn what these cut-points
     allow.
  5. Inborn entries: take-in of smell 2 pays energy, take-in at water pays water, approach smell 2 is good,
     approach smell 1 (another creature) relieves loneliness (mind.rs:411-426). These are four named behaviours,
     keyed by numbers instead of names.
  6. The act set: ten primitive acts, a fixed list; "go to remembered place" is itself a navigation act.
  7. Choice rule: highest score with curiosity bonus `curiosity / tries^2` and search term (mind.rs:1033-1070,
     1166-1169). Exploration is a formula.
  8. The reference minds (`forager`, `plan`, instinct tree C3 to C3d) are hand-written behaviour used as yardsticks;
     the instinct tree is also bred and its weights are used as the standard "to beat".
- **Genome in effect is not the genome in the file** (research/20 M2): values clipped silently at TUNE_RANGE,
  so breeding walks outside the bounds at no cost. Nothing is learned from the clipped region.
- **In-life learning is real, but it is a table.** The old mind learns "what an act did" per key (mind.rs
  Entry). That is inherited as zero except the four inborn entries. The network alternative failed (E4, E4b) and
  has not been shown to learn at all. Nothing in the pen measures whether the table learns in the sense the
  owner wants (new use of body, copying), because the pen has nothing to copy and no new thing appears mid-run.
- **ML-TASK frame hardens this.** ML-TASK section 2 fixes the world, body, judge and boundary and says "If the
  agent believes the world or the judge is wrong, it stops and reports. It does not work around it." Section 3 gives
  "recorded lives from the old mind" as training data: 410,000 rows of which meals are 4% and drinks 0.06%,
  generated by a mind that rests 93% of the time. The agent would learn to predict what a resting mind
  experiences. That is learning the lead's mind's habits.

### 3.2 The split into training / checking / sealed worlds

Not meaningful against the owner's complaint. All worlds come from one generator that takes a seed and shuffles
positions of identical counts of identical things (1.1 item 1, and research/20 "Not checked"). The three
splits test one thing only: whether 33 numbers over-fit a particular arrangement of positions, which 33 numbers
cannot do in any practical sense. They do not test:
- change of food kinds, season length, pond location, number of animals, body, a new hazard (E6 not run);
- whether a brain that never saw the year pattern copes with another.
The splits also leaked: research/20 M8 shows checking worlds 61 to 100 were used for tuning, and the training
set (11 to 60) is not independent of design choices made while looking at debugging worlds 1 to 10 and 61. The
sealed worlds will only protect the final comparison from the choice among five trainings by the checking
worlds; they will not make the final figure mean anything beyond "this generator".

The three starts (a, b, c) are also not independent tests. They share body, stock and fat (research/20 M7) and
differ in season order and run length; they are one test with three phases of the same year.

---

## 4. What is not being done at all, ranked by how much it invalidates the current work

1. **The test has no tie to the goal.** No measure of novelty, surprise, learning across a change, copying,
   making, or watchability exists in the pen. Everything bred or compared is optimised for a quantity the owner
   did not ask for. (Invalidates: the claim that any brain is "better", for the purpose of the project.)
2. **No change of world.** The only way to tell a learner from a fitted controller is to change the rules after
   the controller is fixed and see who recovers. E6 is written and not run; LOG says it "should" show a brain that
   learns in life losing less. Until it is run, "trained" means "fitted to this generator". This is the owner's
   "bullshit" objection in one sentence. (Invalidates: every use of the word "learn" in LOG E1 to E8.)
3. **No independent ceiling and no honest floor.** Rest-and-eat floor unbuilt; omniscient ceiling unbuilt; the
   pen is near saturated. Without these the judge's resolution is unknown. (Invalidates: reading any difference
   between trained brains, and "the pen tells brains apart", which was shown only against a floor chosen to fail.)
4. **The world faults the lead knows of are still in; one new design decision (PERCEPTION) treats symptoms.** The
   tuber duplication, litter, hunger pinned at 1 and berries/rotten fruit that never decay are all in the
   pen the training runs in. (Invalidates: anything the trainings found about autumn and winter.)
5. **No in-world heredity, no young, no variation within a run.** The central claim "creatures are seeded and
   evolution continues" has no place to happen. The body cannot vary. (Invalidates: PROGRAMME rungs 2 to 5 as
   described; nothing in the pen can show that evolution produces anything the lead did not write.)
6. **No competition, predation, scarcity gradient, or social consequence.** The twelve do not matter to each
   other (food 3 to 7 times demand). (Invalidates: "among others" as a test property.)
7. **No evidence about open-endedness at all.** None of the questions in STORY 9 and 14 (rare invention under
   imperfect copying; convergence) has a measurable form in the pen.
8. **Process, not frame, but it matters here:** this review and research/20 were both commissioned by the
   lead, inside the frame (the first review's brief was "the pen, its judge, its training and its minds");
   the judge, score, world faults and decision to keep or drop a brain are all decided by the same session that
   wrote them. Results have been retracted twice in two days (LOG E1, E7), and PROGRAMME 0a rules were written after
   results were seen. That does not make the lead wrong; it means every unverified claim should be taken as
   a claim.

---

## 5. For each problem: what would have to be true or built (checkable conditions)

| # | Problem | Fixed when this is true |
|---|---|---|
| 1 | Test not tied to the goal | There are at least four additional instruments in the pen run, each with a number: (i) a novelty count (distinct (act, part, target kind) uses of a kind of use never listed by the lead, per ten days, recorded by an in-game recorder); (ii) recovery after a rule change (E6) in animals-alive and in days to first meal of a new food; (iii) a behaviour-spread figure (share of the minute budget in rest, walk, handle, per animal and its variance across animals) with a stated lower bound so a lying-still brain fails; (iv) persistence of a learned habit across at least one animal's lifetime (a habit that begins in one animal and appears in another that did not discover it). A brain is compared on these, with the survival number as a floor condition only. |
| 2 | No change of world | At least five changed pens are written down before any brain is run, each different in one rule (sweet fruit moved; one food made harmful at its first eating; winter starting 10 days earlier; a pond removed; a new food with a different smell code) AND a held-out second family of two or more changed pens that nobody tuned against. The comparison is "trained, frozen" versus "trained, learning in life" versus "table as written" on each, with spread over five trainings. A brain "learns" if it loses significantly less in the changed pens than a frozen copy (interval excludes zero). |
| 3 | Floor and ceiling | (a) A scripted animal that rests and takes in whatever is in reach (no strikes, no walking beyond 5 cells) exists and its alive/share/fat numbers on worlds 11 to 60 are in LOG. (b) A scripted omniscient animal (reads the world, chooses best net-energy foods, avoids harm) exists and its uncapped fat at day 60 in kJ is in LOG. (c) The judge's fat figure is uncapped, or capped far above the body's own target (67,557 kJ). The spread between (a) and (b) on the judge's figures exceeds the spread between trainings of one brain. If (a) is within one standard error of a trained brain on alive and share, the pen is declared not discriminating on those axes and the judge is rebuilt before any brain is judged on it. |
| 4 | Known world faults | Tuber regrowth keyed on the tuft's presence anywhere (not on its cell); `ledger` shows duplicate tufts = 0 over three starts and 20 worlds. Husks, nut cases, tuft pieces, sticks and rotten fruit have a decay time (or a limited number of places they can pile); the ledger shows food-bearing things among the eight sensed at day 51 at least 2 of 8 for the as-written mind. The fat target's rise is bounded so that the energy need read at day 30 to 44 is below 1.0 for a fed animal (or the need is no longer clipped), shown by a life report. Only then are results for autumn and winter read. PERCEPTION step 1 is built only after, and only if litter remains blinding. |
| 5 | No heredity or variation within a run | A run can contain more than one generation: animals reproduce under a cost, young inherit the parent's genome with a mutation rate, bodies carry at least two heritable continuous traits (mass, limb length, say) and the run records the distribution of each at the start and end. Checkable: with births on and the same brain for all, at least one heritable trait's mean shifts by more than its run-to-run sd across 20 worlds, in the direction a measured selection pressure predicts (predicted before the run). |
| 6 | No competition or consequence | Food supply per animal per day in the busiest season is no more than 1.5 times demand at the working activity of a trained animal (not 3 to 7), so that the number of animals changes the outcome: alive at 6 animals greater than alive at 12 at fixed food, by a margin the interval excludes zero. Or a stated reason for not doing so. |
| 7 | Open-endedness not measurable | A recorder inside the pen run emits events whose type was not coded as a food or a tool: e.g. first use of an act on a kind of thing by any animal; first time an animal's act changes what another animal does within 10 minutes; an animal-made change in the map persisting more than a day. A rate of such events per 10 days, with spread over worlds, exists for the table mind and the floor, and the floor's rate is clearly lower. |
| 8 | Hand-written behaviour in structure | A written list, one line each, of every place the animal's behaviour is determined by a lead-written rule (the eight items in 3.1), and, for each, an ablation run: that element replaced by a learned or inherited element (a drive weight per need that evolves freely including to zero; inborn entries removed; thresholds on size/feel replaced). A brain is said to have "no hand-written behaviour" only when the survival figure survives the ablations or the ablation shows the element is doing the lead's work. |
| 9 | Fitness is lead-written; training does not select on survival | The five v4 trainings (LOG E8 part 2) give a figure per training; the correlation between the training score of the genome handed back and its alive at day 60 on worlds 61 to 100 is positive and the lethal basin (alive under 2 of 12) is absent in at least four of five, or the five are shown to have the same spread as the written mind with a different seed. The log states the result for all five. If two of five die again, stop line LOG E8 applies. |
| 10 | Splits not meaningful | At least two world-generator families exist (different foods, season pattern, or map structure) and the sealed worlds come from a family never used to design or tune. Then "unseen" means something. |
| 11 | Process | The comparison, the floor, the ceiling and the final judging are specified in a document reviewed by someone other than the author before they are run; any claim in the log that is later withdrawn has its first appearance and its withdrawal both linked from the claim. |

---

## 6. What I would need to see to be unsure no longer

- A rest-and-eat floor and an omniscient ceiling run on worlds 11 to 60, all three starts. I expect the floor
  to be within two animals of the trained brains on alive and share; if so, section 1.3 (a) is confirmed.
- The five v4 trainings judged on worlds 61 to 100. I expect two of five to fail again, as the score still
  carries no summer-versus-autumn structure, but I do not know; the whole-year training of E8 part 1 is the only
  one that is even across starts, and it is one training.
- Any run in a changed world (E6). I expect that a bred mind, whose behaviour is mostly its weights, loses more than
  the table as written; I do not know.
- The lead's reading of the owner's words: what does Om mean by "bullshit"? If he means "the animals only learn
  the lead's puzzle", this review supports it. If he means "the learner is too weak", it does not; the frame, not the
  learner, is the problem.

## 7. Things I checked and found NOT wrong (so they are not mistaken for problems)

- The core claim in PROGRAMME 0a that a comparison needs a floor and ceiling is correct; it has not been done.
- The decision to drop the small situations as a score is a loss, not a gain, for the owner's wants (W4, W12); but
  it removes the hand-built tests, which reduces one kind of lead authorship.
- The law "quantities, not types" is mostly respected at the boundary (boundary.rs header: nothing that crosses
  holds a label); the leak is in the inborn entries and the smell numbers (3.1 item 5, 2.1 item 4).
- The statistical machinery (judge.rs `stats`) is sound arithmetic for what it computes; the issue is what it
  computes.
