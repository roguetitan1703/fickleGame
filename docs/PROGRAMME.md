# The programme (27 Nov 2026)

**Overtaken, 30 Nov 2026.** This programme is overtaken by `RESEARCH-PLAN.md`, which Om adopted
on 30 Nov 2026 and which is now the one plan. Kept as the record of what was meant then.

Written by the lead after three rounds of reading (`docs/research/00` to `13`). It replaces the
build table in `PLAN.md`. `PROBLEM.md` remains the statement of the problem; where this file
and that one differ on aim or method, this one is later and wins.

## 0. Ruling of 28 Nov 2026 (later than sections 6 and 8, and wins over them)

Om ruled, after the first round of candidates (`CANDIDATES.md` 32 to 36):

1. **One test: the pen.** The small one-animal situations are dropped as a score and are no
   longer reported. A brain is judged by living a whole year in the pen among others, and the
   same run records what the animals did, so that the judge and the fault-finder are one tool.
   Work goes into making that one tool better, not into more tests.
2. **No hand-written behaviour.** The lead does not write rules for what an animal should do.
   The lead may change only three things: what the judge counts; how a brain is trained (how
   long, in which lives); and the design a brain is given to work with (what it can sense and do,
   what it remembers, what is inherited, and the body and world around it).
3. **The judge must not count survival alone.** Counting only who is alive bred an animal that
   lies still all summer. The judge is not to reward activity directly either, for that is a
   behaviour rule by another door. It is to count what a life in nature is paid in: condition at
   winter's end, and later young raised. The record beside it shows what the animals do.
4. **Brains kept and retired.**
   - Kept, main line: the old mind (the learner in `mind.rs`), with its settings inherited.
   - Kept, on trial: the small network trained from nothing, now trained in the pen. It stays
     only if pen training lifts it; it gets one fair trial with a written stop line.
   - Retired: the instinct tree (C3 to C3d; kept in the code only as a yardstick), the reckoning
     brain (C7), the first learner (C1), and the network copied from the instinct tree (N2).
5. Seeds 101 to 130 stay unused until a final comparison.

## 0a. Method, from 28 Nov 2026 (Om: "approach this as serious research")

What was not research in the work up to section 36 of `CANDIDATES.md`, stated plainly: results
rested on one training run each; no spread was reported; there were no floor or ceiling runs in
the pen, so nobody knew whether the pen can tell a good brain from a trivial one; the measure
was changed after seeing results; and brains were dropped on evidence later found unsound.

Rules from now on. A result that breaks one of them is reported as "not yet a result".

1. **A question, a prediction and a stop line are written before a run**, in the log
   (`docs/LOG.md`, one dated entry per experiment: question, prediction, exact commands, numbers,
   what was concluded, what would overturn it). Misses stay in the log.
2. **Seeds are split and never mixed.** Training worlds 11 to 60. Checking worlds 61 to 100,
   used to compare brains; they have now been looked at, so they are no longer blind. Sealed
   worlds 101 to 130, opened once, for the final comparison only. Worlds 1 to 10 are for
   debugging and prove nothing.
3. **Every trained result is repeated.** At least five trainings from different starting draws.
   A claim is made about the spread of the five, never about the best one.
4. **Numbers come with their spread**: mean, lowest and highest run, and a 95% interval over
   worlds. A difference smaller than the spread between repeat trainings is not a difference.
5. **Every comparison has a floor and a ceiling.** Floor: brains that are trivial on purpose
   (rest and eat what is in reach; wander at random). Ceiling: the best figure any brain has
   reached. If a floor brain scores near a real one, the judge is at fault and is mended before
   any brain is.
6. **The judge is checked like any instrument**: the same brain judged twice gives the same
   figure (it must, the world is repeatable); the figure moves when a known fault is put in; and
   it does not move for a change that should not matter.
7. **One change at a time.** When a brain improves, the changed settings are put back one group
   at a time to find which change did the work, before anything is said about why.
8. **A brain is retired only on pen evidence under these rules.** Retirements made before today
   on lab evidence (first learner, small network) are marked weak; the small network is being
   retried for that reason.
