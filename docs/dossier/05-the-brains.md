# 5. The brains

Written 30 Nov 2026 for an outside reader. No run or build was made for this document; every
figure is copied from the record and its source is given. Where a figure was reported by a
builder and not rerun by the lead, this is said.

## The questions this document answers

1. Every brain tried, in the order made: what goes in at a decision, the steps it performs (from
   the code where code and design differ), what it stores, what changes when something happens to
   the animal, its cost if recorded, its measured results, and why it was kept or set aside.
2. What each knows by day 1, day 10 and day 40.
3. What each cannot represent at all, from its data structures.

## Words used here

- **The pen.** The small grid world in which almost every brain below was run (code under
  `pen/src/`). Ground is in cells; 8 cells make a block. Animals there have a body with stores
  (fat, water, damage and so on) and act one decision at a time; each act takes some minutes.
- **The older world-map simulation.** The project's first simulation (`D:/Work/games/fickleGame/core/`),
  a large map stepped by the hour, before the pen.
- **The old pen and world A.** The pen first had a 60-day year (here "the old pen"). On 28 Nov it
  was rebuilt as **world A**: a 160-day year (spring 35 days, summer 40, autumn 35, a hard season
  of 50), food that decays and regrows at a rate, an animal able to act on everything within its
  reach, plain readings of the body, tiredness that costs, and colours, smells, sizes, shapes and
  ground dealt afresh for each world (`LOG.md` E10 to E26).
- **A world, a seed.** One numbered layout of world A. Worlds 1 to 40 are **building worlds**
  (used while making a brain or its numbers). Worlds 41 to 60 are **held-back worlds**, kept unseen
  to test a brain afterwards. Worlds 101 to 130 are sealed for the final exam. In the earlier
  "small situations" work, seeds 1 to 10 were **tuning seeds** and 101 to 130 **test seeds**.
- **Need, reading.** How the body reports itself to a brain: energy (later "reserve"), water,
  damage, tiredness, loneliness, cold, fullness. Earlier these were held between 0 and 1; in world A
  they became plain amounts (`LOG.md` E15, step 2).
- **The boundary, the contract.** The fixed interface between world and brain: at each decision a
  brain is given `Senses` (the readings, inner senses such as light and day length, a list of the
  things it perceives, and the options open to it), returns a `Choice`, and at its next decision is
  given the `Outcome` of that choice (`pen/src/boundary.rs`). **Contract version 2** (frozen 29 Nov)
  gives each perceived thing a row of 24 numbers (amounts such as length, distance, height,
  hardness, wetness; and a colour and a smell number), 8 readings and 12 inner senses; under it the
  world's minute (`tick`) reads 0, so a brain cannot read the clock.
- **Look.** The pair (colour number, smell number) of a thing. Looks are dealt per world, so a
  look means nothing from one world to the next.
- **Token.** A number naming one thing for one animal for its life, made by hashing the thing, the
  animal and the world seed.
- **Acts by number.** 0 approach, 1 retreat, 2 move on (walk to look about), 3 rest, 4 strike,
  5 push, 6 grip, 7 take in (eat or drink), 8 release, 9 go to a place.
- **Inborn list.** At most 64 numbers a brain is born with, each a multiple of 1/256 between -8
  and 8. The **physics-only list** is an inborn list whose numbers are taken only from the body's
  own numbers (`docs/BODY-NUMBERS.md`), with 0, 1, 2 or a half wherever the body says nothing.