9. **Reading before designing.** A design choice cites what was read (`docs/research/`) or says
   that nothing was found.

## 1. The goal, in Om's words

A simulation modelled after the real world, represented so that its essence is kept: land,
nature, animals, genes, heredity, evolution, instincts, memory, how a brain works. It is built
to be observed, because nobody can say in advance what will happen in it. Things he wants to be
able to see: animals migrating; a kind changing over long ages, as whales came to be; real
behaviour such as a crow raising water with stones; people whose way of life changes with their
era; a kingdom, then a city; what people do once their basic needs are met. Many questions are
to be answered with it. Each build is a building on the road and never the goal.

It is not a game to be made entertaining. It is run as research: every choice has its reasons
and its rejected alternatives written down, alternatives are measured, and what others have
done is read first, in full.

## 2. How we work

1. **Read first.** Before a design, the primary papers are read and written up in
   `docs/research`. Reading continues daily and whenever a build waits. Claims that rest on a
   search summary are marked and are not leaned on until someone has read the source.
2. **Record the choice.** Each design decision is written as: the question, the options, the
   evidence for each, the choice, and what result would change it.
3. **Expect before running.** Expectations are written before any run, per option.
4. **One change at a time.** An experiment varies one thing. Everything else is on the
   held-constant list (section 5).
5. **Measure with spread.** Thirty seeds per setting unless stated; results are reported as a
   middle value and a range, never the best run. Failures are kept.
6. **Judge by what appears unwritten.** A layer of the model is sound when real behaviours that
   were not written into the rules appear from them (section 3). This is the method ecologists
   call pattern-oriented modelling; its founding paper is on the reading list and has not yet
   been read by us.
7. **Who does what.** The lead reads, designs, writes specifications and expectations, and
   judges. Workers build and run and report numbers.

## 3. The ladder of things to observe

Each rung lists what must exist, what stays fixed, and the behaviours that must appear without
being written in. A rung is not started until the one below has passed.

| Rung | What we should be able to observe | Needs | Held fixed | Must appear unwritten |
|---|---|---|---|---|
| 0 | A body whose daily sums match a real animal of its size | Body rules from measured figures (section 4) | Everything else | Nothing; this is calibration against a table of real figures |
| 1 | One animal living through years | The brain (section 6) | Other animals as now, no breeding, instincts hand-fed | Fattens before winter; shelters from wind and wet; rests at night; mixes its diet and avoids what sickened it; drinks less on green food; returns to places that fed it |
| 2 | Animals among others | A hunter, flesh as food, breeding and young, refuges; each added alone | Body plan, instincts, plants | Hunter and prey both persist; feeding gives way to watchfulness when danger is near and not when starving; young stay near the mother; rank forms from wins and losses; huddling in cold |
| 3 | Heredity | Genes for body sizes, comfort levels, inborn links, learning settings, brain size | Plants, land | Bodies drift under pressure within 10 to 400 generations; what was learned becomes inborn where the world is steady; kinds part where groups are partly separated |
| 4 | Movement over land | A world larger than a pen, and the join between fine and coarse (ours to invent) | | Seasonal movement; home ranges; return to breeding places |
| 5 | Habits that outlive their finder | Copying that favours the better-off, several bands | | A seeded habit persists in at least one band of three; habits differ between bands |
| 6 | Thinking ahead | A learned picture of what follows what, run forward before acting | | An animal solves a problem on first meeting that needs two steps (the crow and the pot); food hidden for later |
| 7 | Signals with meaning | Inborn signal forms, learned meanings | | Changing a signal changes the listener's act |
| 8 | Making and staying put | Joining and shaping things, stores, shelters | Materials table hand-written | Made things that last and are reused by others |
| 9 | People and eras | An open list of needs, some never met by a full stomach | | What they do changes when the easy needs are met |

Rungs 4, 6, 7 and 9 each contain something nobody has done cheaply. Those are marked in
section 9.

## 4. Rung 0: the body

**Choice.** Build on the measured-terms energy budget (Sibly and others 2013), with the
standard heat model (heat loss is conductance times the gap between body and air), and the
split of the body into lean tissue and fat used for polar bears. **Rejected:** dynamic energy
budget theory, because its "reserve" cannot be weighed (it is 92% of a fox by weight in the
standard collection) and its starvation rule had to be rebuilt by hand in the one general
individual-based version; the growth-only models, because they have no store, feeding or
temperature. Source: `research/12`.

**State of one body:** lean mass, fat, gut contents, body water, core temperature, coat, how
grown it is, breeding load, damage, and an inner clock of day length. Every number follows from
body mass, so a body of another size needs no new rules.

**What changes from the pen today:**
- Cold begins where heat made at rest no longer covers heat lost: 3 to 7 degrees for 6 kg, near
  minus 13 with a winter coat, far higher in wind, wet or while active. The pen's cost per
  degree is already right; its fixed 18 degree start is wrong.
- Fat store limited by body mass (up to about 40%), not by a fixed number; lean tissue is
  burned when fat is gone, and death comes from wasting.
- Day length drives targets for fat and coat. This is the inborn autumn appetite.
- Water comes with food and from burning fuel; green food nearly covers it, dry food does not.
- A ceiling on how much can be eaten and spent in a day (2.5 to 5 times the resting rate).
- Growth from birth, the cost of young, and ageing are specified now and switched on at rung 2.

**Passes when** a table of our animal's daily sums in summer and winter, at rest and active,
sits within the ranges of the real figures in `research/04` and `research/12`.

**Unread sources this rests on:** Sibly 2013 in full; the fat-against-size equation (from
memory in the report). To be read before the specification is final.

## 5. Held constant until a rung unfreezes it

Land, weather and seasons as they are; plants as amounts per square with fixed regrowth (no
single trees); the hand-written table of materials; the pen's size and step; the body plan
(until rung 3); instincts, hand-fed as data (until rung 3); the set of primitive acts; the
recorder of the big world; the screen and the art.

## 6. Rung 1: the brain, chosen by measurement

### 6.1 What the reading settled and did not

- Nobody has run any of the candidate kinds in an animal with many bodily needs. Per-need
  learners beat one learner for all in two small grid studies (18.2 against 6.3; and an
  advantage that grows with the number of needs). That is the best evidence there is, and it is
  thin.
- "One learner per need" and "learn what follows what, valued by present needs" are the same
  tables when what is predicted is the change in each need (`research/09`). They are one
  candidate with switches.
- The circuit modelled on the brain's action-picker is a way of choosing, not a brain. It is a
  factor that any candidate can use (`research/10`).
- Real animals show three patterns together: a cue's pull changes at first meeting after the
  body changes; an act usually changes only after the outcome is met again in the new state;
  an overtrained habit does not change. No single simple learner shows all three.
- Small inherited networks learn fast in life only after hundreds of thousands of evolved
  lives; the general rule without that needs thousands of tries per lesson (`research/11`).
- Networks that learn inside a frozen set of weights do so over a few thousand steps at most;
  a life here is half a million steps a year. Learning by small updates during life now works
  for single aims, and has not been shown with several needs (`research/13`).

### 6.2 The candidates

All share one body, the same senses (nearby things as rows of measured properties, the body's
needs, inner senses), the same primitive acts, and the same teaching signals (the change in
each need). The table mind is kept only as the floor.