- **Selection.** Choosing inborn lists by how many animal-days their animals live, and nothing
  else: a population of lists, the best kept and varied each generation (`LOG.md`, "First results
  from both brains", 29 Nov).
- **Breeding (`evolve`).** The earlier way of setting a brain's numbers: a population of 24, many
  generations, scored by a "body-keeping" score of the lead's own making (`CANDIDATES.md` 27).
- **The small situations, T1 to T34.** Eleven test grounds made on 27 Nov, each one animal alone
  testing one ability (`docs/TESTS.md` section 3): T1 two needs whose sources are apart; T2 a year
  with a winter in the big pen with 12 animals; T3 leaving an empty source; T4 food that sickens
  later; T5 a first-time need; T6 two equal needs; T7 a drink on the way; T8 going round a hazard;
  T10 using what was seen; T11 relearning; T34 a meal of two acts. A brain "meets" a situation when
  it passes the mark in at least one of three variants.
- **The judge.** The program command that counts animals alive and animal-days over a set of
  worlds. Its rules changed on 28 Nov (`LOG.md` E8): before, "alive at winter's end" was counted at
  run day 45, 60 or 38 depending on start day; after, every start runs 60 days.
- **Measuring tool.** A scripted animal allowed to read the world's truth. It is never a
  candidate brain; it sets a floor or a ceiling. The tools are listed by name in `TOOLS` in the
  code.
- **Told and untold.** A **told** animal is given the true worth of each material by the program.
  An **untold** one is given the rules as they stood before a change in the world (`--told old`).
- **The exam, the sheet.** The fixed test the two brain builders work toward (`docs/ML-TASK.md`,
  `docs/CONTRACT.md`). Its pass line: animals alive at day 320 on 12 worlds, above the restless
  finder and at least half the patient finder. **Item 2** (the learning item, version 3.1): on a
  change day drawn between day 40 and 50, one of the animals' three most-eaten foods is poisoned;
  a world passes if that food's share of take-ins falls to a tenth or less, other foods stay at
  half or more, and animal-days stay at nine tenths or more; each poisoned bite costs 0.05 of the
  damage that kills. **Item 5**: the lead reads the brain's code for behaviour written by hand.
- **Builder A, Builder B.** The two agents set on 29 Nov to build brains for the exam, each on its
  own branch (`brain-a`, `brain-b`), not reading each other's code.

## The record

### All brains, in the order made

"Best measured result" is the figure the record itself gives most weight to; full results are in
each section. "Pen year" means alive of 12 at winter's end in the old pen (old judge unless said).

| # | Brain | Kind | Made | Best measured result | Status |
|---|---|---|---|---|---|
| 1 | World-map animals (`core/src/animals.rs`) | fixed scoring of named acts by 20 inherited numbers; no learning | before the pen | "hunters die out within three years in all ten worlds tried" (HANDOVER 3) | set aside: "scaffolding, not the goal" |
| 2 | Dish mind (`kernel/src/mind.rs`, branch `dish`) | table of what acts did, at four grains, with look-ahead | before the pen | bodies "fill 0 or 1" of 7 to 16 lesson places (HANDOVER 4) | set aside; six builds reached none of the ten proofs |
| 3 | Old mind, `--mind table` (`pen/src/mind.rs`) | table of what each act did to each need, at five grains, learned in life | first pen mind | pen year 9.25 / 5.60 / 10.30 on fresh seeds (old judge); 4.78 / 5.60 / 4.80 at day 60 (new judge); bred: 11.07 / 11.07 / 11.00 | kept as the floor of the old pen; not run in world A that I found |
| 4 | still, random (`boundary.rs`) | always rest; seeded random pick | test floors | 0 situations; 0 alive | kept as floors |
| 5 | forager, plan (`hand.rs`) | hand-written rules over a learned table per look | 27 Nov | 3 situations each; 0 alive in the pen | set aside as floors |
| 6 | C1, c1-replay, c1-one (`c1.rs`) | learned worth per need and key (Sarsa with traces) | 27 Nov | c1-replay 3 situations; c1 0 | set down as failed |
| 7 | C2 | critics and a doer | specified only | none | not built; `c2.rs` exits |
| 8 | C3 (`c3.rs`) | instinct tree (Tyrrell free-flow) over the kit's learned facts | 27 Nov | 5 situations | succeeded by C3b |
| 9 | C4, C5, C6 | networks | specified in a table only | none | not built |
| 10 | C3b (`c3b.rs`) | C3 with four patches | 27 Nov | 7 situations | succeeded by C3c |
| 11 | C7, c7-two (`c7.rs`) | worth reckoned by time over a two-hour span | 27 Nov | C7 1, 2, 2 situations | set down as failed |
| 12 | N1 (`n1.rs`) | 289-weight network scoring options; weights bred, fixed in life | 27 Nov | 2 situations; pen year 0.05 / 0.25 / 0 | not taken further |
| 13 | C3c (`c3c.rs`) | C3b plus "take what lies on the way" | 27 Nov | 8 situations (bred, curiosity put back; and bred on set v2) | died in the pen in days; succeeded by C3d |
| 14 | N2 (`n2.rs`) | 609-weight network copied from C3c then bred | 27 Nov | 5 situations | behind the tree; not taken further |
| 15 | C3d (`c3d.rs`) | C3c with an unbounded brake on harm | 27 Nov | pen year 2.6 / 3.5 / 3.9 (bred with the pen) | "what it lacks is not a number" |
| 16 | net (`net.rs`) | the old mind with its table replaced by a learning network | 28 Nov | pen year 0.10 / 0.07 / 0.23 | stopped by its stop line |
| 17 | idler, grazer, thrifty grazer, sleeper (`scripted.rs`) | scripted measuring tools | 28 to 29 Nov | grazer 10.7 to 11.5 of 12 at day 60 in the old pen; all 0 at day 160 in world A | kept as floors |
| 18 | knower (`knower.rs`) | scripted tool told the whole world | 28 Nov | 12 of 12 at day 160 (withdrawn: an oracle) | kept as a ceiling ("oracle knower") |
| 19 | finder, patient and restless (`finder.rs`) | scripted tool told the rules, knowing only what it perceived | 28 Nov | patient, 6 animals: 6 of 6 alive at day 320 with about 100,000 kJ | kept; the exam's pass line is set from it |
| 20 | table animal, two versions (`table.rs`) | rules over boxes of row amounts fitted on worlds 1 to 10 | 29 Nov | none alive at day 160; at day 110 3, 3, 4, 3, 3, 3, 1 of 8 | a test of the exam, not a candidate |
| 21 | learner, slow learner, wide learner, untold finder, resting animal (flinch), staple-guesser (`finder.rs`) | scripted tools to test the learning item | 29 Nov | learner 12/12/12 PASS; untold 0 FAIL | kept as the item's checks |
| 22 | brain-a (Builder A, `brain_a.rs`) | learned predictor of what an act does, read by a chooser | 29 to 30 Nov | selected list: 30 of 48 alive at day 40 on held-back worlds; 2 of 720 lives reached day 110 | in progress; build 2.1 half run |
| 23 | agentb, E-B1 build and remedies 1 and 2 (Builder B) | reservoir state, look and place memory, learned read-outs of future change | 29 Nov | remedy 1 selected: 29 of 48 alive at day 40 on held-back worlds; remedy 1 unselected: 1 of 96 alive at day 160 | remedy 1 kept in history (commit 9a690ed); remedy 2 taken out |
| 24 | agentb remedy 3 (`agentb.rs` at HEAD) | critic and doer, bounded measure, no model of outcomes | 29 to 30 Nov | 0 of 96 at day 40 unselected | failed; its selection was running |
| 25 | agentb-ep, remedy 4 (`agentb_ep.rs`) | episodic worth read by nearest case | 30 Nov | never run | coded, not built |
| 26 | finder-open (E41) | told finder that never grips, strikes, pushes or lifts | 30 Nov | never run (prediction only) | cut off |

Test minds in `pen/src/kit.rs` (`kit-counter`, `kit-loadflag`) only check the kit's saving and
loading and are not brains. `pen/src/dealt.rs` is a command that reports what each world dealt;
no brain called "dealt" was found in `pen/src/brains.rs`.

---

### 1. The animals of the older world-map simulation (`core/src/animals.rs`)

**What goes in.** Each creature on the map stands for `stand_for` real animals. Each hour it reads
its own body (energy against its fat capacity, water, tiredness, how active it has been) and what
`sense()` returns near it: fear, a carcass, prey, a game trail, a mate, a like animal, kin, and
the food value of its square.

**Steps, from `live()`.**
1. Work out hunger as 1 - energy / fat capacity, and thirst.
2. Sense the surroundings.
3. Score each named act with a fixed formula weighted by the creature's genome. From the code:
   rest = G_TIRED × urg(tired) + 2 × ramp(1 - active, 0.5, 0.9); drink = G_THIRST × urg(thirst) × 2;
   graze = eat_scale × min(food_v / 6, 1.2); flee = G_FEAR × fear × 2.5; wander when hungry =
   eat_scale × 0.45 × (0.3 if a trail or food, else 1); mate, herd and kin likewise.
4. Start from the default `(Act::Wander, Need::Restless, 0.12)` and take the highest score.

**What it stores.** A genome of 20 numbers (`G_MASS` to `G_COLOUR`, including the behaviour
weights `G_HUNGER`, `G_THIRST`, `G_TIRED`, `G_FEAR`, `G_BREED`, `G_NEAR`, `G_KIN`, `G_BOLD`,
`G_COVER`, `G_NIGHT`), and the body. No memory of anything met.

**What changes when something happens.** Only the body. Nothing is learned in life; the genome
changes only between generations.

**Cost.** Never measured per decision.

**Results.** `HANDOVER.md` section 3: "twenty fixed numbers and named actions"; measured, "hunters
die out within three years in all ten worlds tried; herds pile into one square".

**Why set aside.** `HANDOVER.md` section 3 calls these numbers and named acts "scaffolding, not
the goal".

**Day 1, 10, 40.** Never measured. The code holds nothing learned, so what it "knows" is the same
on every day.

**What it cannot represent.** Acts are names, `enum Act { Rest, Drink, Graze, Scavenge, Hunt,
Flee, Mate, Herd, Kin, Wander }`, so an act not in that list, or any act on a particular thing,
cannot exist. A thing met before cannot be told from one never met (no memory). An act's effect
later cannot be held (no memory). A place out of sight exists only as the gradient `sense()` gives
(a game trail). Another animal exists only as a category: fear, prey, mate, like, kin.

### 2. The dish mind (`kernel/src/mind.rs` and `act.rs` on branch `dish`)

`HANDOVER.md` section 4 describes this among the attempts before the pen; I did not establish its
date.

**What goes in.** Each seen thing as a feature bundle `Fb {size 1..5, motion 1..4, colour 1..6,
smell 0..7, sound 0..8, feel 1..3, treat}`, the body's need levels, what is held.

**Steps.**
1. List the options: toward, away from or along each seen thing; strike, grip or take in with
   each part; release; rest; move on; go to a place; emit one of 24 signals.
2. For each option, predict the change in each need level from the finest of four grains of key
   that has been tried at least 3 times, blended with the next coarser grain by tries / (tries + 3).
   The grains: (act, part, full features, held); (act, part, size and feel, held); (act, part,
   held); (act).
3. Value = minus the change of discomfort the predicted levels give, plus the entry's onward value.
4. Score = value + curiosity × calm / (1 + tries), plus a tiny hash tie-break.
5. Within a budget, imagine further steps through `predict_state` (thing taken, opened, held, gone).
6. Take the highest score; pay a deciding cost in proportion to the nerve mass.
7. After acting, move the onward value of the act just done toward discount × best value.

**What it stores.** `Entry {dl[NN], var, tries, change[7], revealed, conf, last, onward, watched,
sketch}` per key; `Others` keyed by a signature (mean change); `Places` of 8 × 8 cells (mean change,
best food found).

**Results.** `HANDOVER.md` section 4: bodies "have room for 7 to 16 remembered lessons and fill 0
or 1". Six dish builds; none reached the ten proofs that section names.

**Why set aside.** As above (HANDOVER 4). Cost never measured in the record I read.

**Day 1, 10, 40.** Never measured by day. The one measured content: 0 or 1 lessons held.

**What it cannot represent.** Things are seen only through `Fb`, so two things with the same
size, motion, colour, smell, sound and feel are one thing to it. A lesson exists only in the 7 to
16 entry places a body has.

### 3. The old mind, `--mind table` (`pen/src/mind.rs`, 1,828 lines)

**What goes in.** This mind does not use the boundary. It reads the world directly,
`decide(w: &mut World, ci)`. It senses the 8 nearest things and animals within range (12 cells by
day, 3 by night; with world A's reach rule, up to 24 within reach plus 8 beyond), and the nearest
water. Each thing becomes a `Bundle {size (5 classes), motion (moved in the last 10 minutes),
colour, smell, feel (0 untouched, else 3 hardness classes), height (above bare reach or not)}`.

**Steps.**
1. Sense as above.
2. For every option (approach a thing more than 1 cell away, retreat, move on, rest, strike,
   push, grip, take in, release, go to a remembered block) make five keys (`keys_for`): (act, mark,
   full bundle, held); (act, mark, smell); (act, mark, size × 4 + feel, holding); (act, mark,
   holding); (act).
3. Look up what the option will do to each need, blending the grains finest first, each taking
   n / (n + 2) of the share left (a thing only watched counts half).
4. Worth = -(discomfort(needs + eventual change) - discomfort(needs now)). Discomfort is a weighted
   sum of squares of needs; damage has a straight and a squared part; fullness counts only above 0.5.
5. Add curiosity 0.005 / (tries + 1)², counting tries at grain 1.
6. Move on scores 0 plus search × pull, where pull sums each unanswered need's discomfort times a
   learned hope (by day and by night), tiredness and fullness left out.
7. Subtract effort, 0.0003 per kJ above resting.
8. Offer go-to options for blocks with a remembered ease for some need.
9. Choose the highest; break ties by hash.

**What it stores.** Up to `MAX_ENTRIES = 1200` entries `Entry {tried, seen, own[7], eventual[7],
dd, spread, last_day, after}` (with up to 6 "after" links each); the least useful is evicted.
Ease per block and need; hope per need by day and by night. Four inborn entries, each counted as
tried 3 times: taking in a sweet-smelling thing eases hunger (-0.05); drinking water eases thirst
(-0.13); approaching a sweet smell eases hunger (-0.03); approaching a flesh smell eases loneliness
(-0.05). 33 settings (`TUNE_DEFAULT`).

**What changes when something happens.** After each act, what it did is judged against resting
for the same time (energy and water from the unclamped need; damage only the act's own harm;
natural drift removed from loneliness and cold). The entry moves at a rate of
max(1 / (tried + 1), 0.15) × (1 + surprise), capped at 1. An act cannot show that it fails to ease
a need that is not there. The eventual change moves toward actual + 0.8 × the next act's eventual
change, if that act was not already on offer. Hope moves 0.2 toward 1 or 0 after a move on; a
block's ease moves at 0.3 and decays × 0.7 on arrival. Every animal that senses the actor learns
from what it saw, at 0.3 × a trust of 0.5.

**Cost.** Not given per decision. `TESTS.md` section 15: the whole set of small situations on ten
seeds costs "about 1,040" run-seconds for the old mind against 82 to 144 for a boundary mind.

**Results.**

| Measure | Figure | Source |
|---|---|---|
| Small situations met | 3 (T1, T3, T6 marks met; also T5 group b 4 of 9, T10 19 of 30) | `TESTS.md` 15 |
| Small situations met, loneliness held at 0 | 4 (T1, T5, T6, T10) | `TESTS.md` 19; `CANDIDATES.md` 15, 16 |
| Pen year, tuning seeds, old judge | 8.0 (3 to 12) / 4.2 (1 to 7) / 10.3 (8 to 12) | `CANDIDATES.md` 32 |
| Pen year, fresh seeds 61 to 100, old judge | 9.25 / 5.60 / 10.30; worst run 6 / 1 / 8 | `CANDIDATES.md` 36 |
| Alive at day 60, new judge, worlds 61 to 100 | 4.78 (2 to 8) / 5.60 (1 to 10) / 4.80 (2 to 8) | `LOG.md` E8 |
| Bred (33 settings), one training, old judge | 11.68 / 11.82 / 11.45 | `CANDIDATES.md` 36 |
| Five trainings of the same command | 11.68 / 11.82 / 11.45; 0.35 / 0.20 / 0.30; 11.80 / 11.70 / 11.85; 11.45 / 11.50 / 11.53; 1.88 / 1.20 / 4.33 | `LOG.md` E1 |
| Bred on whole years, new judge, day 60 | 11.07 / 11.07 / 11.00 | `LOG.md` E8 |
| Days 1 to 6 in the pen, start a, seeds 1 and 2 | 20 meals and 2,519 kJ a day; 19,417 strikes, pushes, grips and releases in six days | `CANDIDATES.md` 35 |

`CANDIDATES.md` 36 carries this note: "Withdrawn in part, 28 Nov (LOG E1 ...). The figures below
are one training ... The count 'at winter's end' was taken at run day 45, 60 or 38 by start, so
the three starts are not one test and the written mind's figures are flattered." In the old pen a
scripted grazer that never handles anything kept 10.7 / 11.5 / 11.1 of 12 at day 60 (`LOG.md` E9),
and the lead wrote: "nothing reported in E1 to E8 as 'trained' is evidence of more than grazing."

**Why kept or set aside.** `CANDIDATES.md` 35: "It is a general learner, not a set of instincts
... The old mind is also what C1 and C7 were reaching for ... already working." It was the floor
for every candidate in the old pen. After E9 the old pen itself was replaced by world A. I found no
run of the old mind in world A in `LOG.md` (searched for "old mind", "mind table").

**Day 1, 10, 40.**
- Measured: in one trace of world 61 on day 35, kernel meals were held in its table "as about
  -0.16" while hunger read 1.000 (`LOG.md` E7). Its guessing error, mean over needs, was 0.0044 in
  days 1 to 10 and 0.0040 in days 21 to 30 in one life (`LOG.md` E4); E7 says these error figures
  "are therefore not sound". Nothing else on the table's contents by day.
- Code implies (my reading, not measured): on day 1 it holds the four inborn entries and nothing
  else; every act tried adds an entry at five grains, so by day 10 it can hold up to 1,200 entries;
  at day 40 the cap is the same and old entries are evicted.

**What it cannot represent.** A thing is only its `Bundle`, so two things with the same size
class, motion, colour, smell, feel and height are the same thing. Time of year: hope is kept
"[day/night]" only; nothing in `Entry` is keyed by season or day length. An act's effect two
steps later is held only as `eventual`, one step of look-ahead (factor 0.8) toward the next act's
own value. A place out of sight exists only as a block with an ease per need (`ease[block][need]`),
not as what is there. Another animal is a thing with smell 1 and a source of watched lessons; there
is no record per animal.

### 4. still and random (`pen/src/boundary.rs`)

**Steps.** still: always rest. random: pick one option evenly with a seeded draw.
**Stores.** Nothing.
**Results.** `TESTS.md` 15: still 0 situations, random 0 (T3 b 1 run of 10). `LOG.md` E9: random 0
alive at day 60 in the old pen, "its own strikes, within 4 days". `LOG.md` E13, E21, E22: random 0
at day 160 in world A.
**Status.** Floors. Day 1, 10, 40: nothing held. They cannot represent anything.

### 5. forager and plan (`pen/src/hand.rs`)

**What goes in.** The boundary's `Senses` and the last `Outcome`.

**What they store.** A table per (colour, smell): `Row {n, energy, water_n, water, damage}`
(water only counted when the water need is at least 0.1). A pair is food if its mean energy is
above 0, drink if its mean water is above 0, bad if damage is above 0 and it is neither.

**Forager, steps.**
1. If fullness is above 0.9, count energy as 0.
2. Take the largest of energy, water and tiredness.
3. If the largest is under 0.15, rest; if it is tiredness, rest.
4. Otherwise, to get X: take in X if in reach; else approach the nearest X; else take in something
   untried and not bad; else approach the nearest such; else move on.

**Plan, steps** (after Bryson).
1. If the last take-in, strike, push or grip hurt, retreat.
2. Hold a routine until its need is under 0.15 or 60 minutes pass.
3. Else: water above 0.6, drink; energy above 0.6 (fullness under 0.9), eat; tiredness above 0.6,
   rest; then the same at 0.25.
4. Else move on at one decision in four, else rest.
5. It remembers where it last ate and drank, goes there when more than 2 cells off, and forgets the
   place if no X is sensed within 2 cells.

**Results.** `TESTS.md` 15: 3 situations each (forager T3, T6, T11; plan T3, T6, T11).
`LOG.md` E2: pen year, worlds 61 to 100, forager 0.00 / 0.00 / 0.00, plan 0.05 / 0.00 / 0.10.
`LOG.md` E8: forager 0 alive at day 60, share of animal-days 0.11 / 0.15 / 0.10.

**Status.** Floors for the candidates; not built on. Day 1: an empty table; it fills one row per
look tried. Never measured by day.

**What they cannot represent.** Anything but a look's mean effect: the key is (colour, smell)
alone, so a thing's size or state does not enter; nothing past the act's own outcome; one
remembered place per need (plan) or none (forager).

### 6. C1, c1-replay and c1-one (`pen/src/c1.rs`)

**What goes in.** `Senses` and the last `Outcome` (the boundary).

**Steps.**
1. For each option, make its keys (the kit's `Key` enum: `Act`, `Sign` = (colour, smell), `Held`,
   `Shape(act, above reach, wet)`, `GoTo(need)`).
2. Q per need = B + ΣW: B is an inborn guess read live (a take-in: what the kit's cue table offers;
   an approach: 0.9 of that; a go-to: 0.5 × the place's strength; move on: 0.03 for energy and
   water), W the learned rows of its keys.
3. Worth = Σ need weight × Q, plus newness, plus 0.002 for the same act on the same target.
4. At one decision in 50, explore.
5. Choose the highest.
6. Learn by Sarsa: discount 0.998 per minute; traces fade by that × 0.8; rate 0.1.

Variants: c1-replay relearns 20 remembered acts after a rest; c1-one keeps one column, not seven.

**What it stores.** Rows `BTreeMap<Key, [f64; 7]>`, 64 traces, 500 memos (c1-replay); the kit's
facts (below, under C3).

**Cost.** 1,738 operations a decision and 4,713 bytes an animal (`CANDIDATES.md` 12).

**Results.** `CANDIDATES.md` 14, tuning seeds: c1 0 situations, c1-replay 3 (T3, T4, T5), c1-one 1.
At the end of a life "resting carried a learned water worth of 0.27 and moving on 0.18, while
drinking itself carried -0.007; the animal drank 3,058 times and took in a worthless thing 129
times."

**Why set aside.** `CANDIDATES.md` 14: "C1 is set down as failed on our animal, by the line written
in section 11". Reason given: "With nothing in the key that says where the animal is or how its
needs stand, 'what comes next' is nearly the same after every act, so all worths drift toward the
life's average". Also: "Replay helped, against what I wrote."

**Day 1, 10, 40.** Measured only at the end of a 30-day life (above). Code implies: on day 1 the
rows are empty and choice runs on B alone.

**What it cannot represent.** A key holds no need level and no place (`CANDIDATES.md` 14 says so);
so "drink when thirsty" and "drink when sated" share one row. Another animal and the time of year
are not in any key.

### 7. C2 (specified, not built)

`CANDIDATES.md` 5 specifies "judges and a doer": C1's per-need predictions as judges, and a separate
table of urges taught by them. `CANDIDATES.md` 14: "C2 is not built this round. Its judges were C1
whole." `pen/src/c2.rs` is a stub that exits with "the mind c2 is not built yet". No results.

### 8. C3, the instinct tree (`pen/src/c3.rs`)

**What goes in.** `Senses`, the last `Outcome`, and the kit's learned facts.

**The kit (`pen/src/kit.rs`), shared by C1, C3, C3b, C3c, C3d, C7, N1 and N2.**
- Need weights w[n] = s(e + h²) (s = 10 and e = 0.1 for damage; 1 and 0.02 otherwise).
- A cue table keyed by (colour, smell): `Cue {p[7], n}`, a running mean at rate 0.2; the first
  take-in sets the value; water's wetness counts from 0.2.
- Places: `PlaceMem {x, y, s, near, cap, real, inside, vsum, vstart, vemptied, offered, emptied,
  rate, vtook}`, 6 per need; a place's strength is how surely the need is answered there; merged
  within 3 cells; halved on arriving to find nothing; dropped under 0.05; offered as a go-to when
  more than 4 cells off. A place only seen starts at 0.3 (`NOTICE_S`).
- Later: up to 64 blocks (`Block{c, stamp}`), the 3 of lowest count offered to look at; learned
  rates of rise at rest and walking; the known edge (`edge [Option<f64>; 4]`); blame for the last 32
  take-ins, kept 480 minutes; newness 0.02 / (1 + N)².

**Steps.**
1. Give each need system its nodes (energy, water, loneliness and cold have nodes on the options;
   only energy and water have a look-about node; rest is driven only by tiredness and damage).
2. Each option gets activity from its nodes by Tyrrell's rule: (max p + a·Σp) / (1 + a) +
   (min q + b·Σq) / (1 + b), a = 1 / count².
3. Subtract fixed penalties (approach -0.08, -0.02; go-to -0.20, -0.35; look -0.25, -0.35).
4. An untried thing carries a born guess (0.6) for energy and water.
5. Look about only when no other node of that system ends above 0.
6. Rest unless some option is above 0.02.
7. Choose the highest.

**What changes when something happens.** Only the kit's cue table and places learn. The tree's
links are fixed.

**Cost.** 152 operations a decision and 250 bytes at the first build (`CANDIDATES.md` 12); about
500 and 520 (section 15); about 625 and 540 (section 16).

**Results.** `CANDIDATES.md` 12: first build met nothing ("moved on 1,038 times, drank 21 times,
never ate, and died about day 10"). Section 14: 2. Section 15: 4. Section 16: 5 (T1, T3, T5, T6,
T11).

**Why succeeded.** `CANDIDATES.md` 16 lists what it cannot do: "A sure place far off outranks food
in view"; "No curiosity. Nothing moves it when its needs are met"; "It drinks at no thirst"; and
"Nothing sums two needs along a path (T7), goes round harm (T8), chains two acts (T34) or prepares
for a season (T2)."

**Day 1, 10, 40.** Never measured. Code implies: day 1 empty cue table and places; the tree's born
links work from the first decision.

**What it cannot represent.** Only five kinds of option get drives (take in, approach, go to, move
on, rest), so strike, push, grip and release are outside it. A look's effect is one running mean
per (colour, smell) (`Cue {p[7], n}`). Six places per need.

### 9. C4, C5 and C6 (specified, not built)

`PROGRAMME.md` (candidate table): C4 "Inherited network that rewires in life, about 1,400 links";
C5 "Shared deep network, fixed in life"; C6 "Private deep learner, about 15,000 numbers".
`CANDIDATES.md` 17: "Not built this round, with reasons: C4, C5, C6 (networks). Round one's misses
were all missing rules, none a lack of capacity". `CANDIDATES.md` 23: N1 is "C5's shape at C4's
size". No results. No code.

### 10. C3b (`pen/src/c3b.rs`)

**Changes from C3** (four patches). The file's own header still says "(1) the go-to penalty grows
with distance"; the code has the revised rule from `CANDIDATES.md` 19.1: "a system's go-to node
counts only when no consume or approach node of that system ends above 0". (2) Look about on
arriving at the strongest place. (3) Curiosity: 0.05 × newness - 0.002 × cells, used only when
nothing is above the rest floor. (4) Consume only when the need is above 0.1. Later a seen place is
trusted at 0.9 (`NOTICE_S_C3B`).

**Cost.** About 950, 930 and then 915 operations a decision; about 1,200 bytes (`CANDIDATES.md`
19 to 21).

**Results.** Situations met, tuning seeds: 4, 5, 6 (`CANDIDATES.md` 19, 20, 21), then 7 at a seen
place trusted at 0.9 (`CANDIDATES.md` 25). Section 21: "the first mind to meet T4, in all three
delays with no animal dead".

**Status.** The base of C3c. Day 1, 10, 40: never measured. Measured content: "does hold the water
place it saw, at sureness 0.3", but "a place only seen pulls 0.7 × 0.3 = 0.21 against a penalty of
0.39 and is never walked to" (section 19.1). Cannot represent: as C3.

### 11. C7 and c7-two (`pen/src/c7.rs`)

**Steps.**
1. For each option, reckon a two-hour span (`H_SPAN` 120 minutes): do the act (T minutes at learned
   walking rates, then what it gives), then lie still for the rest of the span.
2. Discomfort D(h) = Σh² (damage left out) + 2 × damage.
3. Worth = D(lying still the whole span) - D(at the span's end) + bonus (curiosity 0.002, 1.1 for
   the same aim). No division by time.
4. A remembered place gives sureness × min(stock, need then); stock follows a learned refill rate.
5. Choose the highest; no draw. c7-two scores pairs of the four best options (`PAIR_OF` 4).

**Cost.** C7 705, 1,074, then 881 operations a decision; c7-two 1,200, 1,726, then 1,448; about
1,470 bytes each (`CANDIDATES.md` 19 to 21).

**Results.** C7: 1, 2, 2 situations; c7-two 2, 1, 1. First results that came and went: T4a at the
first run; T7a 5 of 10 ("the only mind to drink on the way"); T10 at 23 and 26 pairs of 30.

**Why set aside.** `CANDIDATES.md` 21: "C7 is set down as failed by the line written before its
first run: under five after two rewrites (1, 2, 2)." And: "every quantity it reckons with has to be
learned first ... it never rested so never learned rest; it never drank so never learned water ...
A reckoning mind needs born values good enough to live on from the first hour".

**Day 1, 10, 40.** Never measured. Code implies: on day 1 the rates are their born values (after
the second rewrite, tiredness at rest born -0.002); places empty.

**What it cannot represent.** Anything beyond the two-hour span (`H_SPAN` 120), so tiredness that
can be slept off and hunger that cannot are weighed only within it (`CANDIDATES.md` 19.2, fault 3).

### 12. N1 (`pen/src/n1.rs`)

**What goes in.** For each option a row of 23: the needs (7), the "given" the kit believes (7),
cells away / 32, the block's newness, the kind of option as one of 5, same aim, a bias.

**Steps.** 12 hidden units, a = z / (1 + |z|); one score per option; the highest is done.

**Stores.** 289 weights, fixed in life (bred by `evolve`); unbred, every weight is 0. The kit's facts.

**Cost.** 1,350 to 1,700 operations a decision, 2,600 bytes (`CANDIDATES.md` 27).

**Results.** Body-keeping score stopped at 0.60 from about generation 30; three breedings 0.44 to
0.63 (`CANDIDATES.md` 28). Situations met: 2, 1, 1. In the pen (`LOG.md` E3), generation 150:
0.05 / 0.25 / 0.00 alive of 12 at winter's end; generation 107: 0.10 / 0.08 / 0.00.

**Why not taken further.** `CANDIDATES.md` 28: "It scores each option alone ... N1's row tells it
nothing of the other options" and "It starts knowing nothing". `LOG.md` E3 note: "N1 chooses among
the kit's five options and cannot strike, push, grip or release."

**Day 1, 10, 40.** The weights never change in life; only the kit's facts do. Never measured by day.

**What it cannot represent.** The other options at the same decision (its row is one option's
alone). Strike, push, grip, release.

### 13. C3c (`pen/src/c3c.rs`)

**Change from C3b.** Take what lies on the way: a detour cost of 0.02 (`DETOUR_COST`), a rule for
being stuck, and 16 settings that breeding may move (`N_TUNE = NN + 9`). The file still reads an
environment variable `C3C_TRACE` for a "TEMPORARY trace" that changes nothing in the decision.

**Results.**

| | Situations met | Pen year | Source |
|---|---|---|---|
| C3c by hand | 7 | 0.1 / 0.0 / 0.1 | `CANDIDATES.md` 29, 32 |
| C3c bred (body-keeping 0.75 to 0.95) | 7 | | `CANDIDATES.md` 29 |
| C3c bred, curiosity put back by hand | 8 | 0.0 / 0.0 / 0.0 | `CANDIDATES.md` 29, 32 |
| C3c bred on set v2 | 8 | 0 / 0 / 0 | `CANDIDATES.md` 33, 34.1 |

`CANDIDATES.md` 32: "The brain that passes eight small situations cannot live a week in the pen;
the one that passes four keeps most of its animals to spring." Seed 1, start a: the bred tree's
twelve were all dead "by day 4, of damage". Section 34: "After its first bite every animal's table
said the berry hurts (-0.0499) and the brake was on at -0.5 at every one of the next 278 bites. It
ate them anyway: 290 of its 426 meals." The hand-numbered tree: "Four of the five that died of
thirst held a water place they were sure of (0.90 to 0.97), 24 to 70 cells off".

**Why succeeded.** The brake on harm was a fixed size that breeding could not raise (section 34);
C3d changes that one rule.

**Day 1, 10, 40.** Measured: one bite is enough for the cue table to hold a food's harm (-0.0499,
section 34). Nothing by day.

**What it cannot represent.** As C3: five kinds of option only. Section 35: "The tree can do five
things; the old mind does ten and feeds on what has to be dug, cracked or broken open."

### 14. N2 (`pen/src/n2.rs`)

**What goes in.** A row of 37 per option: N1's 23, then for each need the largest "given" among the
take-in and approach options on offer (7), and the largest sureness among the remembered places on
offer for it (7).

**Steps.** 16 hidden units, a = z / (1 + |z|); score = w2 · a + b; the highest is done, ties to the
first listed; no draw.

**Stores.** 609 weights fixed in life, copied from the teacher C3c by `imitate`, then bred.

**Cost.** 3,000 to 7,800 operations a decision copied; 3,600 to 8,500 bred (`CANDIDATES.md` 30).

**Results.** `CANDIDATES.md` 30: agreement with the teacher on unseen seeds 93.3% (rest 99.2%,
look 89%, approach 79%, go-to 72%, take-in 24%). "It copied when to lie still and not when to eat."
Situations met: copied 1; copied then bred 5 (T1, T3, T4, T5, T6).

**Why not taken further.** Section 30: "as it stands it costs four to ten times the tree, gives
reasons less surely, and is behind it on every situation but T4."

**Day 1, 10, 40.** Weights fixed in life. Never measured by day.

**What it cannot represent.** As N1, but it does see the best of the other options.

### 15. C3d (`pen/src/c3d.rs`)

**Change from C3c.** The brake on a thing that hurts is `harm = Some(t.harm_k * p2)`, with no
ceiling, and `HARM_K` (10 by hand) is the 17th bred number.

**Results.**

| | Pen year | Situations | Source |
|---|---|---|---|
| C3d by hand | 0.1 / 0.0 / 0.1 | | `CANDIDATES.md` 34.1 |
| C3d bred on v3 (one 20-day pen life in breeding) | 2.6 (1 to 4) / 3.5 (1 to 6) / 3.9 (1 to 6) | 7 | `CANDIDATES.md` 34.1 |
| C3d bred on whole pen years, median over ten seeds | 3.5 / 4.0 / 2.0 | 7 | `CANDIDATES.md` 35 |
| C3d bred, worlds 61 to 100, old judge | 3.43 / 3.43 / 3.98 | | `LOG.md` E2 |
| Instinct tree bred, day 60, new judge | 2.73 / 3.42 / 0.60 | | `LOG.md` E8 |

Days 1 to 6 beside the old mind (`CANDIDATES.md` 35): rest share 0.94 against 0.48; 5 meals and
757 kJ a day against 20 and 2,519; 0 strikes, pushes, grips and releases against 19,417.

**Why set aside.** `CANDIDATES.md` 35: "A year of winter in its breeding bought nothing: the tree's
seventeen numbers are at their ceiling, and what it lacks is not a number ... it has five acts and
cannot work for food."

**Day 1, 10, 40; cannot represent.** As C3c.

### 16. net, the learning network (`pen/src/net.rs`)

**What it is.** `CANDIDATES.md` 37: "the old mind with that table of beliefs replaced by a
network. Everything else is the old mind's own code and its 33 inherited settings, unchanged".

**What goes in to the network.** For one option: the seven needs, the nine inner senses, the act
as one place in ten, the part (length, strength, lined or not, holding and the props of what it
holds), the target's props or a no-target flag (52 inputs, `NIN`).

**Steps.** As the old mind (section 3), except where the old mind reads a belief it asks the
network: 24 hidden units (`NH`), a = z / (1 + |z|), seven linear outputs, added to the four inborn
entries. The bonus for trying is the curiosity setting times the act's running guessing error.

**What changes when something happens.** One step down the slope of the squared error for the act
done; a store of the last 256 (row, result) pairs (`STORE`), 4 relearned each decision (`REPLAY`);
step 0.05. Weights are not inherited.

**Results.** `LOG.md` E4, unbred, worlds 61 to 100: 0.10 / 0.07 / 0.23 alive of 12 at winter's end,
against the table's 9.25 / 5.60 / 10.30. One life: error two to three times the table's, "does not
fall"; cells walked a day 1,594 rising to 2,654 (table 588). E4b, ten worlds: learning step 0.01
gives 2.0 / 1.2 / 3.4; step 0.2 gives 0.0 / 0.0 / 0.0. "the faster it learns the worse it lives".
E7: the error figures in E4 and E4b "are not sound"; E8: with the act log on, the network "lives a
different life", so its life-reports are void; the alive counts stand.

**Why set aside.** `LOG.md` E4: "The prediction was wrong and the stop line is reached ... No
breeding, by the stop line."

**Day 1, 10, 40.** A newborn `net` "chooses as a newborn `table`" (E4). Never measured by day
otherwise.

**What it cannot represent.** As the old mind; and an event older than the last 256 stored pairs
can be relearned only through the weights.

### 17. The scripted animals: idler, grazer, thrifty grazer, sleeper (`pen/src/scripted.rs`)

All four read the world's truth; none strikes, pushes, grips or releases.

- **Idler.** Stays within 5 cells of where it began, eats harmless food in reach, walks to water
  only when thirsty.
- **Grazer.** 1. Drink when water is above 0.5, until under 0.1. 2. Rest at night. 3. Take the
  nearest harmless food it can eat as it is. 4. Move on while fullness is under 1.
- **Thrifty grazer.** As the grazer, but moves on only while fullness is under 0.5.
- **Sleeper.** As the thrifty grazer until the first day of the hard season (read from day length),
  then lies down: drinks, eats what is in reach, rests (`LOG.md` E26, mended version).

**Results.**

| Animal | Result | Source |
|---|---|---|
| Idler, old pen | 2.3 / 2.5 / 2.2 of 12 at day 60 | `LOG.md` E9 |
| Grazer, old pen | 10.7 / 11.5 / 11.1 of 12 at day 60 | `LOG.md` E9 |
| Grazer, world A, food by rate | 4.1 / 3.6 / 3.6 / 0 alive at days 40 / 75 / 110 / 160 | `LOG.md` E11 |
| Thrifty, world A, food by rate | 4.3 / 3.8 / 3.8 / 0 | `LOG.md` E11 |
| Grazer and thrifty, reach on | 4.4 / 4.2 / 4.2 / 0 and 5.4 / 4.6 / 4.6 / 0 | `LOG.md` E13 |
| Grazer, idler, random at 6, contract 2 | 0 at day 160 in all eight worlds | `LOG.md` E22 |
| Sleeper, six | none alive at day 160 in any of 12 worlds; deaths days 125 to 156 | `LOG.md` E26 |

**Status.** Kept as floors. They hold no memory to speak of; they know the rules from the first
minute. They cannot represent a lesson.

### 18. The knower (`pen/src/knower.rs`)

**What goes in.** The whole world's truth.

**Steps** (`LOG.md` E12). By day, go for whichever food gives most energy per minute after the
cost of the walk and the acts, working out what opens a thing from the world's own breaking rule
(bare part first, else the nearest stone or stick); take only harmless food and no way that hurts;
drink when thirsty; rest at night, when full, or when nothing pays. E13 added: pass over food that
another animal is nearer to.

**Results.** E12: 12 knowers 11.1 / 7.5 / 6.9 / 0.4 alive at days 40 / 75 / 110 / 160; six 6 / 6 /
6 / 2.4. E13: 12 of 12 at day 160 in every world, "Withdrawn on 28 Nov after the third outside
review ... the knower lived only because its rule of passing over food 'another animal is nearer
to' read the place of every animal in the pen". E22 (as "oracle knower"): six 6 / 6 at days 160
and 320 with 122,000 to 123,000 kJ; twelve about 9.5.

**Status.** Kept as a ceiling tool. Knows everything from day 1.

### 19. The finder, patient and restless (`pen/src/finder.rs`)

**What goes in.** `finder.rs` header: it "knows the world's rules ... but knows of things and
animals only what it has itself perceived". It may read a perceived thing's "true place, cell,
material, weight, contents ... height, size, wetness and guard"; another animal only "its cell, and
only while it is in the current perceived list"; water "only once perceived ... up to 8"; and the
world's minute.

**Steps** (from the code's header and the summary of `decide`).
1. Carry on the plan under way.
2. Let go of a tool no plan needs.
3. If water is above 0.5 (`THIRSTY`), until under 0.1 (`QUENCHED`): go to the nearest remembered
   water, else look about.
4. Rest at night.
5. Choose among the foods it perceives or remembers by the knower's score, gain less cost over
   minutes, a remembered food's gain multiplied by 1 / (1 + days since seen / 1). Ways: plain
   take-in; a bare strike or push; or fetch a stone or stick first. Pass over a food only for an
   animal it perceives now that is nearer.
6. Else look about while the gut is under half full (`LOOK_FULL_BELOW` 0.5), else rest. The
   **patient** finder looks about for at most 120 minutes a day; the **restless** one has no limit
   (`LOG.md` E15 step 1).

**What it stores.** "a plain vector of remembered things ... at most 400" (`MEMORY_CAP`), and up to
8 water cells (`WATER_CAP`).

**Results.**

| Run | Alive at day 160 / 320; fat at 320 | Source |
|---|---|---|
| Patient, 6, worlds 11 to 14 / 21 to 24 | 6 / 6 and 6 / 6; 104,000 and 98,000 kJ | `LOG.md` E22 |
| Patient, 8 | 8 / 8 and 8 / 6.25 | `LOG.md` E22 |
| Restless, 6 | 6 / 5.75 and 5.25 / 5.25 | `LOG.md` E22 |
| Restless, 8 | 4 / 3.75 and 2.25 / 2.25 | `LOG.md` E22 |
| Patient, 6, with a fat limit of 0.2 | 1 / 0.75 and 0.75 / 0.75 | `LOG.md` E22 |

`LOG.md` E22: "Earlier scales (E14 to E17) are withdrawn as depressed by the list order." E21: the
finder and the knower "are tools on a named list; they are not 'inside the contract'".

**Status.** Kept. The exam's pass line is written against the patient and restless finders.
Every animal that has lived through the hard season used its full set of acts (`LOG.md` E41).

**Day 1, 10, 40; cannot represent.** Told the rules from birth; knows only things perceived. It
cannot hold more than 400 things or 8 water cells; it cannot know a thing it has never perceived.

### 20. The table animal (`pen/src/table.rs`, name "table-animal")

Not the old mind, though both are called "table" in places.

**What goes in.** The boundary only.

**What it stores.** An inborn list of 23 numbers, set by `table-fit` from worlds 1 to 10: a food
box over row places 0 (length), 10 (width), 4 (height), 6 (colour), 7 (smell), 8 (hardness), and a
water box over the first five. Version two also keeps `bad`, the last 16 tokens whose take-in gave
nothing.

**Steps** (the first rule that applies).
1. Lie down by day length against a threshold.
2. If water is above 0.5, until under 0.1: take in or approach a thing in the water box, else walk.
3. Take in a thing in the food box while fullness is under 1.
4. Approach the nearest thing in the food box.
5. By day, walk 4 blocks along one of 8 headings (redrawn when cut short); by night, rest.

**Results.** `LOG.md` E27 (version one): "none alive at day 75. In five worlds all eight die of
thirst on day 3. In the other seven all starve on days 14 to 18"; "one animal spent 2,052 of 2,055
take-ins on one stone". E29: the thirst deaths came because "the table's water box held water's
look in worlds 1 to 10, and in five of the 12 worlds water looked otherwise". E30 (version two):
"None alive at day 160 in any of the 12 worlds"; at day 110 "3, 3, 4, 3, 3, 3 and 1 of eight"
where its water box fits. Builder's numbers; the lead reran the fingerprints and checks, not the
runs.

**Status.** Built to test whether the exam can be passed without learning. `LOG.md` E30: "it does
not reach day 160".

**What it cannot represent.** Anything outside its boxes, which are fixed at birth: a look it was
not fitted on is not food or water to it.

### 21. The animals that test the learning item (`pen/src/finder.rs`)

| Animal | Rule | E40 result (12 worlds, draws 1 / 2 / 3) |
|---|---|---|
| learner (`finder-learns`, E31) | copies the material table at its first decision; corrects one material when an outcome differs from it | 12 PASS / 12 PASS / 12 PASS |
| slow learner (`finder-learns-slow`) | corrects a material only at the third such outcome (`SLOW_AT` 3) | 12 PASS each |
| wide learner (`finder-learns-wide`) | also marks the food with the nearest look as harmful | 12 / 11 / 12 PASS |
| told finder | given the new rule | 12 PASS each |
| untold finder (`--told old`) | never finds out | 0 FAIL each |
| rests while hurt (`finder-flinch`) | the untold finder plus "rest if damage above 0.05" | 0 FAIL each |
| staple-guesser (`finder-majority`) | one bit, set at the first harmful take-in; afterwards never takes in the most common food look in view | 0 FAIL each |

Source: `LOG.md` "E40 result". Builder's numbers; the lead reran the fingerprints and checks. At a
bite of 0.15 (E39) the slow learner failed: "8, 9, 9 of 12, FAIL. Predicted PASS; wrong." E40: "The
untold finder is dead of damage by day 47 or 48 where the staple is poisoned and by day 55 to 65
where it is grub or hopper flesh".

**Status.** Kept as the item's checks. **Day 1:** each is told the whole material table at birth
(the learner copies it at its first decision); what changes is one entry after a bad bite.

### 22. Builder A's brain, `brain-a` (`pen/src/brains/brain_a.rs` on branch `brain-a`, 1,956 lines)

**What goes in.** The boundary only (contract 2): the options, each thing's row, the readings,
the inner senses, and the last `Outcome`. Header: "The brain reads only `crate::boundary`."

**Steps, from `decide` (lines 1398 to 1683).**
1. Note the longest bare reach among the parts that move, and the part that takes in.
2. If there was a last outcome, learn from it (`after`).
3. Build one description (`Raw`) per option, and one per remembered place more than half a block
   away (a walk there).
4. Mark the block it stands in as met (by day also the eight around it, at half weight).
5. Add 8 walks to blocks two blocks out (`FRONT`), each valued by optimism by how often that block
   was met.
6. For each option: predict the outcome (`predict`); value it (`value`); add optimism
   OPT × drive / (1 + n)²; divide by the act's mean minutes (`V_RATE`).
7. For an approach: if the take-in it allows (asked of the same predictor) is worth more than 0,
   mix it in (`A_LOOK`).
8. For a strike, push, grip or release with a record of what that act made takeable: mix in the
   best take-in of what it made takeable, weighted by the share of tries that made it (`A_MAKE`,
   build 2.1).
9. For a walk to a remembered place: add what the place promises (`A_PROM` for water; `A_PROM_E`
   for energy, set to 0 by remedy 1).
10. With chance EPS², pick at random; otherwise the best, ties by a seeded draw.
11. Learn the step before toward what the chosen option promises (temporal difference), and
    relearn 4 stored moments (`NREPLAY`).

**How an option is valued** (`value`, lines 903 to 921). For reserve, water and damage: a weight
times the predicted change over the distance to that store's death line (reserve's line is 0;
water counts nothing below one drink's debt, `X0_W`); minus tiredness and cold in straight lines;
plus a bonus for changing a thing, a novelty bonus BETA / (1 + n)², the predicted later novelty,
and a weight times the two copies' disagreement. Damage is read pessimistically. The learned future
(`A_F`) is set to 0 in both lists.

**What it stores** (struct `BrainA`, lines 451 to 501).
- The slow part: weights `w`, "((act x 2 + copy) x NF + slot) x NO + output", allocated as
  `vec![0.0; NA * 2 * NF * NO]`. Worked out here from the constants: NF = 346, so 16 × 2 × 346 × 12
  = 132,864 numbers, all 0 at birth.
- The fast part: up to 256 `Mem {key, n, mean[NO], dev[3], mx[3], cxx[3], cxy[6], stamp}` (`NMEM`),
  keyed by target look, held look, act, part and whether the target is beyond reach.
- Up to 32 places `Place {e, s, wat, en, n, stamp}` (`NPLACE`); up to 1,024 blocks met (`NVISIT`).
- A store of 128 moments in two halves (something happened; ordinary) (`NSTORE`).
- Mean minutes per act; up to 256 records `Make {act, part, hlook, tlook, tries, outs}` of what an
  act made takeable, each with up to 3 looks (`NMAKE`, `NMO`).
- The inborn list: 56 numbers at first, 61 after the lead's rulings, 62 with `A_MAKE`.

**What changes when something happens.** The slow part takes a step toward the outcome; the fast
part's residual mean, count and spread move (a residual beyond KAPPA spreads cuts the count back);
a place is written when a gain is worth more than W_PLACE; the act's mean minutes move; the record
of what an act made takeable gains a try and its looks.

**Cost.** One world's 30-day run 22.7 s (Builder A's log, Experiment 1). Operations per decision:
not given in the log I read.

**Development and remedies** (Builder A's log, `docs/research/27-agent-a-log.md`, 29 Nov). Share of
animal-days lived, worlds 1 to 4:

| Step | Change | Share lived |
|---|---|---|
| a | the plan as written | 0.75 (5 days); "15 of 16 dead of thirst by day 5" |
| b | fast part keeps the residual over the slow part | 0.75 |
| c | residual follows the level of its store | 0.75 |
| d | optimism; walks two blocks out | 0.71 |
| e | an aimed block counts as met when the walk ends | 0.60 |
| f | places promise water | 0.61 |
| g | context amounts | 0.52; "rest 'led to' drinks" |
| h | learned future's weight A_F = 0 | 0.82 (10 days), 0.33 (30 days) |
| i | value per minute; X0_W | 0.45 (30 days) |
| j | an approach valued with the take-in it allows | 0.71 (30 days) |

**Measured results.** All are Builder A's figures; `LOG.md` reports them and does not say they were
rerun by the lead.

| Run | Result | Source (Builder A's log section) |
|---|---|---|
| Experiment 1, worlds 1 to 12, 30 days, own list | 36 of 96 alive; physics-only list 6 | "Experiment 1 result" |
| first drink by day 3 (by day 4.5) | own 80% (81%); physics 49% | same |
| food take-ins giving nothing, days 0-4 then 25-29 | 72% to 47% | same |
| error on meals | 27 kJ to 20.5 kJ (down 24%) | same |
| slow part's error over a plain mean, first meeting of a look | 1.10 (1,166 meetings) | same |
| one rule off at a time (base 39 alive at day 30) | X0_W 16; OPT 22; FRONT 37; A_PROM 31; V_RATE 1; A_LOOK 1 | "Ablation table" |
| remedy 1 (A_PROM_E = 0) | 47 alive at day 30; 38 at day 40 (bar 48) | "Remedy 1" |
| own numbers swapped into the physics list (remedy 1) | none 9; exploration 28; learning rates 17; scales 11; costs 11; W_PLACE 8; all 47 | "What the physics-only list lacks" |
| selection, 40-day stage, held-back worlds 41 to 46 | selected 30 of 48; own 21; physics 3; selected frozen from birth 0; shuffled 0; own frozen 0 | "Selection, the 40-day stage"; "The lead's three additions" |
| selection, 110-day stage | "of 720 animal-lives ... 2 reached day 110"; 160-day stage not run | "Selection, the 110-day stage" |
| build 2.1, A_MAKE off, 110 days | 0 of 96 alive at day 110 (energy 73, damage 22, water 1) | "Claim (2)" |

Damage deaths under selection: "All had struck with a bare limb 104 to 199 times in their first
three days". Why they starve after day 40: "they eat food worth less than half the knower's ...
nothing in the brain links a strike to the fruit it brings down and the take-in after it."

**Builder A's own words on what the selected list is.** "So selection tuned a learner and packed
no habit; what it keeps alive is learned in the life."

**Status.** In progress. Build 2.1's "on" half was running when the record ends; "Machine time:
about 5.8 of 45 hours."

**Day 1, 10, 40.**

| | Measured | Source |
|---|---|---|
| Day 1 (days 0 to 3) | first drink by day 3: 80% of animals (own list) | Experiment 1 |
| Days 0 to 4 / 25 to 29 | food take-ins giving nothing 72% / 47%; meal error 27 / 20.5 kJ | Experiment 1 |
| Records of what acts made takeable, mean held, by block of days (A_MAKE off, still learned) | 175 (days 0-9), 217 (10-19), 238 (20-39), 254 (40-59), 256 (60-79) | "Claim (2)" |
| Day 40 | 30 of 48 alive (selected list, held-back worlds) | 40-day stage |

Code implies (not measured): on day 1 the slow part's weights are all 0 and the fast memory is
empty, so every guess is 0 and choice runs on optimism, novelty and the inborn shapes; the fast
memory can hold 256 (look, act) keys, and the record above shows the "made takeable" store full by
day 60, so "later keys are lost" (Builder A's words).

**What it cannot represent.**
- A thing's identity beyond its look and amounts: the fast key is "((self.tlook as u128) << 64) |
  ((self.hlook as u128) << 32) | ((self.act as u128) << 16) | ((self.part as u128) << 8) |
  self.reach_bit()".
- More than 256 such keys, 32 places, or 3 looks made takeable per record.
- An effect more than one step on, except through the learned future, whose weight is 0, and the
  two one-step look-aheads (`A_LOOK`, `A_MAKE`).
- Another animal as such: an animal reaches it only as a row in the list of things.
- Time of year: only through the inner senses fed to the slow part as body amounts (`IN_LIGHT`,
  `IN_DAYLEN`, `IN_TEMP`); no store is kept by season.

### 23. Builder B's first brain and remedies 1 and 2 (`agentb.rs` at commits 77923a1 to 9a690ed, branch `brain-b`)

**What goes in.** The boundary only. The header at commit 9a690ed: "It works from contract 2 alone
and never asks for the world's truth."

**What it stores** (header at 9a690ed).
- "A short state: NR leaky units with fixed random links drawn at the first decision (a
  reservoir)", NR = 64.
- "A look memory: per look met (the exact colour and smell pair of a row) and act number, a count
  and the running mean of what the act did", 64 looks (NL).
- "A place memory: up to NPL places (own place, in blocks) where an act took in energy or water",
  NPL = 256.
- Read-outs, one per reading (NK = 5), of "that reading's discounted change from now on".

**Steps** (header at 9a690ed).
1. Describe every offered act and walk "by its act number, the target's row (amounts only, never
   the colour or smell numbers), the part, the memory's record for it, the readings and the state,
   mixed by a fixed random layer of NH units".
2. "An act's worth is these read-outs weighted by the drive's slope now".
3. Choose the best "after a bonus for an untried pair and a seeded jitter".
4. Learn the read-outs "by recursive least squares temporal-difference learning with traces
   (RLS-TD(lambda)) ... discounted by each act's minutes, slowly forgetting".

**Remedies.** Remedy 1: the jitter divided by √(1 + the pair's count). Remedy 2: worth as the
drive's discounted reduction (Keramati and Gutkin 2014). Then the place record kept per act number.

**Cost.** One world's year 58 to 64 s (Builder B's log, E-B1).

**Results.** Builder B's figures; `LOG.md`: "Numbers as reported; the lead has not rerun them."

| Run | Alive at day 40 / 75 / 110 / 160 (of 96) | Other | Source (Builder B's log) |
|---|---|---|---|
| E-B1, always pays | 6 / 5 / 3 / 0 | thirst deaths 47 (median day 4) | "E-B1 ... Result" |
| E-B1, set-point | 3 / 3 / 2 / 0 | | same |
| E-B1, brain's own view | | thirsty with water in reach: drink "ranked first by worth in only 21% of them ... chosen in 11%" (2,552 decisions); chosen act best by worth in 24% of 961,025 | "What the brain saw" |
| remedy 1, always pays | 6 / 5 / 5 / 1 | share 0.116; best by worth 74%; drink when thirsty in reach 5% | "Remedy 1, result" |
| remedy 1 printout | | drink top in 12% of 4,953 thirsty decisions | "Before remedy 2" |
| remedy 2, always pays | 3 / 2 / 1 / 0 | "after worths ran to minus tens of thousands" | "Remedy 2, result" |
| per-act places | 1 at day 40 | water place's expected fall 0.268 (was 0.009) | "The place record kept per act number" |
| selection, held-back worlds 41 to 46 | selected 29 of 48; physics 3; frozen from birth 0; shuffled 0 | look-ahead 6 hours to 42 minutes; trace 10 minutes to 1 | "Selection on survival, 40-day stage" |

Builder B's reading of the selected priors (rest +0.78, take in +0.72, move on -1.15): "A packed
habit: take in and rest are favoured before anything is learned, roaming is held down." The same
section, on the frozen run: "the selected list does not live by a packed habit alone; it needs
learning in life." Both are quoted; the record holds both.

**Why remedy 2 was taken out.** "Remedy 2 is taken out: the brain goes back to remedy 1".
**Why the first brain was left.** The lead's direction of 29 Nov (`LOG.md`, "two different
approaches"): "Both builders had drifted to one shape: a store keyed by look, a prediction of each
body reading, valued by present need ... B returns to its own approach".

**Day 1, 10, 40.** Measured: E-B1 "All 51 had water in their rows, 49 of them first on day 0";
"the memory's record for it expected -0.43" for a thirsty drink (over the whole run, not by day).
Not measured by day otherwise.

**What it cannot represent.** A look beyond 64; a place beyond 256; colour and smell as amounts
(the row enters "amounts only"); another animal except as a row.

### 24. Builder B's remedy 3: critic and doer (`agentb.rs` at HEAD 09caab9, 998 lines)

**What goes in.** The boundary only.

**Steps, from `decide` (lines 622 to 734) and `learn` (528 to 614).**
1. On the first decision, draw the fixed random links.
2. Work out the measure m = -(weighted sum of bounded drives): reserve 1/(1+r) less half the
   set-point (not below 0) plus a straight-line part; water and damage the square of the reading
   over its death line (held at 1); tiredness and cold by weights.
3. If m rose over the last act, remember the place where that act was done (up to 256).
4. Move the short state on by the last act (readings, their change, changed, share, cut short,
   minutes, act number, light, day length).
5. Learn: reward = m now - m before; surprise δ = reward + discount × V(now) - V(before); the
   critic V by RLS-TD(lambda); the preference links move by step × δ (over its running size) × the
   fading marks.
6. List the candidates; each one's preference = links from its features (act, the target's row
   amounts, the part, a fixed random mix with the state), plus, for an act on a look met before,
   that (look, act) pair's links to the readings.
7. Score = preference / its running spread + the act's inborn prior + bonus / (1 + n) + jitter
   (temp × a draw / √(1 + n)).
8. Take the highest; fade the marks; add the chosen candidate's features less the mean on offer.

**What it stores** (struct `AgentB`, lines 137 to 176). Fixed random links `wr`, `wu`, `tau`, `wh`;
the state `res` (64); the critic `v`, `pv`, `zv`; the preference links `theta`, `ztheta`; the pair
links `pair` (`vec![0.0; NL * NA * NQ]`, 64 × 16 × 7 = 7,168, worked out here); `marks`; "looks met
and tries per pair"; "places where the measure rose, with how often". The header: "None of it
predicts an outcome."

**Results.** Builder B's figures, not rerun by the lead.

| Measure | Result | Source |
|---|---|---|
| Alive at day 40, worlds 1 to 12, physics-only list | 0 of 96 (predicted 2 to 10) | Builder B's log, "Remedy 3, result"; `LOG.md` 30 Nov |
| Drunk when thirsty and in reach | 2.0% of 5,961 such decisions (predicted 15 to 40%) | same |
| Drink highest preference, thirsty and in reach | 1.6% on day 1, 1.5% on day 3 | same |
| Take-ins | 78% of 1,028,701 decisions; 0.03% of them paid drinks | same |
| Paid drinks | 527, mean reward 0.045 against a spread of 0.070 (0.180 over moving acts) | same |
| Water take-ins at a reading under 0.2 | 628,879 of 629,218, 288 paid | "Where the drinks went" |
| Selection of remedy 3 (running) | generation 0 best 686, median 480; generation 1 829, 574 (of 1,920 animal-days) | "Remedy 3 selection, curve so far" |

**Status.** Builder B: "This is the third failed remedy ... I stop here". The lead set a stop line
(fewer than 10 of 48 alive at day 40 on worlds 41 to 46 with the selected list), later made advice
by the owner's direction. Its selection was running when the record ends.

**Day 1, 10, 40.** Measured: drink ranked first 1.6% on day 1, 1.5% on day 3; "One life does not
move the links". Day 10 and 40: never measured (no animal lived to day 40).

**What it cannot represent.** An outcome of any act (by design). A look beyond 64: the 65th look
takes the slot of the least-tried look and clears its tries and links (`slot_for`). Another animal
except as a row. A place's contents (positions only).

### 25. Builder B's remedy 4, episodic worth (`agentb_ep.rs`, 913 lines)

**Design, from the file's header.** For each act on a look met before, and each act with no look,
up to 8 cases (`NC`): "A case holds the readings it was made at, the sum of the worths written into
it and their count." A worth is "the change of the measure over the following minutes, discounted
by minutes, plus the weight left times the critic's worth of the present state, less the critic's
worth of the state the act was done in", rewritten as minutes pass until the weight left is under
1/256. The chooser reads each candidate's worth "from its pair's cases by nearness of the readings".
Structures: `Case {x: [f64; NRD], sum, cnt, stamp}`, `Open {pair, ci, stamp, base, ret, w, put}` (up
to 4,096 open).

**Results.** None. Builder B's log: "It is coded but **not yet built or run**." Prediction: alive
at day 40, 5 to 25 of 96; drunk when thirsty and in reach, 30 to 70%.

### 26. finder-open (E41, branch `pen-a2-open`)

A told finder "that never grips, strikes, pushes or lifts". Prediction only (`LOG.md` E41): alive
at day 160, 30 to 60 of 96 (told finder about 80). No numbers; the experiment was cut off.

## Reading

This part is my reading, not the record.

**What the brains are made of, in three families.** (a) Fixed rules: the world-map animals, the
forager and plan, the C3 trees, the scripted tools, the table animal. (b) Tables of what an act
did, learned in life: the dish mind, the old mind, C1, Builder A's fast part, Builder B's first
brain. (c) Weights: N1 and N2 (fixed in life, bred), `net` (learned in life), Builder A's slow part,
Builder B's remedy 3. Of these, only the told tools (finder, knower) and, in the old pen, the old
mind and the plain grazer lived a year. The record contradicts itself on world A at day 160:
`research/28`, "What nobody has shown", lists "An animal not told the world's rules alive at day
160", while Builder B's log ("Remedy 1, result") gives remedy 1, always-paying list, "6 / 5 / 5 / 1"
alive at days 40 / 75 / 110 / 160, that is one animal of 96 at day 160. Both are quoted; I did not
find the lead's reading of that one animal.

**The same failure recurs under different names.** Credit carried past one act fails in C1 (worths
drift to the life's average), in Builder A ("rest 'led to' drinks"), in Builder B's first brain (the
after terms "5 to 50 times the own terms") and is bred out by selection (B's look-ahead 6 hours to
42 minutes). The brains that work at all carry one step of look-ahead written by hand (the old
mind's 0.8, Builder A's `A_LOOK`).

**The small situations misled.** C3c met 8 of 11 and died in the pen in four days; the old mind met
3 or 4 and kept most animals. The record says this itself (`CANDIDATES.md` 32).

**What looks awkward for the plan.**
- Builder A's slow part, the part meant to judge a never-met thing, is 1.10 times worse than a
  plain mean; Builder A's own stop line (not below 1.0 after two steps) would reduce brain-a to "a
  table of looks with selected priors".
- Both builders' selected lists reach 29 to 30 of 48 at day 40, and both brains fall short of
  day 110 (A: 2 of 720 lives; B's remedy 3 0 of 96 at day 40 unselected).
- Selection "tuned a learner" per Builder A and per Builder B's frozen run, yet Builder B calls its
  own priors "a packed habit".
- The exam's pass line rests on the finder, a tool that reads the truth; every animal that has
  lived through the hard season used the finder's full set of acts.
- In the old pen, a grazer that never handled anything matched the best trained brain.
- One untold animal (Builder B's remedy 1) is recorded alive at day 160, against the shared page's
  line that nobody has shown this.

**Day 1, 10, 40, in general.** Almost nothing was measured by day. The measured points are: Builder
A's first-drink share and empty take-ins, its "made takeable" record sizes by day block; Builder
B's remedy 3 drink ranking on days 1 and 3; the old mind's kernel belief on day 35; C3c's harm
belief after one bite; the dish's 0 or 1 lessons.

## Not known

1. **What the old mind does in world A.** I found no run of it there. Answer: run `--mind table`
   in world A on worlds 1 to 12 at eight animals.
2. **The date and order of the dish mind against the pen.** Answer: `git log` on branch `dish`.
3. **The dish mind's cost and its full results.** Read `HANDOVER.md` section 4 in full and the
   `dish` branch's log.
4. **Operations per decision and bytes for the old mind, brain-a and Builder B's brains.** Never
   measured in the record I read. Answer: the meter (T13) run on each.
5. **What any brain holds by day 1, 10 and 40** beyond the few points listed. Answer: save each
   brain at days 1, 10 and 40 (save and load exist in every boundary mind) and read the stores:
   table entries, fast-memory keys, cue values, places.
6. **Whether the old mind's 8.0 / 4.2 / 10.3 survives the new judge on tuning seeds.** E8 reran
   fresh seeds only. Answer: the new judge on seeds 1 to 10.
7. **Builder A's build 2.1 "on" half.** Running when the record ends.
8. **Builder B's remedy 3 selection end and its held-back runs.** Running when the record ends.
9. **Builder B's remedy 4.** Never built or run. Answer: its E-B1 command in Builder B's log.
10. **E41, finder-open.** No numbers. Answer: the run as written in `LOG.md` E41.
11. **Whether brain-a's selected list is a learner and not a habit at 110 days.** The frozen run
    was made at 40 days only.
12. **Builder A's operations per decision and the size of its stores at death.** Not in the log.
13. **What "the dealt animals" in the brief means.** No brain of that name is registered
    (`pen/src/brains.rs`); `pen/src/dealt.rs` reports dealt worlds. I treated the scripted animals as
    the nearest match. The person who wrote the brief would know.
14. **N2's code in detail.** I read its header and `CANDIDATES.md` 28 and 30, not its body.
15. **The exact rules of remedy 1's code** (as distinct from its header). I read the header at
    commit 9a690ed and Builder B's log, not the whole file at that commit.
16. **Whether the 81% and 80% first-drink figures are one figure.** Builder A's log gives "80% (81%)"
    for by day 3 and by day 4.5; `LOG.md` gives 81%. Read as two windows; not checked further.
17. **The one animal of Builder B's remedy 1 alive at day 160:** which world, how it lived, and
    whether the lead counts it. Answer: Builder B's run files for remedy 1 under `pen/out/` on
    `brain-b`, read by animal.
18. **Contract version 2's exact field list** (24-place row, 8 readings, 12 inner senses) is from
    `CONTRACT.md` as summarised; `boundary.rs`'s comment lists the version-1 fields. Answer: read
    `docs/CONTRACT.md` side by side with `boundary.rs`.