| | Candidate | What it stores and does | Lead's expectation before measuring | Chief doubt |
|---|---|---|---|---|
| C1 | Need columns | For each act and each banded sense, the expected future change in every need. Choice weighs these by how deprived each need is now. Learns from the act actually taken. Switches: weights follow the body at once or not; replay at rest or not | Best on first winter and on many needs; shows first-meeting change; never forms a habit | Slow on long chains; predictions tied to its own past behaviour |
| C2 | Critics and a doer | The same per-need predictions as judges, plus a separate table of urges to act, taught by them. Inborn links are the starting urges | Slower to change when needs change, like a habit; steadier behaviour; best fit for hand-fed instincts | More parts to get wrong; no published many-need test |
| C3 | Instinct tree with tuned strengths | The ethologists' hierarchy: needs and stimuli flow down fixed links to acts. Link strengths inherited, then adjusted in life by comparing the expected effect of an act with the measured one | Strong from the first day; weak when the world changes | Hundreds of strengths to set; little evidence on tuning them |
| C4 | Inherited network that rewires in life | About 1,400 links; rules for changing them are inherited per group of links | Helpless without a long history of breeding; after it, quick recovery from changes of a familiar kind | Evolution may switch the learning off |
| C5 | Shared deep network, fixed in life | One network for the kind, trained across lives; each animal learns only through its own running memory; one value per need; a head predicting what comes next | Competent inside what it was trained on; poor outside; reasons hard to read | Learning in memory has never been shown to last a life |
| C6 | Private deep learner | A small network per animal (about 15,000 numbers) learning by small updates in life, started from inherited values | Like C2 with more capacity; needs most of a year to become competent | Unproven with several needs; 1.2 GB for 10,000 animals |

**Dropped, with reasons:** rule sets with wildcards (fail on long chains and look-alike places;
never bred across generations; their one model-learning form did not finish a 9 by 9 maze in
32,000 decisions); the full sense-to-sense picture of what follows what (ten million numbers per
animal) as a first brain, though it returns at rung 6 in a smaller form.

**A factor crossed with the candidates:** how the winner is picked (highest wins with a bonus
for the act under way; or the action-picker circuit).

**The lead's guess, recorded so it can be wrong:** C1 wins rung 1; the brain we keep is C1 and
C2 joined, with the choice between them by how sure each is, because that is what gives all
three animal patterns.

### 6.2a What round one changed (27 Nov; details in `CANDIDATES.md` sections 10 to 17)

- **Outcome on the tuning seeds:** old mind 4 of 11 situations, hand-written forager 3,
  C3 5. C1 failed by the line written before its run (0; 3 with replay). C2 was not built,
  its judges being C1. The lead's guess above ("C1 wins") was wrong.
- **Why:** a stored worth for an act on a kind of thing cannot see where the thing is or
  how high the needs stand. C3 works because it works worth out from what is so now.
- **Round two** is therefore two candidates: C7, which learns facts about the world and
  reckons each option by how much better off it leaves the body per minute, and C3b, C3
  with each known limit patched by a rule of its own. C4, C5 and C6 come after, since the
  misses so far were missing rules and not a lack of capacity.
- **Changed in the practice of the tests:** eleven situations with three variants each
  (`TESTS.md`); two hand-written baselines (forager, plan) beside the old mind; the alone
  need held at 0 where there is one animal; what an act changed is taken before a need's
  ceiling (`BOUNDARY.md` item 10); T4 and T34 judge "fed" by the energy need, not by a
  figure in kJ; tuning seeds 1 to 10 with counted passes, test seeds 101 to 130 run once at
  the end for every mind together.
- **A fifth inborn link** was needed by every candidate: an untried thing is worth a try.

### 6.3 Fair conditions

- Same seeds, same founder bodies, same hand-fed instincts where a candidate can take them.
- **An equal allowance of earlier lives.** Some candidates are nothing without a history (C4,
  C5). So each is measured at two allowances: none, and 50,000 lives (about 8 hours of the pen
  at today's speed) spent however that candidate uses a history: breeding its settings, breeding
  its rules, or training its weights. A candidate that cannot start at "none" is recorded as
  such; that is a finding, since instincts are meant to be fed by hand for now.
- Cost is measured, not estimated: operations per decision and bytes per animal, from a meter
  at the boundary between body and mind.

### 6.4 The test situations, fixed before any candidate is built

| # | Situation | Measure |
|---|---|---|
| T1 | Food and water far apart | Days lived; mean distance of needs from comfort; evenness between needs |
| T2 | A full year with winter | Share alive in spring; fat on the first cold day |
| T3 | A known food place goes empty and another fills | Visits wasted before switching |
| T4 | A food that sickens hours later | Meals of it before it is refused; whether a harmless food eaten beside it is wrongly refused |
| T5 | The body changes so a never-wanted thing is now needed | (a) approach to its cue before tasting; (b) change in the act after one tasting; (c) the same after long overtraining |
| T6 | Two strong needs evenly matched, resources apart; and a useless act made tempting | Switches per hour; acts left unfinished |
| T7 | A lesser need's resource lies on the way to a greater one | Share of passes on which it is taken |
| T8 | A hazard between the animal and food | Path taken; injuries per meal |
| T9 | Needs raised from 2 to 4 to 7 to 10 | Days lived against number of needs |
| T10 | Free wandering while sated, then a need arises | Time to the resource against a naive animal |
| T11 | The world's rules change in mid-life, and again late in life | Recovery time early against late |
| T12 | The body changes (a part lost) | Recovery of feeding rate |
| T13 | Cost | Operations per decision; bytes per animal |
| T14 | Reasons | Share of acts for which removing the logged cause changes the act |

T1, T6, T7 and T8 come from the tests the earlier authors used (`research/10`, section c); T5
and T10 from the animal experiments (`research/09`); T11 from the loss-of-plasticity work
(`research/13`). Situations for copying, signals and thinking ahead are written when their
rungs come.

## 7. The boundary between body and mind

One interface: the body hands the mind its senses and the changes in its needs; the mind hands
back an act. Behind it any candidate plugs in. It carries the cost meter and the log of every
act (who, what act on what thing as measured amounts, the change in each need, and the cause
the mind gives). A mind's whole state can be saved and loaded, which is also what the later
test-bench use and "save the creatures" need. The simulation core stays exactly repeatable, so
any network runs in whole-number arithmetic inside it; training may happen outside.

## 8. Order of work

1. The boundary, the act log and the cost meter; the table mind moved behind the boundary
   unchanged, and shown to give the same world as before.
2. The body specification (lead), then built; the calibration table checked.
3. The test situations built as pen set-ups; the table mind run through them for the floor.
4. Candidate specifications, one page each (lead); built in the order C1, C2, C3, then C6, C4,
   C5, since the last three need the earlier-lives tooling. *As it went (27 Nov):* C1 and C3
   built, C2 not; then round two, C3b and C7 (section 6.2a); the networks after that.
5. The comparison, written up with spread; the choice recorded with its reasons.
6. Rung 2, one addition at a time.

Steps 1 and 2 can be built at the same time; they touch different files.

## 9. Where nobody has gone, and what we do about it

| Gap | Rung | Our stance |
|---|---|---|
| One brain keeping many bodily needs in balance, measured | 1 | Our comparison is new work; write it up as such |
| A set-of-things input with no type labels | 1 | Required by our law; every published network was given types. Test early in C5 |
| Learning in memory that lasts a life | 1 | C5 tests it; expect failure and record how it fails |
| Joining a detailed place to a coarse world without losing learners | 4 | Until solved, everything that learns runs as an individual |
| Thinking ahead, cheaply, for many animals | 6 | Designed when rung 5 passes; the small picture of what follows what is the starting point |
| Signals by convention; honesty under conflict | 7 | Start from inborn forms and learned meanings |
| Materials that arise unlisted | 8 | Parked; the table is hand-written |
| A world that keeps producing new things | all | Other living things as the main problem; problems that grow with ability; a world that accumulates |
| Needs beyond the body | 9 | The needs list is open from rung 1; read first (section 10) |

## 10. Reading queue

1. Pattern-oriented modelling (Grimm and others 2005), since our method of judging rests on it.
2. Sibly and others 2013 in full, and the fat-against-size source, before the body is final.
3. Singh, Lewis, Barto and Sorg 2010 on rewards that serve survival without being survival, and
   the work on wanting to know and wanting to master, for needs beyond the body.
4. Daw, Niv and Dayan 2005 in full, for how a habit system and a foresight system share control.
5. Tyrrell's thesis, for the one large head-to-head of ways to choose. It exists only as an
   archive file; downloading it needs Om's word.
6. The Animal-AI test set, for more test situations.
7. Henrich 2004 and Enquist 2010 in full, before rung 5.
